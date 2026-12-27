// SPDX-License-Identifier: GPL-3.0-only

//! The time by which everything of a place moves by itself: particles, water, grass, the wind.
//!
//! It is [`Place::time`], and nothing else writes it. A kind that reads it in the same frame runs after [`TimeSystems`].

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::time::Duration;

use bevy::app::{App, Update};
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::schedule::{IntoScheduleConfigs, SystemSet};
use bevy::ecs::system::{Local, Res, ResMut};
use nvengine_loop::{Frame, RunningGame, Stage};
use nvengine_render::Place;

/// The system that writes the time.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TimeSystems;

/// Writes [`Place::time`]: how long the game ran up to the moment of this frame, which is between its last two ticks. While the
/// world rests there is no tick, so the time stands still.
fn follow(
    game: Option<Res<'_, RunningGame>>,
    frame: Res<'_, Frame>,
    mut place: ResMut<'_, Place>,
    mut before: Local<'_, Duration>,
) {
    let time = game.map_or(Duration::ZERO, |game| {
        let ticks = game.world().tick().0.saturating_sub(1);
        let part = f64::from(frame.fraction.clamp(0.0, 1.0));
        #[expect(
            clippy::cast_precision_loss,
            reason = "a game has fewer ticks than this can count"
        )]
        let ticks = ticks as f64 + part;
        Duration::from_secs_f64(ticks / f64::from(game.ticks_per_second().get()))
    });
    // While the game stands still nobody writes here, so that a picture can be made of any moment.
    if *before != time {
        *before = time;
        place.time = time;
    }
}

/// Adds the system of the time. The build calls it.
pub fn register(app: &mut App) {
    app.add_systems(
        Update,
        follow
            .in_set(TimeSystems)
            .run_if(resource_exists::<Place>)
            .after(Stage::Mirror)
            .before(Stage::Present),
    );
}

#[cfg(test)]
mod tests {
    use nvengine_loop::LoopPlugins;

    use super::*;

    // That the time goes with the game and rests with it is in the tests of `emitters`, which needs it.
    #[test]
    fn without_a_game_a_program_can_choose_the_time() {
        let mut app = App::new();
        app.add_plugins(LoopPlugins).init_resource::<Place>();
        register(&mut app);
        let noon = Duration::from_secs(12);
        app.world_mut().resource_mut::<Place>().time = noon;
        app.update();
        app.update();
        assert_eq!(app.world().resource::<Place>().time, noon);
    }
}
