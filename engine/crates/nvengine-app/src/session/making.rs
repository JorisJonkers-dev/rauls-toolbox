// SPDX-License-Identifier: GPL-3.0-only

//! A game is made beside the frames, and so is the state of a save for the game that runs. That takes seconds, and in a frame
//! that waited for it the window would hang and nothing on the loading screen would turn.

use std::fmt;
use std::io;
use std::thread::{Builder, JoinHandle};
use std::time::Duration;

use nvengine_loop::{GameLoader, RunningGame, SaveReader, Saves};
use nvengine_world::Cells;
use nvsim_game::Loaded;
use nvsim_save::SaveName;

use super::card::Played;
use super::{enter, goes_on, new_game, new_number, not_loaded, owner};
use crate::Play;

/// What the player begins with.
#[derive(Debug, Clone)]
pub enum Begins {
    /// A new game, with a character of this name.
    New(String),
    /// A save, when no game runs.
    Saved(SavedGame),
    /// A save, in the game that runs.
    Again(GameLoader, SavedGame),
}

/// A save from which a game goes on, and who plays it.
#[derive(Debug, Clone)]
pub struct SavedGame {
    pub save: SaveName,
    /// Whoever it belongs to, as the list of the saves says when the save is read.
    pub owner: Option<Played>,
    /// The name of the character when it belongs to nobody.
    pub new_name: String,
}

impl SavedGame {
    pub const fn new(save: SaveName, new_name: String) -> Self {
        Self {
            save,
            owner: None,
            new_name,
        }
    }
}

/// What came of it.
#[derive(Debug)]
pub enum Made {
    /// A game before its first tick and its cells, who plays it, and the save from which it goes on.
    Game {
        game: RunningGame,
        cells: Cells,
        played: Played,
        from: Option<SaveName>,
    },
    /// The state of the save, for the game that runs.
    State(Loaded, SavedGame),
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
            && let Some(mut begins) = self.wanted.take()
        {
            if let Begins::Saved(from) | Begins::Again(_, from) = &mut begins {
                from.owner = owner(saves, &from.save);
            }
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
        Begins::New(name) => {
            let mut game = new_game(&play)?;
            let played = Played::new(new_number(), name, Duration::ZERO);
            enter(&mut game, &play.enters, played.id);
            Ok(Made::Game {
                cells: Cells::of(&game),
                game,
                played,
                from: None,
            })
        }
        Begins::Saved(from) => {
            let mut game = new_game(&play)?;
            let loaded = reader.load(&mut game, &from.save, &[]);
            loaded.map_err(|why| not_loaded(&why))?;
            let played = goes_on(&mut game, &play.enters, from.owner, from.new_name);
            Ok(Made::Game {
                cells: Cells::of(&game),
                game,
                played,
                from: Some(from.save),
            })
        }
        Begins::Again(game, from) => {
            let loaded = reader.read(&game, &from.save, &[]);
            let loaded = loaded.map_err(|why| not_loaded(&why))?;
            Ok(Made::State(loaded, from))
        }
    };
    Builder::new().name("begin".to_owned()).spawn(makes)
}
