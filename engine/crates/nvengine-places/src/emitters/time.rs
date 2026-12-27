// SPDX-License-Identifier: GPL-3.0-only

//! The time by which everything of a place moves by itself: particles, water, grass.

use std::time::Duration;

use bevy::ecs::system::{Local, Res, ResMut};
use nvengine_loop::{Frame, RunningGame};
use nvengine_render::Place;

/// Writes [`Place::time`]: how long the game ran up to the moment of this frame, which is between its last two ticks. While the
/// world rests there is no tick, so the time stands still.
pub fn follow(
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
