// SPDX-License-Identifier: GPL-3.0-only

//! Places a new reference.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::WorldEvent;
use crate::stores::positions::place_reference;

/// A new reference to an object of a plugin shall stand here.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// The object.
    pub base: FormId,
    /// X, Y and Z, like those of a [move](crate::commands::move_::Command).
    pub at: [f32; 3],
}

impl Command {
    /// Applies the command and returns the new reference.
    ///
    /// # Errors
    ///
    /// Like [`place_reference`].
    pub fn apply<E: From<WorldEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        place_reference(change, self.base, self.at).map(Some)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The object, then X, Y and Z as `f32`.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.base, keys, out)?;
        self.at.into_iter().for_each(|number| out.f32(number));
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let base = read_named(input, keys)?;
        let at = [input.f32()?, input.f32()?, input.f32()?];
        Ok(Self { base, at })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::placed;
    use crate::forms::reference::ReferenceForm;
    use crate::stores::positions::POSITIONS;
    use crate::testing::{Game, id, log, object, placed as reference};
    use crate::{Position, WorldCommand};
    use nvsim_core::{CommandSource, Creator, EventSeq, Form, Origin, Tick};

    const LAB: Origin = Origin::Command {
        source: CommandSource::Lab,
        seq: 1,
    };

    fn game() -> Game {
        let records = [object(7), object(8), reference(0x10, 7, [1.0; 3])];
        Game::new(&[("Base.esm", &[], &records)])
    }

    #[test]
    fn a_new_reference_is_found_like_one_of_a_plugin() {
        let (mut stores, mut events) = (game().stores(), log());
        let mut change = Change::new(&mut stores, &mut events, Tick(4), LAB);
        let (base, at) = (id(0, 8), [0.5, -6.0, 7.0]);
        let command = WorldCommand::Place(Command { base, at });
        let made = command.apply(&mut change).unwrap().unwrap();
        assert_eq!(made.to_string(), "FF000000");

        let position = Position::new(at).unwrap();
        let forms = stores.forms();
        let form = forms.get::<ReferenceForm>(made).unwrap();
        assert_eq!((form.base, form.position), (base, position));
        assert_eq!(forms.kind(made), Some(ReferenceForm::KIND));
        let all: Vec<_> = forms.ids_of(ReferenceForm::KIND).collect();
        assert_eq!(all, [id(0, 0x10), made]);
        let by = Creator::Source(CommandSource::Lab);
        assert_eq!(forms.creator(made), Some(&by));
        assert_eq!(stores.get(POSITIONS).get(made), Some(&position));
        let said: Vec<_> = events.since(EventSeq(0)).unwrap().cloned().collect();
        let event = placed::Event {
            reference: made,
            base,
            at: position,
        };
        assert_eq!(said.len(), 1);
        assert_eq!(said[0].event, WorldEvent::Placed(event));
    }

    #[test]
    fn what_is_no_object_or_no_place_is_refused_and_uses_no_id_up() {
        let (mut stores, mut events) = (game().stores(), log());
        let mut change = Change::new(&mut stores, &mut events, Tick(4), LAB);
        let cases = [
            (
                id(0, 9),
                [0.0; 3],
                "there is no object with the id 00000009",
            ),
            (
                id(3, 7),
                [0.0; 3],
                "there is no object with the id 03000007",
            ),
            (
                id(0, 0x10),
                [0.0; 3],
                "there is no object with the id 00000010",
            ),
            (
                id(0, 7),
                [0.0, f32::NAN, 0.0],
                "(0, NaN, 0) is not a position",
            ),
        ];
        for (base, at, told) in cases {
            let refusal = Command { base, at }.apply(&mut change).unwrap_err();
            assert!(refusal.to_string().starts_with(told), "{refusal}");
        }
        let (base, at) = (id(0, 7), [0.0; 3]);
        let first = Command { base, at }.apply(&mut change).unwrap().unwrap();
        assert_eq!(first.local().get(), 0);
        // What was placed is no object that can be placed again.
        let base = first;
        assert!(Command { base, at }.apply(&mut change).is_err());
        assert_eq!(events.end(), EventSeq(1));
    }
}
