// SPDX-License-Identifier: GPL-3.0-only

//! Saves are written while the game goes on.

mod folder;
#[cfg(test)]
mod tests;

use std::fmt;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{Builder, JoinHandle};

use bevy::ecs::resource::Resource;
use bevy::ecs::system::ResMut;
use nvsim_core::Tick;
use nvsim_game::{LoadReport, Loaded};
use nvsim_save::{SaveName, SaveStore, SectionId, StoreError};

pub use folder::SaveFolder;

use crate::{GameLoader, RunningGame};

type Store = dyn SaveStore + Send;

/// The place of the saves, and the one that is being written. Put it into the app to save a game.
///
/// [`Saves::save`] copies the state of the last tick and returns; a thread turns the copy into a file. The new file
/// takes the name of the old one when it is whole, so a crash or a full disk at any moment leaves the save before it.
/// Only one save is written at a time.
///
/// Whoever drops it, as the end of the program does, waits for the save that is being written.
#[derive(Resource)]
// state: presentation
pub struct Saves {
    store: Arc<Mutex<Store>>,
    writing: Option<Writing>,
    last: Option<Saved>,
}

/// Loads saves on another thread, for a game that is not in the app yet and for the one that runs. [`Saves::reader`] gives it.
#[derive(Clone)]
pub struct SaveReader(Arc<Mutex<Store>>);

struct Writing {
    name: SaveName,
    tick: Tick,
    thread: JoinHandle<Result<(), StoreError>>,
}

/// How a save ended.
#[derive(Debug)]
pub struct Saved {
    /// Its name.
    pub name: SaveName,
    /// The tick whose state it has.
    pub tick: Tick,
    /// What went wrong, if anything. A whole save has this name then, as [`nvsim_save::save`] says, when there was one
    /// before.
    pub done: Result<(), NotSaved>,
}

/// Why a game was not saved.
#[derive(Debug)]
pub enum NotSaved {
    /// This save is still being written.
    Busy(SaveName),
    /// The state or the file.
    Store(StoreError),
    /// The system gives no thread to write with.
    NoThread(io::Error),
    /// The thread panicked. That is a fault in the code, and the log has the panic.
    Panicked,
}

impl fmt::Display for NotSaved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Busy(name) => write!(f, "the save `{name}` is still being written"),
            Self::Store(error) => error.fmt(f),
            Self::NoThread(error) => write!(f, "there is no thread to write with: {error}"),
            Self::Panicked => f.write_str("the thread that wrote it panicked"),
        }
    }
}

impl std::error::Error for NotSaved {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Store(error) => Some(error),
            Self::NoThread(error) => Some(error),
            Self::Busy(_) | Self::Panicked => None,
        }
    }
}

impl fmt::Debug for Saves {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Saves")
            .field("writing", &self.writing())
            .field("last", &self.last)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for SaveReader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SaveReader").finish_non_exhaustive()
    }
}

impl SaveReader {
    /// The same as [`Saves::load`].
    ///
    /// # Errors
    ///
    /// Returns a [`StoreError`] like [`Saves::load`].
    pub fn load(
        &self,
        game: &mut RunningGame,
        name: &SaveName,
        without: &[SectionId],
    ) -> Result<LoadReport, StoreError> {
        let loaded = self.read(&game.loader(), name, without)?;
        Ok(game.take_up(loaded))
    }

    /// Works out the state of a save for the game that runs, which can go on meanwhile. [`RunningGame::take_up`] goes on from
    /// it.
    ///
    /// # Errors
    ///
    /// Returns a [`StoreError`] like [`Saves::load`].
    pub fn read(
        &self,
        game: &GameLoader,
        name: &SaveName,
        without: &[SectionId],
    ) -> Result<Loaded, StoreError> {
        let file = nvsim_save::load_without(&*locked(&self.0), name, without)?;
        Ok(game.load_without(file, without)?)
    }
}

impl Saves {
    /// Saves go to this store.
    #[must_use]
    pub fn new(store: impl SaveStore + Send + 'static) -> Self {
        Self {
            store: Arc::new(Mutex::new(store)),
            writing: None,
            last: None,
        }
    }

    /// Saves go to this folder.
    #[must_use]
    pub fn in_folder(folder: impl Into<PathBuf>) -> Self {
        Self::new(SaveFolder::new(folder))
    }

    /// Saves the state at the end of the last tick under this name, on another thread. [`Saves::last`] says how it
    /// ended, some frames later, and so does the run log.
    ///
    /// # Errors
    ///
    /// Returns [`NotSaved`] when no thread started: the save before this one is still being written, the state does not
    /// fit into a save, or the system gives no thread. The game is not disturbed by any of them.
    pub fn save(&mut self, game: &RunningGame, name: SaveName) -> Result<(), NotSaved> {
        self.finish(false);
        if let Some(writing) = &self.writing {
            return Err(NotSaved::Busy(writing.name.clone()));
        }
        let file = game.save().map_err(StoreError::Save);
        let file = file.map_err(NotSaved::Store)?;
        let tick = game.world().tick();
        let store = Arc::clone(&self.store);
        let own = name.clone();
        let thread = Builder::new()
            .name("save".to_owned())
            .spawn(move || nvsim_save::save(&mut *locked(&store), &own, &file))
            .map_err(NotSaved::NoThread)?;
        self.writing = Some(Writing { name, tick, thread });
        Ok(())
    }

    /// The save that is being written.
    #[must_use]
    pub fn writing(&self) -> Option<&SaveName> {
        self.writing.as_ref().map(|writing| &writing.name)
    }

    /// How the last save ended that a thread wrote.
    #[must_use]
    pub const fn last(&self) -> Option<&Saved> {
        self.last.as_ref()
    }

    /// Waits until no save is being written.
    pub fn wait(&mut self) {
        self.finish(true);
    }

    /// Whether there is a save with this name. It does not say that the save can be loaded. It waits for the save that is
    /// being written.
    #[must_use]
    pub fn has(&self, name: &SaveName) -> bool {
        locked(&self.store).read(&name.file(), 0).is_ok()
    }

    /// Goes on from the save with this name, also when some of the sections `without` are damaged and their parts can
    /// start empty ([`RunningGame::load_without`]). It waits for the save that is being written, which can be this one.
    ///
    /// # Errors
    ///
    /// Returns a [`StoreError`] when there is no such save or it cannot be loaded. The game is as it was then.
    pub fn load(
        &mut self,
        game: &mut RunningGame,
        name: &SaveName,
        without: &[SectionId],
    ) -> Result<LoadReport, StoreError> {
        self.wait();
        SaveReader(Arc::clone(&self.store)).load(game, name, without)
    }

    /// What loads a save on another thread. There is none while a save is being written, which can be the one that somebody
    /// wants to load.
    #[must_use]
    pub fn reader(&self) -> Option<SaveReader> {
        let reader = || SaveReader(Arc::clone(&self.store));
        self.writing.is_none().then(reader)
    }

    /// Whether the thread is through and nobody has looked yet.
    fn is_through(&self) -> bool {
        let writing = self.writing.as_ref();
        writing.is_some_and(|writing| writing.thread.is_finished())
    }

    /// Takes the end of the save that is being written. When the thread is not through, this waits for it or does
    /// nothing.
    fn finish(&mut self, wait: bool) {
        if !wait && !self.is_through() {
            return;
        }
        let Some(Writing { name, tick, thread }) = self.writing.take() else {
            return;
        };
        let done = match thread.join() {
            Ok(stored) => stored.map_err(NotSaved::Store),
            Err(_) => Err(NotSaved::Panicked),
        };
        match &done {
            Ok(()) => tracing::info!(save = %name, tick = tick.0, "the game was saved"),
            Err(error) => {
                tracing::error!(save = %name, tick = tick.0, %error, "the game was not saved");
            }
        }
        self.last = Some(Saved { name, tick, done });
    }
}

impl Drop for Saves {
    fn drop(&mut self) {
        self.wait();
    }
}

/// The store. A panic in it leaves nothing half done that the next save would not replace.
fn locked(store: &Mutex<Store>) -> MutexGuard<'_, Store> {
    store.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Looks once per frame whether a save has ended.
pub fn finish(saves: Option<ResMut<Saves>>) {
    if let Some(mut saves) = saves
        && saves.is_through()
    {
        saves.finish(false);
    }
}
