// SPDX-License-Identifier: GPL-3.0-only

//! The time of the game.
//!
//! The [`Clock`] is one value of the state. The system [`Advance`] moves it on in every tick, by the time scale. A
//! [`TimeCommand`] and a script function change it through the same functions, which are in
//! [`stores::clock`](mod@stores::clock). The date follows from the [`Moment`] and the [`FirstDay`],
//! and is never stored.
//!
//! It also knows which cells somebody was in, and resets one that has expired when somebody enters it again: see
//! [`stores::cells`].
//!
//! No clock of the machine is asked anywhere.

#![forbid(unsafe_code)]

mod advance;
mod calendar;
mod clock;
mod globals;
mod moment;
mod section;
#[cfg(test)]
mod testing;

use nvsim_core::{Level, Permission, SimSystem};

pub use advance::Advance;
pub use calendar::{Date, FirstDay};
pub use clock::{Clock, NotAScale, Scale};
pub use commands::TimeCommand;
pub use events::TimeEvent;
pub use globals::TimeGlobal;
pub use moment::Moment;
pub use section::TimeSection;

/// The permission to change the clock and what is known of the cells, `time.write`.
pub const WRITE: Permission = Permission::new("time", Level::Write);

/// The permission to stop the world, `time.run`. Whoever plays alone has it, and in a session the host.
pub const RUN: Permission = Permission::new("time", Level::Run);

/// The systems of this domain.
#[must_use]
pub fn systems<E>() -> Vec<Box<dyn SimSystem<E>>> {
    vec![Box::new(Advance)]
}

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
    use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand};
    use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

    include!(concat!(env!("OUT_DIR"), "/commands.rs"));

    impl TimeCommand {
        /// Applies the command. None of this domain makes a form.
        ///
        /// # Errors
        ///
        /// The [`Refusal`] for the sender. Nothing was changed then.
        pub fn apply<E: From<crate::TimeEvent>>(
            &self,
            change: &mut Change<'_, E>,
        ) -> Result<Option<FormId>, Refusal> {
            time_command!(self, command => command.apply(change))
        }
    }

    impl Guarded for TimeCommand {
        fn permission(&self) -> Permission {
            time_command!(self, command => command.permission())
        }
    }

    /// The name of the file, then the command.
    impl SaveCommand for TimeCommand {
        fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
            out.text(self.name())?;
            time_command!(self, command => command.write(keys, out))
        }

        fn read(
            version: u32,
            input: &mut SectionReader<'_>,
            keys: &SessionKeys<'_>,
        ) -> Result<Self, SaveError> {
            time_command!(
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
