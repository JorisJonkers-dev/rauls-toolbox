// SPDX-License-Identifier: GPL-3.0-only

//! How the values of this crate are written into a save. The bytes can come from anybody, so everything that is read
//! is held to the limits.

use nvbase_digest::Sha256;
use nvdata_resolve::FormId;
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys, StableKey};

use crate::data::{CameFrom, Place, Values};
use crate::limits::{DataLimits, MOST_NAMES};
use crate::schema::{Each, Field, Kind, Schema};
use crate::value::DataValue;

/// The number of its kind, then the value.
pub fn write_value(value: &DataValue, out: &mut SectionWriter) -> Result<(), SaveError> {
    out.u8(value.kind() as u8);
    match value {
        DataValue::Int(number) => out.i64(*number),
        DataValue::Float(number) => out.f64(*number),
        DataValue::Text(text) => out.text(text)?,
    }
    Ok(())
}

pub fn read_value(input: &mut SectionReader<'_>) -> Result<DataValue, SaveError> {
    Ok(match read_kind(input)? {
        Kind::Int => DataValue::Int(input.i64()?),
        Kind::Float => DataValue::Float(input.f64()?),
        Kind::Text => DataValue::Text(input.text()?.to_owned()),
    })
}

fn read_kind(input: &mut SectionReader<'_>) -> Result<Kind, SaveError> {
    match input.u8()? {
        0 => Ok(Kind::Int),
        1 => Ok(Kind::Float),
        2 => Ok(Kind::Text),
        other => Err(input.wrong(format!("{other} is no kind of value"))),
    }
}

/// The version, then a list: a name, the number of its kind, and whether there is a value for each form.
pub fn write_schema(schema: &Schema, out: &mut SectionWriter) -> Result<(), SaveError> {
    out.u32(schema.version());
    out.list(schema.fields(), |out, (name, field)| {
        out.text(name)?;
        out.u8(field.kind as u8);
        out.bool(field.each == Each::Form);
        Ok(())
    })
}

pub fn read_schema(input: &mut SectionReader<'_>) -> Result<Schema, SaveError> {
    let version = input.u32()?;
    let mut count = 0;
    let fields = input.list(|input| {
        count += 1;
        if count > MOST_NAMES {
            return Err(input.wrong(format!("a mod has more than {MOST_NAMES} names")));
        }
        let name = input.text()?.to_owned();
        let kind = read_kind(input)?;
        let each = if input.bool()? {
            Each::Form
        } else {
            Each::Game
        };
        Ok((name, Field { kind, each }))
    })?;
    Schema::new(version, fields).map_err(|problem| input.wrong(problem.to_string()))
}

/// The source and the version as texts.
pub fn write_source(came_from: &CameFrom, out: &mut SectionWriter) -> Result<(), SaveError> {
    out.text(&came_from.source)?;
    out.text(&came_from.version)
}

pub fn read_source(input: &mut SectionReader<'_>) -> Result<CameFrom, SaveError> {
    let source = input.text()?.to_owned();
    let version = input.text()?.to_owned();
    Ok(CameFrom { source, version })
}

pub fn write_limits(limits: DataLimits, out: &mut SectionWriter) {
    out.u32(limits.values);
    out.u64(limits.bytes);
}

pub fn read_limits(input: &mut SectionReader<'_>) -> Result<DataLimits, SaveError> {
    let (values, bytes) = (input.u32()?, input.u64()?);
    Ok(DataLimits { values, bytes })
}

/// A list: what the values are about, then a list of names with their values. The game is 0, a form is 1 with its key,
/// and 2 is an id that no form can have. Such a one is only in a command that will be refused.
pub fn write_values(
    values: &Values,
    keys: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    out.list(values, |out, (place, named)| {
        let key = match place {
            Place::Game => None,
            Place::Form(form) => Some(keys.to_stable(*form).ok()),
            Place::Gone(key) => Some(Some(StableKey::Plugin(key.clone()))),
        };
        match key {
            None => out.u8(0),
            Some(Some(key)) => {
                out.u8(1);
                out.form(&key)?;
            }
            Some(None) => out.u8(2),
        }
        out.list(named, |out, (name, value)| {
            out.text(name)?;
            write_value(value, out)
        })
    })
}

/// Reads what [`write_values`] wrote. A form whose plugin is missing is [`Place::Gone`].
pub fn read_values(
    input: &mut SectionReader<'_>,
    keys: SessionKeys<'_>,
) -> Result<Values, SaveError> {
    let mut values = Values::new();
    input.list(|input| {
        let place = match input.u8()? {
            0 => Place::Game,
            1 => {
                let key = input.form()?;
                match (keys.from_stable(&key), key) {
                    (Some(form), _) => Place::Form(form),
                    (None, StableKey::Plugin(key)) => Place::Gone(key),
                    (None, _) => return Err(input.wrong("a form has no key")),
                }
            }
            2 => Place::Form(FormId::MAX),
            other => return Err(input.wrong(format!("{other} is nothing that has data"))),
        };
        let named = values.entry(place).or_default();
        input.list(|input| {
            named.insert(input.text()?.to_owned(), read_value(input)?);
            Ok(())
        })?;
        Ok(())
    })?;
    Ok(values)
}

/// Reads the digest of some data.
pub(crate) fn read_digest(input: &mut SectionReader<'_>) -> Result<Sha256, SaveError> {
    let bytes: [u8; nvbase_digest::LEN] = input
        .bytes()?
        .try_into()
        .map_err(|_| input.wrong("a digest has 32 bytes"))?;
    Ok(bytes.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    use nvbase_digest::Sha256;
    use nvsim_core::SaveCommand;
    use nvsim_save::{SaveFile, SaveHeader, SaveSection, SectionId};

    use crate::DataValue::{Float, Int, Text};
    use crate::commands::{open, remove, set};
    use crate::testing::{Play, gone, id, limits, schema, source, values};
    use crate::{DataProblem, ModDataCommand};

    /// Commands that wait in a save.
    struct Waiting;

    impl SaveSection for Waiting {
        type State = Vec<ModDataCommand>;
        const ID: SectionId = SectionId::new("waiting");
        const VERSION: u32 = 1;
        const CAN_START_EMPTY: bool = false;

        fn write(
            commands: &Vec<ModDataCommand>,
            keys: &SessionKeys<'_>,
            out: &mut SectionWriter,
        ) -> Result<(), SaveError> {
            out.list(commands, |out, command| command.write(keys, out))
        }

        fn read(
            input: &mut SectionReader<'_>,
            keys: &SessionKeys<'_>,
        ) -> Result<Vec<ModDataCommand>, SaveError> {
            input.list(|input| ModDataCommand::read(1, input, keys))
        }
    }

    /// The commands after they were saved in the game `one` and loaded in the game `other`.
    fn moved(commands: &Vec<ModDataCommand>, one: &Play, other: &Play) -> Vec<ModDataCommand> {
        let header = SaveHeader {
            plan_digest: Sha256::of(b"a plan"),
            plugins: Vec::new(),
            tick: 1,
        };
        let mut save = SaveFile::new(header);
        save.put::<Waiting>(commands, &one.keys()).unwrap();
        let save = SaveFile::read(&save.to_bytes().unwrap()).unwrap();
        save.get::<Waiting>(&other.keys()).unwrap().unwrap()
    }

    fn open(values: Values) -> ModDataCommand {
        let of = Sha256::of(b"what was there");
        open::Command {
            schema: schema(7),
            came_from: source("a page"),
            limits: limits(3, 400),
            instead: Some(open::Instead { of, values }),
        }
        .into()
    }

    #[test]
    fn a_command_that_waits_in_a_save_is_the_same_after_a_load() {
        let words = Text("two\nwords".to_owned());
        let mut all = values(&[(None, "words", words.clone()), (Some(0x10), "mood", words)]);
        all.insert(gone("Lost.esp", 5), all[&Place::Game].clone());
        let (visits, weight) = ("visits".to_owned(), "weight".to_owned());
        let form = Some(id(0, 0x11));
        let commands = vec![
            open(all),
            open(Values::new()),
            open::Command {
                schema: schema(1),
                came_from: source(""),
                limits: limits(0, 0),
                instead: None,
            }
            .into(),
            set::Command {
                form: None,
                name: visits,
                value: Int(-3),
            }
            .into(),
            set::Command {
                form,
                name: weight.clone(),
                value: Float(0.25),
            }
            .into(),
            remove::Command { form, name: weight }.into(),
        ];
        let play = Play::new();
        assert_eq!(moved(&commands, &play, &play), commands);
    }

    #[test]
    fn a_command_that_will_be_refused_does_not_spoil_the_save() {
        let nowhere = Place::Form(id(9, 1));
        let nowhere = [(nowhere, BTreeMap::from([("visits".to_owned(), Int(1))]))].into();
        let not_a_number = set::Command {
            form: Some(id(9, 1)),
            name: "Not a name".to_owned(),
            value: Float(f64::NAN),
        };
        let play = Play::new();
        let read = moved(&vec![open(nowhere), not_a_number.into()], &play, &play);
        let [ModDataCommand::Open(open), ModDataCommand::Set(set)] = &read[..] else {
            panic!("{read:?}");
        };
        let places: Vec<_> = open.instead.as_ref().unwrap().values.keys().collect();
        assert_eq!(places, [&Place::Form(FormId::MAX)]);
        assert_eq!((set.form, &*set.name), (Some(FormId::MAX), "Not a name"));
        assert_eq!(set.value.clone().kept(), Err(DataProblem::NotANumber));
    }

    #[test]
    fn a_form_in_a_command_is_found_again_when_the_plugins_change_places() {
        let (one, other) = (
            Play::with(&["Base.esm", "Mod.esp"]),
            Play::with(&["Mod.esp"]),
        );
        let mood = BTreeMap::from([("mood".to_owned(), Text(String::new()))]);
        let forms = [id(0, 0x10), id(1, 0x10)];
        let all = forms.map(|form| (Place::Form(form), mood.clone())).into();
        let read = moved(&vec![open(all)], &one, &other);
        let [ModDataCommand::Open(open)] = &read[..] else {
            panic!("{read:?}");
        };
        let places: Vec<_> = open.instead.as_ref().unwrap().values.keys().collect();
        assert_eq!(places, [&Place::Form(id(0, 0x10)), &gone("Base.esm", 0x10)]);
    }
}
