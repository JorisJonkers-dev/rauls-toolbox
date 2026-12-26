// SPDX-License-Identifier: GPL-3.0-only

//! The world rests while a film is on.

use nvengine_input::send;
use nvengine_loop::RunningGame;
use nvsim_core::Tick;
use nvsim_time::TimeCommand;
use nvsim_time::commands::pause;
use nvsim_time::stores::pause::{PAUSE, is_paused};

/// The pause of the world that the films asked for.
///
/// It is the pause of the simulation, on which every machine of a session agrees. It counts only as long as nobody else plays:
/// with others in the session the world goes on behind the film.
#[derive(Debug, Default)]
pub struct World {
    /// The tick for which a pause was asked. Nothing when the world was paused before or no game runs.
    asked: Option<Tick>,
    /// Whether the world rested since then. It does not when the player may not pause it.
    rested: bool,
}

impl World {
    /// Lets the world rest while a film is on, and go on after it. A pause that somebody else began before the film stays.
    ///
    /// The simulation knows only whether the world is paused, and not for whom. So one that somebody else begins during a film
    /// ends with it.
    pub fn rest(&mut self, is_on: bool, game: Option<&mut RunningGame>) {
        let Some(game) = game else {
            *self = Self::default();
            return;
        };
        let next = game.next_tick();
        if !is_on {
            if self.asked.is_some() {
                tell(game, next, false);
            }
            *self = Self::default();
            return;
        }
        let rests = is_paused(game.world().stores().get(PAUSE));
        let is_gone = self.asked.is_some_and(|asked| next < asked) || self.rested && !rests;
        if is_gone {
            // Another game was loaded, or somebody let the world go on.
            *self = Self::default();
        }
        if self.asked.is_some() {
            self.rested |= rests;
        } else if !rests {
            tell(game, next, true);
            self.asked = Some(next);
        }
    }
}

pub fn tell(game: &mut RunningGame, tick: Tick, on: bool) {
    send(game, tick, TimeCommand::from(pause::Command { on }).into());
}
