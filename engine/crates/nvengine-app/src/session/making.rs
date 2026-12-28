// SPDX-License-Identifier: GPL-3.0-only

//! A game is made beside the frames, and so is the state of a save for the game that runs. That takes seconds, and in a frame
//! that waited for it the window would hang and nothing on the loading screen would turn.

use std::fmt;
use std::io;
use std::thread::{Builder, JoinHandle};

use nvengine_loop::{GameLoader, RunningGame, SaveReader, Saves};
use nvengine_world::Cells;
use nvsim_game::Loaded;

use super::{newest, not_loaded};
use crate::Play;

/// What the player begins with.
#[derive(Debug, Clone)]
pub enum Begins {
    /// A new game.
    New,
    /// The save, when no game runs.
    Saved,
    /// The save, in the game that runs.
    Again(GameLoader),
}

/// What came of it.
#[derive(Debug)]
pub enum Made {
    /// A game before its first tick, and its cells.
    New(RunningGame, Cells),
    /// A game that goes on from the save, and its cells.
    Saved(RunningGame, Cells),
    /// The state of the save, for the game that runs.
    Again(Loaded),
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
            match start(play, begins, reader) {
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

fn start(play: &Play, begins: Begins, reader: SaveReader) -> io::Result<JoinHandle<Done>> {
    let play = play.clone();
    let makes = move || match begins {
        Begins::New => super::begin(&play, None).map(|game| {
            let cells = Cells::of(&game);
            Made::New(game, cells)
        }),
        Begins::Saved => super::begin(&play, Some(&reader)).map(|game| {
            let cells = Cells::of(&game);
            Made::Saved(game, cells)
        }),
        Begins::Again(game) => {
            let loaded = reader.read(&game, &newest(), &[]);
            loaded.map(Made::Again).map_err(|why| not_loaded(&why))
        }
    };
    Builder::new().name("begin".to_owned()).spawn(makes)
}
