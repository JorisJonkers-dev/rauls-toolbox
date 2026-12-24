// SPDX-License-Identifier: GPL-3.0-only

//! The domains of the simulation, joined into one.
//!
//! Every domain is a crate of its own and a file in `src/domains/`. The build finds the files and makes one
//! [`Command`] and one [`Event`] from them. [`Simulation::start`] makes a simulation of all of them from the plugins of
//! a game. The engine, a server without a window and the lab all start it here.
//!
//! This crate holds no rule of the game.

#![forbid(unsafe_code)]

mod parts;
mod simulation;
#[cfg(test)]
mod testing;

pub use domains::{Command, Event};
use parts::Parts;
pub use simulation::{Setup, Simulation, StartError};

/// One module per file of `src/domains/`, and what the build joins from them.
mod domains {
    use nvdata_resolve::FormId;
    use nvsim_core::{Change, Refusal};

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
}
