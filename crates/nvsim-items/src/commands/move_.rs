// SPDX-License-Identifier: GPL-3.0-only

//! Moves things from one to another. The file is not called `move.rs`, because that is a word of Rust.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::commands::{read_thing, write_thing};
use crate::stores::held::move_things;
use crate::{ItemEvent, Thing};

/// Things shall go from one container or person to another.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// Who has them.
    pub from: FormId,
    /// Who gets them.
    pub to: FormId,
    /// What.
    pub thing: Thing,
    /// How many.
    pub count: u32,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`move_things`].
    pub fn apply<E: From<ItemEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        move_things(change, self.from, self.to, self.thing, self.count).map(|()| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The fields in their order.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.from, keys, out)?;
        write_named(self.to, keys, out)?;
        write_thing(self.thing, *keys, out)?;
        out.u32(self.count);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let from = read_named(input, keys)?;
        let to = read_named(input, keys)?;
        let thing = read_thing(input, *keys)?;
        let count = input.u32()?;
        Ok(Self {
            from,
            to,
            thing,
            count,
        })
    }
}
