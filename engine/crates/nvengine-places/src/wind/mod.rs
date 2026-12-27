// SPDX-License-Identifier: GPL-3.0-only

//! The wind of the weather.
//!
//! The rows of `nvsim-weather` say which weather is on, which one goes, and where the wind blows to. The speed of the wind is in
//! the records of the two. Here that becomes [`Place::wind`].
//!
//! **Whose weather.** That of a player who is under the sky in the space of the camera. When several are, it is that of the one
//! with the lowest id, so all of them see the same wind. In a room there is none.
//!
//! **It takes some seconds to turn.** The rows have a new direction from one tick to the next, and grass would jump. When the
//! camera comes into another space, the wind there blows at once.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::time::Duration;

use bevy::app::{App, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::{FloatExt, Vec2};
use nvdata_resolve::FormId;
use nvengine_loop::{Deltas, RunningGame, Stage, follow as follow_rows};
use nvengine_render::Place;
use nvengine_render::place::WindState;
use nvengine_world::{CameraSpace, CameraSystems};
use nvsim_core::ProjectionDelta;
use nvsim_weather::forms::weather::Weather;
use nvsim_weather::rows::weather::WeatherRow;
use nvsim_world::Space;

use crate::time::TimeSystems;

/// The wind turns and grows so slowly that two thirds of a change are there after so many seconds. It is a choice of this
/// engine.
const TURNS: f32 = 2.0;
/// Below this strength there is no wind.
const CALM: f32 = 1.0e-3;

/// The weather of each player, and the wind in the scene.
#[derive(Resource, Debug, Default)]
// state: presentation
struct Winds {
    players: BTreeMap<FormId, WeatherRow>,
    /// Where the camera is and how the wind blows there: east and south, and as long as it is strong. Without one the next wind
    /// is there at once.
    now: Option<(Space, Vec2)>,
    /// The time of the scene at that moment.
    at: Duration,
    /// The wind of the scene is that of a weather.
    is_ours: bool,
}

impl Winds {
    fn take(&mut self, delta: &ProjectionDelta<WeatherRow>) {
        if delta.full {
            self.players.clear();
        }
        for id in &delta.removed {
            self.players.remove(id);
        }
        let rows = delta.added.iter().chain(&delta.changed);
        self.players.extend(rows.copied());
    }

    /// The weather in this space.
    fn weather(&self, space: Space) -> Option<&WeatherRow> {
        let (Space::World(here) | Space::Inside(here)) = space;
        let mut rows = self.players.values();
        rows.find(|row| row.is_outside && row.space == here)
    }

    /// Goes some of the way to the wind that should blow here.
    fn turn(&mut self, wanted: Option<(Space, Vec2)>, time: Duration) -> Option<WindState> {
        let since = time.saturating_sub(self.at).as_secs_f32();
        self.at = time;
        self.now = match (self.now, wanted) {
            (Some((before, push)), Some((space, wanted))) if before == space => {
                let share = 1.0 - (-since / TURNS).exp();
                Some((space, push.lerp(wanted, share)))
            }
            (_, wanted) => wanted,
        };
        let (_, push) = self.now?;
        let strength = push.length();
        (strength > CALM).then(|| WindState {
            direction: push / strength,
            strength: strength.min(1.0),
        })
    }
}

/// How the wind of this weather blows: east and south, and as long as it is strong. While a weather comes and another one goes,
/// it is between both.
fn blows(row: &WeatherRow, strength: impl Fn(FormId) -> f32) -> Vec2 {
    let of = |weather: Option<FormId>| weather.map_or(0.0, &strength);
    let strength = of(row.from).lerp(of(row.on), row.share.clamp(0.0, 1.0));
    let (east, north) = row.wind.to_radians().sin_cos();
    Vec2::new(east, -north) * strength
}

/// Lets the wind blow.
fn blow(
    rows: Res<'_, Deltas<WeatherRow>>,
    game: Option<Res<'_, RunningGame>>,
    space: Res<'_, CameraSpace>,
    mut winds: ResMut<'_, Winds>,
    mut place: ResMut<'_, Place>,
) {
    for delta in rows.start.iter().chain(&rows.ticks) {
        winds.take(delta);
    }
    if rows.start.is_some() {
        winds.now = None;
    }
    let forms = game.as_ref().map(|game| game.world().stores().forms());
    let strength = |weather| {
        let weather = forms.and_then(|forms| forms.get::<Weather>(weather));
        weather.map_or(0.0, |weather| f32::from(weather.wind) / f32::from(u8::MAX))
    };
    let wanted = space.0.and_then(|space| {
        let row = winds.weather(space)?;
        Some((space, blows(row, strength)))
    });
    let wind = winds.turn(wanted, place.time);
    if wind.is_none() && !winds.is_ours {
        // Where no weather is, a program can let a wind of its own blow.
        return;
    }
    winds.is_ours = wind.is_some();
    place.wind = wind;
}

/// Adds the system of the wind. The build calls it.
pub fn register(app: &mut App) {
    follow_rows::<WeatherRow>(app);
    app.init_resource::<Winds>().add_systems(
        Update,
        blow.run_if(resource_exists::<Place>)
            .run_if(resource_exists::<CameraSpace>)
            .after(Stage::Mirror)
            .after(TimeSystems)
            .after(CameraSystems)
            .before(Stage::Present),
    );
}
