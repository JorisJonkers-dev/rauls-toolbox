// SPDX-License-Identifier: GPL-3.0-only

//! Starts, stops, completes or fails a quest.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::stores::progress::mark_quest;
use crate::{Mark, QuestEvent};

/// A mark of a quest shall be set or taken away. A quest is started with [`Mark::Running`] and stopped without it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// The quest.
    pub quest: FormId,
    /// Which mark.
    pub mark: Mark,
    /// Whether it shall be set.
    pub on: bool,
}

impl Command {
    /// Applies the command.
    ///
    /// # Errors
    ///
    /// Like [`mark_quest`].
    pub fn apply<E: From<QuestEvent>>(&self, change: &mut Change<'_, E>) -> Result<(), Refusal> {
        mark_quest(change, self.quest, self.mark, self.on)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The fields in their order, the mark as its number.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.quest, keys, out)?;
        out.u8(self.mark as u8);
        out.bool(self.on);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let quest = read_named(input, keys)?;
        let mark = Mark::from_number(input.u8()?);
        let mark = mark.ok_or_else(|| input.wrong("a quest has no such mark"))?;
        let on = input.bool()?;
        Ok(Self { quest, mark, on })
    }
}
