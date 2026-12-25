// SPDX-License-Identifier: GPL-3.0-only

//! A mod gives a value.

use nvdata_resolve::FormId;
use nvsim_core::{CommandSource, Forms, Guarded, Permission, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::bytes::{read_value, write_value};
use crate::data::Place;
use crate::mods::{ModData, Step, code_mod};
use crate::problem::DataProblem;
use crate::value::DataValue;

/// The mod that sends this keeps the value from now on, in the place of the one it had under the name.
#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    /// The form that the value is about, or nothing for a value of the game.
    pub form: Option<FormId>,
    /// The name that the mod declared.
    pub name: String,
    /// The value.
    pub value: DataValue,
}

impl Command {
    pub(crate) fn step(
        &self,
        by: &CommandSource,
        mods: &ModData,
        forms: Forms<'_>,
    ) -> Result<Step, DataProblem> {
        let id = code_mod(by)?;
        let data = mods.needed(id)?;
        let place = self.form.map_or(Place::Game, Place::Form);
        let value = data.room_for(&place, &self.name, self.value.clone())?;
        if let Some(form) = self.form
            && forms.record_kind(form).is_none()
        {
            return Err(DataProblem::NoForm(form));
        }
        Ok(value.map_or(Step::Nothing, |value| {
            Step::Put(id.clone(), place, self.name.clone(), value)
        }))
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// Whether it is about a form, the form, the name and the value.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.bool(self.form.is_some());
        if let Some(form) = self.form {
            write_named(form, keys, out)?;
        }
        out.text(&self.name)?;
        write_value(&self.value, out)
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let about_a_form = input.bool()?;
        let form = about_a_form.then(|| read_named(input, keys)).transpose()?;
        let name = input.text()?.to_owned();
        let value = read_value(input)?;
        Ok(Self { form, name, value })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::DataValue::{Float, Int, Text};
    use crate::commands::{remove, set};
    use crate::events::changed;
    use crate::testing::{Play, id, limits, mod_id, opened};

    #[test]
    fn a_mod_reads_what_it_gave() {
        let mut play = opened("a-mod");
        play.set("a-mod", None, "visits", Int(3)).unwrap();
        play.set("a-mod", Some(0x10), "mood", Text("calm".into()))
            .unwrap();
        play.set("a-mod", Some(0x11), "weight", Float(-0.0))
            .unwrap();
        let read = |play: &Play, form: Option<u32>, name: &str| {
            let form = form.map(|local| id(0, local));
            play.kept()
                .get(&mod_id("a-mod"), form, name)
                .map(Option::<&DataValue>::cloned)
        };
        assert_eq!(read(&play, None, "visits"), Ok(Some(Int(3))));
        assert_eq!(
            read(&play, Some(0x10), "mood"),
            Ok(Some(Text("calm".into())))
        );
        assert_eq!(read(&play, Some(0x11), "mood"), Ok(None));
        let Ok(Some(Float(weight))) = read(&play, Some(0x11), "weight") else {
            panic!("the weight is there");
        };
        assert!(weight.is_sign_positive());

        play.said();
        play.set("a-mod", Some(0x10), "mood", Text("calm".into()))
            .unwrap();
        assert_eq!(play.said(), []);
        play.by(
            "a-mod",
            remove::Command {
                form: Some(id(0, 0x10)),
                name: "mood".into(),
            },
        )
        .unwrap();
        assert_eq!(read(&play, Some(0x10), "mood"), Ok(None));
        let (id, form, name) = (mod_id("a-mod"), Some(id(0, 0x10)), "mood".to_owned());
        assert_eq!(play.said(), [changed::Event { id, form, name }.into()]);
    }

    #[test]
    fn what_was_not_declared_like_that_is_refused_with_the_reason() {
        let mut play = opened("a-mod");
        let before = play.digest();
        let cases = [
            (
                None,
                "other",
                Int(1),
                "the mod declared no data with the name `other`",
            ),
            (
                None,
                "visits",
                Text("one".into()),
                "`visits` is a whole number, and not a text",
            ),
            (
                None,
                "visits",
                Float(1.0),
                "`visits` is a whole number, and not a number with a fraction",
            ),
            (
                None,
                "mood",
                Text("calm".into()),
                "`mood` is kept for each form, and no form was named",
            ),
            (
                Some(0x10),
                "visits",
                Int(1),
                "`visits` is one value for the game, and a form was named",
            ),
            (
                Some(0x99),
                "weight",
                Float(1.0),
                "there is no form with the id 00000099",
            ),
            (
                Some(0x10),
                "weight",
                Float(f64::NAN),
                "the value is not a number (NaN)",
            ),
            (
                None,
                "words",
                Text("w".repeat(65537)),
                "a text has at most 65536 bytes",
            ),
        ];
        for (form, name, value, reason) in cases {
            assert_eq!(play.set("a-mod", form, name, value), Err(reason.to_owned()));
        }
        assert_eq!(
            play.set("another", None, "visits", Int(1)),
            Err("the mod has no data in this game".to_owned())
        );
        assert_eq!(play.digest(), before);
    }

    #[test]
    fn only_a_mod_has_data_whatever_else_the_sender_may_do() {
        let mut play = opened("a-mod");
        let set = set::Command {
            form: None,
            name: "visits".into(),
            value: Int(1),
        };
        for source in [
            CommandSource::Input,
            CommandSource::Console,
            CommandSource::DllHost(mod_id("a-mod")),
        ] {
            let refused = play.from(source, set.clone());
            assert_eq!(
                refused,
                Err("only a code mod has data of its own".to_owned())
            );
        }
    }

    #[test]
    fn a_mod_fills_up_its_own_data_and_no_other() {
        let mut play = Play::new();
        play.open("full", limits(3, 30));
        play.open("other", limits(3, 30));
        // `visits` and `mood` have 6 and 4 bytes, and a number 8.
        play.set("full", None, "visits", Int(1)).unwrap();
        play.set("full", Some(0x10), "mood", Text("x".repeat(12)))
            .unwrap();
        let too_large = Err("the mod can keep 30 bytes, and no more".to_owned());
        assert_eq!(
            play.set("full", Some(0x11), "mood", Text(String::new())),
            too_large
        );
        assert_eq!(
            play.set("full", Some(0x10), "mood", Text("x".repeat(13))),
            too_large
        );
        play.set("full", Some(0x10), "mood", Text(String::new()))
            .unwrap();
        play.set("full", Some(0x11), "mood", Text(String::new()))
            .unwrap();
        let too_many = Err("the mod can keep 3 values, and no more".to_owned());
        assert_eq!(
            play.set("full", Some(0x12), "mood", Text(String::new())),
            too_many
        );
        // One that is there can change.
        play.set("full", None, "visits", Int(2)).unwrap();
        let used = play.data("full").unwrap().used();
        assert_eq!((used.values, used.bytes), (3, 22));

        play.set("other", None, "visits", Int(1)).unwrap();
        assert_eq!(play.data("other").unwrap().used().bytes, 14);
        // A limit that became smaller takes nothing away, and what is over it can only shrink.
        play.open("full", limits(1, 10));
        assert_eq!(
            play.set("full", Some(0x10), "mood", Text("x".into()))
                .unwrap_err(),
            "the mod can keep 1 values, and no more"
        );
        play.set("full", None, "visits", Int(3)).unwrap();
    }
}
