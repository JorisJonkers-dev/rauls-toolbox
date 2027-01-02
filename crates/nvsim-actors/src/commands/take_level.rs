// SPDX-License-Identifier: GPL-3.0-only

//! Takes the level of a character when its experience is enough.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::ActorEvent;
use crate::stores::levels::take_level;

/// This character shall take the level that its experience is enough for.
///
/// In a session only the host may send it. Until a screen for a new level exists, this command takes the level; what
/// the game itself does when the experience is enough is claim C4 of `specs/fallout3/levels-and-perks.md`
/// (`[documented]`: a level comes by itself, but not during a fight).
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// Who.
    pub person: FormId,
}

impl Command {
    /// Applies the command. It makes no form.
    ///
    /// # Errors
    ///
    /// Like [`take_level`].
    pub fn apply<E: From<ActorEvent>>(
        &self,
        change: &mut Change<'_, E>,
    ) -> Result<Option<FormId>, Refusal> {
        take_level(change, self.person).map(|()| None)
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::RUN
    }
}

/// The person alone.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.person, keys, out)
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let person = read_named(input, keys)?;
        Ok(Self { person })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{BOB, Game, made};
    use crate::values::testing::{enters, game, id};
    use crate::ActorCommand;
    use nvdata_resolve::LoadOrder;
    use nvsim_core::{CommandSource, Precision};
    use nvsim_save::{Packed, SectionId};

    /// Takes the level of this person, as the host.
    fn takes(person: FormId) -> ActorCommand {
        ActorCommand::from(Command { person })
    }

    /// Gives this person this much experience, as the host.
    fn gives(person: FormId, amount: i64) -> ActorCommand {
        ActorCommand::from(crate::commands::give_experience::Command { person, amount })
    }

    #[test]
    fn only_the_host_takes_a_level() {
        let mut game = game();
        game.host(ActorCommand::from(enters(BOB, 71))).unwrap();
        let body = made(0);
        for source in [CommandSource::Peer(BOB), CommandSource::Input] {
            assert_eq!(
                game.does(source, takes(body)).unwrap_err(),
                "the permission `actors.run` is missing"
            );
        }
        // The test kit hands in no settings, so no level can be taken, and the refusal says so.
        assert_eq!(
            game.host(takes(body)).unwrap_err(),
            "it is not known how much experience a level needs"
        );
        // A gift counts all the same.
        game.host(gives(body, 100)).unwrap();
        assert_eq!(
            game.host(takes(body)).unwrap_err(),
            "it is not known how much experience a level needs"
        );
    }

    #[test]
    fn a_command_comes_back_as_it_was() {
        let order = LoadOrder::from_names(["Base.esm"]).unwrap();
        let keys = SessionKeys::new(&order);
        let read = |input: &mut SectionReader<'_>| Command::read(1, input, &keys);
        for person in [id(0x41), made(3)] {
            let command = Command { person };
            let written = Packed::new(1, |out| command.write(&keys, out)).unwrap();
            let opened = written.open(SectionId::new("test"), &[], keys, read);
            assert_eq!(opened.unwrap().value, command);
        }
    }

    /// What is no character is refused, and nothing changes.
    #[test]
    fn what_is_no_character_is_refused() {
        let mut game = Game::new();
        let before = game.stores().digest(Precision::Exact);
        assert_eq!(
            game.host(takes(made(0))).unwrap_err(),
            format!("{} is no character of this game", made(0))
        );
        assert_eq!(game.stores().digest(Precision::Exact), before);
        assert!(game.stores().get(crate::stores::levels::LEVELS).is_empty());
    }
}
