// SPDX-License-Identifier: GPL-3.0-only

//! Changes a value of a person.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::stores::values::{ValueChange, change_value};
use crate::{ActorEvent, People};

/// This value of this person shall change.
///
/// In a session only the host may send it. A player's program never says how healthy or skilled somebody is, not even its
/// own player: a rule of the game does, on every machine.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// Who.
    pub person: FormId,
    /// Which value, by its number. It comes from outside and can be any; one that the game
    /// that is played does not have is refused.
    pub value: u8,
    /// What happens to it.
    pub what: ValueChange,
    /// Who or what causes it, when that is known.
    pub by: Option<FormId>,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`change_value`], and when the game that is played has no such value.
    pub fn apply<E: From<ActorEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        let names = People::during(change).names();
        let value = names.value(self.value);
        let value = value.map_err(|error| Refusal::Impossible {
            reason: error.to_string(),
        })?;
        // Its plugin can be gone since the command was sent.
        let by = self.by;
        let by = by.filter(|by| change.forms().record_kind(*by).is_some());
        change_value(change, self.person, value, self.what, by).map(|()| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::RUN
    }
}

/// The person, the value as `u8`, what happens to it as `u8` with the number as `f32`, and whether somebody causes it as
/// `bool`, with who that is.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.person, keys, out)?;
        out.u8(self.value);
        let (what, number) = match self.what {
            ValueChange::SetBase(number) => (0, number),
            ValueChange::Force(number) => (1, number),
            ValueChange::Add(number) => (2, number),
            ValueChange::Damage(number) => (3, number),
            ValueChange::Restore(number) => (4, number),
        };
        out.u8(what);
        out.f32(number);
        out.bool(self.by.is_some());
        self.by.map_or(Ok(()), |by| write_named(by, keys, out))
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let person = read_named(input, keys)?;
        let (value, what, number) = (input.u8()?, input.u8()?, input.f32()?);
        let what = match what {
            0 => ValueChange::SetBase(number),
            1 => ValueChange::Force(number),
            2 => ValueChange::Add(number),
            3 => ValueChange::Damage(number),
            4 => ValueChange::Restore(number),
            _ => return Err(input.wrong(format!("nothing that happens to a value is {what}"))),
        };
        let by = input.bool()?.then(|| read_named(input, keys));
        Ok(Self {
            person,
            value,
            what,
            by: by.transpose()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::out_of_health;
    use crate::stores::values::VALUES;
    use crate::testing::{BOB, Game, made};
    use crate::values::testing::{changes, enters, game, id};
    use crate::{ActorCommand, ActorValue};
    use nvdata_resolve::LoadOrder;
    use nvsim_core::CommandSource;
    use nvsim_save::{Packed, SectionId};

    const HURTS: ValueChange = ValueChange::Damage(5.0);

    fn health(game: &Game, person: FormId) -> Option<f32> {
        let people = People::of(game.stores());
        people.now(person, ActorValue::HEALTH).ok()
    }

    #[test]
    fn only_the_host_changes_a_value_and_no_player_not_even_their_own() {
        let mut game = game();
        game.host(ActorCommand::from(enters(BOB, 71))).unwrap();
        for person in [made(0), id(0x41)] {
            let command = changes(person, ActorValue::HEALTH, HURTS);
            for source in [CommandSource::Peer(BOB), CommandSource::Input] {
                assert_eq!(
                    game.does(source, command.clone()).unwrap_err(),
                    "the permission `actors.run` is missing"
                );
            }
            assert_eq!(health(&game, person), Some(50.0));
            assert_eq!(game.host(command), Ok(None));
            assert_eq!(health(&game, person), Some(45.0));
        }
    }

    #[test]
    fn a_value_that_there_is_not_is_refused_by_its_number() {
        let mut game = game();
        for value in [77, u8::MAX] {
            let command = Command {
                person: id(0x41),
                value,
                what: HURTS,
                by: None,
            };
            let refused = game.host(ActorCommand::from(command)).unwrap_err();
            let expected = format!("there is no actor value {value}: they go from 0 to 76");
            assert_eq!(refused, expected);
        }
        assert!(game.stores().get(VALUES).is_empty());
    }

    #[test]
    fn who_caused_it_is_said_when_there_is_such_a_one() {
        let mut game = game();
        for (person, by, said) in [(0x41, 0x42, Some(id(0x42))), (0x42, 0x99, None)] {
            let command = Command {
                person: id(person),
                value: ActorValue::HEALTH.code(),
                what: ValueChange::Damage(50.0),
                by: Some(id(by)),
            };
            game.host(ActorCommand::from(command)).unwrap();
            let expected = out_of_health::Event {
                person: id(person),
                by: said,
            };
            assert_eq!(game.said().last(), Some(&expected.into()));
        }
    }

    #[test]
    fn a_command_comes_back_as_it_was() {
        let order = LoadOrder::from_names(["Base.esm"]).unwrap();
        let keys = SessionKeys::new(&order);
        let read = |input: &mut SectionReader<'_>| Command::read(1, input, &keys);
        for (what, by) in [
            (ValueChange::SetBase(1.5), None),
            (ValueChange::Force(-2.0), Some(id(0x42))),
            (ValueChange::Add(3.0), None),
            (ValueChange::Damage(4.0), Some(made(3))),
            (ValueChange::Restore(5.0), None),
        ] {
            let command = Command {
                person: id(0x41),
                value: 200,
                what,
                by,
            };
            let written = Packed::new(1, |out| command.write(&keys, out)).unwrap();
            let opened = written.open(SectionId::new("test"), &[], keys, read);
            assert_eq!(opened.unwrap().value, command);
        }
        let wrong = Packed::new(1, |out| {
            write_named(id(0x41), &keys, out)?;
            out.u8(16);
            out.u8(5);
            out.f32(1.0);
            out.bool(false);
            Ok(())
        });
        let opened = wrong.unwrap().open(SectionId::new("test"), &[], keys, read);
        let refused = opened.unwrap_err().to_string();
        assert!(
            refused.contains("nothing that happens to a value is 5"),
            "{refused}"
        );
    }
}
