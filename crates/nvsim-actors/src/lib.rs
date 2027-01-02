// SPDX-License-Identifier: GPL-3.0-only

//! Who has a body in the world.
//!
//! A person is a reference of `nvsim-world` that moves by itself. A player plays a [`Character`], and its body is such a
//! reference, made in play. When the player leaves, the body leaves the world and the character stays in the save.
//!
//! A player and the game move a person in the same way: both say with a [`Wish`] what it wants, and one mover reads it.
//!
//! Health, attributes and skills are [`ActorValue`]s. [`People`] says at which number one stands, and
//! [`change_value`](stores::values::change_value) changes one.
//!
//! The level of a character and its experience are a [`Progress`], kept by its body in
//! [`LEVELS`](stores::levels::LEVELS). [`give_experience`](stores::levels::give_experience) gives experience, and
//! [`take_level`](stores::levels::take_level) takes the level that the experience is enough for.
//!
//! What the picture gets of a person is a [`PersonRow`], and what a screen gets of the values of its player a
//! [`ValuesRow`].

#![forbid(unsafe_code)]

mod character;
mod levels;
mod look;
mod player;
mod reach;
mod section;
#[cfg(test)]
mod session_tests;
mod sharding;
mod show;
#[cfg(test)]
mod testing;
mod values;
mod velocity;
mod wish;

use nvsim_core::{Access, Level, Permission, SimSystem};

pub use character::{Character, CharacterId, CharacterState};
pub use commands::ActorCommand;
pub use events::ActorEvent;
pub use levels::{LevelRules, Progress};
pub use look::{Look, NotALook};
pub use player::{FIRST, player_of};
pub use reach::{NOTICES, REACH, Used, in_reach};
pub use rows::person::{Happened, PersonRow};
pub use rows::values::{Stands, ValuesRow};
pub use section::ActorsSection;
pub use sharding::{Players, Values, Wishes};
pub use show::{Motion, MotionOf, Show};
pub use values::{ActorValue, NoNumber, NoSuchValue, People, ShowValues, ValueNames, ValueRules};
pub use velocity::{NotAVelocity, Velocity};
pub use wish::{Walk, Wish};

/// The permission to steer the own body and to use things with it, `actors.write`. Every player has it.
pub const WRITE: Permission = Permission::new("actors", Level::Write);

/// The permission to say who plays and as whom, and to change a value of somebody, `actors.run`. Whoever starts the game
/// has it, and in a session the host alone.
pub const RUN: Permission = Permission::new("actors", Level::Run);

/// The systems that a game needs for this domain. `motion` asks the mover about a body, and `mover` states the stores that
/// it reads for that.
#[must_use]
pub fn systems<E: 'static>(mover: Access, motion: MotionOf<E>) -> Vec<Box<dyn SimSystem<E>>> {
    vec![Box::new(Show::new(mover, motion)), Box::new(ShowValues)]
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

    impl ActorCommand {
        /// Applies the command and returns the form that it made, when it made one.
        ///
        /// # Errors
        ///
        /// The [`Refusal`] for the sender. Nothing was changed then.
        pub fn apply<E: From<crate::ActorEvent> + From<nvsim_world::WorldEvent>>(
            &self,
            change: &mut Change<'_, E>,
        ) -> Result<Option<FormId>, Refusal> {
            actor_command!(self, command => command.apply(change))
        }
    }

    impl Guarded for ActorCommand {
        fn permission(&self) -> Permission {
            actor_command!(self, command => command.permission())
        }
    }

    /// The name of the file, then the command.
    impl SaveCommand for ActorCommand {
        fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
            out.text(self.name())?;
            actor_command!(self, command => command.write(keys, out))
        }

        fn read(
            version: u32,
            input: &mut SectionReader<'_>,
            keys: &SessionKeys<'_>,
        ) -> Result<Self, SaveError> {
            actor_command!(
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
