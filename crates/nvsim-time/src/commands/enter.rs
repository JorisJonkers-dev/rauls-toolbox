// SPDX-License-Identifier: GPL-3.0-only

//! A player enters a cell.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::TimeEvent;
use crate::stores::cells::enter_cell;

/// A player is in this cell from now on. A test or a tool sends it: in a game [`only_in`](crate::stores::cells::only_in) says so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command {
    /// Which one.
    pub cell: FormId,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`enter_cell`].
    pub fn apply<E: From<TimeEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        enter_cell(change, self.cell).map(|_| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The cell.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.cell, keys, out)
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let cell = read_named(input, keys)?;
        Ok(Self { cell })
    }
}
