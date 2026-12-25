// SPDX-License-Identifier: GPL-3.0-only

//! Sets the hour of the day.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::TimeEvent;
use crate::stores::clock::set_hour;

/// It shall be this hour of the present day. An hour above 24 is one of a later day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Command {
    /// The hour, with a fraction. The number comes from outside and is not checked yet.
    pub hour: f32,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`set_hour`].
    pub fn apply<E: From<TimeEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        set_hour(change, self.hour).map(|()| None)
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
        out.f32(self.hour);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        _keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let hour = input.f32()?;
        Ok(Self { hour })
    }
}
