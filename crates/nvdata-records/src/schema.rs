// Ported-From: nvforever/nvforever-records-schema
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! The model of a record layout and its loader.
//!
//! A layout file is JSON in the format `nvdata.records/1`, one file per record type (`layouts/<game>/<sig>.json`), plus
//! `_common.json` for the subrecords any record type may hold and `_types.json` for named types (the shipped data
//! inlines its types, the loader still reads them). The format is that of `NVForever` 0.9.2 (`fnv.schema/1`) with three
//! additions that NVRE uses: a form id may name the record types it refers to (`{"formid": {"of": ["ACTI"]}}`), a union
//! variant may carry a name, and every subrecord states where its layout comes from.
//!
//! ```json
//! {
//!   "format": "nvdata.records/1",
//!   "record": "GLOB",
//!   "name": "Global",
//!   "header_flags": {"bits": {"10": "Quest Item"}, "confidence": "documented", "origin": [ ... ]},
//!   "subrecords": {
//!     "FLTV": {"name": "Value", "type": "f32", "confidence": "documented",
//!              "origin": [{"source": "nvre", "basis": "xedit", "confidence": "documented"}]}
//!   }
//! }
//! ```
//!
//! Type expressions: a primitive name (`u8 u16 u32 u64 i8 i16 i32 i64 f32 f64 formid zstring zstring_array string
//! lstring bytes`), a named type, or an object: `{"struct": [fields]}`, `{"array": T, "count": N}` (no count: fill
//! the rest; a count that is an integer type, `"count": "u32"`, reads the number of elements from a prefix of that
//! type), `{"enum": prim, "values": {"0": "Name"}}`, `{"flags": prim, "bits": {"0": "Name"}}` and `{"union": [...]}`
//! (the first variant whose `size` equals the bytes left, else the first without a `size`).
//!
//! Every subrecord must say where its layout comes from (`origin`): the public definitions of xEdit, a public format
//! document, or a reading of the player's own data files. A file whose origin is missing or names anything else is
//! refused, so no layout can enter without it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde_json::Value;

use crate::strict::parse_strict;

/// The deepest nesting of types the loader and the decoder accept.
pub const MAX_TYPE_DEPTH: usize = 32;

/// The format string every layout file starts with.
pub const FORMAT: &str = "nvdata.records/1";

/// A primitive type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prim {
    /// Unsigned 8 bits.
    U8,
    /// Unsigned 16 bits.
    U16,
    /// Unsigned 32 bits.
    U32,
    /// Unsigned 64 bits.
    U64,
    /// Signed 8 bits.
    I8,
    /// Signed 16 bits.
    I16,
    /// Signed 32 bits.
    I32,
    /// Signed 64 bits.
    I64,
    /// 32-bit float.
    F32,
    /// 64-bit float.
    F64,
    /// A form id, 32 bits as the file stores it.
    FormId,
    /// NUL-terminated Windows-1252 string that is the rest of the field.
    ZString,
    /// NUL-terminated Windows-1252 strings that fill the rest of the field, closed by one more NUL.
    ZStringArray,
    /// Windows-1252 string with no terminator that is the rest of the field.
    String,
    /// Windows-1252 string after a 32-bit byte length, no terminator.
    LString,
    /// Opaque bytes that are the rest of the field.
    Bytes,
}

impl Prim {
    /// The primitive a type name stands for.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "u8" => Self::U8,
            "u16" => Self::U16,
            "u32" => Self::U32,
            "u64" => Self::U64,
            "i8" => Self::I8,
            "i16" => Self::I16,
            "i32" => Self::I32,
            "i64" => Self::I64,
            "f32" => Self::F32,
            "f64" => Self::F64,
            "formid" => Self::FormId,
            "zstring" => Self::ZString,
            "zstring_array" => Self::ZStringArray,
            "string" => Self::String,
            "lstring" => Self::LString,
            "bytes" => Self::Bytes,
            _ => return None,
        })
    }

    /// The size in bytes, `None` for the types that are the rest of the field or carry their own length.
    #[must_use]
    pub fn size(self) -> Option<usize> {
        match self {
            Self::U8 | Self::I8 => Some(1),
            Self::U16 | Self::I16 => Some(2),
            Self::U32 | Self::I32 | Self::F32 | Self::FormId => Some(4),
            Self::U64 | Self::I64 | Self::F64 => Some(8),
            Self::ZString | Self::ZStringArray | Self::String | Self::LString | Self::Bytes => None,
        }
    }

    /// Whether this is an integer type.
    #[must_use]
    pub fn is_integer(self) -> bool {
        matches!(
            self,
            Self::U8
                | Self::U16
                | Self::U32
                | Self::U64
                | Self::I8
                | Self::I16
                | Self::I32
                | Self::I64
        )
    }
}

/// One field of a struct.
#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    /// The name, unique in its struct.
    pub name: String,
    /// The type.
    pub ty: TypeDef,
    /// Whether the field may be absent at the end of the data.
    pub optional: bool,
}

/// How many elements an array has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Count {
    /// Elements fill the rest of the data.
    Rest,
    /// A fixed number.
    Fixed(usize),
    /// The number is read first, as this integer type.
    Prefix(Prim),
}

/// One variant of a union.
#[derive(Debug, Clone, PartialEq)]
pub struct Variant {
    /// A name for the variant, for readers of the layout.
    pub name: Option<String>,
    /// The number of bytes left at which this variant applies; none for the fallback.
    pub size: Option<usize>,
    /// The layout of the variant.
    pub ty: TypeDef,
}

/// A type expression.
#[derive(Debug, Clone, PartialEq)]
pub enum TypeDef {
    /// A primitive.
    Prim(Prim),
    /// A named type of the schema.
    Named(String),
    /// A form id with the record types it refers to; reads and writes as a form id.
    FormRef(Vec<[u8; 4]>),
    /// Fields one after another.
    Struct(Vec<Field>),
    /// Elements of one type.
    Array {
        /// The type of an element.
        elem: Box<TypeDef>,
        /// How many.
        count: Count,
    },
    /// An integer with names for some values.
    Enum {
        /// The integer type.
        base: Prim,
        /// The named values.
        values: Vec<(i64, String)>,
    },
    /// An integer with names for some bits.
    Flags {
        /// The integer type.
        base: Prim,
        /// The named bits.
        bits: Vec<(u32, String)>,
    },
    /// A layout chosen by the number of bytes left.
    Union(Vec<Variant>),
}

/// How sure the layout is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Confidence {
    /// Not confirmed by anything.
    Hypothesis,
    /// Read from the player's data files.
    Observed,
    /// Stated by a public definition or document.
    Documented,
}

impl Confidence {
    /// The word the data files use.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Hypothesis => "hypothesis",
            Self::Observed => "observed",
            Self::Documented => "documented",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "hypothesis" => Self::Hypothesis,
            "observed" => Self::Observed,
            "documented" => Self::Documented,
            _ => return None,
        })
    }
}

/// What a layout rests on. Only public definitions and the player's own files are allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Basis {
    /// The public record definitions of xEdit.
    Xedit,
    /// A public format document (fopdoc).
    Fopdoc,
    /// A reading of the player's own data files.
    OwnReading,
}

impl Basis {
    /// The word the data files use.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Xedit => "xedit",
            Self::Fopdoc => "fopdoc",
            Self::OwnReading => "own_reading",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "xedit" => Self::Xedit,
            "fopdoc" => Self::Fopdoc,
            "own_reading" => Self::OwnReading,
            _ => return None,
        })
    }
}

/// One source that states a layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    /// The project the layout was taken from (`nvforever`, `nvre`).
    pub source: String,
    /// What that project rests it on.
    pub basis: Basis,
    /// The confidence that project gave.
    pub confidence: Confidence,
}

/// A layout that disagrees with the main one, kept with its own origin and a lowered confidence.
#[derive(Debug, Clone, PartialEq)]
pub struct Alternative {
    /// The name of the subrecord in that source.
    pub name: String,
    /// The layout.
    pub ty: TypeDef,
    /// The confidence, lowered because the sources disagree.
    pub confidence: Confidence,
    /// Who states it.
    pub origin: Vec<Origin>,
}

/// The layout of one subrecord.
#[derive(Debug, Clone, PartialEq)]
pub struct SubDef {
    /// The name of the subrecord.
    pub name: String,
    /// The layout the decoder uses.
    pub ty: TypeDef,
    /// The confidence of that layout.
    pub confidence: Confidence,
    /// Who states it.
    pub origin: Vec<Origin>,
    /// Layouts other sources state for the same subrecord.
    pub alternatives: Vec<Alternative>,
}

/// Named bits of the flags in a record header.
#[derive(Debug, Clone, PartialEq)]
pub struct HeaderFlags {
    /// The named bits, sorted by bit.
    pub bits: Vec<(u32, String)>,
    /// The confidence.
    pub confidence: Confidence,
    /// Who states it.
    pub origin: Vec<Origin>,
    /// Bit names another source gives, with lowered confidence.
    pub alternatives: Vec<Vec<(u32, String)>>,
}

/// The layout of a record type.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordDef {
    /// The name of the record type.
    pub name: String,
    /// The subrecords by signature.
    pub subrecords: BTreeMap<[u8; 4], SubDef>,
    /// The named bits of the header flags, when the schema names any.
    pub header_flags: Option<HeaderFlags>,
}

impl RecordDef {
    /// The names of the set bits of `flags` that the schema names, in bit order.
    #[must_use]
    pub fn header_flag_names(&self, flags: u32) -> Vec<&str> {
        self.header_flags.as_ref().map_or_else(Vec::new, |named| {
            named
                .bits
                .iter()
                .filter(|(bit, _)| flags & (1_u32 << bit) != 0)
                .map(|(_, name)| name.as_str())
                .collect()
        })
    }

    /// The mask of the header flag with this name (case-insensitive).
    #[must_use]
    pub fn header_flag(&self, name: &str) -> Option<u32> {
        self.header_flags
            .as_ref()?
            .bits
            .iter()
            .find(|(_, bit_name)| bit_name.eq_ignore_ascii_case(name))
            .map(|(bit, _)| 1_u32 << bit)
    }
}

/// What is wrong with a layout file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaError {
    /// The file, or the label a caller gave the text.
    pub label: String,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for SchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "schema error in {}: {}", self.label, self.message)
    }
}

impl std::error::Error for SchemaError {}

fn fail<T>(label: &str, message: impl Into<String>) -> Result<T, SchemaError> {
    Err(SchemaError {
        label: label.to_owned(),
        message: message.into(),
    })
}

/// All the layouts of a game.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Schema {
    /// Named types.
    pub types: BTreeMap<String, TypeDef>,
    /// Subrecords any record type may hold.
    pub common: BTreeMap<[u8; 4], SubDef>,
    /// The record types.
    pub records: BTreeMap<[u8; 4], RecordDef>,
    /// The labels of the files merged, in order.
    pub files: Vec<String>,
}

fn sig4(text: &str, label: &str, ctx: &str) -> Result<[u8; 4], SchemaError> {
    let bytes = text.as_bytes();
    match <[u8; 4]>::try_from(bytes) {
        // Some subrecords are named with a control byte (the image space modifier ones), so any ASCII byte may stand.
        Ok(sig) if bytes.is_ascii() => Ok(sig),
        _ => fail(
            label,
            format!("{ctx}: signature {text:?} is not 4 ASCII bytes"),
        ),
    }
}

fn integer_base(
    value: Option<&Value>,
    label: &str,
    ctx: &str,
    what: &str,
) -> Result<Prim, SchemaError> {
    match value.and_then(Value::as_str).and_then(Prim::parse) {
        Some(prim) if prim.is_integer() => Ok(prim),
        _ => fail(label, format!("{ctx}: {what} must be an integer type")),
    }
}

fn parse_struct(fields: &Value, label: &str, ctx: &str) -> Result<TypeDef, SchemaError> {
    let Some(items) = fields.as_array() else {
        return fail(label, format!("{ctx}: struct must be an array"));
    };
    let mut out: Vec<Field> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let Some(name) = item.get("name").and_then(Value::as_str) else {
            return fail(label, format!("{ctx}: field #{index} needs a name"));
        };
        let Some(ty) = item.get("type") else {
            return fail(label, format!("{ctx}.{name}: missing type"));
        };
        let ty = parse_type(ty, label, &format!("{ctx}.{name}"))?;
        let optional = item
            .get("optional")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        // A repeated name would make a decoded struct keep one of the fields and the encoder could not write the
        // others back.
        if out.iter().any(|field| field.name == name) {
            return fail(label, format!("{ctx}: field {name:?} named twice"));
        }
        out.push(Field {
            name: name.to_owned(),
            ty,
            optional,
        });
    }
    // Only a trailing run of fields may be optional.
    let first_optional = out
        .iter()
        .position(|field| field.optional)
        .unwrap_or(out.len());
    if out[first_optional..].iter().any(|field| !field.optional) {
        return fail(
            label,
            format!("{ctx}: optional fields must all be at the end"),
        );
    }
    Ok(TypeDef::Struct(out))
}

fn parse_array(
    value: &Value,
    elem: &Value,
    label: &str,
    ctx: &str,
) -> Result<TypeDef, SchemaError> {
    let count = match value.get("count") {
        None => Count::Rest,
        Some(Value::String(prefix)) => match Prim::parse(prefix).filter(|prim| prim.is_integer()) {
            Some(prim) => Count::Prefix(prim),
            None => {
                return fail(
                    label,
                    format!("{ctx}: a count prefix must be an integer type"),
                );
            }
        },
        Some(other) => match other.as_u64().and_then(|n| usize::try_from(n).ok()) {
            Some(n) => Count::Fixed(n),
            None => return fail(label, format!("{ctx}: bad count")),
        },
    };
    Ok(TypeDef::Array {
        elem: Box::new(parse_type(elem, label, ctx)?),
        count,
    })
}

fn parse_enum(value: &Value, base: &Value, label: &str, ctx: &str) -> Result<TypeDef, SchemaError> {
    let base = integer_base(Some(base), label, ctx, "enum base")?;
    let mut values = Vec::new();
    if let Some(Value::Object(map)) = value.get("values") {
        for (key, name) in map {
            let Ok(number) = key.parse::<i64>() else {
                return fail(label, format!("{ctx}: enum key {key:?}"));
            };
            values.push((number, name.as_str().unwrap_or("").to_owned()));
        }
    }
    values.sort();
    Ok(TypeDef::Enum { base, values })
}

fn parse_flags(
    value: &Value,
    base: &Value,
    label: &str,
    ctx: &str,
) -> Result<TypeDef, SchemaError> {
    let base = integer_base(Some(base), label, ctx, "flags base")?;
    let mut bits = Vec::new();
    if let Some(Value::Object(map)) = value.get("bits") {
        for (key, name) in map {
            let Ok(bit) = key.parse::<u32>() else {
                return fail(label, format!("{ctx}: bit {key:?}"));
            };
            if bit > 63 {
                return fail(label, format!("{ctx}: bit {bit} out of range"));
            }
            bits.push((bit, name.as_str().unwrap_or("").to_owned()));
        }
    }
    bits.sort();
    Ok(TypeDef::Flags { base, bits })
}

fn parse_union(variants: &Value, label: &str, ctx: &str) -> Result<TypeDef, SchemaError> {
    let Some(items) = variants.as_array() else {
        return fail(label, format!("{ctx}: union must be an array"));
    };
    let mut out = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let size = match item.get("size") {
            None => None,
            Some(n) => match n.as_u64().and_then(|n| usize::try_from(n).ok()) {
                Some(n) => Some(n),
                None => return fail(label, format!("{ctx}: union #{index} bad size")),
            },
        };
        let Some(ty) = item.get("type") else {
            return fail(label, format!("{ctx}: union #{index} missing type"));
        };
        out.push(Variant {
            name: item.get("name").and_then(Value::as_str).map(str::to_owned),
            size,
            ty: parse_type(ty, label, &format!("{ctx}[{index}]"))?,
        });
    }
    if out.is_empty() {
        return fail(label, format!("{ctx}: union needs at least one variant"));
    }
    Ok(TypeDef::Union(out))
}

fn parse_form_ref(of: &Value, label: &str, ctx: &str) -> Result<TypeDef, SchemaError> {
    let Some(list) = of.get("of").and_then(Value::as_array) else {
        return fail(
            label,
            format!("{ctx}: a form id with targets needs an \"of\" list"),
        );
    };
    let mut targets = Vec::new();
    for item in list {
        let Some(text) = item.as_str() else {
            return fail(label, format!("{ctx}: \"of\" holds record types as text"));
        };
        targets.push(sig4(text, label, ctx)?);
    }
    Ok(TypeDef::FormRef(targets))
}

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-esm/src/schema.rs: parse_type
fn parse_type(value: &Value, label: &str, ctx: &str) -> Result<TypeDef, SchemaError> {
    match value {
        Value::String(name) => {
            Ok(Prim::parse(name).map_or_else(|| TypeDef::Named(name.clone()), TypeDef::Prim))
        }
        Value::Object(map) => {
            if let Some(fields) = map.get("struct") {
                parse_struct(fields, label, ctx)
            } else if let Some(elem) = map.get("array") {
                parse_array(value, elem, label, ctx)
            } else if let Some(base) = map.get("enum") {
                parse_enum(value, base, label, ctx)
            } else if let Some(base) = map.get("flags") {
                parse_flags(value, base, label, ctx)
            } else if let Some(variants) = map.get("union") {
                parse_union(variants, label, ctx)
            } else if let Some(of) = map.get("formid") {
                parse_form_ref(of, label, ctx)
            } else {
                fail(label, format!("{ctx}: unrecognised type object"))
            }
        }
        _ => fail(label, format!("{ctx}: type must be a string or an object")),
    }
}

fn parse_confidence(
    value: Option<&Value>,
    label: &str,
    ctx: &str,
) -> Result<Confidence, SchemaError> {
    match value.and_then(Value::as_str) {
        None => fail(label, format!("{ctx}: needs a confidence")),
        Some(text) => Confidence::parse(text).map_or_else(
            || {
                fail(
                    label,
                    format!("{ctx}: confidence {text:?} is not documented, observed or hypothesis"),
                )
            },
            Ok,
        ),
    }
}

fn parse_origin(value: Option<&Value>, label: &str, ctx: &str) -> Result<Vec<Origin>, SchemaError> {
    let Some(list) = value
        .and_then(Value::as_array)
        .filter(|list| !list.is_empty())
    else {
        return fail(
            label,
            format!("{ctx}: needs an origin (where the layout comes from)"),
        );
    };
    let mut out = Vec::new();
    for item in list {
        let Some(source) = item
            .get("source")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        else {
            return fail(label, format!("{ctx}: an origin needs a source"));
        };
        let Some(basis) = item
            .get("basis")
            .and_then(Value::as_str)
            .and_then(Basis::parse)
        else {
            return fail(
                label,
                format!("{ctx}: an origin's basis must be xedit, fopdoc or own_reading"),
            );
        };
        out.push(Origin {
            source: source.to_owned(),
            basis,
            confidence: parse_confidence(item.get("confidence"), label, ctx)?,
        });
    }
    Ok(out)
}

fn parse_alternatives(
    value: Option<&Value>,
    label: &str,
    ctx: &str,
) -> Result<Vec<Alternative>, SchemaError> {
    let Some(list) = value else {
        return Ok(Vec::new());
    };
    let Some(list) = list.as_array() else {
        return fail(label, format!("{ctx}: alternatives must be a list"));
    };
    list.iter()
        .enumerate()
        .map(|(index, item)| {
            let ctx = format!("{ctx}.alternatives[{index}]");
            let Some(ty) = item.get("type") else {
                return fail(label, format!("{ctx}: missing type"));
            };
            Ok(Alternative {
                name: item
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                ty: parse_type(ty, label, &ctx)?,
                confidence: parse_confidence(item.get("confidence"), label, &ctx)?,
                origin: parse_origin(item.get("origin"), label, &ctx)?,
            })
        })
        .collect()
}

fn parse_subdef(value: &Value, label: &str, ctx: &str) -> Result<SubDef, SchemaError> {
    let Some(ty) = value.get("type") else {
        return fail(label, format!("{ctx}: missing type"));
    };
    Ok(SubDef {
        name: value
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        ty: parse_type(ty, label, ctx)?,
        confidence: parse_confidence(value.get("confidence"), label, ctx)?,
        origin: parse_origin(value.get("origin"), label, ctx)?,
        alternatives: parse_alternatives(value.get("alternatives"), label, ctx)?,
    })
}

fn parse_bits(value: &Value, label: &str, ctx: &str) -> Result<Vec<(u32, String)>, SchemaError> {
    let Some(map) = value.as_object() else {
        return fail(label, format!("{ctx}: needs a \"bits\" object"));
    };
    let mut out = Vec::new();
    for (key, name) in map {
        let Ok(bit) = key.parse::<u32>() else {
            return fail(label, format!("{ctx}: bit {key:?}"));
        };
        if bit > 31 {
            return fail(
                label,
                format!("{ctx}: bit {bit} out of range (the field is 32 bits)"),
            );
        }
        let Some(name) = name.as_str().filter(|name| !name.is_empty()) else {
            return fail(label, format!("{ctx}: bit {bit} needs a name"));
        };
        out.push((bit, name.to_owned()));
    }
    out.sort();
    Ok(out)
}

fn parse_header_flags(value: &Value, label: &str, ctx: &str) -> Result<HeaderFlags, SchemaError> {
    let Some(bits) = value.get("bits") else {
        return fail(label, format!("{ctx}: needs a \"bits\" object"));
    };
    let mut alternatives = Vec::new();
    if let Some(list) = value.get("alternatives").and_then(Value::as_array) {
        for item in list {
            let Some(bits) = item.get("bits") else {
                return fail(label, format!("{ctx}: an alternative needs \"bits\""));
            };
            alternatives.push(parse_bits(bits, label, ctx)?);
        }
    }
    Ok(HeaderFlags {
        bits: parse_bits(bits, label, ctx)?,
        confidence: parse_confidence(value.get("confidence"), label, ctx)?,
        origin: parse_origin(value.get("origin"), label, ctx)?,
        alternatives,
    })
}

impl Schema {
    /// An empty schema.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The layout that applies to `sub` inside a `rec` record: the record's own, else the common one.
    #[must_use]
    pub fn lookup(&self, rec: [u8; 4], sub: [u8; 4]) -> Option<&SubDef> {
        self.records
            .get(&rec)
            .and_then(|record| record.subrecords.get(&sub))
            .or_else(|| self.common.get(&sub))
    }

    /// The mask of the named header flag of a record type, when the schema names it.
    #[must_use]
    pub fn header_flag(&self, rec: [u8; 4], name: &str) -> Option<u32> {
        self.records.get(&rec)?.header_flag(name)
    }

    /// Merges one layout file. A record, a common subrecord or a type already present is an error: use
    /// [`Schema::overlay_str`] to replace records.
    ///
    /// # Errors
    /// [`SchemaError`] when the text is not a valid layout file or repeats a definition.
    pub fn merge_str(&mut self, text: &str, label: &str) -> Result<(), SchemaError> {
        self.merge(text, label, false)
    }

    /// Merges one layout file whose records replace the records of the same type. A replacement is whole: the file
    /// carries the complete record, because a partial one would drop the subrecords it did not repeat.
    ///
    /// # Errors
    /// [`SchemaError`] when the text is not a valid layout file or repeats a common subrecord or a type.
    pub fn overlay_str(&mut self, text: &str, label: &str) -> Result<(), SchemaError> {
        self.merge(text, label, true)
    }

    fn merge(&mut self, text: &str, label: &str, replace: bool) -> Result<(), SchemaError> {
        let value = match parse_strict(text) {
            Ok(value) => value,
            Err(error) => return fail(label, error.to_string()),
        };
        if value.get("format").and_then(Value::as_str) != Some(FORMAT) {
            return fail(label, format!("missing \"format\": \"{FORMAT}\""));
        }
        if let Some(Value::Object(types)) = value.get("types") {
            for (name, ty) in types {
                let parsed = parse_type(ty, label, &format!("types.{name}"))?;
                if self.types.insert(name.clone(), parsed).is_some() {
                    return fail(label, format!("type {name} defined twice"));
                }
            }
        }
        if let Some(Value::Object(common)) = value.get("common") {
            for (sig, def) in common {
                let key = sig4(sig, label, "common")?;
                let parsed = parse_subdef(def, label, &format!("common.{sig}"))?;
                if self.common.insert(key, parsed).is_some() {
                    return fail(label, format!("common subrecord {sig} defined twice"));
                }
            }
        }
        if let Some(record) = value.get("record") {
            let Some(sig) = record.as_str() else {
                return fail(label, "\"record\" must be text");
            };
            let key = sig4(sig, label, "record")?;
            let def = Self::parse_record(&value, sig, label)?;
            if self.records.insert(key, def).is_some() && !replace {
                return fail(label, format!("record {sig} defined twice"));
            }
        }
        self.files.push(label.to_owned());
        Ok(())
    }

    fn parse_record(value: &Value, sig: &str, label: &str) -> Result<RecordDef, SchemaError> {
        let mut subrecords = BTreeMap::new();
        if let Some(Value::Object(map)) = value.get("subrecords") {
            for (sub_sig, def) in map {
                let key = sig4(sub_sig, label, sig)?;
                subrecords.insert(key, parse_subdef(def, label, &format!("{sig}.{sub_sig}"))?);
            }
        }
        let header_flags = match value.get("header_flags") {
            None => None,
            Some(flags) => Some(parse_header_flags(
                flags,
                label,
                &format!("{sig}.header_flags"),
            )?),
        };
        Ok(RecordDef {
            name: value
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            subrecords,
            header_flags,
        })
    }

    /// Checks that every named type resolves, without a cycle and not deeper than [`MAX_TYPE_DEPTH`].
    ///
    /// # Errors
    /// [`SchemaError`] naming the first definition that does not resolve.
    pub fn validate(&self) -> Result<(), SchemaError> {
        let label = "schema";
        let check = |ty: &TypeDef, ctx: &str| self.check_type(ty, 0, label, ctx);
        for (name, ty) in &self.types {
            check(ty, &format!("types.{name}"))?;
        }
        for (sig, def) in &self.common {
            check_def(def, &format!("common.{}", sig_text(*sig)), &check)?;
        }
        for (rec, record) in &self.records {
            for (sig, def) in &record.subrecords {
                check_def(
                    def,
                    &format!("{}.{}", sig_text(*rec), sig_text(*sig)),
                    &check,
                )?;
            }
        }
        Ok(())
    }

    fn check_type(
        &self,
        ty: &TypeDef,
        depth: usize,
        label: &str,
        ctx: &str,
    ) -> Result<(), SchemaError> {
        if depth > MAX_TYPE_DEPTH {
            return fail(label, format!("{ctx}: type nesting too deep (a cycle?)"));
        }
        match ty {
            TypeDef::Prim(_)
            | TypeDef::FormRef(_)
            | TypeDef::Enum { .. }
            | TypeDef::Flags { .. } => Ok(()),
            TypeDef::Named(name) => match self.types.get(name) {
                Some(inner) => self.check_type(inner, depth + 1, label, ctx),
                None => fail(label, format!("{ctx}: unknown type {name:?}")),
            },
            TypeDef::Struct(fields) => fields
                .iter()
                .try_for_each(|field| self.check_type(&field.ty, depth + 1, label, ctx)),
            TypeDef::Array { elem, .. } => self.check_type(elem, depth + 1, label, ctx),
            TypeDef::Union(variants) => variants
                .iter()
                .try_for_each(|variant| self.check_type(&variant.ty, depth + 1, label, ctx)),
        }
    }

    /// The type a name or a chain of names stands for.
    #[must_use]
    pub fn resolve<'a>(&'a self, ty: &'a TypeDef) -> &'a TypeDef {
        let mut ty = ty;
        for _ in 0..=MAX_TYPE_DEPTH {
            match ty {
                TypeDef::Named(name) => match self.types.get(name) {
                    Some(inner) => ty = inner,
                    None => break,
                },
                _ => break,
            }
        }
        ty
    }

    /// The fixed size in bytes of a type, `None` when it varies.
    #[must_use]
    pub fn fixed_size(&self, ty: &TypeDef) -> Option<usize> {
        match self.resolve(ty) {
            TypeDef::Prim(prim) => prim.size(),
            TypeDef::FormRef(_) => Some(4),
            TypeDef::Enum { base, .. } | TypeDef::Flags { base, .. } => base.size(),
            TypeDef::Struct(fields) => fields.iter().try_fold(0_usize, |sum, field| {
                if field.optional {
                    None
                } else {
                    sum.checked_add(self.fixed_size(&field.ty)?)
                }
            }),
            TypeDef::Array {
                elem,
                count: Count::Fixed(n),
            } => self.fixed_size(elem)?.checked_mul(*n),
            TypeDef::Array { .. } | TypeDef::Named(_) | TypeDef::Union(_) => None,
        }
    }

    /// Every record type, as signatures.
    #[must_use]
    pub fn record_types(&self) -> BTreeSet<[u8; 4]> {
        self.records.keys().copied().collect()
    }
}

fn check_def(
    def: &SubDef,
    ctx: &str,
    check: &dyn Fn(&TypeDef, &str) -> Result<(), SchemaError>,
) -> Result<(), SchemaError> {
    check(&def.ty, ctx)?;
    for alternative in &def.alternatives {
        check(&alternative.ty, &format!("{ctx}.alternatives"))?;
    }
    Ok(())
}

/// A signature as text, with a byte that is not printable shown as `?`.
#[must_use]
pub fn sig_text(sig: [u8; 4]) -> String {
    sig.iter()
        .map(|&b| {
            if b.is_ascii_graphic() {
                char::from(b)
            } else {
                '?'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
