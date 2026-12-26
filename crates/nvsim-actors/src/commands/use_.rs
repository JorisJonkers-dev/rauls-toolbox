// SPDX-License-Identifier: GPL-3.0-only

//! A player uses something: takes it, talks to it, or whatever one does with a thing of its kind.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::reach::{Used, in_reach};

/// The body of the sender shall use this. The command names no body, so no player acts for another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command {
    /// The reference that is used.
    pub thing: FormId,
}

impl Command {
    /// What the player reaches for. Whoever joins the domains asks this and hands it to the domain of that kind of thing,
    /// because this crate knows none of them.
    ///
    /// # Errors
    ///
    /// Like [`in_reach`].
    pub fn used<E>(&self, change: &Change<'_, E>) -> Result<Used, Refusal> {
        in_reach(change, self.thing)
    }

    /// Applies the command in a game in which no domain has something to do with this thing: it is refused.
    ///
    /// # Errors
    ///
    /// Always, with the reason. Nothing is changed.
    pub fn apply<E>(&self, change: &mut Change<'_, E>) -> Result<Option<FormId>, Refusal> {
        Err(self.used(change)?.useless())
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The thing.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.thing, keys, out)
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let thing = read_named(input, keys)?;
        Ok(Self { thing })
    }
}
