// SPDX-License-Identifier: GPL-3.0-only

//! What a player wants to do.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::stores::wishes::steer;
use crate::{Look, Walk, Wish};

/// The body of the sender shall do this. The command names no body, so no player can steer that of another.
///
/// A program sends one when something changes, and again before the last one stops to hold
/// ([`HOLDS`](crate::stores::wishes::HOLDS)). It may send one in every tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command {
    /// Where to walk, as seen from the body.
    pub walk: Walk,
    /// How the body is turned, like [`Look::around`].
    pub around: u16,
    /// How far up to look, like [`Look::up`]. It comes from outside and can be anything; a command that looks further up
    /// than straight up is refused.
    pub up: i16,
    /// Whether to jump.
    pub jump: bool,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`steer`], and when nobody can look that far up or down.
    pub fn apply<E>(&self, change: &mut Change<'_, E>) -> Result<Option<FormId>, Refusal> {
        let look = Look::new(self.around, self.up).map_err(|error| Refusal::Impossible {
            reason: error.to_string(),
        })?;
        let (walk, jump) = (self.walk, self.jump);
        steer(change, Wish { walk, look, jump }).map(|()| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// Seven bytes: the direction and the share as `u8`, around as `u16`, up as the two bytes of an `i16`, and whether to jump.
impl SaveCommand for Command {
    fn write(&self, _: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.u8(self.walk.direction);
        out.u8(self.walk.share);
        out.u16(self.around);
        out.u16(self.up.cast_unsigned());
        out.bool(self.jump);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        _: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        Ok(Self {
            walk: Walk {
                direction: input.u8()?,
                share: input.u8()?,
            },
            around: input.u16()?,
            up: input.u16()?.cast_signed(),
            jump: input.bool()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_resolve::LoadOrder;
    use nvsim_save::Packed;

    #[test]
    fn a_command_has_seven_bytes() {
        let order = LoadOrder::from_names(["Base.esm"]).unwrap();
        let keys = SessionKeys::new(&order);
        let command = Command {
            walk: Walk {
                direction: 64,
                share: 200,
            },
            around: 0x1234,
            up: -2,
            jump: true,
        };
        let written = Packed::new(1, |out| command.write(&keys, out)).unwrap();
        let bytes = Packed::new(1, |out| {
            for byte in [64, 200, 0x34, 0x12, 0xfe, 0xff, 1] {
                out.u8(byte);
            }
            Ok(())
        });
        assert_eq!(written, bytes.unwrap());
        let read = |input: &mut SectionReader<'_>| Command::read(1, input, &keys);
        let section = nvsim_save::SectionId::new("test");
        let opened = written.open(section, &[], keys, read).unwrap();
        assert_eq!(opened.value, command);
    }
}
