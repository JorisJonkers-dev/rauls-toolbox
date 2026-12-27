// SPDX-License-Identifier: GPL-3.0-only

//! A game is made beside the frames. Its plugins are read for seconds, and in a frame that waited for them the window would
//! hang and nothing on the loading screen would turn.

use std::fmt;
use std::io;
use std::thread::{Builder, JoinHandle};

use nvengine_loop::{RunningGame, SaveReader, Saves};

use crate::Play;

/// What the player begins with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Begins {
    /// A new game.
    New,
    /// The save.
    Saved,
}

/// What came of it: a game before its first tick, or why there is none.
pub type Made = Result<RunningGame, String>;

/// Makes one game at a time.
#[derive(Default)]
pub struct Making {
    /// What somebody wants and no thread does yet.
    wanted: Option<Begins>,
    thread: Option<(Begins, JoinHandle<Made>)>,
}

impl fmt::Debug for Making {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Making")
            .field("wanted", &self.wanted)
            .field("made", &self.thread.as_ref().map(|(begins, _)| begins))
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
    pub fn goes_on(
        &mut self,
        play: &Play,
        saves: &mut Saves,
        waits: bool,
    ) -> Option<(Begins, Made)> {
        if waits && self.wanted == Some(Begins::Saved) {
            saves.wait();
        }
        if let Some(begins) = self.wanted
            && let Some(reader) = saves.reader()
        {
            self.wanted = None;
            match start(play, begins, reader) {
                Ok(thread) => self.thread = Some((begins, thread)),
                Err(why) => {
                    let why = format!("there is no thread to begin with: {why}");
                    return Some((begins, Err(why)));
                }
            }
        }
        let is_there = |(_, thread): &mut (_, JoinHandle<Made>)| waits || thread.is_finished();
        let (begins, thread) = self.thread.take_if(is_there)?;
        let made = thread.join();
        let made = made.unwrap_or_else(|_| Err("the thread that made it panicked".to_owned()));
        Some((begins, made))
    }
}

fn start(play: &Play, begins: Begins, reader: SaveReader) -> io::Result<JoinHandle<Made>> {
    let play = play.clone();
    Builder::new().name("begin".to_owned()).spawn(move || {
        let saves = (begins == Begins::Saved).then_some(&reader);
        super::begin(&play, saves)
    })
}
