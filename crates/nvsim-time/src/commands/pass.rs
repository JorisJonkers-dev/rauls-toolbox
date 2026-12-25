// SPDX-License-Identifier: GPL-3.0-only

//! Lets time pass at once.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::TimeEvent;
use crate::stores::clock::pass;

/// So many hours of the game shall pass now. Waiting, sleeping and a journey ask for it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Command {
    /// How many, with a fraction. The number comes from outside and is not checked yet.
    pub hours: f32,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`pass`].
    pub fn apply<E: From<TimeEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        pass(change, self.hours).map(|()| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The number.
impl SaveCommand for Command {
    fn write(&self, _keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.f32(self.hours);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        _keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let hours = input.f32()?;
        Ok(Self { hours })
    }
}
