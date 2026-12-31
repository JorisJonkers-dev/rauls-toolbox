// SPDX-License-Identifier: GPL-3.0-only

//! Saves are written while the game goes on.

mod folder;
#[cfg(test)]
mod tests;

use std::fmt;
use std::io;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{Builder, JoinHandle};

use bevy::ecs::resource::Resource;
use bevy::ecs::system::ResMut;
use nvsim_core::Tick;
use nvsim_game::{LoadReport, Loaded};
use nvsim_save::{SaveCard, SaveEntry, SaveName, SaveStore, SectionId, StoreError};

pub use folder::SaveFolder;

use crate::{GameLoader, RunningGame};

type Store = dyn SaveStore + Send;

/// Makes the bytes of a JPEG. It is called on the thread that writes, so it does not cost the frame anything.
pub type Draws = Box<dyn FnOnce() -> Option<Vec<u8>> + Send>;

/// The place of the saves, and the one that is being written. Put it into the app to save a game.
///
/// [`Saves::save_next`] copies the state of the last tick and returns; a thread turns the copy into a file. The new file
/// takes the name of the old one when it is whole, so a crash or a full disk at any moment leaves the save before it.
/// Only one save is written at a time.
///
/// It also keeps the [list](Saves::list) of what is there. That is read on a thread too, and again after everything that changes it.
///
/// Whoever drops it, as the end of the program does, waits for the save that is being written.
#[derive(Resource)]
// state: presentation
pub struct Saves {
    store: Arc<Mutex<Store>>,
    writing: Option<Writing>,
    last: Option<Saved>,
    list: Option<Arc<Vec<SaveEntry>>>,
    /// The list is being read, and nothing was changed since that began.
    looking: Option<JoinHandle<Option<Vec<SaveEntry>>>>,
}

/// Loads saves on another thread, for a game that is not in the app yet and for the one that runs. [`Saves::reader`] gives it.
#[derive(Clone)]
pub struct SaveReader(Arc<Mutex<Store>>);

struct Writing {
    /// Nothing while only the thread knows which one is next.
    name: Option<SaveName>,
    tick: Tick,
    /// Through this the thread gets the picture for which it waits. It goes on without one when this is dropped.
    picture: Option<Sender<Draws>>,
    thread: JoinHandle<Written>,
}

/// What a thread did.
struct Written {
    done: Result<SaveName, StoreError>,
    list: Option<Vec<SaveEntry>>,
}

/// How a save ended.
#[derive(Debug)]
pub struct Saved {
    /// Its name. Nothing when it was not known before it was written, and it was not written.
    pub name: Option<SaveName>,
    /// The tick whose state it has.
    pub tick: Tick,
    /// What went wrong, if anything. A whole save has this name then, as [`nvsim_save::save`] says, when there was one
    /// before.
    pub done: Result<(), NotSaved>,
}

/// Why a game was not saved.
#[derive(Debug)]
pub enum NotSaved {
    /// Another save is still being written.
    Busy,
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
            Self::Busy => f.write_str("another save is still being written"),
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
            Self::Busy | Self::Panicked => None,
        }
    }
}

impl fmt::Debug for Saves {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Saves")
            .field("is_writing", &self.is_writing())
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
            list: None,
            looking: None,
        }
    }

    /// Saves go to this folder.
    #[must_use]
    pub fn in_folder(folder: impl Into<PathBuf>) -> Self {
        Self::new(SaveFolder::new(folder))
    }

    /// Saves the state at the end of the last tick under this name, on another thread. [`Saves::last`] says how it
    /// ended, some frames later, and so does the run log. The save says no character.
    ///
    /// # Errors
    ///
    /// Returns [`NotSaved`] when no thread started: the save before this one is still being written, the state does not
    /// fit into a save, or the system gives no thread. The game is not disturbed by any of them.
    pub fn save(&mut self, game: &RunningGame, name: SaveName) -> Result<(), NotSaved> {
        let own = name.clone();
        self.write(game, None, Some(name), None, move |store, file| {
            nvsim_save::save(store, &own, file).map(|()| own)
        })
    }

    /// Saves like [`Saves::save`], for the character that the card names first, in the place that is next for it: a save by hand is a
    /// new one, and of the other kinds there are `keep` ([`nvsim_save::save_next`]).
    ///
    /// When it `awaits_a_picture`, the save counts as being written until [`Saves::give_picture`] was called. The state is on
    /// the disk before that.
    ///
    /// # Errors
    ///
    /// Like [`Saves::save`].
    pub fn save_next(
        &mut self,
        game: &RunningGame,
        card: SaveCard,
        keep: u32,
        awaits_a_picture: bool,
    ) -> Result<(), NotSaved> {
        let (gives, waits) = channel();
        let gives = awaits_a_picture.then_some(gives);
        self.write(game, Some(card), None, gives, move |store, file| {
            let name = nvsim_save::save_next(store, file, keep)?;
            put_picture(store, &name, &waits);
            Ok(name)
        })
    }

    /// Gives the save that awaits it its picture, or nothing when there will be none.
    pub fn give_picture(&mut self, draws: Option<Draws>) {
        let gives = self.writing.as_mut().and_then(|one| one.picture.take());
        if let (Some(gives), Some(draws)) = (gives, draws) {
            // The thread is gone when the save was not written. Then there is nothing beside which it could be.
            let _ = gives.send(draws);
        }
    }

    /// Whether the save that is being written still awaits its picture.
    #[must_use]
    pub fn awaits_a_picture(&self) -> bool {
        let writing = self.writing.as_ref();
        writing.is_some_and(|writing| writing.picture.is_some())
    }

    fn write(
        &mut self,
        game: &RunningGame,
        card: Option<SaveCard>,
        name: Option<SaveName>,
        picture: Option<Sender<Draws>>,
        writes: impl FnOnce(&mut Store, &nvsim_save::SaveFile) -> Result<SaveName, StoreError>
        + Send
        + 'static,
    ) -> Result<(), NotSaved> {
        self.finish(false);
        if self.is_writing() {
            return Err(NotSaved::Busy);
        }
        let file = game.save().map_err(StoreError::Save);
        let mut file = file.map_err(NotSaved::Store)?;
        file.header.card = card;
        let tick = game.world().tick();
        let store = Arc::clone(&self.store);
        let thread = Builder::new()
            .name("save".to_owned())
            .spawn(move || {
                let mut store = locked(&store);
                let done = writes(&mut *store, &file);
                let list = listed(&*store);
                Written { done, list }
            })
            .map_err(NotSaved::NoThread)?;
        // What it finds may not have the new save.
        self.looking = None;
        self.writing = Some(Writing {
            name,
            tick,
            picture,
            thread,
        });
        Ok(())
    }

    /// The saves that are there, the newest first. Nothing until they were read for the first time, which [`Saves::look`] begins.
    #[must_use]
    pub const fn list(&self) -> Option<&Arc<Vec<SaveEntry>>> {
        self.list.as_ref()
    }

    /// Reads the list anew on another thread, and gives the time of the frame back at once. [`finish`] takes what it found.
    pub fn look(&mut self) {
        if self.is_writing() || self.looking.is_some() {
            return;
        }
        let store = Arc::clone(&self.store);
        let thread = Builder::new().name("saves".to_owned());
        let looks = thread.spawn(move || listed(&*locked(&store)));
        match looks {
            Ok(looks) => self.looking = Some(looks),
            Err(error) => tracing::error!(%error, "there is no thread to read the saves with"),
        }
    }

    /// Gives a save another title, and reads the list. It waits for the save that is being written.
    ///
    /// # Errors
    ///
    /// Those of [`nvsim_save::give_title`].
    pub fn give_title(&mut self, name: &SaveName, title: &str) -> Result<(), StoreError> {
        self.change(|store| nvsim_save::give_title(store, name, title))
    }

    /// Takes these saves out of the list ([`nvsim_save::delete`]). It waits for the save that is being written. `now` is in seconds
    /// since the start of 1970.
    ///
    /// # Errors
    ///
    /// Those of [`nvsim_save::delete`].
    pub fn delete(&mut self, names: &[SaveName], now: u64) -> Result<(), StoreError> {
        self.change(|store| nvsim_save::delete(store, names, now))
    }

    fn change(
        &mut self,
        change: impl FnOnce(&mut Store) -> Result<(), StoreError>,
    ) -> Result<(), StoreError> {
        self.wait();
        self.looking = None;
        let mut store = locked(&self.store);
        let done = change(&mut *store);
        if let Some(list) = listed(&*store) {
            self.list = Some(Arc::new(list));
        }
        done
    }

    /// Whether a save is being written.
    #[must_use]
    pub const fn is_writing(&self) -> bool {
        self.writing.is_some()
    }

    /// How the last save ended that a thread wrote.
    #[must_use]
    pub const fn last(&self) -> Option<&Saved> {
        self.last.as_ref()
    }

    /// Waits until no save is being written and the list is there. A save that still awaits its picture gets none.
    pub fn wait(&mut self) {
        self.finish(true);
        if let Some(looks) = self.looking.take() {
            self.found(looks);
        }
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
        let Some(Writing {
            name,
            tick,
            picture,
            thread,
        }) = self.writing.take()
        else {
            return;
        };
        // It may still wait for one.
        drop(picture);
        let (stored, list) = match thread.join() {
            Ok(Written { done, list }) => (done.map_err(NotSaved::Store), list),
            Err(_) => (Err(NotSaved::Panicked), None),
        };
        if let Some(list) = list {
            self.list = Some(Arc::new(list));
        }
        let (name, done) = match stored {
            Ok(name) => {
                tracing::info!(save = %name, tick = tick.0, "the game was saved");
                (Some(name), Ok(()))
            }
            Err(error) => {
                let save = name.as_ref().map_or("the next one", SaveName::as_str);
                tracing::error!(%save, tick = tick.0, %error, "the game was not saved");
                (name, Err(error))
            }
        };
        self.last = Some(Saved { name, tick, done });
    }

    /// Takes the list that a thread has read.
    fn found(&mut self, looks: JoinHandle<Option<Vec<SaveEntry>>>) {
        // One that panicked is as one that could not read them. The log has it.
        self.list = Some(Arc::new(looks.join().ok().flatten().unwrap_or_default()));
    }
}

impl Drop for Saves {
    fn drop(&mut self) {
        self.wait();
    }
}

/// Waits for the picture of the save that was just written, and puts it beside that.
fn put_picture(store: &mut Store, name: &SaveName, waits: &Receiver<Draws>) {
    let Some(picture) = waits.recv().ok().and_then(|draws| draws()) else {
        return;
    };
    if let Err(error) = nvsim_save::put_picture(store, name, &picture) {
        // The save is as good without one.
        tracing::warn!(save = %name, %error, "the picture of a save was not written");
    }
}

/// The saves of this store. The log says why there are none when it cannot be read.
fn listed(store: &Store) -> Option<Vec<SaveEntry>> {
    let list = nvsim_save::list(store);
    list.map_err(|error| tracing::error!(%error, "the saves cannot be listed"))
        .ok()
}

/// The store. A panic in it leaves nothing half done that the next save would not replace.
fn locked(store: &Mutex<Store>) -> MutexGuard<'_, Store> {
    store.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Looks once per frame whether a save has ended and whether the list is there.
pub fn finish(saves: Option<ResMut<Saves>>) {
    let Some(mut saves) = saves else { return };
    if saves.is_through() {
        saves.finish(false);
    }
    if saves.looking.as_ref().is_some_and(JoinHandle::is_finished)
        && let Some(looks) = saves.looking.take()
    {
        saves.found(looks);
    }
}
