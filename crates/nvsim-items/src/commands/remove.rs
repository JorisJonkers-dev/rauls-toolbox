// SPDX-License-Identifier: GPL-3.0-only

//! Destroys things that somebody holds.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::commands::{read_thing, write_thing};
use crate::stores::held::remove;
use crate::{ItemEvent, Thing};

/// A container or a person shall have so many fewer of a thing.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// Who has them.
    pub holder: FormId,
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
    /// Like [`remove`].
    pub fn apply<E: From<ItemEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        remove(change, self.holder, self.thing, self.count).map(|()| None)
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
        write_named(self.holder, keys, out)?;
        write_thing(self.thing, *keys, out)?;
        out.u32(self.count);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let holder = read_named(input, keys)?;
        let thing = read_thing(input, *keys)?;
        let count = input.u32()?;
        Ok(Self {
            holder,
            thing,
            count,
        })
    }
}
