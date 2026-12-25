// SPDX-License-Identifier: GPL-3.0-only

//! Begins the random numbers of a game.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::stores::luck::set_seed;

/// The things that lists give from now on follow from this seed. Whoever starts a game sends it once, before anything
/// else, and it needs a permission of its own, because it decides what everybody finds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command {
    /// Any number.
    pub seed: u64,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// None. It has the form of the other commands.
    pub fn apply<E>(&self, change: &mut Change<'_, E>) -> Result<Option<FormId>, Refusal> {
        set_seed(change, self.seed);
        Ok(None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::RUN
    }
}

/// The seed.
impl SaveCommand for Command {
    fn write(&self, _keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.u64(self.seed);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        _keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let seed = input.u64()?;
        Ok(Self { seed })
    }
}
