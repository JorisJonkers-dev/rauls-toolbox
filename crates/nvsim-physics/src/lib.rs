// SPDX-License-Identifier: GPL-3.0-only

//! What holds a body in the world: the ground, the walls and the steps.
//!
//! [`Shapes`] are what is solid of a model, and [`Solids`] what is solid in a cell, made from its [`Contents`].
//! [`step_body`] says where a [`Body`] is one tick later, and it is a pure function. The system [`Move`] calls it for every
//! body that [`Around`] names, and keeps how each moves in the store [`stores::motion`](mod@stores::motion). Where a body is
//! belongs to another domain. Whoever falls down limp is in the hands of [`limp`].

#![forbid(unsafe_code)]

mod around;
mod cache;
mod cell;
pub mod limp;
mod motion;
mod mover;
mod rules;
mod section;
mod solids;
#[cfg(test)]
mod testing;

use nvsim_core::{Level, Permission};

pub use around::{Around, Move, Moving, seconds_per_tick};
pub use cache::SolidsCache;
pub use cell::CellKey;
pub use commands::PhysicsCommand;
pub use events::PhysicsEvent;
pub use motion::Motion;
pub use mover::{Body, Wish, step_body};
pub use rules::Rules;
pub use section::{Motions, PhysicsSection};
pub use solids::shapes::{Flaw, Kind, LeftOut, Shapes};
pub use solids::sight::{Sight, Small};
pub use solids::{Contents, Solids, Thing};

/// The permission to throw a body and to let somebody fall down, `physics.write`.
pub const WRITE: Permission = Permission::new("physics", Level::Write);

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

    impl PhysicsCommand {
        /// Applies the command and returns the form that it made, when it made one.
        ///
        /// # Errors
        ///
        /// The [`Refusal`] for the sender. Nothing was changed then.
        pub fn apply<E: From<crate::PhysicsEvent>>(
            &self,
            change: &mut Change<'_, E>,
        ) -> Result<Option<FormId>, Refusal> {
            physics_command!(self, command => command.apply(change))
        }
    }

    impl Guarded for PhysicsCommand {
        fn permission(&self) -> Permission {
            physics_command!(self, command => command.permission())
        }
    }

    /// The name of the file, then the command.
    impl SaveCommand for PhysicsCommand {
        fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
            out.text(self.name())?;
            physics_command!(self, command => command.write(keys, out))
        }

        fn read(
            version: u32,
            input: &mut SectionReader<'_>,
            keys: &SessionKeys<'_>,
        ) -> Result<Self, SaveError> {
            physics_command!(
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
