// SPDX-License-Identifier: GPL-3.0-only

//! A mod declares its data.

use std::sync::Arc;

use nvbase_digest::Sha256;
use nvsim_core::{CommandSource, Forms, Guarded, ModId, Permission, SaveCommand};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::bytes::{
    read_limits, read_schema, read_source, read_values, write_limits, write_schema, write_source,
    write_values,
};
use crate::data::{CameFrom, Data, Place, Values};
use crate::limits::DataLimits;
use crate::mods::{ModData, Step, code_mod};
use crate::problem::DataProblem;
use crate::schema::Schema;

/// The mod that sends this keeps data under this schema from now on. Whoever runs the mods sends it for a mod, before
/// the mod does anything else.
///
/// Without data in the game it starts with none. Data that is there already stays when it has the same schema and is of
/// a mod from the same place. In every other case the command has to bring what comes [instead](Self::instead).
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// What the mod declares.
    pub schema: Schema,
    /// Where the mod came from.
    pub came_from: CameFrom,
    /// How much it can keep.
    pub limits: DataLimits,
    /// What takes the place of the data that is there.
    pub instead: Option<Instead>,
}

/// Data that was made from the data in the game, such as by a migration.
#[derive(Debug, Clone, PartialEq)]
pub struct Instead {
    /// The [digest](Data::digest) of the data that it was made from. When that changed, the command is refused, so
    /// nothing gets lost.
    pub of: Sha256,
    /// The new values. They are about the game and about forms that the old data has something about.
    pub values: Values,
}

impl Command {
    /// Whether the command would change something for the mod `id` in a game that keeps this. Nothing is changed yet,
    /// so whoever runs the mods knows it before the mod is started. Without a change there is nothing to send.
    ///
    /// # Errors
    ///
    /// Returns the [`DataProblem`] for which it would be refused.
    pub fn check(&self, id: &ModId, kept: &ModData) -> Result<bool, DataProblem> {
        let data = self.opened(id, kept)?;
        Ok(kept.of(id) != Some(&data))
    }

    pub(crate) fn step(
        &self,
        by: &CommandSource,
        mods: &ModData,
        _forms: Forms<'_>,
    ) -> Result<Step, DataProblem> {
        let id = code_mod(by)?;
        let data = self.opened(id, mods)?;
        Ok(if mods.of(id) == Some(&data) {
            Step::Nothing
        } else {
            Step::Open(id.clone(), Arc::new(data))
        })
    }

    /// The data that the mod has with this command.
    fn opened(&self, id: &ModId, mods: &ModData) -> Result<Data, DataProblem> {
        let (came_from, limits) = (self.came_from.clone(), self.limits);
        let new = |values| Data::new(self.schema.clone(), came_from.clone(), limits, values);
        match (mods.of(id), &self.instead) {
            (None, None) => new(Values::new()),
            (Some(before), None) => {
                before.fits_mod(&self.schema, &came_from)?;
                before.stated(came_from, limits)
            }
            (before, Some(instead)) => {
                let before = before.filter(|before| before.digest() == instead.of);
                let before = before.ok_or(DataProblem::ChangedSince)?;
                let known =
                    |place: &Place| *place == Place::Game || before.values().contains_key(place);
                if !instead.values.keys().all(known) {
                    return Err(DataProblem::NotFromThere);
                }
                let data = new(instead.values.clone())?;
                data.within_limits(before.used())?;
                Ok(data)
            }
        }
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The schema, the source, the limits, and whether something comes instead. That is the digest as 32 bytes and the
/// values.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_schema(&self.schema, out)?;
        write_source(&self.came_from, out)?;
        write_limits(self.limits, out);
        out.bool(self.instead.is_some());
        let Some(Instead { of, values }) = &self.instead else {
            return Ok(());
        };
        out.bytes(of.as_bytes())?;
        write_values(values, *keys, out)
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let schema = read_schema(input)?;
        let came_from = read_source(input)?;
        let limits = read_limits(input)?;
        let instead = if input.bool()? {
            let of: [u8; nvbase_digest::LEN] = input
                .bytes()?
                .try_into()
                .map_err(|_| input.wrong("a digest has 32 bytes"))?;
            let of = of.into();
            let values = read_values(input, *keys)?;
            Some(Instead { of, values })
        } else {
            None
        };
        Ok(Self {
            schema,
            came_from,
            limits,
            instead,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DataValue::{Int, Text};
    use crate::testing::{Play, field, gone, limits, mod_id, schema, source, values};
    use crate::{Each, Kind, ModDataEvent, Used, events::opened};

    fn open(version: u32) -> Command {
        Command {
            schema: schema(version),
            came_from: source("a page"),
            limits: limits(4, 100),
            instead: None,
        }
    }

    #[test]
    fn a_mod_has_data_once_it_declared_it() {
        let mut play = Play::new();
        assert_eq!(play.by("a-mod", open(1)), Ok(()));
        let data = play.data("a-mod").unwrap();
        assert_eq!((data.schema(), data.used()), (&schema(1), Used::default()));
        assert_eq!(data.came_from(), &source("a page"));
        let (id, from, to) = (mod_id("a-mod"), None, 1);
        assert_eq!(play.said(), [opened::Event { id, from, to }.into()]);
        // Once more is no change, so nobody hears of it.
        assert_eq!(play.by("a-mod", open(1)), Ok(()));
        assert_eq!(play.said(), []);
        assert_eq!(play.data("another"), None);
    }

    #[test]
    fn the_same_mod_goes_on_with_its_data_under_what_is_stated_now() {
        let mut play = Play::new();
        play.by("a-mod", open(1)).unwrap();
        play.set("a-mod", None, "visits", Int(3)).unwrap();
        let newer = CameFrom {
            version: "2.0".to_owned(),
            ..source("a page")
        };
        let again = Command {
            came_from: newer.clone(),
            limits: limits(1, 14),
            ..open(1)
        };
        play.by("a-mod", again).unwrap();
        let data = play.data("a-mod").unwrap();
        assert_eq!(data.get(None, "visits"), Ok(Some(&Int(3))));
        assert_eq!((data.came_from(), data.limits()), (&newer, limits(1, 14)));
    }

    #[test]
    fn data_that_does_not_fit_the_mod_is_never_taken_over_by_itself() {
        let mut play = Play::new();
        play.by("a-mod", open(2)).unwrap();
        let before = play.digest();
        let other_names = Schema::new(2, [field("other", Kind::Int, Each::Game)]).unwrap();
        let cases = [
            (
                open(3),
                "the data in the game has version 2, and the mod has version 3",
            ),
            (
                open(1),
                "the data in the game has version 2, and the mod has version 1",
            ),
            (
                Command {
                    schema: other_names,
                    ..open(2)
                },
                "the data in the game has version 2 like that of the mod, and other names: the author of the mod has \
                 to raise the version with every change",
            ),
            (
                Command {
                    came_from: source("elsewhere"),
                    ..open(2)
                },
                "the data in the game is of a mod from `a page`, and this one with the same id is from `elsewhere`",
            ),
        ];
        for (command, reason) in cases {
            assert_eq!(play.by("a-mod", command), Err(reason.to_owned()));
        }
        assert_eq!(play.digest(), before);
    }

    #[test]
    fn what_comes_instead_is_made_from_the_data_that_is_there() {
        let mut play = Play::new();
        play.by("a-mod", open(1)).unwrap();
        play.set("a-mod", Some(0x10), "mood", Text("calm".into()))
            .unwrap();
        let of = play.data("a-mod").unwrap().digest();
        let instead = |of, values| Command {
            came_from: source("elsewhere"),
            instead: Some(Instead { of, values }),
            ..open(3)
        };
        let new = values(&[
            (None, "visits", Int(1)),
            (Some(0x10), "mood", Text("low".into())),
        ]);
        let forged = [
            (
                Sha256::of(b"else"),
                new.clone(),
                "the data is not the one any more that this was made for",
            ),
            (
                of,
                values(&[(Some(0x11), "mood", Text("low".into()))]),
                "the new data is about a form that the old data has nothing about",
            ),
            (
                of,
                [(gone("Lost.esp", 1), new[&Place::Game].clone())].into(),
                "the new data is about a form that the old data has nothing about",
            ),
            (
                of,
                values(&[(None, "visits", Text("one".into()))]),
                "`visits` is a whole number, and not a text",
            ),
            (
                of,
                values(&[(None, "words", Text("w".repeat(101)))]),
                "the mod can keep 100 bytes, and no more",
            ),
        ];
        let before = play.digest();
        for (of, values, reason) in forged {
            assert_eq!(
                play.by("a-mod", instead(of, values)),
                Err(reason.to_owned())
            );
            assert_eq!(
                play.by("another", instead(of, Values::new())),
                Err("the data is not the one any more that this was made for".to_owned())
            );
        }
        assert_eq!(play.digest(), before);

        play.said();
        play.by("a-mod", instead(of, new.clone())).unwrap();
        let data = play.data("a-mod").unwrap();
        assert_eq!((data.values(), data.schema().version()), (&new, 3));
        assert_eq!(data.came_from(), &source("elsewhere"));
        let (id, from, to) = (mod_id("a-mod"), Some(1), 3);
        let said: Vec<ModDataEvent> = play.said();
        assert_eq!(said, [opened::Event { id, from, to }.into()]);
        // It was made from the data before, so it cannot come twice.
        assert!(play.by("a-mod", instead(of, new)).is_err());
    }

    #[test]
    fn a_source_is_a_short_text() {
        let came_from = source(&"x".repeat(201));
        let long = Command {
            came_from,
            ..open(1)
        };
        let reason = "where a mod came from, and its version, are texts of at most 200 bytes";
        assert_eq!(Play::new().by("a-mod", long), Err(reason.to_owned()));
    }
}
