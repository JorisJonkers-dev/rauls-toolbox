// SPDX-License-Identifier: GPL-3.0-only

//! Sets how large the square of cells around every player is.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::stores::attended::set_side;
use crate::{Side, WorldEvent};

/// The square of cells around every player shall be this large from now on, for this game and for everybody in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// How many cells long its side is. It comes from outside and can be anything; one that is no [`Side`] is refused.
    pub cells: u8,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Returns [`Refusal::Impossible`] with the reason when the number is no [`Side`]. Nothing is changed then.
    pub fn apply<E: From<WorldEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        let side = Side::new(self.cells).map_err(|error| Refusal::Impossible {
            reason: error.to_string(),
        })?;
        set_side(change, side);
        Ok(None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The number as `u8`.
impl SaveCommand for Command {
    fn write(&self, _: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.u8(self.cells);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        _: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let cells = input.u8()?;
        Ok(Self { cells })
    }
}

#[cfg(test)]
mod tests {
    use nvsim_core::Precision;

    use super::*;
    use crate::commands::WorldCommand;
    use crate::stores::attended::{SIDE, side};
    use crate::testing::{Game, Hands, looped, send};

    #[test]
    fn the_command_sets_the_side_and_what_cannot_be_is_refused() {
        let game = Game::new(&[]);
        let mut sim = looped(&game, Hands::default());
        send(&mut sim, 1, Command { cells: 7 }.into());
        sim.run(1, |_| ());
        assert_eq!(side(sim.world().stores().get(SIDE)).cells(), 7);
        let before = sim.world().stores().digest(Precision::Exact);
        send(&mut sim, 2, Command { cells: 6 }.into());
        sim.run(1, |_| ());
        assert_eq!(sim.world().stores().digest(Precision::Exact), before);
    }

    /// A number that is refused can wait in a save too, because it is refused in its tick and not before.
    #[test]
    fn a_waiting_command_keeps_its_number() {
        let order = nvdata_resolve::LoadOrder::from_names(["Base.esm"]).unwrap();
        let keys = SessionKeys::new(&order);
        let section = nvsim_save::SectionId::new("command");
        for cells in [0, 5, u8::MAX] {
            let command = WorldCommand::from(Command { cells });
            assert_eq!(command.permission(), crate::WRITE);
            let packed = nvsim_save::Packed::new(1, |out| command.write(&keys, out)).unwrap();
            let read = packed.open(section.clone(), &[], keys, |input| {
                WorldCommand::read(1, input, &keys)
            });
            assert_eq!(read.unwrap().value, command);
        }
    }
}
