// SPDX-License-Identifier: GPL-3.0-only

//! Opens or closes a door that only closes a wall.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::WorldEvent;
use crate::stores::doors::set_open;

/// The reference shall be open or closed from now on. One that shall close waits until the way is free, as [`set_open`]
/// says: the game closes it in the same tick when nobody stands there, and one that is told to close while the world
/// rests closes when the world goes on.
///
/// This is the way a script opens and closes such a door until the script functions `GetOpenState` and `SetOpenState`
/// have their own pages and bodies: claims C7 and the open questions of `specs/world/doors-in-place.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// Which one.
    pub reference: FormId,
    /// Whether it shall be open.
    pub open: bool,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`set_open`].
    pub fn apply<E: From<WorldEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        set_open(change, self.reference, self.open).map(|_| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The reference, then whether it shall be open.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.reference, keys, out)?;
        out.bool(self.open);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let reference = read_named(input, keys)?;
        let open = input.bool()?;
        Ok(Self { reference, open })
    }
}

#[cfg(test)]
mod tests {
    use nvsim_core::{EventSeq, Origin, SystemId, Tick};

    use super::*;
    use crate::WorldCommand;
    use crate::stores::doors::{DOORS, State};
    use crate::testing::{Game, id, log, placed};
    use nvdata_testkit::plugin_file::RecordSpec;

    const RULE: Origin = Origin::System(SystemId("a rule"));

    /// A game with one door in place.
    fn game() -> Game {
        let records = [
            RecordSpec::new(b"DOOR", 7),
            placed(0x10, 7, [0.0; 3]),
        ];
        Game::new(&[("Base.esm", &[], &records)])
    }

    #[test]
    fn the_command_opens_and_closes_a_door_in_place() {
        let (mut stores, mut events) = (game().stores(), log());
        let reference = id(0, 0x10);
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        for (open, state) in [(false, State::Closing), (true, State::Open)] {
            let command = WorldCommand::from(Command { reference, open });
            assert_eq!(command.apply(&mut change), Ok(None));
            assert_eq!(change.read(DOORS).get(reference), Some(&state));
        }
        // It was open all the time: it waited to close and was opened again.
        assert_eq!(events.end(), EventSeq(0));
    }
}
