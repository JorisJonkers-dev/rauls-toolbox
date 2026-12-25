// SPDX-License-Identifier: GPL-3.0-only

//! Takes what lies in the world.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::ItemEvent;
use crate::stores::lying::take_reference;

/// Somebody or a container shall have what a reference stands for.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// What lies there.
    pub reference: FormId,
    /// Who gets it.
    pub by: FormId,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`take_reference`].
    pub fn apply<E: From<ItemEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        take_reference(change, self.reference, self.by).map(|()| None)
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
        write_named(self.reference, keys, out)?;
        write_named(self.by, keys, out)?;
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let reference = read_named(input, keys)?;
        let by = read_named(input, keys)?;
        Ok(Self { reference, by })
    }
}
