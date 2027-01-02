// SPDX-License-Identifier: GPL-3.0-only

//! Gives a character experience.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::ActorEvent;
use crate::stores::levels::give_experience;

/// This character shall get this much experience.
///
/// In a session only the host may send it. A script function calls it through whoever runs the game, and a player's
/// program never says how much experience somebody has, not even its own player: a rule of the game does, on every
/// machine.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// Who.
    pub person: FormId,
    /// How much experience. It is 0 or more; no page says what the original does with a negative one.
    pub amount: i64,
}

impl Command {
    /// Applies the command. It makes no form and takes no level; `TakeLevel` does that.
    ///
    /// # Errors
    ///
    /// Like [`give_experience`].
    pub fn apply<E: From<ActorEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        give_experience(change, self.person, self.amount).map(|()| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::RUN
    }
}

/// The person, and the amount as `i64`.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.person, keys, out)?;
        out.i64(self.amount);
        Ok(())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let person = read_named(input, keys)?;
        let amount = input.i64()?;
        Ok(Self { person, amount })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ActorCommand;
    use crate::levels::Progress;
    use crate::stores::levels::LEVELS;
    use crate::testing::{BOB, Game, joins, made};
    use crate::values::testing::{enters, game, id};
    use nvdata_resolve::LoadOrder;
    use nvsim_core::CommandSource;
    use nvsim_save::{Packed, SectionId};

    /// Gives this person this much experience, as the host.
    fn gives(person: FormId, amount: i64) -> ActorCommand {
        ActorCommand::from(Command { person, amount })
    }

    #[test]
    fn only_the_host_gives_experience_and_no_player_not_even_their_own() {
        let mut game = game();
        game.host(ActorCommand::from(enters(BOB, 71))).unwrap();
        let body = made(0);
        for source in [CommandSource::Peer(BOB), CommandSource::Input] {
            assert_eq!(
                game.does(source, gives(body, 100)).unwrap_err(),
                "the permission `actors.run` is missing"
            );
        }
        assert!(game.stores().get(LEVELS).get(body).is_none());
        assert_eq!(game.host(gives(body, 100)), Ok(None));
        assert_eq!(
            game.stores().get(LEVELS).get(body),
            Some(&Progress {
                level: 1,
                experience: 100
            })
        );
    }

    #[test]
    fn a_command_comes_back_as_it_was() {
        let order = LoadOrder::from_names(["Base.esm"]).unwrap();
        let keys = SessionKeys::new(&order);
        let read = |input: &mut SectionReader<'_>| Command::read(1, input, &keys);
        for (person, amount) in [(id(0x41), 100), (made(3), 0), (id(0x42), -5)] {
            let command = Command { person, amount };
            let written = Packed::new(1, |out| command.write(&keys, out)).unwrap();
            let opened = written.open(SectionId::new("test"), &[], keys, read);
            assert_eq!(opened.unwrap().value, command);
        }
    }

    /// A join of the test kit makes a body that is no person; a gift to it is still a gift to a character.
    #[test]
    fn a_gift_to_a_body_that_is_no_person_counts() {
        let mut game = Game::new();
        game.host(joins(BOB, 71, [0.0; 3])).unwrap();
        assert_eq!(game.host(gives(made(0), 50)), Ok(None));
        assert_eq!(
            game.stores().get(LEVELS).get(made(0)),
            Some(&Progress {
                level: 1,
                experience: 50
            })
        );
    }
}
