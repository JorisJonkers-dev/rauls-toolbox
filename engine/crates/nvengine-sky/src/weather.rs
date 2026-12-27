// SPDX-License-Identifier: GPL-3.0-only

//! The weather that is on where the camera is, and the light that it gives by day and at night.
//!
//! The simulation says which weather is on, which one goes, and how far that is. The form of a weather has a colour of each
//! kind for six times of the day. How high the real sun stands chooses between them: `docs/design/original-places.md`, "The
//! real sky and the weather of the game".
//!
//! **What a colour of the light means.** The page of the record names the colours and says nothing of how they are added. Here
//! a surface shows its own colour multiplied with the light around, and with the light of the sun on top as far as it
//! reaches it, and all of that in the numbers that a file and a screen have. That is a `[hypothesis]`: claim C36 of
//! `specs/weather/weather-climate-and-day.md`.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::f32::consts::PI;

use bevy::ecs::change_detection::DetectChangesMut;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::Vec3;
use nvdata_resolve::FormId;
use nvengine_loop::{Deltas, RunningGame};
use nvengine_render::place::LampState;
use nvengine_render::{LightState, light_of_number};
use nvengine_world::CameraSpace;
use nvsim_core::{Forms, ProjectionDelta};
use nvsim_weather::forms::weather::{ColorKind, KINDS, TIMES, TimeOfDay, Weather};
use nvsim_weather::rows::weather::WeatherRow;
use nvsim_world::Space;

/// How high the sun is when the colours of its rising or its setting count, and from where on those of the day do, in
/// degrees. In the climates of both games they lie one to two hours apart, and in one hour the sun goes up by some ten degrees.
const LOW: f32 = 2.0;
const HIGH: f32 = 14.0;
/// From here on it is night, in degrees. The air of the real sky is that of a night there too.
const NIGHT: f32 = -8.0;

/// The weather of the game in the space of the camera.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct GameWeather {
    /// The rows of all players.
    rows: BTreeMap<FormId, WeatherRow>,
    /// The colours of what is on. There are none in a made-up world without a weather, nor in a room.
    pub now: Option<Colours>,
}

impl GameWeather {
    fn take(&mut self, delta: &ProjectionDelta<WeatherRow>) {
        if delta.full {
            self.rows.clear();
        }
        for id in &delta.removed {
            self.rows.remove(id);
        }
        let rows = delta.added.iter().chain(&delta.changed);
        self.rows.extend(rows.copied());
    }

    /// The weather in this space. Two players in one worldspace can have two weathers, when they are in two of its regions.
    /// Nothing here knows which one the camera belongs to, so both see that of the first.
    fn row(&self, space: Space) -> Option<&WeatherRow> {
        let (Space::World(space) | Space::Inside(space)) = space;
        let mut rows = self.rows.values();
        rows.find(|row| row.is_outside && row.space == space)
    }

    /// The colours of the weather in this space.
    fn colours(&self, forms: Forms<'_>, space: Space) -> Option<Colours> {
        let row = self.row(space)?;
        let of = |weather: Option<FormId>| forms.get(weather?).map(Colours::of);
        let on = of(row.on)?;
        Some(match of(row.from) {
            Some(from) => from.toward(&on, row.share),
            None => on,
        })
    }
}

/// The colours of a weather, or of two of which one goes over into the other, by [`ColorKind`] and in there by [`TimeOfDay`].
/// They are the numbers of the files, with 1 for 255.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colours([[Vec3; TIMES]; KINDS]);

impl Colours {
    fn of(weather: &Weather) -> Self {
        let number = |colour: [u8; 3]| Vec3::from_array(colour.map(f32::from)) / 255.0;
        let mut colours = weather.colors.map(|times| times.map(number));
        // Many weathers of New Vegas have six times and no light around at midnight. Nobody filled that in: there the night
        // counts for every kind, as in a weather of Fallout 3.
        for (time, other) in [
            (TimeOfDay::Noon, TimeOfDay::Day),
            (TimeOfDay::Midnight, TimeOfDay::Night),
        ] {
            if colours[ColorKind::Around as usize][time as usize] == Vec3::ZERO {
                for row in &mut colours {
                    row[time as usize] = row[other as usize];
                }
            }
        }
        Self(colours)
    }

    /// The colours on the way to those of `other`, from 0 to 1.
    fn toward(&self, other: &Self, share: f32) -> Self {
        let mut mixed = *self;
        let colours = mixed.0.as_flattened_mut().iter_mut();
        for (colour, to) in colours.zip(other.0.as_flattened()) {
            *colour = colour.lerp(*to, share);
        }
        mixed
    }

    /// The light with the sun here. That of the sun and of the moon is as strong as if nothing stood in its way, also while
    /// they are below the horizon.
    pub fn light(&self, sun: SunPlace) -> WeatherLight {
        let number = |kind: ColorKind, [(one, part), (other, _)]: [(TimeOfDay, f32); 2]| {
            let times = &self.0[kind as usize];
            times[other as usize].lerp(times[one as usize], part)
        };
        let around = number(ColorKind::Around, sun.times_with_the_night());
        let shade = light_of_number(around);
        // A surface without gloss spreads what comes from one side over half a ball.
        let from_one_side = |times| {
            let both = around + number(ColorKind::Sunlight, times);
            (light_of_number(both) - shade) * LampState::WHITE * PI
        };
        WeatherLight {
            around: shade * LampState::WHITE / LightState::OF_A_SKY,
            sun: from_one_side(sun.times()),
            moon: from_one_side(sun.times_of_the_night()),
        }
    }
}

/// The light of a weather, in the units of [`LightState`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeatherLight {
    /// The light from the whole sky. With it alone a surface shows its colour multiplied with that of the weather.
    pub around: Vec3,
    /// The light of the sun. A surface that faces it shows its colour multiplied with the sum of both.
    pub sun: Vec3,
    /// The same of a full moon that is high. A weather has one colour for what comes from one side, and at night it is this one.
    pub moon: Vec3,
}

/// Where the sun is on its way through the day, as far as it chooses between the times of a weather.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SunPlace {
    /// How high it is, in degrees.
    pub height: f32,
    /// How high it gets on this day.
    pub highest: f32,
    /// How low it gets in this night. It is less than 0 but in the summer of the far north.
    pub lowest: f32,
    /// Whether it is on its way up.
    pub rises: bool,
}

impl SunPlace {
    /// The two times of the day between which the sun is. The first has this share and the other one the rest.
    ///
    /// The night is not among them, for the light of the sun itself.
    fn times(self) -> [(TimeOfDay, f32); 2] {
        let low = if self.rises {
            TimeOfDay::Sunrise
        } else {
            TimeOfDay::Sunset
        };
        let on_the_way = |from: f32, to: f32| ((self.height - from) / (to - from)).clamp(0.0, 1.0);
        if self.height <= HIGH {
            let share = on_the_way(LOW, HIGH);
            return [(TimeOfDay::Day, share), (low, 1.0 - share)];
        }
        // On a day on which it does not get this high there is no noon.
        let share = on_the_way(HIGH, self.highest.max(HIGH + 1.0));
        [(TimeOfDay::Noon, share), (TimeOfDay::Day, 1.0 - share)]
    }

    /// The night and its middle, in the same way. By day it is the night as it begins.
    fn times_of_the_night(self) -> [(TimeOfDay, f32); 2] {
        let lowest = self.lowest.min(NIGHT - 1.0);
        let share = ((self.height - NIGHT) / (lowest - NIGHT)).clamp(0.0, 1.0);
        [
            (TimeOfDay::Midnight, share),
            (TimeOfDay::Night, 1.0 - share),
        ]
    }

    /// The whole day and the night, for all that is not the light of the sun or of the moon itself.
    fn times_with_the_night(self) -> [(TimeOfDay, f32); 2] {
        if self.height >= LOW {
            return self.times();
        }
        if self.height < NIGHT {
            return self.times_of_the_night();
        }
        let share = (self.height - NIGHT) / (LOW - NIGHT);
        let [_, (low, _)] = self.times();
        [(low, share), (TimeOfDay::Night, 1.0 - share)]
    }
}

/// Which weathers count where the camera is, each at a time of the day and with its share. Together the shares are 1. Where
/// no weather is, as in most rooms, there is none.
///
#[derive(Resource, Debug, Default, Clone, PartialEq)]
// state: presentation
pub struct WeatherNow(pub Vec<(FormId, TimeOfDay, f32)>);

impl WeatherNow {
    /// The weather of this row with the sun here. Without a sun it is day.
    fn of(row: &WeatherRow, sun: Option<SunPlace>) -> Self {
        let day = [(TimeOfDay::Day, 1.0), (TimeOfDay::Noon, 0.0)];
        let times = sun.map_or(day, SunPlace::times_with_the_night);
        let share = match (row.on, row.from) {
            (Some(_), Some(_)) => row.share.clamp(0.0, 1.0),
            // One that comes or goes alone is there as a whole.
            (Some(_), None) => 1.0,
            (None, _) => 0.0,
        };
        let mut parts = Vec::new();
        for (weather, share) in [(row.on, share), (row.from, 1.0 - share)] {
            for (time, part) in times {
                if let Some(weather) = weather.filter(|_| part * share > 0.0) {
                    parts.push((weather, time, part * share));
                }
            }
        }
        Self(parts)
    }
}

/// Works out which weathers count now, and at which time of the day.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn tell(
    weather: Res<'_, GameWeather>,
    space: Res<'_, CameraSpace>,
    sun: Res<'_, TheSun>,
    mut now: ResMut<'_, WeatherNow>,
) {
    let row = space.0.and_then(|space| weather.row(space));
    let is_now = row.map_or_else(WeatherNow::default, |row| WeatherNow::of(row, sun.0));
    now.set_if_neq(is_now);
}

/// Where the sun is now where the game is set, also when the sky is not the real one.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct TheSun(pub Option<SunPlace>);

/// Follows the weather of the game in the space of the camera.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn follow(
    rows: Res<'_, Deltas<WeatherRow>>,
    game: Option<Res<'_, RunningGame>>,
    space: Res<'_, CameraSpace>,
    mut weather: ResMut<'_, GameWeather>,
) {
    for delta in rows.start.iter().chain(&rows.ticks) {
        weather.take(delta);
    }
    let here = game.as_deref().zip(space.0);
    weather.now =
        here.and_then(|(game, space)| weather.colours(game.world().stores().forms(), space));
}
