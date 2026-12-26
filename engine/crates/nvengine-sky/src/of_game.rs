// SPDX-License-Identifier: GPL-3.0-only

//! When and where the game that runs has its sky.

use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use nvengine_loop::{Deltas, RunningGame};
use nvengine_world::CameraSpace;
use nvplay_contract::game::Game;
use nvsim_almanac::{Civil, Place};
use nvsim_time::rows::clock::ClockRow;
use nvsim_world::Space;

/// The time and the place of the sky, as the game that runs has them.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
// state: presentation
pub struct GameSky {
    /// The date and the time of the clock of the game. There is none while no game runs, and none in a year
    /// for which the almanac cannot say where everything stands.
    pub time: Option<Civil>,
    /// Where on Earth the camera is.
    pub place: Place,
    /// Whether the place is that of a space in which the camera was, and not only that of the game.
    is_seen: bool,
}

impl Default for GameSky {
    /// Without a game the sky is that of the first one of the table.
    fn default() -> Self {
        Self {
            time: None,
            place: of(Game::ALL[0]),
            is_seen: false,
        }
    }
}

impl GameSky {
    /// Another game goes on from now on, or none.
    fn begin(&mut self, game: Option<&RunningGame>) {
        let played = game.and_then(RunningGame::played);
        *self = played.map_or_else(Self::default, |played| Self {
            place: of(played.runs()),
            ..Self::default()
        });
    }

    /// The camera is here. In a room the sky stays that of the worldspace from which it was entered, because
    /// a room of a mod can be anywhere. A game that begins or is loaded in a room has the sky that a worldspace of
    /// the same plugin has.
    fn look(&mut self, game: &RunningGame, space: Space) {
        let form = match space {
            Space::World(world) => world,
            Space::Inside(cell) if !self.is_seen => cell,
            Space::Inside(_) => return,
        };
        if let Some(played) = game.played() {
            let plugin = game.plugin_of(form);
            let brought_by = plugin.map(|plugin| played.game_of(plugin.as_str()));
            self.place = of(brought_by.unwrap_or_else(|| played.runs()));
        }
        self.is_seen = true;
    }
}

/// Where this game is set.
fn of(game: Game) -> Place {
    let place = Place::named(game.own().sky_place);
    place.expect("a test names the place of every game")
}

/// The time that a clock shows, in the usual calendar.
fn time(clock: &ClockRow) -> Option<Civil> {
    let year = i32::try_from(clock.date.year).ok()?;
    Civil::from_game(year, clock.date.month, clock.date.day, clock.hour.into()).ok()
}

/// Follows the clock and the camera of the game.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn follow(
    clock: Res<'_, Deltas<ClockRow>>,
    game: Option<Res<'_, RunningGame>>,
    space: Res<'_, CameraSpace>,
    mut sky: ResMut<'_, GameSky>,
) {
    let game = game.as_deref();
    let begins = clock.start.is_some();
    if begins {
        sky.begin(game);
    }
    for delta in clock.start.iter().chain(&clock.ticks) {
        if let Some((_, row)) = delta.added.iter().chain(&delta.changed).last() {
            sky.time = time(row);
        }
    }
    if let (Some(game), Some(space)) = (game, space.0) {
        sky.look(game, space);
    }
    // In the frame in which a game begins the camera can still be where the one before it was, when a program moves it that
    // has no body for the player. So what is seen counts from the next frame on.
    sky.is_seen &= !begins;
}

#[cfg(test)]
mod tests;
