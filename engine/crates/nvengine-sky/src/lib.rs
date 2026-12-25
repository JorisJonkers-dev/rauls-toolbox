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
use nvengine_render::{CameraState, Sky, SkyState, StarState};
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
pub use nvsim_almanac::{Civil, Place};
pub use state::GALAXY;

use crate::look::Taste;

/// NASA's map of the moon, byte for byte as NASA publishes it: a JPEG file of 2048 by 1024 pixels.
///
/// It is `lroc_color_2k.jpg` of the CGI Moon Kit of NASA's Scientific Visualization Studio. The credit and
/// the terms are in `notices/nasa-svs/`.
pub const MOON_MAP: &[u8] = include_bytes!("../assets/lroc_color_2k.jpg");

/// Whom the map is from, for a program that shows it.
pub const MOON_CREDIT: &str = "Map of the moon: NASA's Scientific Visualization Studio";

/// The Milky Way: a photograph of the whole sky by ESO/S. Brunier, changed as `notices/eso-milky-way/`
/// says, as a JPEG file. The galaxy's equator is in the middle from left to right.
pub const MILKY_WAY_MAP: &[u8] = include_bytes!("../assets/milky_way.jpg");

/// Whom the picture is from, for a program that shows it.
pub const MILKY_WAY_CREDIT: &str = "Milky Way: ESO/S. Brunier (CC BY 4.0), changed";

/// Whether the sky is the real one. It starts on: the owner chose that, against the rule that an addition to
/// the picture starts off (ADR 0059). Off, the sky is the plain one, and that is how everything has to run
/// that compares a picture with the original game or with an earlier picture.
pub const REAL: SettingKey<bool> = SettingKey::new("sky.real");

/// From where the sky is seen.
pub const PLACE: SettingKey<String> = SettingKey::new("sky.place");

/// The words of [`PLACE`] and what they mean.
pub const PLACES: [(&str, Place); 2] = [
    ("las-vegas", Place::LAS_VEGAS),
    ("washington", Place::WASHINGTON),
];

/// How many times its real size the sun is drawn.
pub const SUN_SIZE: SettingKey<i64> = SettingKey::new("sky.sun-size");
/// How many times its real size the moon is drawn.
pub const MOON_SIZE: SettingKey<i64> = SettingKey::new("sky.moon-size");
/// How strong the stars are, in percent. 100 draws all of them equally wide, and with more the bright ones
/// get larger.
pub const STARS: SettingKey<i64> = SettingKey::new("sky.stars");
/// How bright the Milky Way is, in percent.
pub const MILKY_WAY: SettingKey<i64> = SettingKey::new("sky.milky-way");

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
    taste: Option<Taste>,
    /// The sky that this wrote.
    shown: Option<Arc<SkyState>>,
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
        if let Some(own) = std::mem::take(&mut *known).shown {
            // Only what this made: a program can show a sky of its own while the real one is off.
            if sky.0.as_ref().is_some_and(|sky| Arc::ptr_eq(sky, &own)) {
                sky.0 = None;
            }
        }
        return;
    };
    let name: String = settings.get(PLACE);
    let place = PLACES.iter().find(|place| place.0 == name);
    let place = place.expect("the setting takes only these").1;
    let step = f64::from(camera.field_of_view / STEPS) / TURN;
    let taste = taste(&settings);
    if known.taste == Some(taste)
        && known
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
    known.taste = Some(taste);
    let made = Arc::new(state::sky(civil, place, stars, taste));
    known.shown = Some(Arc::clone(&made));
    sky.0 = Some(made);
}

/// What the player chose.
#[allow(clippy::cast_precision_loss, reason = "the numbers are small")]
fn taste(settings: &Settings) -> Taste {
    let number = |key| settings.get::<i64>(key) as f32;
    Taste {
        sun_size: number(SUN_SIZE),
        moon_size: number(MOON_SIZE),
        stars: number(STARS) / 100.0,
        milky_way: number(MILKY_WAY) / 100.0,
    }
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
        // A player reads here whose pictures the sky is made of.
        let about = format!(
            "Whether the sun, the moon and the stars are where they really are at the date and the place of the game. Off, the sky is the plain one. {MOON_CREDIT}. {MILKY_WAY_CREDIT}."
        );
        let real = SettingDef::switch(REAL, "Real sky", &about, true);
        let place = SettingDef::choice(
            PLACE,
            "Place of the sky",
            "From where the real sky is seen: the city of the game.",
            &PLACES.map(|place| place.0),
            PLACES[0].0,
        );
        let size = |key, label, about| SettingDef::number(key, label, about, 1..=10, 5);
        let sun = size(
            SUN_SIZE,
            "Size of the sun",
            "How many times its real size the sun is drawn. 1 is the real size.",
        );
        let moon = size(
            MOON_SIZE,
            "Size of the moon",
            "How many times its real size the moon is drawn. 1 is the real size.",
        );
        let stars = SettingDef::number(
            STARS,
            "Strength of the stars",
            "How strong the stars of the real sky are, in percent. With 100 all are equally wide, and with more the bright ones get larger.",
            0..=400,
            200,
        );
        let milky_way = SettingDef::number(
            MILKY_WAY,
            "Brightness of the Milky Way",
            "How bright the Milky Way of the real sky is, in percent. With 0 there is none.",
            0..=300,
            100,
        );
        declare(app, [real, place, sun, moon, stars, milky_way]);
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
