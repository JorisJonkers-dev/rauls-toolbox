// SPDX-License-Identifier: GPL-3.0-only

//! A game is made beside the frames. Its plugins are read for seconds, and in a frame that waited for them the window would
//! hang and nothing on the loading screen would turn.

use std::fmt;
use std::io;
use std::thread::{Builder, JoinHandle};
use std::time::Duration;

use nvengine_loop::{RunningGame, SaveReader, Saves};
use nvsim_save::SaveName;

use super::card::Played;
use super::{enter, goes_on, new_game, new_number, not_loaded, owner};
use crate::Play;

/// What the player begins with.
#[derive(Debug, Clone)]
pub enum Begins {
    /// A new game, with a character of this name.
    New(String),
    /// This save. When it says no character, whoever plays it gets the name.
    Saved(SaveName, String),
}

/// A game before its first tick.
#[derive(Debug)]
pub struct Made {
    pub game: RunningGame,
    pub played: Played,
    /// The save from which it goes on.
    pub from: Option<SaveName>,
}

/// What was made, or why nothing was.
type Done = Result<Made, String>;

/// Makes one game at a time.
#[derive(Default)]
pub struct Making {
    /// What somebody wants and no thread does yet.
    wanted: Option<Begins>,
    thread: Option<JoinHandle<Done>>,
}

impl fmt::Debug for Making {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Making")
            .field("wanted", &self.wanted)
            .field("made", &self.thread.is_some())
            .finish()
    }
}

impl Making {
    /// The player wants a game. Whoever waits for one already goes on waiting for that.
    pub fn wants(&mut self, begins: Begins) {
        if !self.is_busy() {
            self.wanted = Some(begins);
        }
    }

    /// Whether the player waits for a game.
    pub const fn is_busy(&self) -> bool {
        self.wanted.is_some() || self.thread.is_some()
    }

    /// Goes on with it, and gives the game when it is there. A save that is being written is read when it is whole.
    ///
    /// Whoever counts the frames, as a test does, waits for it here (`waits`), and the game is there in the same frame each time.
    pub fn goes_on(&mut self, play: &Play, saves: &mut Saves, waits: bool) -> Option<Done> {
        if waits && self.wanted.is_some() {
            saves.wait();
        }
        if let Some(reader) = saves.reader()
            && let Some(begins) = self.wanted.take()
        {
            let owner = match &begins {
                Begins::New(_) => None,
                Begins::Saved(name, _) => owner(saves, name),
            };
            match start(play, begins, owner, reader) {
                Ok(thread) => self.thread = Some(thread),
                Err(why) => {
                    return Some(Err(format!("There is no thread to begin with: {why}")));
                }
            }
        }
        let is_there = |thread: &mut JoinHandle<Done>| waits || thread.is_finished();
        let made = self.thread.take_if(is_there)?.join();
        Some(made.unwrap_or_else(|_| Err("The thread that made the game panicked.".to_owned())))
    }
}

fn start(
    play: &Play,
    begins: Begins,
    owner: Option<Played>,
    reader: SaveReader,
) -> io::Result<JoinHandle<Done>> {
    let play = play.clone();
    let makes = move || {
        let mut game = new_game(&play)?;
        let (played, from) = match begins {
            Begins::New(name) => {
                let played = Played::new(new_number(), name, Duration::ZERO);
                enter(&mut game, &play.enters, played.id);
                (played, None)
            }
            Begins::Saved(save, name) => {
                let loaded = reader.load(&mut game, &save, &[]);
                loaded.map_err(|why| not_loaded(&why))?;
                (goes_on(&mut game, &play.enters, owner, name), Some(save))
            }
        };
        Ok(Made { game, played, from })
    };
    Builder::new().name("begin".to_owned()).spawn(makes)
}
