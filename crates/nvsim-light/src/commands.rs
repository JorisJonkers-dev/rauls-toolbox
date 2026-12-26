// SPDX-License-Identifier: GPL-3.0-only

//! The commands and the events of this domain. There is none of either: only a script changes a light, and whoever
//! wants to know of a change reads the rows. The joined game asks every domain for both types.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

/// A command about light. Nobody can make one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LightCommand {}

/// An event about light. Nobody can make one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LightEvent {}

impl LightCommand {
    /// Applies the command.
    ///
    /// # Errors
    ///
    /// Never, because there is no command.
    pub fn apply<E>(&self, _: &mut Change<'_, E>) -> Result<Option<FormId>, Refusal> {
        match *self {}
    }
}

impl Guarded for LightCommand {
    fn permission(&self) -> Permission {
        match *self {}
    }
}

/// No save has one. A save that says so is refused.
impl SaveCommand for LightCommand {
    fn write(&self, _: &SessionKeys<'_>, _: &mut SectionWriter) -> Result<(), SaveError> {
        match *self {}
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        _: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        Err(input.wrong("there is no command about light"))
    }
}
