// SPDX-License-Identifier: GPL-3.0-only

//! The quests of a game.
//!
//! What a plugin says about a quest is a [`forms::quest::Quest`], and what play made of it is its [`Progress`]. Quests are
//! shared: a stage is reached once, for all players, and what it changes happens once. One set of functions changes them,
//! in [`stores::progress`]. A [`QuestCommand`] calls it, and so does a script function.
//!
//! What a stage starts is not done by whoever sets it. It waits in [`stores::waiting`], and the system [`Quests`] takes
//! the entries of the stage one after the other: it asks their conditions, says so in an event, and has their scripts
//! run. The game around it, which knows the functions of the conditions and runs scripts, answers through [`Around`].
//!
//! The script of the quest itself runs while the quest runs, once in its delay: the system [`QuestScripts`] has it run
//! in the phase of the scripts of the world, and [`stores::scripts`] keeps when the runs fall.

#![forbid(unsafe_code)]

mod around;
mod bridge;
mod game_mode;
mod progress;
mod results;
mod section;
#[cfg(test)]
mod testing;
mod text;

use nvsim_core::{Level, Permission};

pub use around::{Around, Script, asks, holds_for};
pub use bridge::ScriptQuests;
pub use commands::QuestCommand;
pub use events::QuestEvent;
pub use game_mode::QuestScripts;
pub use progress::{Mark, Marks, Objective, ObjectiveMark, Progress};
pub use results::{ID, Quests, run_results};
pub use section::QuestsSection;
pub use stores::players::Seat;
pub use text::Text;

/// The permission to change a quest, `quests.write`.
pub const WRITE: Permission = Permission::new("quests", Level::Write);

/// The permission to choose the quest that one follows, `follow.write`. It is narrower than [`WRITE`], so that a player
/// follows a quest without the right to change one: the command takes his character from the sender and not from what
/// it names, so he changes only his own.
pub const FOLLOW: Permission = Permission::new("follow", Level::Write);

/// The permission to say who plays, `quests.run`. Only whoever runs the session has it.
pub const RUN: Permission = Permission::new("quests", Level::Run);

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

    impl QuestCommand {
        /// Applies the command. None of this domain makes a form.
        ///
        /// # Errors
        ///
        /// The [`Refusal`] for the sender. Nothing was changed then.
        pub fn apply<E: From<crate::QuestEvent>>(
            &self,
            change: &mut Change<'_, E>,
        ) -> Result<Option<FormId>, Refusal> {
            quest_command!(self, command => command.apply(change)).map(|()| None)
        }
    }

    impl Guarded for QuestCommand {
        fn permission(&self) -> Permission {
            quest_command!(self, command => command.permission())
        }
    }

    /// The name of the file, then the command.
    impl SaveCommand for QuestCommand {
        fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
            out.text(self.name())?;
            quest_command!(self, command => command.write(keys, out))
        }

        fn read(
            version: u32,
            input: &mut SectionReader<'_>,
            keys: &SessionKeys<'_>,
        ) -> Result<Self, SaveError> {
            quest_command!(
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

/// The bodies of the script functions about quests: one module per file of `src/functions/`.
pub mod functions {
    include!(concat!(env!("OUT_DIR"), "/functions.rs"));
}

/// What readers outside the simulation can subscribe to: one module per file of `src/rows/`.
pub mod rows {
    include!(concat!(env!("OUT_DIR"), "/rows.rs"));
}
