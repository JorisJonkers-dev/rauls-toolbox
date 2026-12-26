// SPDX-License-Identifier: GPL-3.0-only

//! Switches a placed reference on or off.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::WorldEvent;
use crate::stores::disabled::enable_reference;

/// The reference shall be on or off from now on, with everything that has it as its enable parent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// Which one.
    pub reference: FormId,
    /// Whether it shall be on.
    pub on: bool,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`enable_reference`].
    pub fn apply<E: From<WorldEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        enable_reference(change, self.reference, self.on).map(|()| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The reference, then whether it shall be on.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.reference, keys, out)?;
        out.bool(self.on);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let reference = read_named(input, keys)?;
        let on = input.bool()?;
        Ok(Self { reference, on })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WorldCommand;
    use crate::events::enabled;
    use crate::stores::disabled::{DISABLED, Disabled};
    use crate::stores::positions::POSITIONS;
    use crate::testing::{Game, id, log, placed, switched_off, with_parent};
    use nvsim_core::{EventSeq, Origin, Precision, Stores, SystemId, Tick};

    const RULE: Origin = Origin::System(SystemId("a rule"));

    /// A lamp that is on, one that follows it, one that is its opposite, and one that follows the last.
    fn game() -> Game {
        let there = |local| placed(local, 7, [1.0; 3]);
        let records = [
            there(0x10),
            with_parent(there(0x11), 0x10, false),
            // What its own record says does not count.
            switched_off(with_parent(there(0x12), 0x10, true)),
            with_parent(there(0x13), 0x12, false),
        ];
        Game::new(&[("Base.esm", &[], &records)])
    }

    fn enable(local: u32, on: bool) -> WorldCommand {
        let reference = id(0, local);
        Command { reference, on }.into()
    }

    fn off(stores: &Stores) -> Vec<FormId> {
        stores.get(DISABLED).iter().map(|(id, _)| id).collect()
    }

    #[test]
    fn a_parent_switches_its_children_and_each_that_changed_is_told_once_with_its_cause() {
        let (mut stores, mut events) = (game().stores(), log());
        assert_eq!(off(&stores), [0x12, 0x13].map(|local| id(0, local)));
        let before = stores.digest(Precision::Exact);
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        for on in [true, false, false] {
            assert_eq!(enable(0x10, on).apply(&mut change), Ok(None));
        }
        assert_eq!(off(&stores), [0x10, 0x11].map(|local| id(0, local)));
        assert_ne!(stores.digest(Precision::Exact), before);
        let said = events.since(EventSeq(0)).unwrap();
        let said: Vec<_> = said.map(|said| (said.cause, said.event.clone())).collect();
        let event = |local, on, cause| {
            let reference = id(0, local);
            (cause, WorldEvent::Enabled(enabled::Event { reference, on }))
        };
        // Also that of 0x13, whose own parent is 0x12.
        let cause = Some(EventSeq(0));
        let expected = [
            event(0x10, false, None),
            event(0x11, false, cause),
            event(0x12, true, cause),
            event(0x13, true, cause),
        ];
        assert_eq!(said, expected);

        // Back on, it is as if nothing had happened.
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        enable(0x10, true).apply(&mut change).unwrap();
        assert_eq!(stores.digest(Precision::Exact), before);
    }

    #[test]
    fn a_child_that_is_not_in_the_world_is_switched_without_a_word() {
        let (mut stores, mut events) = (game().stores(), log());
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        change.write(POSITIONS).remove(id(0, 0x11));
        enable(0x10, false).apply(&mut change).unwrap();
        assert_eq!(change.read(DISABLED).get(id(0, 0x11)), Some(&Disabled));
        let said = events.since(EventSeq(0)).unwrap();
        assert_eq!(said.count(), 3);
    }

    #[test]
    fn a_parent_that_left_the_world_switches_its_children_still_and_says_nothing_of_itself() {
        let (mut stores, mut events) = (game().stores(), log());
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        change.write(POSITIONS).remove(id(0, 0x10));
        enable(0x10, false).apply(&mut change).unwrap();
        assert_eq!(off(&stores), [0x10, 0x11].map(|local| id(0, local)));
        let said = events.since(EventSeq(0)).unwrap();
        let said: Vec<_> = said.map(|said| (said.cause, said.event.clone())).collect();
        // None of the children is the cause of another one.
        let expected = [(0x11, false), (0x12, true), (0x13, true)].map(|(local, on)| {
            let reference = id(0, local);
            (None, WorldEvent::Enabled(enabled::Event { reference, on }))
        });
        assert_eq!(said, expected);
    }

    #[test]
    fn a_child_and_what_is_not_there_are_refused_and_nothing_is_switched() {
        let (mut stores, mut events) = (game().stores(), log());
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        for (local, told) in [
            (
                0x13,
                "00000013 is not switched by itself: it follows 00000012",
            ),
            (0x99, "there is no placed reference with the id 00000099"),
            (0x07, "there is no placed reference with the id 00000007"),
        ] {
            for on in [true, false] {
                let refusal = enable(local, on).apply(&mut change).unwrap_err();
                assert_eq!(refusal.to_string(), told);
            }
        }
        assert_eq!(off(&stores), [0x12, 0x13].map(|local| id(0, local)));
        assert_eq!(events.end(), EventSeq(0));
    }

    #[test]
    fn everybody_in_a_ring_is_switched_by_itself() {
        let there = |local| placed(local, 7, [1.0; 3]);
        let records = [
            with_parent(there(0x10), 0x11, true),
            switched_off(with_parent(there(0x11), 0x10, true)),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let (mut stores, mut events) = (game.stores(), log());
        assert_eq!(off(&stores), [id(0, 0x11)]);
        let mut change = Change::new(&mut stores, &mut events, Tick(1), RULE);
        enable(0x10, false).apply(&mut change).unwrap();
        assert_eq!(off(&stores), [0x10, 0x11].map(|local| id(0, local)));
    }
}
