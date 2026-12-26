// SPDX-License-Identifier: GPL-3.0-only

//! Gives a character its number.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::CharacterId;
use crate::stores::players::renumber;

/// This character shall have another number from now on. Nothing else about it changes.
///
/// A save from before the saves of each character were kept apart has a character with the number 1, like every other save of
/// that time. Whoever loads one sends this, so that it is not mistaken for another character.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// The number that it has.
    pub from: CharacterId,
    /// The number that it gets.
    pub to: CharacterId,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`renumber`].
    pub fn apply<E>(&self, change: &mut Change<'_, E>) -> Result<Option<FormId>, Refusal> {
        renumber(change, self.from, self.to).map(|()| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::RUN
    }
}

/// The two numbers as `u64`.
impl SaveCommand for Command {
    fn write(&self, _: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.u64(self.from.0);
        out.u64(self.to.0);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        _: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let [from, to] = [input.u64()?, input.u64()?].map(CharacterId);
        Ok(Self { from, to })
    }
}
