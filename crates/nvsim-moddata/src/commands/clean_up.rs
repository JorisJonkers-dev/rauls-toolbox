// SPDX-License-Identifier: GPL-3.0-only

//! The player removes what a mod left behind.

use nvbase_digest::Sha256;
use nvsim_core::{CommandSource, Forms, Guarded, ModId, Permission, SaveCommand};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::bytes::read_digest;
use crate::mods::{ModData, Step};
use crate::problem::DataProblem;

/// Everything that a mod keeps is gone for good, also from the next save.
///
/// [`ModData::clean_up`] makes this command, and says before what it takes away. Whoever runs the mods sends it only
/// for a mod that does not use its data now: this crate does not know which mods run. A mod cannot send it, and in a
/// session no other player than the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// The mod.
    pub id: ModId,
    /// The [digest](crate::Data::digest) of the data that the player saw. When that changed, the command is refused.
    pub of: Sha256,
}

impl Command {
    pub(crate) fn step(
        &self,
        by: &CommandSource,
        mods: &ModData,
        _forms: Forms<'_>,
    ) -> Result<Step, DataProblem> {
        match by {
            CommandSource::CodeMod(_) | CommandSource::DllHost(_) | CommandSource::Peer(_) => {
                Err(DataProblem::NotForYou)
            }
            CommandSource::Input
            | CommandSource::Console
            | CommandSource::Lab
            | CommandSource::Editor => {
                if mods.needed(&self.id)?.digest() == self.of {
                    Ok(Step::CleanUp(self.id.clone()))
                } else {
                    Err(DataProblem::ChangedSince)
                }
            }
        }
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::CLEAN_UP
    }
}

/// The id of the mod, and the digest as 32 bytes.
impl SaveCommand for Command {
    fn write(&self, _: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.text(self.id.as_str())?;
        out.bytes(self.of.as_bytes())
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        _: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let id = input.text()?.parse();
        let id = id.map_err(|_| input.wrong("this is not the id of a mod"))?;
        let of = read_digest(input)?;
        Ok(Self { id, of })
    }
}

#[cfg(test)]
mod tests {
    use nvsim_core::PeerId;

    use super::*;
    use crate::DataValue::{Int, Text};
    use crate::events::cleaned_up;
    use crate::testing::{Play, limits, mod_id};

    /// Two mods, of which one keeps something about the game and about a form.
    fn played() -> Play {
        let mut play = Play::new();
        for id in ["gone-mod", "other"] {
            play.open(id, limits(10, 100));
            play.set(id, None, "visits", Int(3)).unwrap();
        }
        let calm = Text("calm".to_owned());
        play.set("gone-mod", Some(0x10), "mood", calm).unwrap();
        play.said();
        play
    }

    #[test]
    fn a_clean_up_says_what_goes_and_takes_it_from_one_mod() {
        let mut play = played();
        let id = mod_id("gone-mod");
        let (about, command) = play.kept().clean_up(&id, play.stores.forms()).unwrap();
        assert_eq!(
            about.to_string(),
            "the mod `gone-mod` from `a page`, version `1.0`, keeps 2 values in 22 bytes; forms that this game has: 1, forms \
             that are not there now: 0"
        );
        let other = play.data("other").unwrap().clone();
        assert_eq!(play.from(CommandSource::Input, command.clone()), Ok(()));
        assert_eq!(play.said(), [cleaned_up::Event { id: id.clone() }.into()]);
        assert_eq!(play.data("gone-mod"), None);
        assert_eq!(play.data("other"), Some(&other));

        let nothing = "the mod has no data in this game".to_owned();
        assert_eq!(play.from(CommandSource::Input, command), Err(nothing));
        assert_eq!(play.kept().clean_up(&id, play.stores.forms()), None);
        // The mod can start again from nothing.
        play.open("gone-mod", limits(10, 100));
        assert_eq!(play.kept().get(&id, None, "visits"), Ok(None));
    }

    #[test]
    fn nothing_goes_that_the_player_did_not_see_or_that_somebody_else_asked_for() {
        let mut play = played();
        let id = mod_id("gone-mod");
        let (_, command) = play.kept().clean_up(&id, play.stores.forms()).unwrap();
        let before = play.digest();
        for source in [
            CommandSource::CodeMod(id.clone()),
            CommandSource::CodeMod(mod_id("other")),
            CommandSource::DllHost(id),
            CommandSource::Peer(PeerId(1)),
        ] {
            let reason =
                "only the player can remove the data of a mod, and in a session only the host";
            assert_eq!(play.from(source, command.clone()), Err(reason.to_owned()));
        }
        assert_eq!(play.digest(), before);

        play.set("gone-mod", None, "visits", Int(4)).unwrap();
        let before = play.digest();
        let reason = "the data is not the one any more that this was made for".to_owned();
        assert_eq!(play.from(CommandSource::Input, command), Err(reason));
        assert_eq!(play.digest(), before);
    }
}
