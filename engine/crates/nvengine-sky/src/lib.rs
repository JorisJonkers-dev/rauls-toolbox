// SPDX-License-Identifier: GPL-3.0-only

//! The real sky: the sun, the moon and the stars as they stand at a date, a time and a place.
//!
//! The almanac (`nvsim-almanac`) says where everything is. This crate adds how bright it is and in
//! which colours (`src/look.rs`), and hands both to the scene of a frame as
//! [`Sky`](nvengine_render::Sky). A backend draws it.
//!
//! The date and the time are the resource [`SkyTime`], which the program sets. The place, and whether
//! there is a real sky at all, are the settings [`PLACE`] and [`REAL`]. The simulation knows nothing of
//! it: the sky is only looked at.
//!
//! [`SkyPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

mod look;
mod state;

use std::sync::Arc;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, Res, ResMut};
use nvengine_loop::Stage;
use nvengine_render::{CameraState, Sky, StarState};
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
pub use nvsim_almanac::{Civil, Place};

/// NASA's map of the moon, byte for byte as NASA publishes it: a JPEG file of 2048 by 1024 pixels.
///
/// It is `lroc_color_2k.jpg` of the CGI Moon Kit of NASA's Scientific Visualization Studio. The credit and
/// the terms are in `notices/nasa-svs/`.
pub const MOON_MAP: &[u8] = include_bytes!("../assets/lroc_color_2k.jpg");

/// Whom the map is from, for a program that shows it.
pub const MOON_CREDIT: &str = "Map of the moon: NASA's Scientific Visualization Studio";

/// Whether the sky is the real one. It starts off, like every addition to the picture. Then the sky is
/// the plain one.
pub const REAL: SettingKey<bool> = SettingKey::new("sky.real");

/// From where the sky is seen.
pub const PLACE: SettingKey<String> = SettingKey::new("sky.place");

/// The words of [`PLACE`] and what they mean.
pub const PLACES: [(&str, Place); 2] = [
    ("las-vegas", Place::LAS_VEGAS),
    ("washington", Place::WASHINGTON),
];

/// The date and the time that the sky shows. The program sets it.
///
/// Without one there is nothing to work out, and the sky is the plain one.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
// state: presentation
pub struct SkyTime(pub Option<Civil>);

/// The parts of the height of a picture that make one step. The sky is worked out again when it turned
/// by one, which is about an eighth of a line of a screen with a thousand lines.
const STEPS: f32 = 8000.0;
/// How far the stars turn in a second, in radians.
const TURN: f64 = std::f64::consts::TAU / 86_164.0;

/// What the sky was worked out for, and what stays with it.
#[derive(Default)]
struct Known {
    now: Option<(Civil, Place)>,
    /// The stars of one year.
    stars: Option<(i32, Arc<[StarState]>)>,
}

/// Works the sky out when it is another one than before.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn follow(
    time: Res<'_, SkyTime>,
    settings: Res<'_, Settings>,
    camera: Res<'_, CameraState>,
    mut known: Local<'_, Known>,
    mut sky: ResMut<'_, Sky>,
) {
    let real: bool = settings.get(REAL);
    let Some(civil) = time.0.filter(|_| real) else {
        // Only what this made: a program can show a sky of its own while the real one is off.
        if known.now.is_some() {
            sky.0 = None;
            *known = Known::default();
        }
        return;
    };
    let name: String = settings.get(PLACE);
    let place = PLACES.iter().find(|place| place.0 == name);
    let place = place.expect("the setting takes only these").1;
    let step = f64::from(camera.field_of_view / STEPS) / TURN;
    if known
        .now
        .is_some_and(|now| still(now, (civil, place), step))
    {
        return;
    }
    let stars = match &known.stars {
        Some((year, stars)) if *year == civil.year() => Arc::clone(stars),
        _ => state::stars(civil.year()),
    };
    known.stars = Some((civil.year(), Arc::clone(&stars)));
    known.now = Some((civil, place));
    sky.0 = Some(Arc::new(state::sky(civil, place, stars)));
}

/// Whether the sky of the two looks the same: the same place, and less than so many seconds between them.
/// Midnight counts as a change.
fn still((was, there): (Civil, Place), (is, here): (Civil, Place), step: f64) -> bool {
    let day = |civil: Civil| (civil.year(), civil.month(), civil.day());
    there == here && day(was) == day(is) && (was.seconds() - is.seconds()).abs() < step
}

/// Keeps the [`Sky`] of the scene up to date.
#[derive(Debug, Clone, Copy, Default)]
pub struct RealSkyPlugin;

impl Plugin for RealSkyPlugin {
    fn build(&self, app: &mut App) {
        let real = SettingDef::switch(
            REAL,
            "Real sky",
            "Whether the sun, the moon and the stars are where they really are at the date and the place of the game.",
            false,
        );
        let place = SettingDef::choice(
            PLACE,
            "Place of the sky",
            "From where the real sky is seen: the city of the game.",
            &PLACES.map(|place| place.0),
            PLACES[0].0,
        );
        declare(app, [real.graphics_addition(), place]);
        let system = follow.after(Stage::Mirror).before(Stage::Present);
        app.init_resource::<SkyTime>()
            .init_resource::<Sky>()
            .add_systems(Update, system);
    }
}

/// The plugin group of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct SkyPlugins;

impl PluginGroup for SkyPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(RealSkyPlugin)
    }
}

#[cfg(test)]
mod tests;
