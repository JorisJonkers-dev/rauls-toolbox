// SPDX-License-Identifier: GPL-3.0-only

//! A game is made beside the frames, and so is the state of a save for the game that runs. That takes seconds, and in a frame
//! that waited for it the window would hang and nothing on the loading screen would turn.
//!
//! One thread makes them all, and it stays. The allocator gives a thread a part of the memory of its own, and what is given back
//! goes to the part from which it came. A new thread can get another part. Then what the game before had lies there unused, and
//! in a large game the program grows by more than a gigabyte with each one that begins.

use std::fmt;
use std::io;
use std::sync::mpsc::{Receiver, RecvError, Sender, TryRecvError, channel};
use std::thread::Builder;

use bevy::platform::cell::SyncCell;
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

/// What the thread needs to make one.
struct Job {
    play: Play,
    begins: Begins,
    reader: SaveReader,
}

/// The thread. It ends when nobody has this any more.
struct Maker {
    jobs: Sender<Job>,
    done: SyncCell<Receiver<Done>>,
}

impl Maker {
    fn new() -> io::Result<Self> {
        let (jobs, all) = channel::<Job>();
        let (sends, done) = channel();
        let makes = move || {
            for job in all {
                if sends.send(make(job)).is_err() {
                    break;
                }
            }
        };
        Builder::new().name("begin".to_owned()).spawn(makes)?;
        let done = SyncCell::new(done);
        Ok(Self { jobs, done })
    }
}

/// Makes one game at a time.
#[derive(Default)]
pub struct Making {
    /// What somebody wants and the thread does not do yet.
    wanted: Option<Begins>,
    /// The thread is at work.
    is_at_work: bool,
    maker: Option<Maker>,
}

impl fmt::Debug for Making {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Making")
            .field("wanted", &self.wanted)
            .field("is_at_work", &self.is_at_work)
            .finish_non_exhaustive()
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
        self.wanted.is_some() || self.is_at_work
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
            let play = play.clone();
            if let Err(why) = self.gives(Job {
                play,
                begins,
                reader,
            }) {
                return Some(Err(format!("There is no thread to begin with: {why}")));
            }
        }
        if !self.is_at_work {
            return None;
        }
        let done = self.maker.as_mut()?.done.get();
        let made = if waits {
            done.recv().map_err(|RecvError| ())
        } else {
            match done.try_recv() {
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => Err(()),
                Ok(made) => Ok(made),
            }
        };
        self.is_at_work = false;
        Some(made.unwrap_or_else(|()| {
            // The next game gets another thread.
            self.maker = None;
            Err("The thread that made the game panicked.".to_owned())
        }))
    }

    /// Gives the thread something to do, and makes it when there is none yet.
    fn gives(&mut self, job: Job) -> io::Result<()> {
        let maker = match self.maker.take() {
            Some(maker) => maker,
            None => Maker::new()?,
        };
        // Without a thread there comes no answer either, and that says it.
        let _ = maker.jobs.send(job);
        self.maker = Some(maker);
        self.is_at_work = true;
        Ok(())
    }
}

fn make(job: Job) -> Done {
    let Job {
        play,
        begins,
        reader,
    } = job;
    match begins {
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
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread::ThreadId;

    use nvdata_testkit::TempDir;
    use nvengine_actors::FilesOfPeople;
    use nvengine_assets::Layers;
    use nvengine_ui::Game;
    use nvsim_testkit::id;
    use nvsim_world::Space;

    use super::*;
    use crate::{Enters, Names, Starts};

    /// A game that nobody can play, because `starts` makes none.
    fn play(starts: Starts) -> Play {
        Play {
            game: Game::NewVegas,
            name: String::new(),
            files: Layers::default(),
            starts,
            enters: Enters {
                base: id(0, 0x100),
                space: Space::Inside(id(0, 0x200)),
                at: [0.0; 3],
                around: 0,
            },
            people: FilesOfPeople::default(),
            names: Names::default(),
            settings: None,
            chosen: BTreeMap::new(),
            saves: "saves".into(),
            pictures: None,
        }
    }

    fn makes(making: &mut Making, play: &Play, saves: &mut Saves) -> String {
        making.wants(Begins::New);
        let made = making.goes_on(play, saves, true).expect("somebody waited");
        assert!(!making.is_busy());
        made.expect_err("no game can begin")
    }

    #[test]
    fn one_thread_makes_every_game() {
        let home = TempDir::new("making");
        let mut saves = Saves::in_folder(home.path());
        let threads = Arc::<Mutex<Vec<ThreadId>>>::default();
        let seen = Arc::clone(&threads);
        let play = play(Arc::new(move |_| {
            seen.lock().unwrap().push(std::thread::current().id());
            Err("no plugins".to_owned())
        }));
        let mut making = Making::default();
        for _ in 0..10 {
            let why = makes(&mut making, &play, &mut saves);
            assert_eq!(why, "The game cannot begin: no plugins");
        }
        let threads = threads.lock().unwrap();
        assert_eq!(threads.len(), 10);
        let first = threads[0];
        assert!(threads.iter().all(|one| *one == first), "{threads:?}");
        assert_ne!(first, std::thread::current().id());
    }

    #[test]
    fn a_game_can_begin_after_one_whose_making_panicked() {
        let home = TempDir::new("making-panics");
        let mut saves = Saves::in_folder(home.path());
        let count = AtomicUsize::new(0);
        let play = play(Arc::new(move |_| {
            assert!(count.fetch_add(1, Ordering::Relaxed) != 1, "the second one");
            Err("no plugins".to_owned())
        }));
        let mut making = Making::default();
        let why = [(); 3].map(|()| makes(&mut making, &play, &mut saves));
        let no = "The game cannot begin: no plugins";
        assert_eq!(why, [no, "The thread that made the game panicked.", no]);
    }
}
