// SPDX-License-Identifier: GPL-3.0-only

//! How long the graphics card takes for each effect.
//!
//! Bevy has the card write down the time at the beginning and at the end of a pass, when the driver can, but only in a
//! program that asks for it with [`PassTimesPlugin`](crate::PassTimesPlugin): it costs a little in every frame, so nobody
//! measures unless somebody looks. The numbers come some frames later, under the name of the pass. The time that the
//! processor needs to ask for a pass is known on every machine, but it says nothing about what the effect costs, so it
//! is never shown in the place of the other one.

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::app::App;
use bevy::diagnostic::{Diagnostic, DiagnosticPath, DiagnosticsStore};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::platform::time::Instant;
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
    passes: Passes,
    since: Instant,
    /// The settings as they were when the drawing began. A time from before a change of them, such as another step of
    /// quality, says nothing about the picture now: a pass that stays the same may be drawn another way.
    revision: u64,
    /// For each pass the moment of its newest time, and how many frames ago that one came.
    newest: Vec<(Option<Instant>, u32)>,
}

impl Folders {
    /// What the effects need together that are on.
    pub fn need(&self, settings: &Settings) -> CameraNeeds {
        let effects = self.0.iter().flat_map(|(_, effects)| effects);
        let on = effects.filter(|watched| (watched.effect.passes)(settings).is_some());
        on.fold(CameraNeeds::default(), |sum, watched| {
            let CameraNeeds {
                depths,
                brighter_than_white,
                normals,
                movement,
            } = watched.effect.needs;
            CameraNeeds {
                depths: sum.depths || depths,
                brighter_than_white: sum.brighter_than_white || brighter_than_white,
                normals: sum.normals || normals,
                movement: sum.movement || movement,
            }
        })
    }

    /// Says no when two effects that are on draw a pass of the same name: a time is known by the name alone, so the
    /// number of the one would be taken for that of the other.
    ///
    /// Names both folders and both switches. Only a test asks this in every build with every effect on: while the
    /// program runs the names never change, and a fault in the code must not stop the game of a player.
    fn the_same_name_twice(&self, settings: &Settings) -> Option<String> {
        // The pass and who draws it: the folder and the switch of the effect.
        let mut owner: BTreeMap<&str, (&str, &str)> = BTreeMap::new();
        for (folder, effects) in &self.0 {
            for watched in effects {
                let Some(passes) = (watched.effect.passes)(settings) else {
                    continue;
                };
                let is_mine = (*folder, watched.effect.switch);
                for pass in passes {
                    let pass = *pass;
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
    fn cost(&mut self, settings: &Settings, store: &DiagnosticsStore) -> Option<Cost> {
        let passes = (self.effect.passes)(settings);
        let revision = settings.revision();
        let is_new = self
            .draws
            .as_ref()
            .map(|draws| (draws.passes, draws.revision))
            != passes.map(|passes| (passes, revision));
        if is_new {
            // What was measured before belongs to other passes, to another time or to another step of quality: a pass
            // that stays the same may be drawn another way now.
            self.draws = passes.map(|passes| Draws {
                passes,
                since: Instant::now(),
                revision,
                newest: vec![(None, 0); passes.len()],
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
    mut last: Local<'_, u64>,
) {
    let revision = settings.revision();
    if *last == revision {
        return;
    }
    *last = revision;
    if let Some(what) = folders.the_same_name_twice(&settings) {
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
) {
    for (name, effects) in &mut folders.0 {
        let of_effects = effects.iter_mut().filter_map(|watched| {
            let cost = watched.cost(&settings, &store)?;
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
        assert_eq!(mist.cost(&settings, &store), None);

        set(&mut settings, "thin");
        assert_eq!(mist.cost(&settings, &store), unknown);
        // The time of the processor is no time of the card.
        took(&mut store, "mist", "elapsed_cpu", 9.0);
        assert_eq!(mist.cost(&settings, &store), unknown);
        took(&mut store, "mist", "elapsed_gpu", 1.0);
        took(&mut store, "mist", "elapsed_gpu", 2.0);
        took(&mut store, "mist", "elapsed_gpu", -5.0);
        assert_eq!(mist.cost(&settings, &store), measured(1500));
        // Nothing draws it for a while, and then something does.
        for _ in 1..FRAMES_WITHOUT {
            assert_eq!(mist.cost(&settings, &store), measured(1500));
        }
        assert_eq!(mist.cost(&settings, &store), unknown);
        took(&mut store, "mist", "elapsed_gpu", 3.0);
        assert_eq!(mist.cost(&settings, &store), measured(2000));

        // Of two passes both have to be measured, and what is older does not count.
        set(&mut settings, "thick");
        assert_eq!(mist.cost(&settings, &store), unknown);
        took(&mut store, "mist", "elapsed_gpu", 3.0);
        assert_eq!(mist.cost(&settings, &store), unknown);
        took(&mut store, "more_mist", "elapsed_gpu", 0.5);
        assert_eq!(mist.cost(&settings, &store), measured(3500));

        set(&mut settings, "inside");
        assert_eq!(mist.cost(&settings, &store), unknown);
        set(&mut settings, "off");
        assert_eq!(mist.cost(&settings, &store), None);
        set(&mut settings, "thin");
        assert_eq!(mist.cost(&settings, &store), unknown);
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
        assert_eq!(mist.cost(&settings, &store), Some(Cost::NotMeasured));
        took(&mut store, "mist", "elapsed_gpu", 1.0);
        took(&mut store, "mist", "elapsed_gpu", 2.0);
        let measured = Some(Cost::Measured(Duration::from_micros(1500)));
        assert_eq!(mist.cost(&settings, &store), measured);
        // Another step of quality: the pass stays the same, but what it cost before says nothing about this picture.
        step(&mut settings, "high");
        assert_eq!(mist.cost(&settings, &store), Some(Cost::NotMeasured));
        took(&mut store, "mist", "elapsed_gpu", 4.0);
        assert_eq!(
            mist.cost(&settings, &store),
            Some(Cost::Measured(Duration::from_micros(4000)))
        );
        // A value that does not change keeps the times, because nothing else was drawn.
        step(&mut settings, "high");
        assert_eq!(
            mist.cost(&settings, &store),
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
        app.insert_resource(settings).init_resource::<Costs>();
        app.insert_resource(DiagnosticsStore::default());
        add_folder(&mut app, "air", vec![mist().effect]);
        add_folder(&mut app, "fog", vec![haze]);
        let settings = app.world().resource::<Settings>().clone();
        let folders = app.world().resource::<Folders>();
        let refused = folders.the_same_name_twice(&settings);
        let refused =
            refused.expect("two effects that are on draw the pass `mist` with the same name");
        for (folder, switch) in [("air", MIST.name()), ("fog", HAZE.name())] {
            assert!(
                refused.contains(folder) && refused.contains(switch),
                "both are not named: {refused}"
            );
        }
    }

    /// Every effect that the build found, with every switch set so that its effect draws: no two of them may draw a pass
    /// of the same name, because a time is known by the name alone. This is the one place that refuses it, so that a
    /// fault in the code of a folder is found before it can stop the game of a player.
    #[test]
    fn no_two_effects_that_are_on_together_draw_a_pass_of_the_same_name() {
        // The folders bring plugins of their own, such as bloom, which need what the engine brings.
        let mut app = App::new();
        app.add_plugins((
            bevy::app::TaskPoolPlugin::default(),
            nvengine_app::EnginePlugins,
            nvengine_assets::AssetPlugins,
        ));
        app.add_plugins(crate::ScreenPlugin);
        // Every effect on: the first value of its switch under which it draws something.
        let switches: Vec<_> = app
            .world()
            .resource::<Folders>()
            .0
            .iter()
            .flat_map(|(_, effects)| effects.iter().map(|watched| watched.effect))
            .map(|effect| (effect.switch, effect.passes))
            .collect();
        for (switch, passes) in switches {
            let is_on = |settings: &mut Settings, value: &SettingValue| {
                settings
                    .set(switch, value.clone())
                    .is_ok_and(|_| passes(settings).is_some())
            };
            let def = app
                .world()
                .resource::<Settings>()
                .defs()
                .get(switch)
                .cloned();
            let Some(def) = def else {
                continue;
            };
            let mut settings = app.world_mut().resource_mut::<Settings>();
            for value in values_to_try(&def) {
                if is_on(&mut settings, &value) {
                    break;
                }
            }
        }
        let settings = app.world().resource::<Settings>().clone();
        let folders = app.world().resource::<Folders>();
        let refused = folders.the_same_name_twice(&settings);
        assert!(refused.is_none(), "two effects draw one pass: {refused:?}");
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
}
