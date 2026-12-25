// SPDX-License-Identifier: GPL-3.0-only

//! The domains of the simulation, joined into one.
//!
//! Every domain is a crate of its own and a file in `src/domains/`. The build finds the files and makes one
//! [`Command`] and one [`Event`] from them. [`Simulation::start`] makes a simulation of all of them from the plugins of
//! a game. The engine, a server without a window and the lab all start it here. [`Simulation::save`] gives a save of it,
//! and [`Simulation::load`] goes on from one.
//!
//! This crate holds no rule of the game.

#![forbid(unsafe_code)]

#[cfg(test)]
mod made_up;
mod parts;
mod report;
mod rest;
mod save;
mod simulation;
#[cfg(test)]
mod testing;

pub use domains::{Command, Event};
use parts::Parts;
pub use report::LoadReport;
pub use simulation::{Setup, Simulation, StartError};

/// One module per file of `src/domains/`, and what the build joins from them.
mod domains {
    use nvdata_resolve::FormId;
    use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand};
    use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

    include!(concat!(env!("OUT_DIR"), "/domains.rs"));

    impl Command {
        /// Hands the command to its domain and returns the form that it made, when it made one.
        ///
        /// # Errors
        ///
        /// The [`Refusal`] for the sender. Nothing was changed then.
        pub fn apply(&self, change: &mut Change<'_, Event>) -> Result<Option<FormId>, Refusal> {
            command!(self, command => command.apply(change))
        }
    }

    impl Guarded for Command {
        fn permission(&self) -> Permission {
            command!(self, command => command.permission())
        }
    }

    /// The name of the domain, then its command.
    impl SaveCommand for Command {
        fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
            out.text(self.name())?;
            command!(self, command => command.write(keys, out))
        }

        fn read(
            version: u32,
            input: &mut SectionReader<'_>,
            keys: &SessionKeys<'_>,
        ) -> Result<Self, SaveError> {
            command!(
                input.text()?,
                type Part => Part::read(version, input, keys).map(Self::from),
                _ => Err(input.wrong("there is no domain with this name"))
            )
        }
    }
}
