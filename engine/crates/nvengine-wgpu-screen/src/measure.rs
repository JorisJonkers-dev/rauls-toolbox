// SPDX-License-Identifier: GPL-3.0-only

//! How long the graphics card takes for each effect.
//!
//! Bevy has the card write down the time at the beginning and at the end of a pass, when the driver can. The numbers come some
//! frames later, under the name of the pass. The time that the processor needs to ask for a pass is known on every machine, but it
//! says nothing about what the effect costs, so it is never shown in the place of the other one.

use std::time::Duration;

use bevy::app::App;
use bevy::diagnostic::{Diagnostic, DiagnosticPath, DiagnosticsStore};
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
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
    /// call too. An effect without a pass of its own, such as one inside the drawing of the things, gives an empty list, and then
    /// its time is shown as not measured.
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
        if self.draws.as_ref().map(|draws| draws.passes) != passes {
            // What was measured before belongs to other passes, or to another time.
            self.draws = passes.map(|passes| Draws {
                passes,
                since: Instant::now(),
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
    use nvengine_settings::{SettingDef, SettingKey, SettingValue};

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
}
