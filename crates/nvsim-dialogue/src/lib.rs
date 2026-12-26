// SPDX-License-Identifier: GPL-3.0-only

//! Conversations between the players and somebody else.
//!
//! What can be said is in the forms: a [`forms::topic::Topic`] is what a player can choose, and a [`forms::line::Line`] is
//! one answer to it. A [`Talk`] is one conversation: who leads it, what is being said, and which answers are open. One set
//! of functions changes it, in [`stores::talks`]. A [`DialogueCommand`] calls them, and so does a script function.
//!
//! One conversation goes on at a time, and the world [`rests`] meanwhile. Whoever joins the domains lets it.
//!
//! What is said next is found by the system [`Talks`], because it asks conditions and runs scripts. The game around it
//! answers through [`Talking`].
//!
//! Every player is in it. The others see what the leader sees, in a row, and vote with [`Votes`], which is no part of the
//! simulation.

#![forbid(unsafe_code)]

mod choice;
mod lines;
mod section;
mod system;
mod talk;
#[cfg(test)]
mod testing;
mod votes;

use nvdata_resolve::FormId;
use nvsim_conditions::Unanswered;
use nvsim_core::{Change, Level, Permission, Start};
use nvsim_quests::Around;

pub use commands::DialogueCommand;
pub use events::DialogueEvent;
pub use lines::{LINES, Lines, TopicOf};
pub use section::DialogueSection;
pub use stores::talks::rests;
pub use system::{ID, Talks};
pub use talk::{Answer, Now, Speech, Talk};
pub use votes::Votes;

/// The permission to talk, `dialogue.write`: to choose, to go on and to end. Every player has it.
pub const WRITE: Permission = Permission::new("dialogue", Level::Write);

/// The permission to let anybody begin to talk, wherever they are: `dialogue.run`. Whoever starts the game has it. A player
/// uses the person instead, and the simulation checks that they are near.
pub const RUN: Permission = Permission::new("dialogue", Level::Run);

/// What conversations ask of the game around them, beside what quests ask.
pub trait Talking: Around<Event: From<DialogueEvent>> {
    /// Whether the player succeeds in a speech challenge of this difficulty, from very easy (1) to very hard (5). No page
    /// says what decides it.
    ///
    /// # Errors
    ///
    /// Returns [`Unanswered::UnknownFunction`] when nobody knows. The line is not said then.
    fn challenge(
        &self,
        change: &Change<'_, Self::Event>,
        speaker: FormId,
        player: Option<FormId>,
        difficulty: u8,
    ) -> Result<bool, Unanswered>;
}

/// Adds the stores of this domain. `topic_of` says to which topic a line belongs.
pub fn register(start: &mut Start<'_>, topic_of: TopicOf) {
    stores::register(start);
    let lines = Lines::new(start.forms(), topic_of);
    start.store(LINES, [(lines::HOME, lines)]);
}

/// What the records of the plugins become: one module per file of `src/forms/`.
pub mod forms {
    include!(concat!(env!("OUT_DIR"), "/forms.rs"));
}

/// The state of this domain, with the functions that change it: one module per file of `src/stores/`. [`register`] adds
/// all of them.
pub mod stores {
    include!(concat!(env!("OUT_DIR"), "/stores.rs"));
}

/// What can be asked of this domain from outside: one module per file of `src/commands/`.
pub mod commands {
    use nvdata_resolve::FormId;
    use nvsim_core::{
        Change, CommandSource, Guarded, Origin, Permission, Refusal, SaveCommand, read_named,
        write_named,
    };
    use nvsim_quests::stores::players::sender;
    use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

    include!(concat!(env!("OUT_DIR"), "/commands.rs"));

    impl DialogueCommand {
        /// Applies the command. None of this domain makes a form.
        ///
        /// # Errors
        ///
        /// The [`Refusal`] for the sender. Nothing was changed then.
        pub fn apply<E: From<crate::DialogueEvent>>(
            &self,
            change: &mut Change<'_, E>,
        ) -> Result<Option<FormId>, Refusal> {
            dialogue_command!(self, command => command.apply(change)).map(|()| None)
        }
    }

    impl Guarded for DialogueCommand {
        fn permission(&self) -> Permission {
            match self {
                Self::Start(_) => crate::RUN,
                _ => crate::WRITE,
            }
        }
    }

    /// The name of the file, then the command.
    impl SaveCommand for DialogueCommand {
        fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
            out.text(self.name())?;
            dialogue_command!(self, command => command.write(keys, out))
        }

        fn read(
            version: u32,
            input: &mut SectionReader<'_>,
            keys: &SessionKeys<'_>,
        ) -> Result<Self, SaveError> {
            dialogue_command!(
                input.text()?,
                type Part => Part::read(version, input, keys).map(Self::from),
                _ => Err(input.wrong("there is no command with this name"))
            )
        }
    }

    /// Who does it: a player himself, or for a code mod and the console the player that the command names.
    pub(crate) fn by<E>(
        change: &Change<'_, E>,
        named: Option<FormId>,
    ) -> Result<Option<FormId>, Refusal> {
        if let Origin::Command { source, .. } = change.origin()
            && matches!(source, CommandSource::Input | CommandSource::Peer(_))
        {
            let player = sender(change).ok_or_else(|| Refusal::Impossible {
                reason: "a player without a character in the world talks to nobody".to_owned(),
            })?;
            return Ok(Some(player));
        }
        Ok(named)
    }

    /// Writes a form that a command can name.
    pub(crate) fn write_maybe(
        form: Option<FormId>,
        keys: SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.bool(form.is_some());
        form.map_or(Ok(()), |form| write_named(form, &keys, out))
    }

    /// Reads what [`write_maybe`] wrote.
    pub(crate) fn read_maybe(
        input: &mut SectionReader<'_>,
        keys: SessionKeys<'_>,
    ) -> Result<Option<FormId>, SaveError> {
        let is_named = input.bool()?;
        is_named.then(|| read_named(input, &keys)).transpose()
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
