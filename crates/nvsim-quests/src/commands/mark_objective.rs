// SPDX-License-Identifier: GPL-3.0-only

//! Shows, hides or completes an objective.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::stores::progress::mark_objective;
use crate::{ObjectiveMark, QuestEvent};

/// A mark of an objective shall be set or taken away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// The quest.
    pub quest: FormId,
    /// The number of the objective.
    pub objective: i32,
    /// Which mark.
    pub mark: ObjectiveMark,
    /// Whether it shall be set.
    pub on: bool,
}

impl Command {
    /// Applies the command.
    ///
    /// # Errors
    ///
    /// Like [`mark_objective`].
    pub fn apply<E: From<QuestEvent>>(&self, change: &mut Change<'_, E>) -> Result<(), Refusal> {
        mark_objective(change, self.quest, self.objective, self.mark, self.on)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The quest, the number, whether it is the mark for completed, and whether that is set.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.quest, keys, out)?;
        out.i32(self.objective);
        out.bool(self.mark == ObjectiveMark::Completed);
        out.bool(self.on);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let quest = read_named(input, keys)?;
        let objective = input.i32()?;
        let mark = if input.bool()? {
            ObjectiveMark::Completed
        } else {
            ObjectiveMark::Shown
        };
        let on = input.bool()?;
        Ok(Self {
            quest,
            objective,
            mark,
            on,
        })
    }
}
