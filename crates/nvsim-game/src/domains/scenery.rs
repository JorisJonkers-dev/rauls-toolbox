// SPDX-License-Identifier: GPL-3.0-only

//! What only looks: the forms of `nvsim-scenery`, such as whose far land a worldspace shows.
//!
//! Every kind of thing in that crate comes in by this file, so whoever adds one there changes nothing here. It has no store
//! and no system, so nothing of it is in a hash or in a save.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::Parts;

/// There is no command: nobody can change what only looks.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {}

/// Nothing happens to it either.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {}

impl Command {
    /// There is nothing to apply.
    ///
    /// # Errors
    ///
    /// None, because there is no command.
    pub fn apply(&self, _: &mut Change<'_, crate::Event>) -> Result<Option<FormId>, Refusal> {
        match *self {}
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        match *self {}
    }
}

impl SaveCommand for Command {
    fn write(&self, _: &SessionKeys<'_>, _: &mut SectionWriter) -> Result<(), SaveError> {
        match *self {}
    }

    fn read(_: u32, input: &mut SectionReader<'_>, _: &SessionKeys<'_>) -> Result<Self, SaveError> {
        Err(input.wrong("the scenery has no commands"))
    }
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_scenery::register(&mut parts.kinds);
}
