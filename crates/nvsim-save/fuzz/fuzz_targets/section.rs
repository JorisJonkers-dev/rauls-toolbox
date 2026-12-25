// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use libfuzzer_sys::fuzz_target;
use nvbase_digest::Sha256;
use nvdata_resolve::LoadOrder;
use nvsim_save::{
    Packed, SaveError, SaveFile, SaveHeader, SaveSection, Section, SectionId, SectionReader,
    SectionWriter, SessionKeys, StableKey, Upgrade,
};

/// How deep the lists of the target go. The depth of real sections is fixed in their code.
const DEEPEST: usize = 8;

/// A value with its kind before it, in the order of the variants.
enum Value {
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    I32(i32),
    I64(i64),
    F32(f32),
    F64(f64),
    Bool(bool),
    Bytes(Vec<u8>),
    Text(String),
    Form(StableKey),
    List(Vec<Value>),
    /// Values that stand alone.
    Packed(Vec<Value>),
}

fn read(input: &mut SectionReader<'_>, depth: usize) -> Result<Vec<Value>, SaveError> {
    if depth == DEEPEST {
        return Err(input.wrong("the lists are too deep"));
    }
    input.list(|input| {
        Ok(match input.u8()? {
            0 => Value::U8(input.u8()?),
            1 => Value::U16(input.u16()?),
            2 => Value::U32(input.u32()?),
            3 => Value::U64(input.u64()?),
            4 => Value::I32(input.i32()?),
            5 => Value::I64(input.i64()?),
            6 => Value::F32(input.f32()?),
            7 => Value::F64(input.f64()?),
            8 => Value::Bool(input.bool()?),
            9 => Value::Bytes(input.bytes()?.to_vec()),
            10 => Value::Text(input.text()?.to_owned()),
            11 => Value::Form(input.form()?),
            12 => Value::List(read(input, depth + 1)?),
            13 => {
                let none = LoadOrder::default();
                let keys = SessionKeys::new(&none);
                let read = |input: &mut SectionReader<'_>| read(input, depth + 1);
                Value::Packed(input.packed()?.open(Anything::ID, &[], keys, read)?.value)
            }
            kind => return Err(input.wrong(format!("there is no kind {kind}"))),
        })
    })
}

impl Value {
    const fn kind(&self) -> u8 {
        match self {
            Self::U8(_) => 0,
            Self::U16(_) => 1,
            Self::U32(_) => 2,
            Self::U64(_) => 3,
            Self::I32(_) => 4,
            Self::I64(_) => 5,
            Self::F32(_) => 6,
            Self::F64(_) => 7,
            Self::Bool(_) => 8,
            Self::Bytes(_) => 9,
            Self::Text(_) => 10,
            Self::Form(_) => 11,
            Self::List(_) => 12,
            Self::Packed(_) => 13,
        }
    }
}

fn write(values: &[Value], out: &mut SectionWriter) -> Result<(), SaveError> {
    out.list(values, |out, value| {
        out.u8(value.kind());
        match value {
            Value::U8(value) => out.u8(*value),
            Value::U16(value) => out.u16(*value),
            Value::U32(value) => out.u32(*value),
            Value::U64(value) => out.u64(*value),
            Value::I32(value) => out.i32(*value),
            Value::I64(value) => out.i64(*value),
            Value::F32(value) => out.f32(*value),
            Value::F64(value) => out.f64(*value),
            Value::Bool(value) => out.bool(*value),
            Value::Bytes(value) => out.bytes(value)?,
            Value::Text(value) => out.text(value)?,
            Value::Form(value) => out.form(value)?,
            Value::List(values) => write(values, out)?,
            Value::Packed(values) => out.packed(&Packed::new(1, |out| write(values, out))?)?,
        }
        Ok(())
    })
}

/// The forms of a section, those in inner lists too.
fn forms<'a>(values: &'a [Value], found: &mut Vec<&'a StableKey>) {
    for value in values {
        match value {
            Value::Form(form) => found.push(form),
            Value::List(values) | Value::Packed(values) => forms(values, found),
            _ => {}
        }
    }
}

struct Anything;

impl SaveSection for Anything {
    type State = Vec<Value>;
    const ID: SectionId = SectionId::new("anything");
    const VERSION: u32 = 1;
    const CAN_START_EMPTY: bool = true;

    fn write(
        values: &Vec<Value>,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        write(values, out)
    }

    fn read(
        input: &mut SectionReader<'_>,
        _keys: &SessionKeys<'_>,
    ) -> Result<Vec<Value>, SaveError> {
        read(input, 0)
    }
}

/// The same values in a third version: with their number after them, and then before them.
struct Counted;

fn add_number(
    input: &mut SectionReader<'_>,
    _keys: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    let values = read(input, 0)?;
    write(&values, out)?;
    out.u64(values.len() as u64);
    Ok(())
}

fn move_number(
    input: &mut SectionReader<'_>,
    _keys: SessionKeys<'_>,
    out: &mut SectionWriter,
) -> Result<(), SaveError> {
    let values = read(input, 0)?;
    out.u64(input.u64()?);
    write(&values, out)
}

impl SaveSection for Counted {
    type State = Vec<Value>;
    const ID: SectionId = SectionId::new("counted");
    const VERSION: u32 = 3;
    const UPGRADES: &'static [Upgrade] = &[add_number, move_number];
    const CAN_START_EMPTY: bool = true;

    fn write(
        values: &Vec<Value>,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.u64(values.len() as u64);
        write(values, out)
    }

    fn read(
        input: &mut SectionReader<'_>,
        _keys: &SessionKeys<'_>,
    ) -> Result<Vec<Value>, SaveError> {
        let number = input.u64()?;
        let values = read(input, 0)?;
        if number == values.len() as u64 {
            Ok(values)
        } else {
            Err(input.wrong("the number of values is another one"))
        }
    }
}

// The input is the body of a section, which is read as it is and through two steps.
fuzz_target!(|data: &[u8]| {
    let empty = LoadOrder::default();
    let mut save = SaveFile::new(SaveHeader {
        plan_digest: Sha256::of(b""),
        plugins: Vec::new(),
        tick: 0,
    });
    save.insert(Section::new(Anything::ID, Anything::VERSION, data.to_vec()));
    save.insert(Section::new(Counted::ID, 1, data.to_vec()));
    let brought_up = save.get::<Counted>(&SessionKeys::new(&empty));
    let Ok(Some(values)) = save.get::<Anything>(&SessionKeys::new(&empty)) else {
        assert!(brought_up.is_err(), "the steps read what nobody can");
        return;
    };
    let brought_up = brought_up.expect("the steps read it").expect("a section");
    save.put::<Anything>(&brought_up, &SessionKeys::new(&empty))
        .expect("what was read can be written");
    assert!(save.section(&Anything::ID).expect("the section").body() == data);
    save.put::<Anything>(&values, &SessionKeys::new(&empty))
        .expect("what was read can be written");
    let written = save.section(&Anything::ID).expect("the section");
    assert!(written.body() == data);

    let mut found = Vec::new();
    forms(&values, &mut found);
    let plugins = found.iter().filter_map(|form| match form {
        StableKey::Plugin(key) => Some(key.plugin.as_str()),
        _ => None,
    });
    let plugins: std::collections::BTreeSet<_> = plugins.map(str::to_lowercase).collect();
    let Ok(order) = LoadOrder::from_names(&plugins) else {
        return;
    };
    let keys = SessionKeys::new(&order);
    for form in found {
        let id = keys.from_stable(form).expect("a plugin of the order");
        assert!(keys.to_stable(id).as_ref() == Ok(form));
    }
});
