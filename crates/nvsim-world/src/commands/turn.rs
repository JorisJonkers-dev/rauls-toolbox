// SPDX-License-Identifier: GPL-3.0-only

//! Turns a placed reference.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::WorldEvent;
use crate::stores::positions::turn_reference;

/// The reference shall be turned like this from now on. It stays where it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// Which one.
    pub reference: FormId,
    /// The angles about X, Y and Z in radians, as the plugin file has them. They come from outside and can be anything; a
    /// command whose numbers are no [`Turn`](crate::Turn) is refused.
    pub to: [f32; 3],
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`turn_reference`].
    pub fn apply<E: From<WorldEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        turn_reference(change, self.reference, self.to).map(|()| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The reference, then the three angles as `f32`.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.reference, keys, out)?;
        self.to.into_iter().for_each(|angle| out.f32(angle));
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let reference = read_named(input, keys)?;
        let to = [input.f32()?, input.f32()?, input.f32()?];
        Ok(Self { reference, to })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::move_;
    use crate::events::moved;
    use crate::stores::positions::POSITIONS;
    use crate::stores::turns::{TURNS, turn_of};
    use crate::testing::{Game, id, log, placed};
    use crate::{Position, Turn, WorldCommand};
    use nvsim_core::{EventSeq, Origin, Precision, Stores, SystemId, Tick};

    const RULE: Origin = Origin::System(SystemId("a rule"));

    /// How the reference is turned after these commands, what they said, and whether anything is in the store.
    fn after(commands: &[WorldCommand]) -> (Turn, Vec<WorldEvent>, Stores) {
        let game = Game::new(&[("Base.esm", &[], &[placed(0x10, 7, [1.0; 3])])]);
        let (mut stores, mut events) = (game.stores(), log());
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        for command in commands {
            assert_eq!(command.apply(&mut change), Ok(None));
        }
        let said = events.since(EventSeq(0)).unwrap();
        let said = said.map(|record| record.event.clone()).collect();
        let turn = turn_of(stores.forms(), stores.get(TURNS), id(0, 0x10));
        (turn, said, stores)
    }

    fn turns(to: [f32; 3]) -> WorldCommand {
        let reference = id(0, 0x10);
        Command { reference, to }.into()
    }

    #[test]
    fn a_reference_turns_where_it_stands_and_a_move_keeps_its_turn() {
        let angles = [0.0, 0.0, 1.5];
        let (reference, to) = (id(0, 0x10), [2.0; 3]);
        let moves = move_::Command { reference, to };
        let (turn, said, stores) = after(&[turns(angles), moves.into()]);
        assert_eq!(turn, Turn::new(angles).unwrap());
        assert_eq!(stores.get(POSITIONS).get(reference).unwrap().xyz(), to);
        let event = |xyz, turn| {
            let to = Position::new(xyz).unwrap();
            WorldEvent::Moved(moved::Event {
                reference,
                to,
                turn,
            })
        };
        assert_eq!(said, [event([1.0; 3], Some(turn)), event(to, None)]);
    }

    #[test]
    fn one_that_is_turned_back_is_as_if_it_was_never_turned() {
        // The angles that `placed` gives every reference.
        let first = [0.5, 0.25, 0.125];
        let (turn, said, stores) = after(&[turns([1.0; 3]), turns([1.0; 3]), turns(first)]);
        assert_eq!((turn.radians(), said.len()), (first, 2));
        assert!(stores.get(TURNS).is_empty());
        let digest = |stores: &Stores| stores.digest(Precision::Exact);
        assert_eq!(digest(&stores), digest(&after(&[]).2));
        assert_ne!(digest(&stores), digest(&after(&[turns([1.0; 3])]).2));
        assert_eq!(after(&[turns(first)]).1, []);
    }

    #[test]
    fn what_is_no_turn_or_not_there_is_refused_and_nothing_turns() {
        let game = Game::new(&[("Base.esm", &[], &[placed(0x10, 7, [1.0; 3])])]);
        let (mut stores, mut events) = (game.stores(), log());
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        for (local, to, told) in [
            (0x10, [0.0, f32::NAN, 0.0], "(0, NaN, 0) is not a turn"),
            (0x12, [0.0; 3], "there is no placed reference with the id"),
        ] {
            let reference = id(0, local);
            let refusal = Command { reference, to }.apply(&mut change).unwrap_err();
            assert!(refusal.to_string().starts_with(told), "{refusal}");
        }
        assert!(stores.get(TURNS).is_empty());
        assert_eq!(events.end(), EventSeq(0));
    }
}
