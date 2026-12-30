// SPDX-License-Identifier: GPL-3.0-only

//! The sky of the original game, for a player who has the real one off.
//!
//! The weather that is on has the colours of the air, of the sun and of the stars, and the climate has the times of the day, the
//! pictures of the sun and the model of the night sky. Where on the sky the sun and the moon stand, and how large they look, is in
//! no file that says so. What is taken here is a `[hypothesis]`: claims C45 and C47 to C49 of
//! `specs/weather/weather-climate-and-day.md`.

use std::f32::consts::PI;

use bevy::ecs::change_detection::DetectChangesMut;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::{Quat, Vec3};
use nvengine_loop::RunningGame;
use nvengine_render::LightState;
use nvengine_render::place::{DiscState, DomeState, MaskState, NightState};
use nvengine_settings::Settings;
use nvengine_world::CameraSpace;
use nvsim_time::stores::clock::clock_in;
use nvsim_weather::forms::climate::Climate;
use nvsim_weather::forms::weather::ColorKind;

use crate::look::{SUN_COMES, smooth};
use crate::of_game::GameSky;
use crate::weather::{Colours, GameWeather, SunPlace, light_on_screen};
use crate::{REAL, SkyTime};

#[cfg(test)]
mod tests;

/// The model of the air, claim C45. No record names it.
const AIR: &str = "meshes\\sky\\atmosphere.nif";
/// The pictures of the moon by its phase, in the order of claim C32.
const MOONS: [&str; 8] = [
    "textures\\sky\\masser_full.dds",
    "textures\\sky\\masser_three_wan.dds",
    "textures\\sky\\masser_half_wan.dds",
    "textures\\sky\\masser_one_wan.dds",
    "textures\\sky\\masser_new.dds",
    "textures\\sky\\masser_one_wax.dds",
    "textures\\sky\\masser_half_wax.dds",
    "textures\\sky\\masser_three_wax.dds",
];
/// How much of half the width of such a picture the moon itself has. The rest is the glow around it.
const MOON_ITSELF: f32 = 0.3;

/// How far to the east the sun stands when it begins to rise, and how far below the horizon and to the south, in units. Both games
/// have these numbers as `fSunXExtreme`, `fSunZExtreme` and `fSunYExtreme`. Their meaning is claim C47.
const EAST: f32 = 800.0;
const BELOW: f32 = 100.0;
const SOUTH: f32 = 100.0;
/// How wide a picture is at that distance: `fSunBaseSize` and `fSunGlareSize` of the file with the settings of both games, and
/// `iMasserSize`. Claims C47 and C48.
const SUN: f32 = 750.0;
const GLARE: f32 = 800.0;
/// So much of half the width of its picture is the bright disc in the middle, and that is what has to be seen of the sun to have a glare.
/// It is `[observed]` in a picture of this engine with the files of New Vegas: the disc ends sharply at 0.64 degrees, and all around
/// it is a glow that gets thinner slowly.
const SUN_ITSELF: f32 = 0.024;
const MOON: f32 = 85.0;
/// How high the moon is when it is seen first and when it is there as a whole, in degrees: `fMasserAngleFadeEnd` and
/// `fMasserAngleFadeStart` of both games. Claim C48.
const MOON_COMES: [f32; 2] = [20.0, 35.0];

/// The times of a climate that says none, or none that follow each other, in minutes since midnight. They are those of many climates of
/// New Vegas.
const USUAL: [u32; 4] = [360, 480, 1080, 1200];
const DAY: f32 = 1440.0;

/// The sky of the original where the camera is, and the light that falls from it. There is none while the real sky is on, in most
/// rooms, and where no weather is.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
// state: presentation
pub struct WeatherDome(pub Option<(DomeState, LightState)>);

/// The four times of a climate in minutes since midnight: the sun begins to rise, has risen, begins to set, and has set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Times([f32; 4]);

impl Times {
    pub fn of(climate: Option<&Climate>) -> Self {
        let is_a_day = |times: &[u32; 4]| times.is_sorted() && times[0] < times[3];
        let times = climate.map(|climate| climate.sun_times);
        #[expect(clippy::cast_precision_loss, reason = "a day has few minutes")]
        let minutes = |time| time as f32;
        Self(times.filter(is_a_day).unwrap_or(USUAL).map(minutes))
    }

    /// How much of the way from the beginning of the rising to the end of the setting is over, or nothing at night.
    fn day(self, minute: f32) -> Option<f32> {
        let [rises, _, _, has_set] = self.0;
        let part = (minute - rises) / (has_set - rises);
        (0.0..=1.0).contains(&part).then_some(part)
    }

    /// The same for the night. By day it is 0 or 1.
    fn night(self, minute: f32) -> f32 {
        let [rises, _, _, has_set] = self.0;
        let since = (minute - has_set).rem_euclid(DAY);
        (since / (DAY - (has_set - rises)).max(1.0)).min(1.0)
    }

    /// Where the sun is on its way through the day, as far as it chooses between the colours of a weather. In the middle of the
    /// rising are the colours of the sunrise, at its end those of the day, and in the middle of the day those of noon: claim C49.
    /// The heights are not those at which the sun is seen, but those at which the real sun has these colours.
    pub fn sun(self, minute: f32) -> SunPlace {
        let [rises, has_risen, sets, _] = self.0;
        let there_and_back = |part: f32| 1.0 - (2.0 * part - 1.0).abs();
        let place = |height, rises| SunPlace {
            height,
            rises,
            ..SunPlace::NOON
        };
        let Some(_) = self.day(minute) else {
            let night = self.night(minute);
            return place(SunPlace::at_night(there_and_back(night)), night > 0.5);
        };
        if minute < has_risen {
            let part = (minute - rises) / (has_risen - rises);
            place(SunPlace::at_the_rising(part), true)
        } else if minute < sets {
            let part = (minute - has_risen) / (sets - has_risen);
            place(SunPlace::by_day(there_and_back(part)), part < 0.5)
        } else {
            let part = (minute - sets) / (self.0[3] - sets).max(1.0);
            place(SunPlace::at_the_rising(1.0 - part), false)
        }
    }
}

/// The way that the sun goes by day and the moon at night, from the east at 0 to the west at 1. It is a circle that begins and ends
/// a little below the horizon and leans to the south.
fn on_the_way(part: f32) -> Vec3 {
    let below = (BELOW / EAST).atan();
    let (up, east) = part.mul_add(PI + 2.0 * below, -below).sin_cos();
    Quat::from_rotation_x((SOUTH / EAST).atan()) * Vec3::new(east, up, 0.0)
}

/// Half of the angle under which something so wide is seen.
fn half_of(width: f32) -> f32 {
    (width / 2.0 / EAST).atan()
}

/// The sky and its light at this minute of the day, with the moon in this phase.
fn dome(
    weather: &Colours,
    climate: Option<&Climate>,
    minute: f32,
    phase: u8,
) -> (DomeState, LightState) {
    let times = Times::of(climate);
    let sun = times.sun(minute);
    let night = sun.night();
    let is_day = times.day(minute);
    let to_sun = is_day.map(on_the_way);
    let to_moon = on_the_way(times.night(minute));
    let height = |to: Vec3| to.y.clamp(-1.0, 1.0).asin().to_degrees();

    let mut discs = Vec::new();
    let has_moon = climate.is_some_and(|climate| climate.moons != 0);
    let [first, whole] = MOON_COMES;
    let moon_share = ((height(to_moon) - first) / (whole - first)).clamp(0.0, 1.0) * night;
    let moon = (has_moon && moon_share > 0.0).then(|| half_of(MOON));
    if let Some(radius) = moon {
        discs.push(DiscState {
            picture: MOONS[usize::from(phase) % MOONS.len()].into(),
            direction: to_moon,
            radius,
            colour: Vec3::ONE,
            share: moon_share,
            adds: false,
            glare_of: None,
        });
    }
    let file = |path: Option<&str>| path.map(|path| format!("textures\\{path}").into());
    let of_the_sun = climate.map(|climate| {
        [
            (climate.sun.as_deref(), SUN, 1.0, None),
            (
                climate.glare.as_deref(),
                GLARE,
                weather.glare(),
                Some(half_of(SUN * SUN_ITSELF)),
            ),
        ]
    });
    for (path, width, share, glare_of) in of_the_sun.into_iter().flatten() {
        let share = share * (1.0 - night);
        if let Some((picture, direction)) = file(path).zip(to_sun).filter(|_| share > 0.0) {
            discs.push(DiscState {
                picture,
                direction,
                radius: half_of(width),
                colour: weather.shown_at(ColorKind::Sun, sun),
                share,
                adds: true,
                glare_of,
            });
        }
    }

    let stars = light_on_screen(weather.number_at(ColorKind::Stars, sun) * night);
    let model = climate.and_then(|climate| climate.night_sky.as_deref());
    let state = DomeState {
        model: AIR.into(),
        above: weather.shown_at(ColorKind::SkyAbove, sun),
        low: weather.shown_at(ColorKind::SkyBelow, sun),
        horizon: weather.shown_at(ColorKind::Horizon, sun),
        discs,
        night: model
            .filter(|_| stars != Vec3::ZERO)
            .map(|model| NightState {
                model: format!("meshes\\{model}").into(),
                colour: stars,
                moon: moon.map(|radius| MaskState {
                    direction: to_moon,
                    radius: radius * MOON_ITSELF,
                }),
            }),
        clear: weather.clear(),
        spread: weather.spread(),
        by_moon: to_sun.is_none(),
    };

    let light = weather.light(sun);
    let (from, strength) = match to_sun {
        Some(to_sun) => (to_sun, light.sun),
        None => (to_moon, light.moon),
    };
    let light = LightState {
        from,
        direct: strength * smooth(SUN_COMES[0], SUN_COMES[1], height(from)),
        // The light of a place is what a white surface gives back, as in a room, and that of a sky is not.
        around: light.around * LightState::OF_A_SKY,
    };
    (state, light)
}

/// Works the sky out after the weather is known.
#[allow(
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn tell(
    settings: Res<'_, Settings>,
    time: Res<'_, SkyTime>,
    clock: Res<'_, GameSky>,
    game: Option<Res<'_, RunningGame>>,
    space: Res<'_, CameraSpace>,
    weather: Res<'_, GameWeather>,
    mut shown: ResMut<'_, WeatherDome>,
) {
    let is_off = !settings.get(REAL);
    let parts = weather.now.as_ref().zip(game.as_deref());
    let civil = time.0.or(clock.time).filter(|_| is_off);
    let now = parts.zip(civil).map(|((colours, game), civil)| {
        let stores = game.world().stores();
        let climate = weather.climate(stores.forms(), space.0);
        let phase = climate.map_or(0, |climate| climate.moon_phase(clock_in(stores).now()));
        dome(colours, climate, minute(civil), phase)
    });
    shown.set_if_neq(WeatherDome(now));
}

/// So many seconds of the game go by before the sky is another one. In that time the sun goes on by the hundredth part of a degree,
/// which is less than half of a line on a large screen. At the speed of the game it is ten times in a second.
const STEP: f64 = 3.0;

/// The minute of the day, in steps.
#[expect(clippy::cast_possible_truncation, reason = "a day has few minutes")]
pub fn minute(civil: nvsim_almanac::Civil) -> f32 {
    ((civil.seconds() / STEP).floor() * STEP / 60.0) as f32
}
