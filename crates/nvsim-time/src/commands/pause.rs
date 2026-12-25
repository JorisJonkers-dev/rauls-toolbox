// SPDX-License-Identifier: GPL-3.0-only

//! Stops the world, or lets it go on.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::stores::pause::pause;

/// The pause menu is open from now on, or is not any more. The world rests while it is open and nobody else plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command {
    /// Whether it is open.
    pub on: bool,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// None.
    pub fn apply<E>(&self, change: &mut Change<'_, E>) -> Result<Option<FormId>, Refusal> {
        pause(change, self.on);
        Ok(None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::RUN
    }
}

/// Whether it is open.
impl SaveCommand for Command {
    fn write(&self, _: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.bool(self.on);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        _: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let on = input.bool()?;
        Ok(Self { on })
    }
}
