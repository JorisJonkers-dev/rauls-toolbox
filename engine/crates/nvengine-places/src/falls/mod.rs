// SPDX-License-Identifier: GPL-3.0-only

//! Rain and snow, how wet they make the ground, and the roofs on which they end.
//!
//! How much falls is what [`WeatherStorm`] says. The roofs are the solid things that stand around the camera, from the simulation.
//! Another thread looks at them from above, once for each stretch that the camera went, so no frame has to wait.
//!
//! How fast the ground gets wet and dries is a choice of this engine: the games have nothing like it.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

#[cfg(test)]
mod tests;

use std::time::Duration;

use bevy::app::{App, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Local, Res, ResMut, SystemParam};
use bevy::math::{Vec2, Vec3, Vec3Swizzles};
use bevy::tasks::{AsyncComputeTaskPool, Task, TaskPool, block_on};
use nvengine_loop::{Roofs, RunningGame, Stage};
use nvengine_render::place::{FallsState, RoofsState, Shared};
use nvengine_render::{CameraState, Place};
use nvengine_sky::{WeatherStorm, WeatherSystems};
use nvengine_world::axes::{to_bevy, to_plugin};
use nvengine_world::{CameraSpace, CameraSystems};
use nvsim_world::Space;

use crate::time::TimeSystems;

/// So many seconds a heavy shower takes to make dry ground wet, and the ground takes to dry.
const GETS_WET: f32 = 20.0;
const DRIES: f32 = 180.0;
/// When more time than this went by since the last frame, nobody has seen the ground in between.
const UNSEEN: Duration = Duration::from_secs(5);
/// A weather changes little from one frame to the next. When the rain changes by more than this, the place or its weather is another.
const JUMP: f32 = 0.25;

/// How far the camera goes until the roofs around it are looked at anew, in metres. Half of the square is four times as long.
const STRETCH: f32 = 16.0;

/// How wet the ground is, how much rain there was in the last frame, and when that was.
#[derive(Debug, Default, Clone, Copy)]
struct Ground {
    wet: f32,
    rain: f32,
    at: Option<Duration>,
}

impl Ground {
    /// Lets it rain so much up to this moment. Whoever comes to a place where it rains finds it wet, by a door, by a saved game or by
    /// waiting.
    fn goes_on(&mut self, rain: f32, time: Duration) -> f32 {
        let since = self.at.and_then(|at| time.checked_sub(at));
        self.at = Some(time);
        let jumps = (rain - std::mem::replace(&mut self.rain, rain)).abs() > JUMP;
        let Some(since) = since.filter(|since| *since < UNSEEN && !jumps) else {
            self.wet = rain;
            return self.wet;
        };
        let since = since.as_secs_f32();
        self.wet = if rain > self.wet {
            (self.wet + since / GETS_WET).min(rain)
        } else {
            (self.wet - since / DRIES).max(rain)
        };
        self.wet
    }
}

/// Where roofs were looked for.
#[derive(Debug, Clone, PartialEq)]
struct Asked {
    space: Space,
    /// The number of the stretch, to the east and to the south.
    stretch: [i32; 2],
    roofs: Roofs,
}

/// The roofs around the camera, as they were seen last.
#[derive(Default)]
struct Seen {
    asked: Option<Asked>,
    looks: Option<Task<RoofsState>>,
    state: Option<Shared<RoofsState>>,
}

/// The corner of the square of roofs around the middle of this stretch.
fn corner(stretch: [i32; 2]) -> Vec2 {
    #[allow(clippy::cast_precision_loss, reason = "no world is so large")]
    let [x, z] = stretch.map(|number| (number as f32 + 0.5) * STRETCH);
    Vec2::new(x, z) - f32::from(RoofsState::SIDE) * RoofsState::STEP / 2.0
}

/// Looks at every point of the square from above. `top` says how high something stands there, in the unit of a plugin file.
fn look(top: impl Fn([f32; 2]) -> Option<f32>, corner: Vec2) -> RoofsState {
    let side = 0..RoofsState::SIDE;
    let points = side
        .clone()
        .flat_map(|row| side.clone().map(move |column| [column, row]));
    let heights = points.map(|point| {
        let [x, z] = point.map(|number| (f32::from(number) + 0.5) * RoofsState::STEP);
        let [east, north, _] = to_plugin(Vec3::new(corner.x + x, 0.0, corner.y + z));
        top([east, north]).map_or(RoofsState::OPEN, |top| to_bevy([east, north, top]).y)
    });
    let heights = heights.collect();
    RoofsState { corner, heights }
}

impl Seen {
    /// The roofs around a place. While another thread still looks, they are those from before, if they are in the same space.
    fn around(
        &mut self,
        game: &RunningGame,
        space: Space,
        eye: Vec3,
    ) -> Option<Shared<RoofsState>> {
        #[allow(clippy::cast_possible_truncation, reason = "no world is so large")]
        let stretch = (eye.xz() / STRETCH)
            .to_array()
            .map(|along| along.floor() as i32);
        if let Some(looks) = self.looks.take_if(|looks| looks.is_finished()) {
            self.state = Some(Shared(block_on(looks).into()));
        }
        if self.looks.is_none() {
            let roofs = game.roofs_around(space, to_plugin(eye));
            let asked = Some(Asked {
                space,
                stretch,
                roofs,
            });
            if self.asked != asked {
                if self.asked.as_ref().is_none_or(|asked| asked.space != space) {
                    self.state = None;
                }
                let all = asked.as_ref().map(|asked| asked.roofs.clone());
                let all = all.unwrap_or_default();
                let pool = AsyncComputeTaskPool::get_or_init(TaskPool::default);
                self.looks =
                    Some(pool.spawn(async move { look(|at| all.top(at), corner(stretch)) }));
                self.asked = asked;
            }
        }
        self.state.clone()
    }
}

/// The game and where the camera is in it. A program that draws without a game has none of it.
#[derive(SystemParam)]
struct Eye<'w> {
    game: Option<Res<'w, RunningGame>>,
    space: Option<Res<'w, CameraSpace>>,
    camera: Option<Res<'w, CameraState>>,
}

/// Writes what falls. Where no weather is, a program can let it rain.
fn fall(
    storm: Res<'_, WeatherStorm>,
    eye: Eye<'_>,
    (mut ground, mut seen): (Local<'_, Ground>, Local<'_, Seen>),
    mut is_ours: Local<'_, bool>,
    mut place: ResMut<'_, Place>,
) {
    let WeatherStorm { rain, snow, .. } = *storm;
    let wet = ground.goes_on(rain, place.time);
    let falls = (rain.max(snow).max(wet) > 0.0).then(|| {
        let space = eye.space.as_ref().and_then(|space| space.0);
        let eye = eye.game.as_ref().zip(space).zip(eye.camera.as_ref());
        let roofs = eye.and_then(|((game, space), camera)| seen.around(game, space, camera.place));
        FallsState {
            rain,
            snow,
            wet,
            roofs,
        }
    });
    if falls.is_none() {
        // The next shower can be somewhere else.
        *seen = Seen::default();
    }
    if (falls.is_some() || *is_ours) && place.falls != falls {
        place.falls.clone_from(&falls);
    }
    *is_ours = falls.is_some();
}

/// Adds the system of what falls. The build calls it.
pub fn register(app: &mut App) {
    app.add_systems(
        Update,
        fall.run_if(resource_exists::<Place>)
            .run_if(resource_exists::<WeatherStorm>)
            .after(TimeSystems)
            .after(WeatherSystems)
            .after(CameraSystems)
            .before(Stage::Present),
    );
}
