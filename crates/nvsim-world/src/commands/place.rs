// SPDX-License-Identifier: GPL-3.0-only

//! Places a new reference.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::stores::positions::place_reference;
use crate::{Space, WorldEvent};

/// A new reference to an object of a plugin shall stand here. It is not turned until it is told to.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// The object.
    pub base: FormId,
    /// The worldspace or the cell in which it is. It comes from outside like the rest, and one that no plugin has is
    /// refused.
    pub space: Space,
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
        place_reference(change, self.base, self.space, self.at).map(Some)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The space, the object, then X, Y and Z as `f32`.
///
/// A command of an older program has no space. It begins with 0 or 1, which says whether its object has a name, and no
/// space begins with one of the two.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        self.space.write_named(keys, out)?;
        write_named(self.base, keys, out)?;
        self.at.into_iter().for_each(|number| out.f32(number));
        Ok(())
    }

    /// A command that an older program wrote is read with a cell that no plugin has. So it is refused in its tick, and
    /// its sender gets an answer.
    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let kind = input.u8()?;
        let is_old = kind <= 1;
        let (space, base) = if is_old {
            let base = (kind == 1).then(|| input.form()).transpose()?;
            let base = base.and_then(|base| keys.from_stable(&base));
            (Space::Inside(FormId::MAX), base.unwrap_or(FormId::MAX))
        } else {
            let space = Space::read_kind(kind, input, *keys)?;
            (space, read_named(input, keys)?)
        };
        let at = [input.f32()?, input.f32()?, input.f32()?];
        Ok(Self { base, space, at })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::placed;
    use crate::forms::reference::ReferenceForm;
    use crate::stores::positions::POSITIONS;
    use crate::testing::{Game, cell, id, log, object, place, placed as reference};
    use crate::{Position, Turn, WorldCommand};
    use nvdata_resolve::LoadOrder;
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::{CommandSource, Creator, EventSeq, Form, Origin, Precision, Tick};
    use nvsim_save::Packed;

    const LAB: Origin = Origin::Command {
        source: CommandSource::Lab,
        seq: 1,
    };
    const WORLD: u32 = 1;
    const ROOM: u32 = 3;

    fn game() -> Game {
        let records = [
            object(7),
            object(8),
            reference(0x10, 7, [1.0; 3]),
            RecordSpec::new(b"WRLD", WORLD),
            cell(ROOM, None),
        ];
        Game::new(&[("Base.esm", &[], &records)])
    }

    #[test]
    fn a_new_reference_is_found_like_one_of_a_plugin() {
        for space in [Space::World(id(0, WORLD)), Space::Inside(id(0, ROOM))] {
            let (mut stores, mut events) = (game().stores(), log());
            let mut change = Change::new(&mut stores, &mut events, Tick(4), LAB);
            let (base, at) = (id(0, 8), [0.5, -6.0, 7.0]);
            let command = WorldCommand::Place(Command { base, space, at });
            let made = command.apply(&mut change).unwrap().unwrap();
            assert_eq!(made.to_string(), "FF000000");

            let position = Position::new(at).unwrap();
            let forms = stores.forms();
            let form = forms.get::<ReferenceForm>(made).unwrap();
            assert_eq!((form.base, form.position), (base, position));
            assert_eq!(form.space, Some(space));
            assert_eq!(forms.kind(made), Some(ReferenceForm::KIND));
            let all: Vec<_> = forms.ids_of::<ReferenceForm>().collect();
            assert_eq!(all, [id(0, 0x10), made]);
            let by = Creator::Source(CommandSource::Lab);
            assert_eq!(forms.creator(made), Some(&by));
            assert_eq!(stores.get(POSITIONS).get(made), Some(&position));
            let said: Vec<_> = events.since(EventSeq(0)).unwrap().cloned().collect();
            let event = placed::Event {
                reference: made,
                base,
                space,
                at: position,
                turn: Turn::NONE,
            };
            assert_eq!(said.len(), 1);
            assert_eq!(said[0].event, WorldEvent::Placed(event));
        }
    }

    #[test]
    fn two_machines_that_have_it_in_two_spaces_do_not_agree() {
        let made = |space| {
            let mut stores = game().stores();
            place(&mut stores, id(0, 8), space, [0.0; 3]);
            stores.digest(Precision::Rounded)
        };
        let (world, room) = (Space::World(id(0, WORLD)), Space::Inside(id(0, ROOM)));
        assert_ne!(made(world), made(room));
        assert_eq!(made(room), made(room));
    }

    #[test]
    fn what_is_no_object_no_space_or_no_place_is_refused_and_uses_no_id_up() {
        let (mut stores, mut events) = (game().stores(), log());
        let mut change = Change::new(&mut stores, &mut events, Tick(4), LAB);
        let (chair, room) = (id(0, 7), Space::Inside(id(0, ROOM)));
        let (here, nowhere) = ([0.0; 3], [0.0, f32::NAN, 0.0]);
        for (base, space, at, told) in [
            (
                id(0, 9),
                room,
                here,
                "there is no object with the id 00000009",
            ),
            (
                id(3, 7),
                room,
                here,
                "there is no object with the id 03000007",
            ),
            (
                id(0, 0x10),
                room,
                here,
                "there is no object with the id 00000010",
            ),
            (chair, room, nowhere, "(0, NaN, 0) is not a position"),
            (
                chair,
                Space::World(id(2, 9)),
                here,
                "there is no worldspace with the id 02000009",
            ),
            (
                chair,
                Space::World(id(0, ROOM)),
                here,
                "there is no worldspace with the id 00000003",
            ),
            (
                chair,
                Space::Inside(id(0, WORLD)),
                here,
                "there is no cell outside every worldspace with the id 00000001",
            ),
        ] {
            let command = Command { base, space, at };
            let refusal = command.apply(&mut change).unwrap_err();
            assert!(refusal.to_string().starts_with(told), "{refusal}");
        }
        let place = |base| Command {
            base,
            space: room,
            at: here,
        };
        let first = place(chair).apply(&mut change).unwrap().unwrap();
        assert_eq!(first.local().get(), 0);
        // What was placed is no object that can be placed again.
        assert!(place(first).apply(&mut change).is_err());
        assert_eq!(events.end(), EventSeq(1));
    }

    /// The command that these bytes are on a machine with this load order.
    fn read(packed: &Packed, order: &LoadOrder) -> Result<Command, SaveError> {
        let keys = SessionKeys::new(order);
        let section = nvsim_save::SectionId::new("command");
        let opened = packed.open(section, &[], keys, |input| Command::read(1, input, &keys));
        opened.map(|opened| opened.value)
    }

    #[test]
    fn a_waiting_command_names_its_space_in_every_load_order() {
        let (here, there) = (["A.esm", "B.esp"], ["B.esp", "A.esm"]);
        let [here, there] = [here, there].map(|names| LoadOrder::from_names(names).unwrap());
        let keys = SessionKeys::new(&here);
        for kind in [Space::World, Space::Inside] {
            let command = |object, space| Command {
                base: object,
                space: kind(space),
                at: [0.5, f32::INFINITY, -1.0],
            };
            let packed = |command: Command| Packed::new(1, |out| command.write(&keys, out));
            let written = packed(command(id(0, 7), id(1, 3))).unwrap();
            assert_eq!(read(&written, &there), Ok(command(id(1, 7), id(0, 3))));
            // What nobody has stays something that nobody has.
            let written = packed(command(id(0, 7), id(5, 3))).unwrap();
            assert_eq!(read(&written, &here), Ok(command(id(0, 7), FormId::MAX)));
        }
        let strange = Packed::new(1, |out| {
            out.u8(4);
            Ok(())
        });
        let error = read(&strange.unwrap(), &here).unwrap_err().to_string();
        assert!(error.contains("no space of the kind 4"), "{error}");
    }

    #[test]
    fn a_command_of_an_older_program_is_read_and_refused() {
        let order = LoadOrder::from_names(["Base.esm"]).unwrap();
        let keys = SessionKeys::new(&order);
        for base in [id(0, 7), FormId::MAX] {
            let old = Packed::new(1, |out| {
                write_named(base, &keys, out)?;
                for number in [1.0, 2.0, 3.0] {
                    out.f32(number);
                }
                Ok(())
            });
            let command = read(&old.unwrap(), &order).unwrap();
            assert_eq!((command.base, command.at), (base, [1.0, 2.0, 3.0]));
            let (mut stores, mut events) = (game().stores(), log());
            let mut change = Change::new(&mut stores, &mut events, Tick(4), LAB);
            assert!(command.apply(&mut change).is_err());
        }
    }
}
