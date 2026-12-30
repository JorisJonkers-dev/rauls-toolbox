// SPDX-License-Identifier: GPL-3.0-only

//! The rain, the snow and the lightning of the weather where the camera is.
//!
//! A record says what kind of weather it is, when what falls and when the lightning begin and end, and how often lightning comes. No
//! page says how to read these numbers. What is made of them here is a `[hypothesis]`: claims C51 and C52 of
//! `specs/weather/weather-climate-and-day.md`.

#[cfg(test)]
mod tests;

use bevy::ecs::change_detection::DetectChangesMut;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::Vec3;
use nvdata_resolve::FormId;
use nvengine_loop::RunningGame;
use nvengine_world::CameraSpace;
use nvsim_weather::forms::weather::{Class, Fades, Weather};
use nvsim_weather::rows::weather::WeatherRow;

use super::{GameWeather, by_number};

/// The lightning of a weather.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lightning {
    /// How often it comes, from 0 to 1. The record has no other measure.
    pub often: f32,
    /// Its colour, as the number of the file with 1 for 255.
    pub colour: Vec3,
}

/// What the weather where the camera is brings beside its clouds and its fog. In most rooms there is nothing.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
// state: presentation
pub struct WeatherStorm {
    /// How much rain falls, from 0 to 1, which is a heavy shower.
    pub rain: f32,
    /// The same for snow.
    pub snow: f32,
    /// The lightning.
    pub lightning: Option<Lightning>,
}

/// A byte of a record as a part of the change from one weather to the next.
fn part(byte: u8) -> f32 {
    f32::from(byte) / f32::from(u8::MAX)
}

/// How much is there of what comes with a weather of which there is this share: nothing up to its beginning, and then evenly more.
fn comes(fades: Fades, share: f32) -> f32 {
    if share >= 1.0 {
        return 1.0;
    }
    let begins = part(fades.begins);
    ((share - begins) / (1.0 - begins)).max(0.0)
}

/// How much is left of what goes with a weather when there is this share of the next one: evenly less up to its end. A record with 0
/// there has no number, because then all of it would be gone at once. So it goes as long as the change, as with the 255 that most
/// records have.
fn goes(fades: Fades, share: f32) -> f32 {
    let ends = if fades.ends == 0 {
        1.0
    } else {
        part(fades.ends)
    };
    (1.0 - share / ends).clamp(0.0, 1.0)
}

impl WeatherStorm {
    fn of<'a>(row: &WeatherRow, weather: impl Fn(FormId) -> Option<&'a Weather>) -> Self {
        // One that comes or goes alone is there as a whole.
        let share = match (row.on, row.from) {
            (Some(_), Some(_)) => row.share.clamp(0.0, 1.0),
            (Some(_), None) => 1.0,
            (None, _) => 0.0,
        };
        let (mut rain, mut snow, mut often) = (0.0, 0.0, 0.0);
        let mut colours = Vec3::ZERO;
        for (id, is_new) in [(row.on, true), (row.from, false)] {
            let Some(weather) = id.and_then(&weather) else {
                continue;
            };
            let there = if is_new { comes } else { goes };
            let is_there = there(weather.falling, share);
            if weather.is(Class::Snow) {
                snow += is_there;
            }
            // Many weathers without rain have numbers for lightning, and a script can make some only while it rains (C27).
            if weather.is(Class::Rainy) {
                rain += is_there;
                let flashes = part(weather.lightning_often) * there(weather.lightning, share);
                often += flashes;
                colours += by_number(weather.lightning_color) * flashes;
            }
        }
        Self {
            rain: f32::min(rain, 1.0),
            snow: f32::min(snow, 1.0),
            lightning: (often > 0.0).then(|| Lightning {
                often: often.min(1.0),
                colour: colours / often,
            }),
        }
    }
}

/// Works out what falls and what flashes.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn tell(
    weather: Res<'_, GameWeather>,
    game: Option<Res<'_, RunningGame>>,
    space: Res<'_, CameraSpace>,
    mut storm: ResMut<'_, WeatherStorm>,
) {
    let is_now = game.as_deref().zip(space.0).and_then(|(game, space)| {
        let forms = game.world().stores().forms();
        let row = weather.row(space)?;
        Some(WeatherStorm::of(row, |id| forms.get::<Weather>(id)))
    });
    storm.set_if_neq(is_now.unwrap_or_default());
}
