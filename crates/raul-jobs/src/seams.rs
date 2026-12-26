// SPDX-License-Identifier: GPL-3.0-only

//! What the jobs need of other crates and do not reach themselves: the lock of an Instance, the start of a program and
//! the network. The program that builds the [`crate::Env`] puts the real ones in; a test puts in its own.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt::Debug;
use std::path::{Path, PathBuf};
use std::time::Duration;

use nvbase_fetch::Fetcher;
use nvbase_jobs::{CancelToken, Failure, Outcome};
use nvbase_keys::KeyStore;
use nvbase_time::Clock;
use nvplay_ownership::Store;
use raul_core::instance_lock::stop::Holding;
use raul_core::nexus::{KeySource, Secret};
use raul_engine::EngineAdapter;
use raul_store::GameStore;

/// Something that is held until it is dropped.
pub trait Held {}

impl<T> Held for T {}

/// The locks of the Instances. One program at a time changes an Instance.
pub trait InstanceLocks: Debug + Send + Sync {
    /// Takes the lock of the Instance in `folder` for the command `command`, and returns what holds it. A folder that
    /// is no Instance yet has nothing to lock.
    ///
    /// # Errors
    ///
    /// A refusal when someone else holds the lock, such as the running game, and a failure when it cannot be taken.
    fn lock(&self, folder: &Path, command: &str) -> Result<Box<dyn Held>, Failure>;

    // Locks that no other program sees have nobody to ask, which is what the rest says by default.

    /// Who holds the lock of the Instance in `folder`, or None when nobody does.
    ///
    /// # Errors
    ///
    /// A failure when somebody seems to, and nobody can say whether that is still the process that took it.
    fn holding(&self, _folder: &Path) -> Result<Option<Holding>, Failure> {
        Ok(None)
    }

    /// Asks `holding`, which holds the Instance in `folder`, to stop the program that it waits for.
    ///
    /// # Errors
    ///
    /// A failure when it cannot be asked.
    fn ask_to_stop(&self, _folder: &Path, _holding: &Holding) -> Result<(), Failure> {
        Ok(())
    }

    /// Whether this program holds the Instance in `folder` and was asked to stop.
    fn stop_asked(&self, _folder: &Path) -> bool {
        false
    }

    /// Takes back what `ask_to_stop` left for `holding`.
    fn forget_stop(&self, _folder: &Path, _holding: &Holding) {}
}

/// Fetches files, for every job at once. Each [`Fetcher`] that can be shared between threads is one: the real one, and
/// `nvbase_fetch::ScriptedFetcher` in a test.
pub trait Fetches: Fetcher + Debug + Send + Sync {}

impl<T: Fetcher + Debug + Send + Sync> Fetches for T {}

/// The API key of Nexus Mods: where it is found, and where one is saved. A [`Secret`] never prints itself, and no
/// failure repeats the key.
pub trait NexusKeys: Debug + Send + Sync {
    /// The key to use and where it was found, or None when there is none.
    ///
    /// # Errors
    ///
    /// A refusal when a place that may hold the key cannot be read, or holds something that is no key.
    fn find(&self) -> Result<Option<(Secret, KeySource)>, Failure>;

    /// Saves `key` in place of an earlier one.
    ///
    /// # Errors
    ///
    /// A refusal that says what to do instead when it cannot be saved.
    fn set(&self, key: Secret) -> Result<(), Failure>;

    /// Removes the saved key, and says whether there was one. A key in the environment stays.
    ///
    /// # Errors
    ///
    /// A refusal when a place cannot be cleared.
    fn clear(&self) -> Result<bool, Failure>;
}

/// The stores that sold the game, and where Raul keeps what comes of a sign-in. No secret in here prints itself.
pub trait Stores: Debug + Send + Sync {
    /// The store itself.
    fn game_store(&self, store: Store) -> &dyn GameStore;

    /// Where the session with `store` is kept.
    fn session(&self, store: Store) -> &dyn KeyStore;

    /// Where the number is kept that makes the hash of an account another one on each machine.
    fn salt(&self) -> &dyn KeyStore;

    /// The clock by which a check gets old.
    fn clock(&self) -> &dyn Clock;
}

/// Reads what the player types while a job runs.
pub trait Typing: Debug + Send + Sync {
    /// The next line, or None when there is no more. When it is `hidden`, a terminal does not show it.
    fn line(&self, hidden: bool) -> Option<String>;
}

/// The engines that are programs of their own and speak `nvplay-contract`.
pub trait Engines: Debug + Send + Sync {
    /// The engine at `program`. Its launch plans go into the folder `work`. Nothing is started and nothing is written
    /// before a verb of it is called.
    fn at(&self, program: &Path, work: &Path) -> Box<dyn EngineAdapter>;
}

/// A program to start.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Program {
    /// What it is called in a message.
    pub name: String,
    /// The program file.
    pub file: PathBuf,
    /// Its arguments, one word each. There is no shell.
    pub args: Vec<OsString>,
    /// The folder to run in. None is the folder of this program.
    pub folder: Option<PathBuf>,
    /// The variables that it gets besides the search path, by name.
    pub env: BTreeMap<String, String>,
    /// Whether it also gets the whole environment of this program. The game needs that for the home folder, the
    /// display and what Steam says; a tool does not get it, because the environment may hold secrets.
    pub whole_env: bool,
    /// The SHA-256 that the file must have, for a tool with a pinned version. None starts it unchecked.
    pub sha256: Option<String>,
    /// Whether what it prints also goes into the log of this run, line by line.
    pub logged: bool,
    /// How long it may run before it is made to stop, which is a failure. None is as long as it takes.
    pub time_limit: Option<Duration>,
}

/// How a program ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exit {
    /// Its exit code.
    pub code: i32,
    /// The first line of its standard error, when it wrote one.
    pub first_error: Option<String>,
}

/// Starts programs.
pub trait Programs: Debug + Send + Sync {
    /// Starts `program`, gives each line of its standard output to `line`, and ends with its exit code when it has
    /// ended, however long that takes. When `cancel` is cancelled the program is asked to stop, and made to stop when
    /// it does not; that is cancelled. It is a failure when the program cannot be started, is not the one that was
    /// pinned, or ended without an exit code.
    fn run(
        &self,
        program: &Program,
        line: &mut dyn FnMut(&str),
        cancel: &CancelToken,
    ) -> Outcome<i32, Failure>;

    /// As [`Programs::run`], and says what the program complained about first.
    fn run_to_exit(
        &self,
        program: &Program,
        line: &mut dyn FnMut(&str),
        cancel: &CancelToken,
    ) -> Outcome<Exit, Failure> {
        self.run(program, line, cancel).map(|code| Exit {
            code,
            first_error: None,
        })
    }
}
