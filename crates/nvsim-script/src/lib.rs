// SPDX-License-Identifier: GPL-3.0-only

//! The domain of the scripts: what they keep, how one runs, and which functions they can call.
//!
//! - [`forms`] are the scripts, the globals and what has a script, as the plugins say it.
//! - [`stores`] hold what the variables and the globals hold now. [`ScriptSection`] keeps that in a save, and [`rows`]
//!   show it to readers.
//! - [`vm`] runs one script over a host, and [`GameMode`] runs all of them in every tick.
//!
//! The table binds script function rows to their bodies:
//!
//! - A **row** says that a function exists and what it takes (`nvdata-script`).
//! - A **body** is the Rust function that runs. It lives in the crate of its domain.
//! - The [`FunctionTable`] joins the two by name, checks every call against the row, and
//!   reports a row without a body and a body without a row.
//! - A body reaches the outside only through the [`BodyCtx`] it is given. It holds the
//!   [capabilities] that the row names in `needs`, each a small trait. The table refuses a row
//!   that needs more than there is, before any script runs.
//!
//! This crate never links Bevy and needs no GPU. What a script does for the player to see or to
//! hear is a [`ScriptEvent`] in the event log.
//!
//! The bodies in [`functions`] are the ones whose domain is scripting itself. Today that is
//! one synthetic example.

#![forbid(unsafe_code)]

mod around;
mod body;
pub mod capabilities;
mod event;
mod game_mode;
mod in_play;
mod once;
mod players;
mod section;
mod table;
#[cfg(test)]
mod testing;
mod value;
pub mod vm;

use nvsim_core::{Level, Permission};

pub use around::{Around, script_of};
pub use body::{Body, BodyCtx, Recording};
pub use commands::ScriptCommand;
pub use event::ScriptEvent;
pub use game_mode::{
    GAME_MODE_ID, GameMode, STEPS_OF_A_TICK, quest_script, run_quest, runs_in_a_tick,
};
pub use once::run_once;
pub use players::{Players, is_the_player};
pub use section::ScriptSection;
pub use table::{BindProblem, CallError, FunctionTable};
pub use value::{Value, form_at, int_at};

/// The permission to change what scripts keep, `script.write`.
pub const WRITE: Permission = Permission::new("script", Level::Write);

/// The table of a game: every row that is built in, with the bodies of this crate. The domains and the engine add theirs.
///
/// # Panics
///
/// Panics when a file of the catalogue does not read. That is a fault in the code, and the tests of `nvdata-script` find
/// it.
#[must_use]
pub fn built_in() -> FunctionTable {
    let rows = nvdata_script::Catalogue::builtin().expect("the catalogue that is built in reads");
    let mut table = FunctionTable::new(rows, &capabilities::WITH_A_TRAIT);
    functions::register(&mut table);
    table
}

/// The bodies that live in this crate: one module per file of `src/functions/`.
pub mod functions {
    include!(concat!(env!("OUT_DIR"), "/functions.rs"));
}

/// What the records of the plugins become: one module per file of `src/forms/`.
pub mod forms {
    include!(concat!(env!("OUT_DIR"), "/forms.rs"));
}

/// The state of this domain, with the functions that change it: one module per file of `src/stores/`.
pub mod stores {
    use nvsim_core::{HashState, Start, StoreKey, StoreMut, Stores, Tick};

    include!(concat!(env!("OUT_DIR"), "/stores.rs"));

    /// A store before the first tick, to put into it what a save says.
    pub(crate) fn at_start<T: Clone + HashState + Send + Sync + 'static>(
        stores: &mut Stores,
        key: StoreKey<T>,
    ) -> StoreMut<'_, T> {
        stores.get_mut(key).at(Tick(0), &Start::ORIGIN)
    }
}

/// What can be asked of this domain from outside: one module per file of `src/commands/`.
pub mod commands {
    use nvdata_resolve::FormId;
    use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand};
    use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

    include!(concat!(env!("OUT_DIR"), "/commands.rs"));

    impl ScriptCommand {
        /// Applies the command and returns the form that it made, when it made one.
        ///
        /// # Errors
        ///
        /// The [`Refusal`] for the sender. Nothing was changed then.
        pub fn apply<E>(&self, change: &mut Change<'_, E>) -> Result<Option<FormId>, Refusal> {
            script_command!(self, command => command.apply(change))
        }
    }

    impl Guarded for ScriptCommand {
        fn permission(&self) -> Permission {
            script_command!(self, command => command.permission())
        }
    }

    /// The name of the file, then the command.
    impl SaveCommand for ScriptCommand {
        fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
            out.text(self.name())?;
            script_command!(self, command => command.write(keys, out))
        }

        fn read(
            version: u32,
            input: &mut SectionReader<'_>,
            keys: &SessionKeys<'_>,
        ) -> Result<Self, SaveError> {
            script_command!(
                input.text()?,
                type Part => Part::read(version, input, keys).map(Self::from),
                _ => Err(input.wrong("there is no command with this name"))
            )
        }
    }
}

/// What readers outside the simulation can subscribe to: one module per file of `src/rows/`.
pub mod rows {
    include!(concat!(env!("OUT_DIR"), "/rows.rs"));
}
