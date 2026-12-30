// SPDX-License-Identifier: GPL-3.0-only

//! The weather that is on where the camera is, and the light and the fog that it gives by day and at night.
//!
//! The simulation says which weather is on, which one goes, and how far that is. The form of a weather has a colour of each
//! kind for six times of the day. How high the real sun stands chooses between them: `docs/design/original-places.md`, "The
//! real sky and the weather of the game".
//!
//! **What a colour of the light means.** The page of the record names the colours and says nothing of how they are added. Here
//! a surface shows its own colour multiplied with the light around, and with the light of the sun on top as far as it
//! reaches it, and all of that in the numbers that a file and a screen have. That is a `[hypothesis]`: claim C36 of
//! `specs/weather/weather-climate-and-day.md`.

pub mod clouds;
pub mod storm;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::f32::consts::PI;

use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::ecs::change_detection::DetectChangesMut;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::{FloatExt, Vec3};
use nvdata_resolve::FormId;
use nvengine_loop::{Deltas, RunningGame};
use nvengine_render::place::{FogState, LampState};
use nvengine_render::{LightState, light_of_number};
use nvengine_world::CameraSpace;
use nvengine_world::axes::UNITS_PER_METRE;
use nvsim_core::{Forms, ProjectionDelta};
use nvsim_weather::forms::climate::Climate;
use nvsim_weather::forms::region::Region;
use nvsim_weather::forms::weather::{Color, ColorKind, Fog, KINDS, TIMES, TimeOfDay, Weather};
use nvsim_weather::rows::weather::WeatherRow;
use nvsim_world::Space;

use clouds::CloudPictures;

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

    /// The climate in this space.
    pub fn climate<'a>(&self, forms: Forms<'a>, space: Option<Space>) -> Option<&'a Climate> {
        forms.get(self.row(space?)?.climate?)
    }

    /// The colours of the weather in this space.
    fn colours(&self, forms: Forms<'_>, space: Space, pictures: &CloudPictures) -> Option<Colours> {
        let row = self.row(space)?;
        let of = |weather: Option<FormId>| {
            let weather = forms.get(weather?)?;
            let cover = clouds::cover(weather, pictures);
            Some(Colours {
                cover,
                spread: clouds::spread(weather, cover),
                ..Colours::of(weather)
            })
        };
        let on = of(row.on)?;
        Some(match of(row.from) {
            Some(from) => from.toward(&on, row.share),
            None => on,
        })
    }
}

/// Where a fog begins, where it hides everything, both in metres, and the power with which it grows between them.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Thickness {
    near: f32,
    far: f32,
    power: f32,
}

impl Thickness {
    /// That of a record. A fog that does not end behind its beginning is none, as in a room. Six weathers of both games have
    /// only zeros `[observed]`.
    fn of(fog: &Fog) -> Option<Self> {
        let is_real = fog.near.is_finite() && fog.far.is_finite();
        let has_fog = is_real && fog.far > fog.near && fog.far > 0.0;
        has_fog.then(|| Self {
            near: fog.near / UNITS_PER_METRE,
            far: fog.far / UNITS_PER_METRE,
            power: if fog.power > 0.0 { fog.power } else { 1.0 },
        })
    }

    /// The same fog when only this share of it is there: it needs so many times the way.
    fn thinner(self, share: f32) -> Option<Self> {
        (share > 0.0).then(|| Self {
            far: self.near + (self.far - self.near) / share,
            ..self
        })
    }

    /// The fog on the way from one to another one, from 0 to 1.
    fn between(from: Option<Self>, to: Option<Self>, share: f32) -> Option<Self> {
        match (from, to) {
            (Some(from), Some(to)) => Some(Self {
                near: from.near.lerp(to.near, share),
                far: from.far.lerp(to.far, share),
                power: from.power.lerp(to.power, share),
            }),
            (Some(from), None) => from.thinner(1.0 - share),
            (None, Some(to)) => to.thinner(share),
            (None, None) => None,
        }
    }
}

/// A colour of a file, with 1 for 255.
fn by_number(colour: Color) -> Vec3 {
    Vec3::from_array(colour.map(f32::from)) / 255.0
}

/// The time of the day whose colours count at this time. Many weathers of New Vegas have six times and no light around at midnight.
/// Nobody filled that in: there the night counts for every kind, as in a weather of Fallout 3.
fn filled(weather: &Weather, time: TimeOfDay) -> TimeOfDay {
    let other = match time {
        TimeOfDay::Noon => TimeOfDay::Day,
        TimeOfDay::Midnight => TimeOfDay::Night,
        _ => return time,
    };
    let is_empty = weather.colors[ColorKind::Around as usize][time as usize] == [0; 3];
    if is_empty { other } else { time }
}

/// The colours and the fog of a weather, or of two of which one goes over into the other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colours {
    /// By [`ColorKind`] and in there by [`TimeOfDay`]. They are the numbers of the files, with 1 for 255.
    kinds: [[Vec3; TIMES]; KINDS],
    /// How thick the fog is by day and at night.
    fog: [Option<Thickness>; 2],
    /// How much of the sky the clouds hide, from 0 to 1.
    cover: f32,
    /// How much they spread the light of the sun over it, from 0 to 1.
    spread: f32,
    /// How much of the glare of the sun is there, from 0 to 1.
    glare: f32,
}

impl Colours {
    pub fn of(weather: &Weather) -> Self {
        let mut colours = weather.colors.map(|times| times.map(by_number));
        for time in [TimeOfDay::Noon, TimeOfDay::Midnight] {
            let filled = filled(weather, time);
            for row in &mut colours {
                row[time as usize] = row[filled as usize];
            }
        }
        Self {
            kinds: colours,
            fog: [&weather.fog_by_day, &weather.fog_by_night].map(Thickness::of),
            cover: 0.0,
            spread: 0.0,
            glare: f32::from(weather.sun_glare) / 255.0,
        }
    }

    /// The colours on the way to those of `other`, from 0 to 1.
    fn toward(&self, other: &Self, share: f32) -> Self {
        let mut mixed = *self;
        let colours = mixed.kinds.as_flattened_mut().iter_mut();
        for (colour, to) in colours.zip(other.kinds.as_flattened()) {
            *colour = colour.lerp(*to, share);
        }
        for (fog, to) in mixed.fog.iter_mut().zip(other.fog) {
            *fog = Thickness::between(*fog, to, share);
        }
        mixed.cover = mixed.cover.lerp(other.cover, share);
        mixed.spread = mixed.spread.lerp(other.spread, share);
        mixed.glare = mixed.glare.lerp(other.glare, share);
        mixed
    }

    /// The number of a kind between two times of the day.
    fn number(&self, kind: ColorKind, [(one, part), (other, _)]: [(TimeOfDay, f32); 2]) -> Vec3 {
        let times = &self.kinds[kind as usize];
        times[other as usize].lerp(times[one as usize], part)
    }

    /// The same as light that a screen shows as this number.
    fn shown(&self, kind: ColorKind, times: [(TimeOfDay, f32); 2]) -> Vec3 {
        light_on_screen(self.number(kind, times))
    }

    /// The number of a kind with the sun here.
    pub fn number_at(&self, kind: ColorKind, sun: SunPlace) -> Vec3 {
        self.number(kind, sun.times_with_the_night())
    }

    /// The same as light that a screen shows as this number.
    pub fn shown_at(&self, kind: ColorKind, sun: SunPlace) -> Vec3 {
        self.shown(kind, sun.times_with_the_night())
    }

    /// How much of the glare of the sun is there, from 0 to 1.
    pub const fn glare(&self) -> f32 {
        self.glare
    }

    /// The colours of the sky with the sun here: straight up, and at the horizon.
    pub fn air(&self, sun: SunPlace) -> [Vec3; 2] {
        [ColorKind::SkyAbove, ColorKind::Horizon].map(|kind| self.shown_at(kind, sun))
    }

    /// How much of the light of the sun comes through the clouds as it is.
    pub fn clear(&self) -> f32 {
        clouds::clear(self.cover)
    }

    /// How much of that light the clouds spread over the whole sky, as [`SkyState`](nvengine_render::SkyState::spread) has it.
    pub const fn spread(&self) -> f32 {
        self.spread
    }

    /// The light with the sun here. That of the sun and of the moon is as strong as if nothing stood in its way, also while
    /// they are below the horizon.
    pub fn light(&self, sun: SunPlace) -> WeatherLight {
        let around = self.number(ColorKind::Around, sun.times_with_the_night());
        let shade = light_of_number(around);
        // A surface without gloss spreads what comes from one side over half a ball.
        let from_one_side = |times| {
            let both = around + self.number(ColorKind::Sunlight, times);
            (light_of_number(both) - shade) * LampState::WHITE * PI
        };
        WeatherLight {
            around: shade * LampState::WHITE / LightState::OF_A_SKY,
            sun: from_one_side(sun.times()),
            moon: from_one_side(sun.times_of_the_night()),
        }
    }

    /// The fog with the sun here. Its colour goes with the time of the day as every other one, and so does how thick it is
    /// between the day and the night.
    pub fn fog(&self, sun: SunPlace) -> Option<FogState> {
        let times = sun.times_with_the_night();
        let [day, night] = self.fog;
        let Thickness { near, far, power } =
            Thickness::between(day, night, share_of_the_night(times))?;
        Some(FogState {
            colour: self.shown(ColorKind::Fog, times),
            near,
            far,
            power,
            end: None,
        })
    }
}

/// The light that a screen shows for a number.
pub fn light_on_screen(number: Vec3) -> Vec3 {
    LinearRgba::from(Srgba::from_vec3(number)).to_vec3()
}

/// How much of these two times is night.
fn share_of_the_night(times: [(TimeOfDay, f32); 2]) -> f32 {
    let at_night = times
        .iter()
        .filter(|(time, _)| matches!(time, TimeOfDay::Night | TimeOfDay::Midnight));
    at_night.map(|(_, share)| share).sum()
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
    /// High at noon, for a game that does not say where its sun is.
    pub const NOON: Self = Self {
        height: 60.0,
        highest: 60.0,
        lowest: -60.0,
        rises: false,
    };

    /// How high the sun of [`NOON`](Self::NOON) is while it rises: at 0 it is night, at 1 day, and between them are the colours of
    /// the rising.
    pub fn at_the_rising(part: f32) -> f32 {
        if part < 0.5 {
            NIGHT.lerp(LOW, 2.0 * part)
        } else {
            LOW.lerp(HIGH, 2.0 * part - 1.0)
        }
    }

    /// The same by day, from its beginning at 0 to noon at 1.
    pub fn by_day(part: f32) -> f32 {
        HIGH.lerp(Self::NOON.highest, part)
    }

    /// The same at night, from its beginning at 0 to its middle at 1.
    pub fn at_night(part: f32) -> f32 {
        NIGHT.lerp(Self::NOON.lowest, part)
    }

    /// How much of it is night, from 0 to 1.
    pub fn night(self) -> f32 {
        share_of_the_night(self.times_with_the_night())
    }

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
            // On a day on which the sun does not get this high, the low time keeps no share at the highest
            // point of the day, so that the colours of the rising and of the setting sun meet there and do
            // not jump at noon. On a day whose sun stays at or below the horizon the way to that point is
            // measured over LOW degrees, so that nothing is divided by zero.
            let rest = if self.highest > 0.0 && self.highest <= HIGH {
                ((1.0 - share) * (1.0 - self.height / self.highest)).clamp(0.0, 1.0)
            } else if self.highest <= 0.0 {
                ((1.0 - share) * (self.highest - self.height) / LOW).clamp(0.0, 1.0)
            } else {
                1.0 - share
            };
            return [(TimeOfDay::Day, 1.0 - rest), (low, rest)];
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
    pub fn times_with_the_night(self) -> [(TimeOfDay, f32); 2] {
        if self.height >= LOW {
            return self.times();
        }
        if self.height < NIGHT {
            return self.times_of_the_night();
        }
        let share = (self.height - NIGHT) / (LOW - NIGHT);
        let [_, (low, rest)] = self.times();
        // As in `times`: on a day whose sun does not get high, the low time keeps no share at the highest
        // point of the day, so that its two sides meet there and the light does not jump at noon.
        let of_the_low = share * rest;
        [(low, of_the_low), (TimeOfDay::Night, 1.0 - of_the_low)]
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

/// The fog of the weather where the camera is. There is none in most rooms, and in a weather without fog.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
// state: presentation
pub struct WeatherFog(pub Option<FogState>);

/// Works out which weathers count now, at which time of the day, and their fog.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn tell(
    weather: Res<'_, GameWeather>,
    space: Res<'_, CameraSpace>,
    sun: Res<'_, TheSun>,
    mut now: ResMut<'_, WeatherNow>,
    mut fog: ResMut<'_, WeatherFog>,
) {
    let row = space.0.and_then(|space| weather.row(space));
    let is_now = row.map_or_else(WeatherNow::default, |row| WeatherNow::of(row, sun.0));
    now.set_if_neq(is_now);
    let colours = weather.now.as_ref();
    let is_fog = colours.and_then(|colours| colours.fog(sun.0.unwrap_or(SunPlace::NOON)));
    fog.set_if_neq(WeatherFog(is_fog));
}

/// Where the sun is now. With the real sky off that is by the times of the climate, and otherwise as it really is where the game is
/// set.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct TheSun(pub(crate) Option<SunPlace>);

impl TheSun {
    /// The light of the sun over a region now, by the number of its colour with 1 for 255. At night it is that of the moon. Without
    /// a sun it is day. Nothing for a region without a weather.
    ///
    /// Of several weathers the likeliest one counts, and of two of those the first in the list. That is a choice of this engine,
    /// and it is rarely needed: of 31 regions with a weather that light something in a Tale of Two Wastelands installation 29
    /// have a single one `[observed]`.
    #[must_use]
    pub fn over(&self, region: FormId, forms: Forms<'_>) -> Option<Vec3> {
        let list = &forms.get::<Region>(region)?.weathers.as_ref()?.all;
        let likeliest = list.iter().rev().max_by_key(|one| one.chance)?;
        let colours = Colours::of(forms.get(likeliest.weather)?);
        let sun = self.0.unwrap_or(SunPlace::NOON);
        Some(colours.number(ColorKind::Sunlight, sun.times_with_the_night()))
    }
}

/// Follows the weather of the game in the space of the camera.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn follow(
    rows: Res<'_, Deltas<WeatherRow>>,
    game: Option<Res<'_, RunningGame>>,
    space: Res<'_, CameraSpace>,
    pictures: Res<'_, CloudPictures>,
    mut weather: ResMut<'_, GameWeather>,
) {
    for delta in rows.start.iter().chain(&rows.ticks) {
        weather.take(delta);
    }
    let here = game.as_deref().zip(space.0);
    weather.now = here
        .and_then(|(game, space)| weather.colours(game.world().stores().forms(), space, &pictures));
}
