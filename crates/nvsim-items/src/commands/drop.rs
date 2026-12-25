// SPDX-License-Identifier: GPL-3.0-only

//! Puts things into the world.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};
use nvsim_world::WorldEvent;

use crate::commands::{read_thing, write_thing};
use crate::stores::lying::drop_things;
use crate::{ItemEvent, Thing};

/// Things that a container or a person holds shall lie here, as one new reference.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// Who has them.
    pub holder: FormId,
    /// What.
    pub thing: Thing,
    /// How many.
    pub count: u32,
    /// X, Y and Z, with the numbers and the axes of the plugin file. They come from outside and are not checked yet.
    pub at: [f32; 3],
}

impl Command {
    /// Applies the command and returns the new reference.
    ///
    /// # Errors
    ///
    /// Like [`drop_things`].
    pub fn apply<E: From<ItemEvent> + From<WorldEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        drop_things(change, self.holder, self.thing, self.count, self.at).map(Some)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The fields in their order, X, Y and Z as `f32`.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.holder, keys, out)?;
        write_thing(self.thing, *keys, out)?;
        out.u32(self.count);
        self.at.into_iter().for_each(|number| out.f32(number));
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let holder = read_named(input, keys)?;
        let thing = read_thing(input, *keys)?;
        let count = input.u32()?;
        let at = [input.f32()?, input.f32()?, input.f32()?];
        Ok(Self {
            holder,
            thing,
            count,
            at,
        })
    }
}
