// SPDX-License-Identifier: GPL-3.0-only

//! What code mods keep in the simulation.
//!
//! A code mod remembers nothing by itself. What has to last is here, in the state of the game, so it is in the save and
//! in the hash that two machines compare.
//!
//! - A mod declares its data with a [`Schema`]: names, each with a [`Kind`] of value, and whether there is one value
//!   for the game or one for each form.
//! - [`ModData`] holds the [`Data`] of every mod under the id of the mod. It is the one value of the store
//!   [`KEPT`](stores::kept::KEPT).
//! - Only a [`ModDataCommand`] changes it. A mod changes its own data and no other: whose data a command is about is
//!   its source, and no command of a mod names a mod.
//! - What a mod left behind sleeps here until the mod is back, or until the player removes it for good with
//!   [`ModData::clean_up`].
//! - [`DataLimits`] says how much one mod can keep.
//! - [`save`] and [`load`] keep all of it in one section of a save, with a part for each mod that stands alone.
//! - A [`ModDataEvent`] says that something changed, and not what the value is.
//!
//! This crate knows nothing of a sandbox, a manifest or a file. Whoever runs the mods hands it their schemas.

#![forbid(unsafe_code)]

mod bytes;
mod data;
mod limits;
mod mods;
mod problem;
mod schema;
mod section;
#[cfg(test)]
mod testing;
mod value;

use nvsim_core::{Level, Permission};

pub use commands::ModDataCommand;
pub use data::{CameFrom, Data, Place, Used, Values};
pub use events::ModDataEvent;
pub use limits::{DataLimits, MOST_NAME, MOST_NAMES, MOST_SOURCE, MOST_TEXT};
pub use mods::{About, ModData};
pub use problem::DataProblem;
pub use schema::{Each, Field, Kind, Schema};
pub use section::{ID as SECTION, VERSION as SECTION_VERSION, load, save};
pub use stores::kept::kept;
pub use value::DataValue;

/// The permission to keep data, `mod_data.write`.
pub const WRITE: Permission = Permission::new("mod_data", Level::Write);

/// The permission to remove for good what a mod keeps, `mod_data.run`. It is for the player: a mod that has it is
/// refused all the same.
pub const CLEAN_UP: Permission = Permission::new("mod_data", Level::Run);

/// The state of this domain, with the function that changes it: one module per file of `src/stores/`.
pub mod stores {
    include!(concat!(env!("OUT_DIR"), "/stores.rs"));
}

/// What can be asked of this domain from outside: one module per file of `src/commands/`.
pub mod commands {
    use nvdata_resolve::FormId;
    use nvsim_core::{Change, CommandSource, Forms, Guarded, Permission, Refusal, SaveCommand};
    use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

    use crate::mods::Step;
    use crate::stores::kept::change_data;
    use crate::{DataProblem, ModData, ModDataEvent};

    include!(concat!(env!("OUT_DIR"), "/commands.rs"));

    impl ModDataCommand {
        /// Applies the command. It makes no form.
        ///
        /// # Errors
        ///
        /// The [`Refusal`] for the sender. Nothing was changed then.
        pub fn apply<E: From<ModDataEvent>>(
            &self,
            change: &mut Change<'_, E>,
        ) -> Result<Option<FormId>, Refusal> {
            change_data(change, self).map(|()| None)
        }

        /// What the command comes to, for the data as it is. Nothing is changed yet.
        pub(crate) fn step(
            &self,
            by: &CommandSource,
            mods: &ModData,
            forms: Forms<'_>,
        ) -> Result<Step, DataProblem> {
            mod_data_command!(self, command => command.step(by, mods, forms))
        }
    }

    impl Guarded for ModDataCommand {
        fn permission(&self) -> Permission {
            mod_data_command!(self, command => command.permission())
        }
    }

    /// The name of the file, then the command.
    impl SaveCommand for ModDataCommand {
        fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
            out.text(self.name())?;
            mod_data_command!(self, command => command.write(keys, out))
        }

        fn read(
            version: u32,
            input: &mut SectionReader<'_>,
            keys: &SessionKeys<'_>,
        ) -> Result<Self, SaveError> {
            mod_data_command!(
                input.text()?,
                type Part => Part::read(version, input, keys).map(Self::from),
                _ => Err(input.wrong("there is no command with this name"))
            )
        }
    }
}

/// What this domain says has happened: one module per file of `src/events/`.
pub mod events {
    include!(concat!(env!("OUT_DIR"), "/events.rs"));
}

/// What readers outside the simulation can subscribe to: one module per file of `src/rows/`.
pub mod rows {
    include!(concat!(env!("OUT_DIR"), "/rows.rs"));
}
