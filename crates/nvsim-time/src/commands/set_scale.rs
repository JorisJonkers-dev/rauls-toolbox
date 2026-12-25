// SPDX-License-Identifier: GPL-3.0-only

//! Sets the time scale.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::TimeEvent;
use crate::stores::clock::set_scale;

/// So many minutes of the game shall pass in one real minute from now on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Command {
    /// How many. The number comes from outside and is not checked yet.
    pub scale: f32,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`set_scale`].
    pub fn apply<E: From<TimeEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        set_scale(change, self.scale).map(|()| None)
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
        out.f32(self.scale);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        _keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let scale = input.f32()?;
        Ok(Self { scale })
    }
}
