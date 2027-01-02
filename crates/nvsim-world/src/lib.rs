// SPDX-License-Identifier: GPL-3.0-only

//! What a plugin places in the world, and where it stands in play.
//!
//! One kind of thing goes the whole way here, a placed reference:
//!
//! 1. its record becomes a [`ReferenceForm`](forms::reference::ReferenceForm) when the game starts, and never changes;
//! 2. when the game starts, its position goes into the store [`POSITIONS`](stores::positions::POSITIONS), where play
//!    changes it;
//! 3. [`move_reference`](stores::positions::move_reference) is the only function that moves one, and
//!    [`place_reference`](stores::positions::place_reference) the only one that makes a new one in play. A
//!    [`WorldCommand`] calls them, and so does a script;
//!    [`enable_reference`](stores::disabled::enable_reference) switches one on or off, with its children, and
//!    [`send_reference`](stores::spaces::send_reference) puts one into another space, as a door does;
//! 4. a [`WorldEvent`] says that it happened;
//! 5. a [`ReferenceRow`](rows::reference::ReferenceRow) shows it to readers outside the simulation;
//! 6. the [`WorldSection`] of a save holds the references that do not stand where they were put first, those that were
//!    made in play, and what the players attend.
//!
//! What acts in the world acts near a player only. The system [`Attend`] finds the cells near the players in every tick, and
//! [`ATTENDED`](stores::attended::ATTENDED) holds them. The system [`Discover`] finds the places whose map marks come near a
//! player, and [`FOUND`](stores::places::FOUND) and [`VISITED`](stores::places::VISITED) hold them. A mark that is switched
//! off is not found, and one whose record says it is visible from the start is found when the game starts, without an event.
//!
//! Cells and their land come from the plugins and never change: a [`CellForm`](forms::cell::CellForm) and a
//! [`LandForm`](forms::land::LandForm), and a [`CellRow`](rows::cell::CellRow) for readers outside. So does their
//! [`water`].
//!
//! Each of these is one file in the folder of its kind, and the build finds the files. The README says how to add one.

#![forbid(unsafe_code)]

mod attend;
mod cell_place;
mod discover;
mod family;
mod ground;
#[cfg(test)]
mod machines;
mod position;
mod section;
mod sharding;
mod side;
mod size;
mod space;
mod stand;
#[cfg(test)]
mod testing;
mod turn;
pub mod water;

use nvsim_core::{Level, Permission};

pub use attend::{Around, Attend, Body};
pub use cell_place::CellPlace;
pub use commands::WorldCommand;
pub use discover::Discover;
pub use events::WorldEvent;
pub use family::{Family, rings};
pub use ground::{Ground, Layer, Quarter};
pub use position::{NotAPosition, Position};
pub use section::WorldSection;
pub use sharding::{Attended, Centres};
pub use side::{NotASide, Side};
pub use size::{NotASize, Size};
pub use space::Space;
pub use stand::Stand;
pub use turn::{NotATurn, Turn};

/// The permission to change what is in the world, `world.write`.
pub const WRITE: Permission = Permission::new("world", Level::Write);

/// What the records of the plugins become: one module per file of `src/forms/`, and [`water`].
pub mod forms {
    pub use found::*;
    use nvsim_core::FormKinds;

    mod found {
        include!(concat!(env!("OUT_DIR"), "/forms.rs"));
    }

    /// Adds the kinds of every file, and those of the water.
    pub fn register(kinds: &mut FormKinds) {
        found::register(kinds);
        crate::water::register(kinds);
    }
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

    impl WorldCommand {
        /// Applies the command and returns the form that it made, when it made one.
        ///
        /// # Errors
        ///
        /// The [`Refusal`] for the sender. Nothing was changed then.
        pub fn apply<E: From<crate::WorldEvent>>(
            &self,
            change: &mut Change<'_, E>,
        ) -> Result<Option<FormId>, Refusal> {
            world_command!(self, command => command.apply(change))
        }
    }

    impl Guarded for WorldCommand {
        fn permission(&self) -> Permission {
            world_command!(self, command => command.permission())
        }
    }

    /// The name of the file, then the command.
    impl SaveCommand for WorldCommand {
        fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
            out.text(self.name())?;
            world_command!(self, command => command.write(keys, out))
        }

        fn read(
            version: u32,
            input: &mut SectionReader<'_>,
            keys: &SessionKeys<'_>,
        ) -> Result<Self, SaveError> {
            world_command!(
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
