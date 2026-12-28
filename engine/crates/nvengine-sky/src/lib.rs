// SPDX-License-Identifier: GPL-3.0-only

//! The real sky: the sun, the moon and the stars as they stand at a date, a time and a place.
//!
//! The almanac (`nvsim-almanac`) says where everything is. This crate adds how bright it is and in
//! which colours (`src/look.rs`), and hands both to the scene of a frame as
//! [`Sky`](nvengine_render::Sky). A backend draws it.
//!
//! The date, the time and the place are those of the game that runs (`src/of_game.rs`). A program that
//! wants another time sets the resource [`SkyTime`], and a player who wants another place the setting
//! [`PLACE`]. Whether there is a real sky at all is the setting [`REAL`]. The simulation knows nothing
//! of it: the sky is only looked at.
//!
//! [`SkyPlugins`] is this crate's one plugin group.

#![forbid(unsafe_code)]

mod look;
mod of_files;
mod of_game;
mod state;
mod weather;

use std::sync::Arc;

use bevy::app::{App, Plugin, PluginGroup, PluginGroupBuilder, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use bevy::ecs::system::{Local, Res, ResMut};
use nvengine_loop::{RunningGame, Stage, follow as follow_rows};
use nvengine_render::{CameraState, Sky, SkyState, StarState};
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_world::{CameraSpace, CameraSystems};
pub use nvsim_almanac::{Civil, Place};
use nvsim_time::rows::clock::ClockRow;
use nvsim_weather::rows::weather::WeatherRow;
pub use state::GALAXY;

use crate::look::Taste;
pub use crate::of_files::WeatherDome;
use crate::of_files::{Times, minute};
use crate::of_game::GameSky;
pub use crate::weather::clouds::{CloudPictures, WeatherClouds};
pub use crate::weather::storm::{Lightning, WeatherStorm};
use crate::weather::{Colours, GameWeather, TheSun};
pub use crate::weather::{WeatherFog, WeatherNow};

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
/// the picture starts off (ADR 0059). Off, the sky is that of the files of the game ([`WeatherDome`]), or the plain one where no
/// weather is. That is how everything has to run that compares a picture with the original game or with an earlier picture.
pub const REAL: SettingKey<bool> = SettingKey::new("sky.real");

/// From where the sky is seen: [`WHERE_THE_GAME_IS`], or always one of the [`PLACES`].
pub const PLACE: SettingKey<String> = SettingKey::new("sky.place");

/// The word of [`PLACE`] for where the game is set, which is the default. When both games are played in
/// one, the place changes with the worldspace.
pub const WHERE_THE_GAME_IS: &str = "game";

/// The other words of [`PLACE`] and what they mean.
pub const PLACES: [(&str, Place); 2] = Place::NAMED;

/// How many times its real size the sun is drawn.
pub const SUN_SIZE: SettingKey<i64> = SettingKey::new("sky.sun-size");
/// How many times its real size the moon is drawn.
pub const MOON_SIZE: SettingKey<i64> = SettingKey::new("sky.moon-size");
/// How strong the stars are, in percent. 100 draws all of them equally wide, and with more the bright ones
/// get larger.
pub const STARS: SettingKey<i64> = SettingKey::new("sky.stars");
/// How bright the Milky Way is, in percent.
pub const MILKY_WAY: SettingKey<i64> = SettingKey::new("sky.milky-way");

/// A date and a time that a program wants to see in place of those of the game, as an example does that
/// lets you turn the clock.
///
/// Without one the sky shows the time of the game that runs. When none runs either, there is nothing to
/// work out, and the sky is the plain one.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
// state: presentation
pub struct SkyTime(pub Option<Civil>);

/// The parts of the height of a picture that make one step. The sky is worked out again when it turned
/// by one, which is about an eighth of a line of a screen with a thousand lines.
const STEPS: f32 = 8000.0;
/// How far the stars turn in a second, in radians.
const TURN: f64 = std::f64::consts::TAU / 86_164.0;

/// So many seconds of the game go by before the height of the sun is worked out again for the look of the screen. That is one
/// part in three hundred of the way from one time of the day to the next, and one step of a screen has 255.
const SUN_STEP: f64 = 10.0;

/// The date and the time of the sky and the place from which it is seen, if there is one.
fn when(time: &SkyTime, game: &GameSky, settings: &Settings) -> Option<(Civil, Place)> {
    let name: String = settings.get(PLACE);
    // The setting takes only the names of places and the word for that of the game.
    let place = Place::named(&name).unwrap_or(game.place);
    Some((time.0.or(game.time)?, place))
}

/// Finds the sun. With the real sky off a weather goes by the times of its climate.
#[allow(
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    reason = "Bevy hands a system its parameters by value"
)]
fn find_sun(
    time: Res<'_, SkyTime>,
    game: Res<'_, GameSky>,
    settings: Res<'_, Settings>,
    weather: Res<'_, GameWeather>,
    running: Option<Res<'_, RunningGame>>,
    space: Res<'_, CameraSpace>,
    mut known: Local<'_, Option<(Civil, Place)>>,
    mut sun: ResMut<'_, TheSun>,
) {
    let now = when(&time, &game, &settings);
    let by_climate = running.as_deref().zip(now).filter(|_| {
        let is_real: bool = settings.get(REAL);
        weather.now.is_some() && !is_real
    });
    if let Some((running, (civil, _))) = by_climate {
        let climate = weather.climate(running.world().stores().forms(), space.0);
        sun.0 = Some(Times::of(climate).sun(minute(civil)));
        *known = None;
        return;
    }
    let stays = match (*known, now) {
        (Some(known), Some(now)) => still(known, now, SUN_STEP),
        (None, None) => sun.0.is_none(),
        _ => false,
    };
    if !stays {
        *known = now;
        sun.0 = now.map(|(civil, place)| state::sun_at(civil, place));
    }
}

/// What the sky was worked out for, and what stays with it.
#[derive(Default)]
struct Known {
    now: Option<(Civil, Place)>,
    taste: Option<Taste>,
    weather: Option<Colours>,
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
    game: Res<'_, GameSky>,
    weather: Res<'_, GameWeather>,
    settings: Res<'_, Settings>,
    camera: Res<'_, CameraState>,
    mut known: Local<'_, Known>,
    mut sky: ResMut<'_, Sky>,
) {
    let real: bool = settings.get(REAL);
    let Some((civil, place)) = when(&time, &game, &settings).filter(|_| real) else {
        if let Some(own) = std::mem::take(&mut *known).shown {
            // Only what this made: a program can show a sky of its own while the real one is off.
            if sky.0.as_ref().is_some_and(|sky| Arc::ptr_eq(sky, &own)) {
                sky.0 = None;
            }
        }
        return;
    };
    let step = f64::from(camera.field_of_view / STEPS) / TURN;
    let taste = taste(&settings);
    if known.taste == Some(taste)
        && known.weather == weather.now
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
    known.weather = weather.now;
    let made = state::sky(civil, place, stars, taste, weather.now.as_ref());
    let made = Arc::new(made);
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

/// When [`WeatherNow`], [`WeatherFog`], [`WeatherClouds`], [`WeatherStorm`] and [`WeatherDome`] are written. Whoever reads them comes after this.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WeatherSystems;

/// Keeps the [`Sky`] of the scene up to date, the [`WeatherNow`], the [`WeatherFog`], the [`WeatherClouds`], the [`WeatherStorm`] and
/// the [`WeatherDome`].
#[derive(Debug, Clone, Copy, Default)]
pub struct RealSkyPlugin;

impl Plugin for RealSkyPlugin {
    fn build(&self, app: &mut App) {
        // A player reads here whose pictures the sky is made of.
        let about = format!(
            "Whether the sun, the moon and the stars are where they really are at the date and the place of the game. Off, the sky is that of the original game, and the times of the day are those of its climate. {MOON_CREDIT}. {MILKY_WAY_CREDIT}."
        );
        let real = SettingDef::switch(REAL, "Real sky", &about, true);
        let [one, other] = PLACES.map(|place| place.0);
        let place = SettingDef::choice(
            PLACE,
            "Sky location",
            "From where the real sky is seen: from where the game is set, or always from one of the two cities. When both games are played in one, the place of the game changes with the land in which you are.",
            &[WHERE_THE_GAME_IS, one, other],
            WHERE_THE_GAME_IS,
        );
        let size = |key, label, about| SettingDef::number(key, label, about, 1..=10, 5);
        let sun = size(
            SUN_SIZE,
            "Sun size",
            "How many times its real size the sun is drawn. 1 is the real size.",
        );
        let moon = size(
            MOON_SIZE,
            "Moon size",
            "How many times its real size the moon is drawn. 1 is the real size.",
        );
        let stars = SettingDef::number(
            STARS,
            "Star brightness",
            "How bright the stars of the real sky are, in percent. With 100 all are equally wide, and with more the bright ones get larger.",
            0..=400,
            200,
        );
        let milky_way = SettingDef::number(
            MILKY_WAY,
            "Milky Way brightness",
            "How bright the Milky Way of the real sky is, in percent. With 0 there is none.",
            0..=300,
            100,
        );
        declare(app, [real, place, sun, moon, stars, milky_way]);
        follow_rows::<ClockRow>(app);
        follow_rows::<WeatherRow>(app);
        let look = (
            find_sun,
            weather::tell,
            weather::clouds::tell,
            weather::storm::tell,
            of_files::tell,
        )
            .chain()
            .in_set(WeatherSystems);
        let systems = ((of_game::follow, weather::follow), (follow, look)).chain();
        app.init_resource::<SkyTime>()
            .init_resource::<GameSky>()
            .init_resource::<GameWeather>()
            .init_resource::<TheSun>()
            .init_resource::<WeatherNow>()
            .init_resource::<WeatherFog>()
            .init_resource::<WeatherClouds>()
            .init_resource::<WeatherStorm>()
            .init_resource::<WeatherDome>()
            .init_resource::<CloudPictures>()
            .init_resource::<CameraSpace>()
            .init_resource::<Sky>()
            .add_systems(
                Update,
                systems
                    .after(Stage::Mirror)
                    .after(CameraSystems)
                    .before(Stage::Present),
            );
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
