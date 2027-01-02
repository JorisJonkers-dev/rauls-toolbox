// SPDX-License-Identifier: GPL-3.0-only

//! The domains of the simulation, joined into one.
//!
//! Every domain is a crate of its own and a file in `src/domains/`. The build finds the files and makes one
//! [`Command`] and one [`Event`] from them. [`Simulation::start`] makes a simulation of all of them from the plugins of
//! a game. The engine, a server without a window and the lab all start it here. [`Simulation::save`] gives a save of it,
//! and [`Simulation::load`] goes on from one.
//!
//! This crate holds no rule of the game. It puts together those in which the games differ, from the settings of the plugins
//! and from what it is told of the game ([`GameRules`]), and hands each domain its own.

#![forbid(unsafe_code)]

mod ground;
#[cfg(test)]
#[path = "../tests/place/models.rs"]
mod made_models;
#[cfg(test)]
mod made_up;
mod models;
mod mover_of;
mod needed;
mod on_places;
mod parts;
mod reads;
mod report;
mod rest;
mod roofs;
mod rules;
mod save;
mod settings;
mod simulation;
mod skeletons;
#[cfg(test)]
mod testing;
mod walls;

pub use domains::{Command, Event};
pub use models::{ModelLeftOut, Models};
pub use mover_of::MoverOf;
pub use needed::{NeededPiece, NeededSoon};
pub use nvsim_actors::{ValueNames, ValueRules};
pub use nvsim_ai::{Act, Seat, SeatRow};
use nvsim_core::{CommandSource, Grants};
pub use nvsim_time::stores::rules::TimeRules;
pub use on_places::files_of_places;
use parts::Parts;
pub use report::LoadReport;
pub use roofs::Roofs;
pub use rules::{GameRules, GameTable, used_settings};
pub use save::{Loaded, Loader};
pub use simulation::{FromPlugins, NewGame, Setup, Simulation, StartError};
pub use walls::{Floor, UnreadModels, Walls};

/// Lets a player play: steer their own body, use what is in reach, take part in conversations, and choose the quest
/// they follow. Whoever starts the game gives that to everybody, and more only to the one who runs it.
#[must_use]
pub fn plays(grants: Grants, player: &CommandSource) -> Grants {
    let own = [
        nvsim_actors::WRITE,
        nvsim_dialogue::WRITE,
        nvsim_quests::FOLLOW,
    ];
    let give = |grants: Grants, permission| grants.with(player.clone(), permission);
    own.into_iter().fold(grants, give)
}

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
