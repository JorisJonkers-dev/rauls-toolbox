// SPDX-License-Identifier: GPL-3.0-only

//! Lets somebody fall down limp.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::PhysicsEvent;
use crate::limp::Hit;

/// Somebody shall fall down limp, or be pushed when they lie there already.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// Who.
    pub body: FormId,
    /// What hits them. The numbers come from outside and can be anything.
    pub hit: Hit,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`fall`](crate::stores::fallen::fall).
    pub fn apply<E: From<PhysicsEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        crate::stores::fallen::fall(change, self.body, self.hit).map(|()| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The body, then the push, whether there is a place, and the place.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.body, keys, out)?;
        self.hit.write(out);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let body = read_named(input, keys)?;
        let hit = Hit::read(input)?;
        Ok(Self { body, hit })
    }
}
