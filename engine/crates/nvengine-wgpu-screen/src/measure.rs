// SPDX-License-Identifier: GPL-3.0-only

//! How long the graphics card takes for each effect.
//!
//! Bevy has the card write down the time at the beginning and at the end of a pass, when the driver can, but only in a
//! program that asks for it with [`PassTimesPlugin`](crate::PassTimesPlugin): it costs a little in every frame, so nobody
//! measures unless somebody looks. The numbers come some frames later, under the name of the pass. The time that the
//! processor needs to ask for a pass is known on every machine, but it says nothing about what the effect costs, so it
//! is never shown in the place of the other one.

use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use bevy::app::App;
use bevy::diagnostic::{Diagnostic, DiagnosticPath, DiagnosticsStore};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::platform::time::Instant;
use bevy::render::renderer::RenderDevice;
use nvengine_looks::{Cost, Costs};
use nvengine_settings::Settings;
use nvengine_wgpu_seam::CameraNeeds;

/// So many frames may go by without a new time of a pass. Then nothing draws it now, such as rays of the sun at night, and what it
/// cost before says nothing about this picture. Bevy keeps as many times of each pass.
const FRAMES_WITHOUT: u32 = 120;

/// The names of passes.
type Passes = &'static [&'static str];

/// Something that a folder adds to the picture and that the player can switch.
#[derive(Debug, Clone, Copy)]
pub struct Effect {
    /// The name of the setting that switches it. The page of settings can show the time beside it.
    pub switch: &'static str,
    /// The passes that it draws with these settings, or nothing when it is off.
    ///
    /// A pass has the name under which it is timed: `time_span` or `pass_span` of the recorder of Bevy, which Bevy's own effects
    /// call too. No other effect uses that name, because a time is known by the name alone; two that are on with the same name
    /// are a fault in the code, which a test of this crate refuses. An effect without a pass of its own, such as one inside the
    /// drawing of the things, gives an empty list, and then its time is shown as not measured.
    pub passes: fn(&Settings) -> Option<Passes>,
    /// What it needs of the camera while it is on. The camera has it only as long as some effect needs it.
    pub needs: CameraNeeds,
}

/// What an effect asks besides its settings, keyed by the switch that switches it.
///
/// [`Effect::passes`] says what an effect draws with the settings alone. Two things outside the settings decide as
/// well: whether the card can draw the effect at all, and whether the passes that are drawn for what it needs of the
/// camera count, which they do only while nothing else that is on needs the same. Both are asked here, in one place
/// for all folders, so that no folder keeps a list of the others.
#[derive(Resource, Default)]
// state: presentation
pub struct Asks(HashMap<&'static str, Ask>);

/// What one effect asks besides its settings.
#[derive(Clone, Copy, Default)]
pub struct Ask {
    /// Whether the card can draw the effect at all, asked with the card, or none when every card can. Without a card
    /// nothing is drawn, and the question is answered as yes.
    pub card: Option<fn(Option<&RenderDevice>) -> bool>,
    /// Passes that are drawn for what the effect needs of the camera. They count only while nothing else that is on
    /// needs any of what the effect needs, and they stand here and not in [`Effect::passes`], so that whether the
    /// effect is on never depends on what the others need. One pass can serve several needs at once — Bevy draws the
    /// depths and the normals in one pass — and a time is known by the name of the pass alone, so such a pass is not
    /// counted while any one of what it serves is needed by something else, even where the rest is this effect's own.
    pub for_needs: Passes,
}

impl Asks {
    /// What the effect with this switch asks, or nothing when it asks nothing besides its settings.
    #[must_use]
    pub fn of(&self, switch: &str) -> Ask {
        self.0.get(switch).copied().unwrap_or_default()
    }
}

/// Adds what an effect asks besides its settings. Call it in the plugin that declares the setting, as the line of the
/// setting is added to the looks.
///
/// # Panics
///
/// Panics when the switch has an ask already, which is a fault in the code.
pub fn add_ask(app: &mut App, switch: &'static str, ask: Ask) {
    app.init_resource::<Asks>();
    let mut asks = app.world_mut().resource_mut::<Asks>();
    assert!(
        asks.0.insert(switch, ask).is_none(),
        "the switch `{switch}` has an ask already, which is a fault in the code"
    );
}

/// The effects of every folder.
#[derive(Resource, Default)]
// state: presentation
pub struct Folders(Vec<(&'static str, Vec<Watched>)>);

/// An effect, with what it draws while it is on.
struct Watched {
    effect: Effect,
    draws: Option<Draws>,
}

/// What an effect draws, and since when.
struct Draws {
    passes: Vec<&'static str>,
    since: Instant,
    /// The settings as they were when the drawing began. A time from before a change of them, such as another step of
    /// quality, says nothing about the picture now: a pass that stays the same may be drawn another way.
    revision: u64,
    /// For each pass the moment of its newest time, and how many frames ago that one came.
    newest: Vec<(Option<Instant>, u32)>,
}

impl Folders {
    /// What the effects need together that are on.
    pub fn need(
        &self,
        settings: &Settings,
        asks: &Asks,
        card: Option<&RenderDevice>,
    ) -> CameraNeeds {
        let effects = self.0.iter().flat_map(|(_, effects)| effects);
        let on = effects.filter(|watched| {
            is_drawn(
                &watched.effect,
                &asks.of(watched.effect.switch),
                settings,
                card,
            )
        });
        on.fold(CameraNeeds::default(), |sum, watched| {
            or(sum, watched.effect.needs)
        })
    }

    /// What the effects need together that are on, besides each one in turn, and what the parts ask besides the
    /// folders: for each effect, what else draws what it needs, so that a pass drawn for what it needs is not counted
    /// while something else draws it anyway.
    fn besides(
        &self,
        settings: &Settings,
        asks: &Asks,
        card: Option<&RenderDevice>,
        asked: CameraNeeds,
    ) -> Vec<CameraNeeds> {
        let effects: Vec<&Watched> = self
            .0
            .iter()
            .flat_map(|(_, effects)| effects.iter())
            .collect();
        let on: Vec<bool> = effects
            .iter()
            .map(|watched| {
                is_drawn(
                    &watched.effect,
                    &asks.of(watched.effect.switch),
                    settings,
                    card,
                )
            })
            .collect();
        (0..effects.len())
            .map(|at| {
                let mut sum = asked;
                for (other, watched) in effects.iter().enumerate() {
                    if other != at && on[other] {
                        sum = or(sum, watched.effect.needs);
                    }
                }
                sum
            })
            .collect()
    }

    /// Says no when two effects that are on draw a pass of the same name: a time is known by the name alone, so the
    /// number of the one would be taken for that of the other.
    ///
    /// Names both folders and both switches. Only a test asks this in every build with every effect on: while the
    /// program runs the names never change, and a fault in the code must not stop the game of a player.
    fn the_same_name_twice(
        &self,
        settings: &Settings,
        asks: &Asks,
        card: Option<&RenderDevice>,
        besides: &[CameraNeeds],
    ) -> Option<String> {
        // The pass and who draws it: the folder and the switch of the effect.
        let mut owner: BTreeMap<&str, (&str, &str)> = BTreeMap::new();
        let mut at = 0;
        for (folder, effects) in &self.0 {
            for watched in effects {
                let passes = counted(
                    &watched.effect,
                    &asks.of(watched.effect.switch),
                    settings,
                    card,
                    besides[at],
                );
                at += 1;
                let Some(passes) = passes else {
                    continue;
                };
                let is_mine = (*folder, watched.effect.switch);
                for pass in passes {
                    let is_taken = owner.get(pass).is_some_and(|other| *other != is_mine);
                    if is_taken {
                        let (other_folder, other_switch) = owner[pass];
                        return Some(format!(
                            "the pass `{pass}` is drawn by the effect of `{other_folder}` switched by \
                             `{other_switch}` and by that of `{folder}` switched by `{}`",
                            watched.effect.switch
                        ));
                    }
                    owner.insert(pass, is_mine);
                }
            }
        }
        None
    }
}

/// What two needs of the camera make together.
fn or(one: CameraNeeds, other: CameraNeeds) -> CameraNeeds {
    let CameraNeeds {
        depths,
        brighter_than_white,
        normals,
        movement,
    } = one;
    let CameraNeeds {
        depths: other_depths,
        brighter_than_white: other_brighter,
        normals: other_normals,
        movement: other_movement,
    } = other;
    CameraNeeds {
        depths: depths || other_depths,
        brighter_than_white: brighter_than_white || other_brighter,
        normals: normals || other_normals,
        movement: movement || other_movement,
    }
}

/// Whether the effect is drawn with these settings on this card: what its passes say, and what the card can do. The
/// card is asked in the same way as the camera is equipped, so that a pass is never named, lent or counted for an
/// effect that no card draws.
fn is_drawn(effect: &Effect, ask: &Ask, settings: &Settings, card: Option<&RenderDevice>) -> bool {
    (effect.passes)(settings).is_some() && ask.card.is_none_or(|can| can(card))
}

/// The passes that count for the effect now, or nothing when it is off: its own, and the ones drawn for what it needs
/// of the camera while nothing else that is on needs any of what it needs.
fn counted(
    effect: &Effect,
    ask: &Ask,
    settings: &Settings,
    card: Option<&RenderDevice>,
    besides: CameraNeeds,
) -> Option<Vec<&'static str>> {
    if !is_drawn(effect, ask, settings, card) {
        return None;
    }
    let mut passes: Vec<&'static str> = (effect.passes)(settings).unwrap_or(&[]).to_vec();
    let CameraNeeds {
        depths,
        brighter_than_white,
        normals,
        movement,
    } = effect.needs;
    // Whether anything else that is on needs any of what this effect needs: then the passes drawn for what
    // it needs are not counted as its own cost. A pass that serves several needs is one time under one name, so it
    // stays uncounted while any one of them is shared, even where the others are this effect's own.
    let shared = (depths && besides.depths)
        || (brighter_than_white && besides.brighter_than_white)
        || (normals && besides.normals)
        || (movement && besides.movement);
    if !shared {
        passes.extend(ask.for_needs);
    }
    Some(passes)
}

/// Adds the effects of a folder under its name. This crate does it with every folder that the build found, and a test with one that
/// it made up.
///
/// # Panics
///
/// Panics when nobody declared the setting that switches one of the effects, which is a fault in the code.
pub fn add_folder(app: &mut App, name: &'static str, effects: Vec<Effect>) {
    let settings = app.world().get_resource::<Settings>();
    for Effect { switch, .. } in &effects {
        let is_declared = settings.is_some_and(|settings| settings.value(switch).is_some());
        assert!(
            is_declared,
            "an effect of `{name}` is switched by `{switch}`, which is no setting"
        );
    }
    let watched = |effect| Watched {
        effect,
        draws: None,
    };
    let effects = effects.into_iter().map(watched).collect();
    app.init_resource::<Folders>();
    app.world_mut()
        .resource_mut::<Folders>()
        .0
        .push((name, effects));
}

impl Watched {
    /// What the effect costs, or nothing when it is off.
    fn cost(
        &mut self,
        settings: &Settings,
        store: &DiagnosticsStore,
        ask: &Ask,
        card: Option<&RenderDevice>,
        besides: CameraNeeds,
    ) -> Option<Cost> {
        let passes = counted(&self.effect, ask, settings, card, besides);
        let revision = settings.revision();
        let is_new = self
            .draws
            .as_ref()
            .map(|draws| (&draws.passes, draws.revision))
            != passes.as_ref().map(|passes| (passes, revision));
        if is_new {
            // What was measured before belongs to other passes, to another time or to another step of quality: a pass
            // that stays the same may be drawn another way now.
            self.draws = passes.map(|passes| {
                let newest = vec![(None, 0); passes.len()];
                Draws {
                    passes,
                    since: Instant::now(),
                    revision,
                    newest,
                }
            });
        }
        let draws = self.draws.as_mut()?;
        if draws.passes.is_empty() {
            return Some(Cost::NotMeasured);
        }
        let since = draws.since;
        let passes = draws.passes.iter().zip(&mut draws.newest);
        let costs = passes.map(|(pass, newest)| of_pass(pass, since, newest, store));
        // Each of them is asked, so that every one counts its frames.
        let costs: Vec<_> = costs.collect();
        Some(costs.into_iter().sum())
    }
}

/// The average of the last times of a pass, as long as new ones come.
fn of_pass(
    pass: &str,
    since: Instant,
    (newest, frames): &mut (Option<Instant>, u32),
    store: &DiagnosticsStore,
) -> Cost {
    let path = DiagnosticPath::from_components(["render", pass, "elapsed_gpu"]);
    let pass = store.get(&path);
    let last = pass.and_then(Diagnostic::measurement);
    let last = last.map(|time| time.time);
    if last == *newest {
        *frames = frames.saturating_add(1);
    } else {
        (*newest, *frames) = (last, 0);
    }
    if *frames >= FRAMES_WITHOUT {
        return Cost::NotMeasured;
    }
    let times = pass.into_iter().flat_map(Diagnostic::measurements);
    let times = times.filter(|time| time.time >= since);
    // A clock that began anew between the two gives no time.
    let times = times.filter_map(|time| Duration::try_from_secs_f64(time.value / 1000.0).ok());
    let (sum, count) = times.fold((Duration::ZERO, 0), |(sum, count), time| {
        (sum + time, count + 1)
    });
    sum.checked_div(count)
        .map_or(Cost::NotMeasured, Cost::Measured)
}

/// Says in the log when two effects that are on together draw a pass of the same name, once for each change of the
/// settings. It looks only when they change, and a fault like this in the code must not stop the game of a player.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn warn_of_the_same_name_twice(
    folders: Res<'_, Folders>,
    settings: Res<'_, Settings>,
    asks: Res<'_, Asks>,
    asked: Res<'_, CameraNeeds>,
    device: Option<Res<'_, RenderDevice>>,
    mut last: Local<'_, u64>,
) {
    let revision = settings.revision();
    if *last == revision {
        return;
    }
    *last = revision;
    let card = device.as_deref();
    let besides = folders.besides(&settings, &asks, card, *asked);
    if let Some(what) = folders.the_same_name_twice(&settings, &asks, card, &besides) {
        tracing::warn!("{what}");
    }
}

/// Writes down what each effect costs that is on.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn measure(
    mut folders: ResMut<'_, Folders>,
    mut costs: ResMut<'_, Costs>,
    settings: Res<'_, Settings>,
    store: Res<'_, DiagnosticsStore>,
    asks: Res<'_, Asks>,
    asked: Res<'_, CameraNeeds>,
    device: Option<Res<'_, RenderDevice>>,
) {
    let card = device.as_deref();
    // What else draws what each effect needs, asked once here for all folders, and what the parts ask besides them.
    let besides = folders.besides(&settings, &asks, card, *asked);
    let mut at = 0;
    for (name, effects) in &mut folders.0 {
        let of_effects = effects.iter_mut().filter_map(|watched| {
            let besides = besides[at];
            at += 1;
            let ask = asks.of(watched.effect.switch);
            let cost = watched.cost(&settings, &store, &ask, card, besides)?;
            Some((watched.effect.switch, cost))
        });
        costs.set(name, of_effects);
    }
}

#[cfg(test)]
mod tests {
    use bevy::diagnostic::DiagnosticMeasurement;
    use nvengine_settings::{SettingDef, SettingKey, SettingKind, SettingValue};

    use super::*;

    /// One of two ways to draw it, one that is seen nowhere by itself, or off.
    const MIST: SettingKey<String> = SettingKey::new("example.mist");

    fn mist() -> Watched {
        let passes = |settings: &Settings| match settings.get(MIST).as_str() {
            "thin" => Some(["mist"].as_slice()),
            "thick" => Some(["mist", "more_mist"].as_slice()),
            "inside" => Some([].as_slice()),
            _ => None,
        };
        let effect = Effect {
            switch: MIST.name(),
            passes,
            needs: CameraNeeds::default(),
        };
        Watched {
            effect,
            draws: None,
        }
    }

    fn settings() -> Settings {
        let options = ["off", "thin", "thick", "inside"];
        let def = SettingDef::choice(MIST, "Mist", "Mist over water.", &options, "off");
        let mut settings = Settings::default();
        settings.declare(def.graphics_addition()).unwrap();
        settings
    }

    /// The card took so many milliseconds for a pass.
    fn took(store: &mut DiagnosticsStore, pass: &str, field: &str, value: f64) {
        let path = DiagnosticPath::from_components(["render", pass, field]);
        if store.get(&path).is_none() {
            store.add(Diagnostic::new(path.clone()));
        }
        let time = Instant::now();
        let measurement = DiagnosticMeasurement { time, value };
        store.get_mut(&path).unwrap().add_measurement(measurement);
    }

    /// What an effect costs in a test, where no card and nothing else asks anything.
    fn cost_of(
        watched: &mut Watched,
        settings: &Settings,
        store: &DiagnosticsStore,
    ) -> Option<Cost> {
        watched.cost(
            settings,
            store,
            &Ask::default(),
            None,
            CameraNeeds::default(),
        )
    }

    #[test]
    #[should_panic(
        expected = "an effect of `air` is switched by `example.mist`, which is no setting"
    )]
    fn an_effect_with_a_switch_that_is_no_setting_is_a_fault_in_the_code() {
        add_folder(&mut App::new(), "air", vec![mist().effect]);
    }

    #[test]
    fn a_time_is_that_of_the_passes_that_are_drawn_now() {
        let (mut mist, mut settings) = (mist(), settings());
        let mut store = DiagnosticsStore::default();
        let set = |settings: &mut Settings, to: &str| {
            settings
                .set(MIST.name(), SettingValue::Text(to.to_owned()))
                .unwrap();
        };
        let measured = |micros| Some(Cost::Measured(Duration::from_micros(micros)));
        let unknown = Some(Cost::NotMeasured);
        assert_eq!(cost_of(&mut mist, &settings, &store), None);

        set(&mut settings, "thin");
        assert_eq!(cost_of(&mut mist, &settings, &store), unknown);
        // The time of the processor is no time of the card.
        took(&mut store, "mist", "elapsed_cpu", 9.0);
        assert_eq!(cost_of(&mut mist, &settings, &store), unknown);
        took(&mut store, "mist", "elapsed_gpu", 1.0);
        took(&mut store, "mist", "elapsed_gpu", 2.0);
        took(&mut store, "mist", "elapsed_gpu", -5.0);
        assert_eq!(cost_of(&mut mist, &settings, &store), measured(1500));
        // Nothing draws it for a while, and then something does.
        for _ in 1..FRAMES_WITHOUT {
            assert_eq!(cost_of(&mut mist, &settings, &store), measured(1500));
        }
        assert_eq!(cost_of(&mut mist, &settings, &store), unknown);
        took(&mut store, "mist", "elapsed_gpu", 3.0);
        assert_eq!(cost_of(&mut mist, &settings, &store), measured(2000));

        // Of two passes both have to be measured, and what is older does not count.
        set(&mut settings, "thick");
        assert_eq!(cost_of(&mut mist, &settings, &store), unknown);
        took(&mut store, "mist", "elapsed_gpu", 3.0);
        assert_eq!(cost_of(&mut mist, &settings, &store), unknown);
        took(&mut store, "more_mist", "elapsed_gpu", 0.5);
        assert_eq!(cost_of(&mut mist, &settings, &store), measured(3500));

        set(&mut settings, "inside");
        assert_eq!(cost_of(&mut mist, &settings, &store), unknown);
        set(&mut settings, "off");
        assert_eq!(cost_of(&mut mist, &settings, &store), None);
        set(&mut settings, "thin");
        assert_eq!(cost_of(&mut mist, &settings, &store), unknown);
    }

    /// Another step of quality draws the same pass another way, so what it cost before does not count. A change that
    /// changes no value keeps the times.
    #[test]
    fn a_time_from_before_a_change_of_the_quality_does_not_count_after_it() {
        const STEP: SettingKey<String> = SettingKey::new("example.step");
        let (mut mist, mut settings) = (mist(), settings());
        let options = ["low", "high"];
        let def = SettingDef::choice(STEP, "Step", "How fine.", &options, "low");
        settings.declare(def).unwrap();
        let mut store = DiagnosticsStore::default();
        let set_mist = |settings: &mut Settings, to: &str| {
            settings
                .set(MIST.name(), SettingValue::Text(to.to_owned()))
                .unwrap();
        };
        let step = |settings: &mut Settings, to: &str| {
            settings
                .set(STEP.name(), SettingValue::Text(to.to_owned()))
                .unwrap();
        };
        step(&mut settings, "low");
        set_mist(&mut settings, "thin");
        assert_eq!(
            cost_of(&mut mist, &settings, &store),
            Some(Cost::NotMeasured)
        );
        took(&mut store, "mist", "elapsed_gpu", 1.0);
        took(&mut store, "mist", "elapsed_gpu", 2.0);
        let measured = Some(Cost::Measured(Duration::from_micros(1500)));
        assert_eq!(cost_of(&mut mist, &settings, &store), measured);
        // Another step of quality: the pass stays the same, but what it cost before says nothing about this picture.
        step(&mut settings, "high");
        assert_eq!(
            cost_of(&mut mist, &settings, &store),
            Some(Cost::NotMeasured)
        );
        took(&mut store, "mist", "elapsed_gpu", 4.0);
        assert_eq!(
            cost_of(&mut mist, &settings, &store),
            Some(Cost::Measured(Duration::from_micros(4000)))
        );
        // A value that does not change keeps the times, because nothing else was drawn.
        step(&mut settings, "high");
        assert_eq!(
            cost_of(&mut mist, &settings, &store),
            Some(Cost::Measured(Duration::from_micros(4000)))
        );
    }

    /// A second effect of another folder that draws the same pass: a time is known by the name alone, so that is
    /// refused with both names.
    #[test]
    fn two_folders_that_draw_a_pass_of_the_same_name_are_refused() {
        const HAZE: SettingKey<bool> = SettingKey::new("example.haze");
        let mut settings = settings();
        let def = SettingDef::switch(HAZE, "Haze", "Haze over water.", true);
        settings.declare(def).unwrap();
        settings
            .set(MIST.name(), SettingValue::Text("thin".to_owned()))
            .unwrap();
        let haze = Effect {
            switch: HAZE.name(),
            passes: |settings| settings.get(HAZE).then_some(&["mist"]),
            needs: CameraNeeds::default(),
        };
        let mut app = App::new();
        app.insert_resource(settings)
            .init_resource::<Costs>()
            .init_resource::<Asks>()
            .init_resource::<CameraNeeds>();
        app.insert_resource(DiagnosticsStore::default());
        add_folder(&mut app, "air", vec![mist().effect]);
        add_folder(&mut app, "fog", vec![haze]);
        let settings = app.world().resource::<Settings>().clone();
        let folders = app.world().resource::<Folders>();
        let (asks, asked) = (
            app.world().resource::<Asks>(),
            *app.world().resource::<CameraNeeds>(),
        );
        let besides = folders.besides(&settings, asks, None, asked);
        let refused = folders.the_same_name_twice(&settings, asks, None, &besides);
        let refused =
            refused.expect("two effects that are on draw the pass `mist` with the same name");
        for (folder, switch) in [("air", MIST.name()), ("fog", HAZE.name())] {
            assert!(
                refused.contains(folder) && refused.contains(switch),
                "both are not named: {refused}"
            );
        }
    }

    /// Every effect that the build found: no two folders may draw a pass of the same name, because a time is known by the
    /// name alone. One effect can switch another one off, as a smaller picture does with the shade in corners, so they are
    /// never all on together: each is switched on by itself, in every kind that it has, and the names of all are compared.
    /// Two effects of one folder can share a pass when they are never on at the same time, so these are switched on in
    /// pairs, and only what is on together may not share one. This is the one place that refuses it, so that a fault in the
    /// code of a folder is found before the game of a player shows it.
    #[test]
    fn no_two_folders_draw_a_pass_of_the_same_name() {
        // The folders bring plugins of their own, such as bloom, which need what the engine brings.
        let mut app = App::new();
        app.add_plugins((
            bevy::app::TaskPoolPlugin::default(),
            nvengine_app::EnginePlugins,
            nvengine_assets::AssetPlugins,
        ));
        app.add_plugins(crate::ScreenPlugin);
        let world = app.world();
        let (begin, asks) = (world.resource::<Settings>(), world.resource::<Asks>());
        let (folders, asked) = (
            world.resource::<Folders>(),
            *world.resource::<CameraNeeds>(),
        );
        // The settings with each value of its switch under which an effect draws something, and everything else as it was.
        let on = |effect: &Effect, before: &Settings| -> Vec<Settings> {
            let def = begin.defs().get(effect.switch);
            let def = def.unwrap_or_else(|| panic!("no setting `{}`", effect.switch));
            let all = values_to_try(def).into_iter().filter_map(|value| {
                let mut settings = before.clone();
                settings.set(effect.switch, value).ok()?;
                (effect.passes)(&settings).map(|_| settings)
            });
            all.collect()
        };
        // The pass and the folder that draws it.
        let mut owner: BTreeMap<&str, &str> = BTreeMap::new();
        for (folder, effects) in &folders.0 {
            for (number, Watched { effect, .. }) in effects.iter().enumerate() {
                let kinds = on(effect, begin);
                assert!(!kinds.is_empty(), "`{}` never draws", effect.switch);
                for settings in kinds {
                    let drawn = (effect.passes)(&settings).expect("it draws with these");
                    for pass in drawn.iter().chain(asks.of(effect.switch).for_needs) {
                        let other = owner.insert(pass, folder).unwrap_or(folder);
                        assert_eq!(other, *folder, "both draw a pass `{pass}`");
                    }
                    let others = effects[number + 1..].iter();
                    let pairs = others.flat_map(|other| on(&other.effect, &settings));
                    for settings in pairs.chain([settings.clone()]) {
                        let besides = folders.besides(&settings, asks, None, asked);
                        let refused = folders.the_same_name_twice(&settings, asks, None, &besides);
                        assert!(refused.is_none(), "{refused:?}");
                    }
                }
            }
        }
        for pass in ["ssao", "smaa", "fxaa"] {
            assert!(owner.contains_key(pass), "no `{pass}` in {owner:?}");
        }
    }

    /// Every value that a setting can take, the least work first, so that a test finds one under which an effect draws.
    fn values_to_try(def: &SettingDef) -> Vec<SettingValue> {
        match &def.setting.kind {
            SettingKind::Bool => [true, false].map(SettingValue::Bool).to_vec(),
            SettingKind::Choice { options } => options
                .iter()
                .map(|option| SettingValue::Text(option.clone()))
                .collect(),
            SettingKind::Integer { min, max } => (*min..=*max).map(SettingValue::Integer).collect(),
            SettingKind::Text => Vec::new(),
        }
    }

    /// A pass that is drawn for what an effect needs of the camera counts only while nothing else that is on needs
    /// any of what the effect needs: then the pass is drawn without the effect, and its time is not the effect's.
    #[test]
    fn a_pass_drawn_for_what_an_effect_needs_counts_only_while_nothing_else_needs_it() {
        const DEW: SettingKey<bool> = SettingKey::new("example.dew");
        let mut settings = Settings::default();
        settings
            .declare(SettingDef::switch(DEW, "Dew", "Made up.", false))
            .unwrap();
        settings.set(DEW.name(), SettingValue::Bool(true)).unwrap();
        let effect = Effect {
            switch: DEW.name(),
            passes: |settings| settings.get(DEW).then_some(&["mist"]),
            needs: CameraNeeds {
                depths: true,
                ..CameraNeeds::default()
            },
        };
        let ask = Ask {
            card: None,
            for_needs: &["prep"],
        };
        let mut dew = Watched {
            effect,
            draws: None,
        };
        let mut store = DiagnosticsStore::default();
        let measured = |micros| Some(Cost::Measured(Duration::from_micros(micros)));
        let unknown = Some(Cost::NotMeasured);
        let no_one_else = CameraNeeds::default();
        let some_one_else = CameraNeeds {
            depths: true,
            ..CameraNeeds::default()
        };
        // Nothing else needs the depths: the pass drawn for them counts with the effect's own pass.
        assert_eq!(
            dew.cost(&settings, &store, &ask, None, no_one_else),
            unknown
        );
        took(&mut store, "mist", "elapsed_gpu", 1.0);
        took(&mut store, "prep", "elapsed_gpu", 10.0);
        assert_eq!(
            dew.cost(&settings, &store, &ask, None, no_one_else),
            measured(11_000)
        );
        // Something else that is on needs the depths too: the pass is drawn without the dew and does not count.
        assert_eq!(
            dew.cost(&settings, &store, &ask, None, some_one_else),
            unknown
        );
        took(&mut store, "mist", "elapsed_gpu", 2.0);
        took(&mut store, "prep", "elapsed_gpu", 20.0);
        assert_eq!(
            dew.cost(&settings, &store, &ask, None, some_one_else),
            measured(2_000)
        );
    }

    /// What each effect needs besides itself is asked over all folders and over what the parts ask, in one place.
    #[test]
    fn what_each_effect_needs_besides_itself_is_asked_for_all_folders_and_parts() {
        const DEW: SettingKey<bool> = SettingKey::new("example.dew");
        const FROST: SettingKey<bool> = SettingKey::new("example.frost");
        let mut settings = Settings::default();
        for key in [DEW, FROST] {
            settings
                .declare(SettingDef::switch(key, "Dew", "Made up.", false))
                .unwrap();
            settings.set(key.name(), SettingValue::Bool(true)).unwrap();
        }
        let dew = Effect {
            switch: DEW.name(),
            passes: |settings| settings.get(DEW).then_some(&[]),
            needs: CameraNeeds {
                depths: true,
                ..CameraNeeds::default()
            },
        };
        let frost = Effect {
            switch: FROST.name(),
            passes: |settings| settings.get(FROST).then_some(&[]),
            needs: CameraNeeds {
                normals: true,
                ..CameraNeeds::default()
            },
        };
        let mut folders = Folders::default();
        folders.0.push((
            "air",
            vec![Watched {
                effect: dew,
                draws: None,
            }],
        ));
        folders.0.push((
            "fog",
            vec![Watched {
                effect: frost,
                draws: None,
            }],
        ));
        let asks = Asks::default();
        let parts = CameraNeeds {
            depths: true,
            ..CameraNeeds::default()
        };
        let besides = folders.besides(&settings, &asks, None, parts);
        // Beside the dew: the frost's normals and the parts' depths, but not its own depths.
        assert!(besides[0].depths && besides[0].normals);
        // Beside the frost: the dew's depths and the parts' depths, but not its own normals.
        assert!(besides[1].depths && !besides[1].normals);
    }

    /// An effect that no card can draw is not drawn, so nothing is lent for it and nothing is counted.
    #[test]
    fn an_effect_that_no_card_can_draw_is_not_lent_and_not_counted() {
        const DEW: SettingKey<bool> = SettingKey::new("example.dew");
        let mut settings = Settings::default();
        settings
            .declare(SettingDef::switch(DEW, "Dew", "Made up.", false))
            .unwrap();
        settings.set(DEW.name(), SettingValue::Bool(true)).unwrap();
        let effect = Effect {
            switch: DEW.name(),
            passes: |settings| settings.get(DEW).then_some(&["mist"]),
            needs: CameraNeeds {
                depths: true,
                ..CameraNeeds::default()
            },
        };
        let mut folders = Folders::default();
        folders.0.push((
            "air",
            vec![Watched {
                effect,
                draws: None,
            }],
        ));
        let mut asks = Asks::default();
        // A card that cannot draw it, and one that can: the same question the camera is equipped with.
        asks.0.insert(
            DEW.name(),
            Ask {
                card: Some(|card| card.is_some()),
                for_needs: &[],
            },
        );
        let cannot = folders.need(&settings, &asks, None);
        assert!(!cannot.depths);
        asks.0.insert(
            DEW.name(),
            Ask {
                card: Some(|_| true),
                for_needs: &[],
            },
        );
        let can = folders.need(&settings, &asks, None);
        assert!(can.depths);
        // And the cost: nothing while no card draws it, and measured while one does.
        let mut watched = Watched {
            effect,
            draws: None,
        };
        let mut store = DiagnosticsStore::default();
        asks.0.insert(
            DEW.name(),
            Ask {
                card: Some(|card| card.is_some()),
                for_needs: &[],
            },
        );
        let ask = asks.of(DEW.name());
        assert_eq!(
            watched.cost(&settings, &store, &ask, None, CameraNeeds::default()),
            None
        );
        asks.0.insert(
            DEW.name(),
            Ask {
                card: Some(|_| true),
                for_needs: &[],
            },
        );
        let ask = asks.of(DEW.name());
        assert_eq!(
            watched.cost(&settings, &store, &ask, None, CameraNeeds::default()),
            Some(Cost::NotMeasured)
        );
        took(&mut store, "mist", "elapsed_gpu", 1.0);
        assert_eq!(
            watched.cost(&settings, &store, &ask, None, CameraNeeds::default()),
            Some(Cost::Measured(Duration::from_micros(1000)))
        );
    }
}
