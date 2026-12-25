// SPDX-License-Identifier: GPL-3.0-only

//! What containers and people hold.
//!
//! A [`Thing`] is a base form with the [`Details`] that set it apart from others of its kind. [`Contents`] are the stacks
//! of things that one container or person holds. What lies in the world is a reference of `nvsim-world`: when somebody
//! takes it, it becomes a thing in the contents, and when somebody drops a thing it becomes a reference again.
//!
//! One set of functions changes all of it, in [`stores::held`] and [`stores::lying`]. An [`ItemCommand`] calls them, and
//! so does a script function.

#![forbid(unsafe_code)]

mod contents;
mod holder;
#[cfg(test)]
mod random_moves;
mod section;
#[cfg(test)]
mod testing;
mod thing;

use nvsim_core::{Level, Permission};

pub use commands::ItemCommand;
pub use contents::Contents;
pub use events::ItemEvent;
pub use section::ItemsSection;
pub use thing::{Condition, Details, Owner, Thing};

/// The permission to change what somebody holds, `items.write`.
pub const WRITE: Permission = Permission::new("items", Level::Write);

/// What the records of the plugins become: one module per file of `src/forms/`.
pub mod forms {
    include!(concat!(env!("OUT_DIR"), "/forms.rs"));
}

/// The state of this domain, with the functions that change it: one module per file of `src/stores/`.
pub mod stores {
    include!(concat!(env!("OUT_DIR"), "/stores.rs"));
}

/// What can be asked of this domain from outside: one module per file of `src/commands/`.
pub mod commands {
    use nvdata_resolve::FormId;
    use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
    use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

    use crate::{Details, Thing};

    include!(concat!(env!("OUT_DIR"), "/commands.rs"));

    impl ItemCommand {
        /// Applies the command and returns the form that it made, when it made one.
        ///
        /// # Errors
        ///
        /// The [`Refusal`] for the sender. Nothing was changed then.
        pub fn apply<E: From<crate::ItemEvent> + From<nvsim_world::WorldEvent>>(
            &self,
            change: &mut Change<'_, E>,
        ) -> Result<Option<FormId>, Refusal> {
            item_command!(self, command => command.apply(change))
        }
    }

    impl Guarded for ItemCommand {
        fn permission(&self) -> Permission {
            item_command!(self, command => command.permission())
        }
    }

    /// The name of the file, then the command.
    impl SaveCommand for ItemCommand {
        fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
            out.text(self.name())?;
            item_command!(self, command => command.write(keys, out))
        }

        fn read(
            version: u32,
            input: &mut SectionReader<'_>,
            keys: &SessionKeys<'_>,
        ) -> Result<Self, SaveError> {
            item_command!(
                input.text()?,
                type Part => Part::read(version, input, keys).map(Self::from),
                _ => Err(input.wrong("there is no command with this name"))
            )
        }
    }

    /// Writes a thing that a command names.
    pub(crate) fn write_thing(
        thing: Thing,
        keys: SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        write_named(thing.base, &keys, out)?;
        let details = thing.details;
        details.write(out, |form, out| write_named(*form, &keys, out))
    }

    /// Reads what [`write_thing`] wrote.
    pub(crate) fn read_thing(
        input: &mut SectionReader<'_>,
        keys: SessionKeys<'_>,
    ) -> Result<Thing, SaveError> {
        let base = read_named(input, &keys)?;
        let details = Details::read(input, |input| read_named(input, &keys))?;
        Ok(Thing { base, details })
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
