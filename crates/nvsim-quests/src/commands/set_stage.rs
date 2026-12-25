// SPDX-License-Identifier: GPL-3.0-only

//! Sets a stage of a quest.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::QuestEvent;
use crate::stores::players::sender;
use crate::stores::progress::set_stage;

/// A quest shall reach a stage, for all players. When the stage was reached already, nothing happens and nothing is
/// refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// The quest.
    pub quest: FormId,
    /// The number of the stage.
    pub stage: i16,
    /// The player who acts, when somebody else than a player sends it, such as a code mod. A player acts himself, and
    /// this is not looked at.
    pub acting: Option<FormId>,
}

impl Command {
    /// Applies the command.
    ///
    /// # Errors
    ///
    /// Like [`set_stage`].
    pub fn apply<E: From<QuestEvent>>(&self, change: &mut Change<'_, E>) -> Result<(), Refusal> {
        let acting = sender(change).or(self.acting);
        set_stage(change, self.quest, self.stage, acting).map(|_| ())
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The fields in their order, the stage as `i32`.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.quest, keys, out)?;
        out.i32(i32::from(self.stage));
        out.bool(self.acting.is_some());
        self.acting
            .map_or(Ok(()), |acting| write_named(acting, keys, out))
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let quest = read_named(input, keys)?;
        let stage = i16::try_from(input.i32()?);
        let stage = stage.map_err(|_| input.wrong("a stage has a number that is too large"))?;
        let is_named = input.bool()?;
        let acting = is_named.then(|| read_named(input, keys)).transpose()?;
        Ok(Self {
            quest,
            stage,
            acting,
        })
    }
}
