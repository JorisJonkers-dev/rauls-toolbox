// SPDX-License-Identifier: GPL-3.0-only

//! Moves a placed reference. The file is not called `move.rs`, because that is a word of Rust.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::WorldEvent;
use crate::stores::positions::move_reference;

/// The reference shall stand here from now on. It keeps its turn.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// Which one.
    pub reference: FormId,
    /// X, Y and Z, with the numbers and the axes of the plugin file. They come from outside and can be anything; a
    /// command whose numbers are no [`Position`](crate::Position) is refused.
    pub to: [f32; 3],
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`move_reference`].
    pub fn apply<E: From<WorldEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        move_reference(change, self.reference, self.to).map(|()| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The reference, then X, Y and Z as `f32`.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.reference, keys, out)?;
        self.to.into_iter().for_each(|number| out.f32(number));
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
    use crate::events::moved;
    use crate::stores::positions::POSITIONS;
    use crate::testing::{Game, id, log, placed};
    use crate::{Position, WorldCommand};
    use nvsim_core::{CommandSource, EventRecord, EventSeq, Mark, Origin, Tick};

    const PLAYER: Origin = Origin::Command {
        source: CommandSource::Input,
        seq: 3,
    };

    fn game() -> Game {
        let records = [placed(0x10, 7, [1.0; 3]), placed(0x11, 7, [2.0; 3])];
        Game::new(&[("Base.esm", &[], &records)])
    }

    #[test]
    fn a_move_changes_the_store_and_reports_one_event() {
        let (mut stores, mut events) = (game().stores(), log());
        let mut change = Change::new(&mut stores, &mut events, Tick(4), PLAYER);
        let (reference, to) = (id(0, 0x10), [0.5, -6.0, 7.0]);
        let command = WorldCommand::Move(Command { reference, to });
        assert_eq!(command.apply(&mut change), Ok(None));

        let to = Position::new(to).unwrap();
        let positions = stores.get(POSITIONS);
        assert_eq!(positions.get(reference), Some(&to));
        assert_eq!(positions.get(id(0, 0x11)).unwrap().xyz(), [2.0; 3]);
        let (tick, origin) = (Tick(4), PLAYER);
        let mark = Mark {
            tick,
            origin: origin.clone(),
        };
        assert_eq!(positions.mark(reference), Some(&mark));
        let said: Vec<_> = events.since(EventSeq(0)).unwrap().cloned().collect();
        let moved = EventRecord {
            tick,
            seq: EventSeq(0),
            cause: None,
            origin,
            event: WorldEvent::Moved(moved::Event {
                reference,
                to,
                turn: None,
            }),
        };
        assert_eq!(said, [moved]);
    }

    #[test]
    fn moving_what_is_not_there_is_refused() {
        let game = game();
        let (mut stores, mut events) = (game.stores(), log());
        let mut change = Change::new(&mut stores, &mut events, Tick(4), PLAYER);
        // The base object 7 has an id as well, and is no reference.
        for (local, name) in [(0x12, "00000012"), (0x07, "00000007")] {
            let (reference, to) = (id(0, local), [0.0; 3]);
            let refusal = Command { reference, to }.apply(&mut change).unwrap_err();
            let reason = format!("there is no placed reference with the id {name}");
            assert_eq!(refusal, Refusal::Impossible { reason });
        }
        assert_eq!(stores.get(POSITIONS).len(), 2);
        assert_eq!(events.end(), EventSeq(0));
    }
}
