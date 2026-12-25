// SPDX-License-Identifier: GPL-3.0-only

//! Throws a body.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::PhysicsEvent;

/// The body shall fly with this speed.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// Whose it is.
    pub body: FormId,
    /// How fast, in units of a plugin file and in seconds, along the axes of the world. The numbers come from outside
    /// and can be anything.
    pub speed: [f32; 3],
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`throw`](crate::stores::motion::throw).
    pub fn apply<E: From<PhysicsEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        crate::stores::motion::throw(change, self.body, self.speed).map(|()| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The body, then X, Y and Z of the speed as `f32`.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.body, keys, out)?;
        self.speed.into_iter().for_each(|number| out.f32(number));
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let body = read_named(input, keys)?;
        let speed = [input.f32()?, input.f32()?, input.f32()?];
        Ok(Self { body, speed })
    }
}
