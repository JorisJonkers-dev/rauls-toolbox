// Ported-From: nvforever/nvforever-records-schema
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! Schema-driven decoding of subrecords into typed values, with coverage accounting. Data that no layout explains is
//! kept and counted, never dropped.

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};

use nvdata_esm::container::{Record, Subrecord};
use nvdata_resolve::RawFormId;
use nvdata_text::decode_windows_1252;

use crate::schema::{Count, MAX_TYPE_DEPTH, Prim, Schema, TypeDef, sig_text};
use crate::value::Value;

/// The most values one subrecord may decode to: every number, text, struct and list counts as one, and so does every
/// string of a list of strings and every name of a set flag. A value takes some 100 bytes of memory, also when it
/// stands for one byte of data, and the data of a compressed record can come from a thousandth of its size.
///
/// `[hypothesis]` The longest list of the shipped layouts is that of the triangles of a navigation mesh: by the layout
/// they name each other by a signed 16-bit number, so there are at most 32 768 of them. With 9 values and at most 10
/// flag names each, that is 622 592 values.
pub const MAX_VALUES: usize = 1 << 20;
/// The most values all subrecords of one record may decode to, together: two of the longest. A record can be split
/// into any number of subrecords, so the limit for one of them alone would not hold for the record.
pub const MAX_RECORD_VALUES: usize = 2 * MAX_VALUES;

/// Why a subrecord does not decode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// Fewer bytes are left than a field needs.
    Short {
        /// What the field needs.
        needed: usize,
        /// What is left.
        left: usize,
    },
    /// A named type the schema does not hold.
    UnresolvedType(String),
    /// No variant of a union fits the bytes left.
    NoUnionVariant {
        /// The bytes left.
        left: usize,
    },
    /// An array count that is more than the bytes left, or negative.
    CountPastData {
        /// The count as read.
        count: i64,
        /// The bytes left.
        left: usize,
    },
    /// An array element that takes no bytes: it would let a layout ask for unbounded output.
    EmptyElement,
    /// A zero-terminated string with no terminator, or an empty field.
    ZStringNotTerminated,
    /// A list of strings that is not closed by a second NUL.
    ZStringArrayNotClosed,
    /// A base that is not an integer.
    NotInteger,
    /// Types nested deeper than the limit.
    TooDeep,
    /// The subrecord holds more values than the limit ([`MAX_VALUES`]).
    TooManyValues {
        /// The limit.
        limit: usize,
    },
    /// The subrecords of the record up to here hold more values than the limit ([`MAX_RECORD_VALUES`]).
    TooManyRecordValues {
        /// The limit.
        limit: usize,
    },
}

/// A decode error with the path of the field it happened in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodeError {
    /// The fields from the outside in, as `a.b[3].c`; empty at the top.
    pub path: String,
    /// What went wrong.
    pub fault: Fault,
}

impl DecodeError {
    fn new(fault: Fault) -> Self {
        Self {
            path: String::new(),
            fault,
        }
    }

    fn within(mut self, step: &str) -> Self {
        self.path = if self.path.is_empty() || self.path.starts_with('[') {
            format!("{step}{}", self.path)
        } else {
            format!("{step}.{}", self.path)
        };
        self
    }

    /// A short name of the fault, for counts.
    #[must_use]
    pub fn kind(&self) -> &'static str {
        match self.fault {
            Fault::Short { .. } => "short",
            Fault::UnresolvedType(_) => "unresolved_type",
            Fault::NoUnionVariant { .. } => "no_union_variant",
            Fault::CountPastData { .. } => "count_past_data",
            Fault::EmptyElement => "empty_element",
            Fault::ZStringNotTerminated => "zstring_not_terminated",
            Fault::ZStringArrayNotClosed => "zstring_array_not_closed",
            Fault::NotInteger => "not_integer",
            Fault::TooDeep => "too_deep",
            Fault::TooManyValues { .. } => "too_many_values",
            Fault::TooManyRecordValues { .. } => "too_many_record_values",
        }
    }
}

impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.path.is_empty() {
            write!(f, "{}: ", self.path)?;
        }
        match &self.fault {
            Fault::Short { needed, left } => write!(f, "needs {needed} bytes, {left} left"),
            Fault::UnresolvedType(name) => write!(f, "unknown type {name:?}"),
            Fault::NoUnionVariant { left } => write!(f, "no union variant for {left} bytes"),
            Fault::CountPastData { count, left } => {
                write!(f, "array count {count} with {left} bytes left")
            }
            Fault::EmptyElement => f.write_str("array element consumed no bytes"),
            Fault::ZStringNotTerminated => f.write_str("string is not NUL-terminated"),
            Fault::ZStringArrayNotClosed => {
                f.write_str("string list is not closed by a second NUL")
            }
            Fault::NotInteger => f.write_str("base is not an integer"),
            Fault::TooDeep => f.write_str("types nested too deep"),
            Fault::TooManyValues { limit } => {
                write!(f, "the subrecord holds more than {limit} values")
            }
            Fault::TooManyRecordValues { limit } => {
                write!(f, "the record holds more than {limit} values")
            }
        }
    }
}

impl std::error::Error for DecodeError {}

/// How many values may still be made.
struct Budget {
    left: usize,
    /// What to say when there are none left.
    fault: Fault,
}

impl Budget {
    /// For one subrecord of a record whose subrecords before it made `used` values.
    fn after(used: usize) -> Self {
        let left = MAX_RECORD_VALUES.saturating_sub(used);
        if left < MAX_VALUES {
            Self {
                left,
                fault: Fault::TooManyRecordValues {
                    limit: MAX_RECORD_VALUES,
                },
            }
        } else {
            Self {
                left: MAX_VALUES,
                fault: Fault::TooManyValues { limit: MAX_VALUES },
            }
        }
    }

    /// Takes `count` values, before they are made.
    fn take(&mut self, count: usize) -> Result<(), DecodeError> {
        match self.left.checked_sub(count) {
            Some(left) => {
                self.left = left;
                Ok(())
            }
            None => Err(DecodeError::new(self.fault.clone())),
        }
    }
}

/// A read position in a slice of bytes.
struct Cursor<'a> {
    data: &'a [u8],
    at: usize,
    budget: Budget,
}

impl<'a> Cursor<'a> {
    fn left(&self) -> usize {
        self.data.len() - self.at
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], DecodeError> {
        let left = self.left();
        if n > left {
            return Err(DecodeError::new(Fault::Short { needed: n, left }));
        }
        let bytes = &self.data[self.at..self.at + n];
        self.at += n;
        Ok(bytes)
    }

    /// The bytes from here to the end, without moving.
    fn rest_from(&self) -> &'a [u8] {
        &self.data[self.at..]
    }

    fn rest(&mut self) -> &'a [u8] {
        let bytes = &self.data[self.at..];
        self.at = self.data.len();
        bytes
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], DecodeError> {
        let bytes = self.take(N)?;
        let mut out = [0_u8; N];
        out.copy_from_slice(bytes);
        Ok(out)
    }
}

fn read_unsigned(prim: Prim, cursor: &mut Cursor<'_>) -> Result<u64, DecodeError> {
    Ok(match prim {
        Prim::U8 => u64::from(cursor.array::<1>()?[0]),
        Prim::U16 => u64::from(u16::from_le_bytes(cursor.array()?)),
        Prim::U32 | Prim::FormId => u64::from(u32::from_le_bytes(cursor.array()?)),
        Prim::U64 => u64::from_le_bytes(cursor.array()?),
        _ => return Err(DecodeError::new(Fault::NotInteger)),
    })
}

/// Reads an integer of any of the eight integer types. A 64-bit unsigned value is returned with its bits as signed
/// (`raw` of an enum), the way the encoder expects it back.
fn read_int(prim: Prim, cursor: &mut Cursor<'_>) -> Result<i64, DecodeError> {
    Ok(match prim {
        Prim::U8 | Prim::U16 | Prim::U32 => {
            i64::try_from(read_unsigned(prim, cursor)?).unwrap_or(i64::MAX)
        }
        Prim::I8 => i64::from(i8::from_le_bytes(cursor.array()?)),
        Prim::I16 => i64::from(i16::from_le_bytes(cursor.array()?)),
        Prim::I32 => i64::from(i32::from_le_bytes(cursor.array()?)),
        Prim::U64 | Prim::I64 => i64::from_le_bytes(cursor.array()?),
        _ => return Err(DecodeError::new(Fault::NotInteger)),
    })
}

/// The collector of every form id decoded, for reference checks.
pub type OnFormId<'a> = Option<&'a mut dyn FnMut(RawFormId)>;

fn read_prim(
    prim: Prim,
    cursor: &mut Cursor<'_>,
    on_form: &mut OnFormId<'_>,
) -> Result<Value, DecodeError> {
    Ok(match prim {
        Prim::U8 | Prim::U16 | Prim::U32 | Prim::U64 => {
            Value::Unsigned(read_unsigned(prim, cursor)?)
        }
        Prim::I8 | Prim::I16 | Prim::I32 | Prim::I64 => Value::Signed(read_int(prim, cursor)?),
        Prim::F32 => Value::Float32(f32::from_le_bytes(cursor.array()?)),
        Prim::F64 => Value::Float64(f64::from_le_bytes(cursor.array()?)),
        Prim::FormId => {
            let id = RawFormId::new(u32::from_le_bytes(cursor.array()?));
            if let Some(callback) = on_form.as_mut() {
                callback(id);
            }
            Value::FormId(id)
        }
        Prim::ZString => {
            // Up to the first NUL, which belongs to the field. Whatever follows is the next field's, or trailing.
            let rest = cursor.rest_from();
            let Some(end) = rest.iter().position(|&b| b == 0) else {
                return Err(DecodeError::new(Fault::ZStringNotTerminated));
            };
            cursor.at += end + 1;
            Value::Text(decode_windows_1252(&rest[..end]))
        }
        Prim::ZStringArray => {
            let rest = cursor.rest();
            if rest.is_empty() {
                return Ok(Value::TextList(Vec::new()));
            }
            // The canonical form: every string and its NUL, then one NUL that closes the list.
            let Some(body) = rest.strip_suffix(&[0, 0]) else {
                return Err(DecodeError::new(Fault::ZStringArrayNotClosed));
            };
            let strings = body.split(|&b| b == 0);
            cursor.budget.take(strings.clone().count())?;
            Value::TextList(strings.map(decode_windows_1252).collect())
        }
        Prim::String => Value::Text(decode_windows_1252(cursor.rest())),
        Prim::LString => {
            let len = u32::from_le_bytes(cursor.array()?);
            let len = usize::try_from(len).unwrap_or(usize::MAX);
            Value::Text(decode_windows_1252(cursor.take(len)?))
        }
        Prim::Bytes => Value::Bytes(cursor.rest().to_vec()),
    })
}

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-esm/src/decode.rs: decode_type
fn decode_inner(
    schema: &Schema,
    ty: &TypeDef,
    cursor: &mut Cursor<'_>,
    on_form: &mut OnFormId<'_>,
    depth: usize,
) -> Result<Value, DecodeError> {
    if depth > 2 * MAX_TYPE_DEPTH {
        return Err(DecodeError::new(Fault::TooDeep));
    }
    let resolved = match ty {
        TypeDef::Named(name) => match schema.types.get(name) {
            Some(_) => schema.resolve(ty),
            None => return Err(DecodeError::new(Fault::UnresolvedType(name.clone()))),
        },
        other => other,
    };
    // A union gives the value of the variant it picks, and that one counts.
    if !matches!(resolved, TypeDef::Union(_)) {
        cursor.budget.take(1)?;
    }
    match resolved {
        TypeDef::Prim(prim) => read_prim(*prim, cursor, on_form),
        TypeDef::FormRef(_) => read_prim(Prim::FormId, cursor, on_form),
        TypeDef::Named(name) => Err(DecodeError::new(Fault::UnresolvedType(name.clone()))),
        TypeDef::Union(variants) => {
            let left = cursor.left();
            let chosen = variants
                .iter()
                .find(|variant| variant.size == Some(left))
                .or_else(|| variants.iter().find(|variant| variant.size.is_none()))
                .ok_or_else(|| DecodeError::new(Fault::NoUnionVariant { left }))?;
            decode_inner(schema, &chosen.ty, cursor, on_form, depth + 1)
        }
        TypeDef::Struct(fields) => {
            let mut out = Vec::with_capacity(fields.len());
            for field in fields {
                if field.optional && cursor.left() == 0 {
                    break;
                }
                let value = decode_inner(schema, &field.ty, cursor, on_form, depth + 1)
                    .map_err(|error| error.within(&field.name))?;
                out.push((field.name.clone(), value));
            }
            Ok(Value::Struct(out))
        }
        TypeDef::Array { elem, count } => {
            decode_array(schema, elem, *count, cursor, on_form, depth)
        }
        TypeDef::Enum { base, values } => {
            let raw = read_int(*base, cursor)?;
            let name = values
                .iter()
                .find(|(number, _)| *number == raw)
                .map(|(_, name)| name.clone());
            Ok(Value::Enum { raw, name })
        }
        TypeDef::Flags { base, bits } => {
            // The number as unsigned: a 64-bit base keeps its top bit.
            let value = u64::from_ne_bytes(read_int(*base, cursor)?.to_ne_bytes());
            let value = match base {
                Prim::I8 | Prim::I16 | Prim::I32 | Prim::I64 => value & mask(*base),
                _ => value,
            };
            let mut set = Vec::new();
            let mut rest = value;
            for (bit, name) in bits {
                if value & (1_u64 << bit) != 0 {
                    cursor.budget.take(1)?;
                    set.push(name.clone());
                    rest &= !(1_u64 << bit);
                }
            }
            Ok(Value::Flags {
                value,
                set,
                unknown_bits: rest,
            })
        }
    }
}

fn mask(base: Prim) -> u64 {
    match base.size() {
        Some(n) if n < 8 => (1_u64 << (8 * n)) - 1,
        _ => u64::MAX,
    }
}

fn decode_array(
    schema: &Schema,
    elem: &TypeDef,
    count: Count,
    cursor: &mut Cursor<'_>,
    on_form: &mut OnFormId<'_>,
    depth: usize,
) -> Result<Value, DecodeError> {
    let wanted = match count {
        Count::Prefix(prim) => {
            let n = read_int(prim, cursor)?;
            // Every element takes at least a byte: a count past the data is wrong, and no count can ask for more
            // elements than there are bytes.
            match usize::try_from(n) {
                Ok(n) if n <= cursor.left() => Some(n),
                _ => {
                    return Err(DecodeError::new(Fault::CountPastData {
                        count: n,
                        left: cursor.left(),
                    }));
                }
            }
        }
        Count::Fixed(n) => Some(n),
        Count::Rest => None,
    };
    let mut out = Vec::new();
    let mut index = 0_usize;
    while wanted.map_or(cursor.left() > 0, |n| index < n) {
        let before = cursor.at;
        let value = decode_inner(schema, elem, cursor, on_form, depth + 1)
            .map_err(|error| error.within(&format!("[{index}]")))?;
        if cursor.at == before {
            // Zero-width elements would let a layout demand unbounded output from a few bytes of data.
            return Err(DecodeError::new(Fault::EmptyElement).within(&format!("[{index}]")));
        }
        out.push(value);
        index += 1;
    }
    Ok(Value::Array(out))
}

/// Decodes `data` as `ty`, expecting it to be consumed exactly or not: the number of bytes read is returned. At most
/// [`MAX_VALUES`] values are made.
///
/// # Errors
/// [`DecodeError`] with the path of the field that does not decode.
pub fn decode_type(
    schema: &Schema,
    ty: &TypeDef,
    data: &[u8],
    on_form: OnFormId<'_>,
) -> Result<(Value, usize), DecodeError> {
    decode_within(schema, ty, data, on_form, &mut 0)
}

/// [`decode_type`] for a subrecord of a record whose subrecords before it made `used` values. The values of this one
/// are added; one that does not decode keeps no value and adds none.
fn decode_within(
    schema: &Schema,
    ty: &TypeDef,
    data: &[u8],
    on_form: OnFormId<'_>,
    used: &mut usize,
) -> Result<(Value, usize), DecodeError> {
    let budget = Budget::after(*used);
    let start = budget.left;
    let mut cursor = Cursor {
        data,
        at: 0,
        budget,
    };
    let mut on_form = on_form;
    let value = decode_inner(schema, ty, &mut cursor, &mut on_form, 0)?;
    *used += start - cursor.budget.left;
    Ok((value, cursor.at))
}

/// How one subrecord came out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SubStatus {
    /// Decoded and consumed exactly.
    Ok,
    /// No layout for this signature in this record type.
    Unknown,
    /// Decoded, but bytes were left over: the layout is probably incomplete.
    Trailing,
    /// The data does not fit the layout.
    Error,
}

impl SubStatus {
    /// The word for counts.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Unknown => "unknown",
            Self::Trailing => "trailing",
            Self::Error => "error",
        }
    }
}

/// One decoded subrecord.
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedSub {
    /// The signature.
    pub sig: [u8; 4],
    /// The outcome.
    pub status: SubStatus,
    /// The layout is only opaque bytes: nothing about it is understood.
    pub opaque: bool,
    /// The name the layout gives.
    pub name: Option<String>,
    /// The value, for `Ok` and `Trailing`.
    pub value: Option<Value>,
    /// The bytes after the ones the layout explained, for `Trailing`.
    pub trailing: Vec<u8>,
    /// What went wrong, for `Error`.
    pub error: Option<DecodeError>,
}

/// Decodes one subrecord of a `rec` record, to at most [`MAX_VALUES`] values.
#[must_use]
pub fn decode_sub(
    schema: &Schema,
    rec: [u8; 4],
    sub: &Subrecord,
    on_form: OnFormId<'_>,
) -> DecodedSub {
    decode_sub_within(schema, rec, sub, on_form, &mut 0)
}

fn decode_sub_within(
    schema: &Schema,
    rec: [u8; 4],
    sub: &Subrecord,
    on_form: OnFormId<'_>,
    used: &mut usize,
) -> DecodedSub {
    let mut out = DecodedSub {
        sig: sub.sig,
        status: SubStatus::Unknown,
        opaque: false,
        name: None,
        value: None,
        trailing: Vec::new(),
        error: None,
    };
    let Some(def) = schema.lookup(rec, sub.sig) else {
        return out;
    };
    out.name = Some(def.name.clone());
    out.opaque = matches!(schema.resolve(&def.ty), TypeDef::Prim(Prim::Bytes));
    match decode_within(schema, &def.ty, &sub.data, on_form, used) {
        Ok((value, used)) => {
            out.value = Some(value);
            if used == sub.data.len() {
                out.status = SubStatus::Ok;
            } else {
                out.status = SubStatus::Trailing;
                out.trailing = sub.data[used..].to_vec();
            }
        }
        Err(error) => {
            out.status = SubStatus::Error;
            out.error = Some(error);
        }
    }
    out
}

/// One decoded record.
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedRecord {
    /// The record type.
    pub sig: [u8; 4],
    /// The form id as the file stores it.
    pub form_id: RawFormId,
    /// The header flags.
    pub flags: u32,
    /// The names of the header flag bits the schema names for this type.
    pub flag_names: Vec<String>,
    /// The subrecords in order; empty when the record cannot be split.
    pub subs: Vec<DecodedSub>,
    /// The container error, when the subrecords cannot be split.
    pub unreadable: Option<String>,
}

/// Decodes a whole record, to at most [`MAX_RECORD_VALUES`] values. A subrecord over a limit is an error like any
/// other: the ones around it are decoded, and the caller still has its bytes.
#[must_use]
pub fn decode_record(
    schema: &Schema,
    record: &Record<'_>,
    mut on_form: OnFormId<'_>,
) -> DecodedRecord {
    let sig = record.header.sig;
    let mut out = DecodedRecord {
        sig,
        form_id: record.header.form_id,
        flags: record.header.flags,
        flag_names: schema.records.get(&sig).map_or_else(Vec::new, |def| {
            def.header_flag_names(record.header.flags)
                .into_iter()
                .map(str::to_owned)
                .collect()
        }),
        subs: Vec::new(),
        unreadable: None,
    };
    match record.subrecords() {
        Ok(subs) => {
            let mut used = 0;
            for sub in &subs {
                out.subs.push(decode_sub_within(
                    schema,
                    sig,
                    sub,
                    on_form
                        .as_deref_mut()
                        .map(|f| f as &mut dyn FnMut(RawFormId)),
                    &mut used,
                ));
            }
        }
        Err(error) => out.unreadable = Some(error.to_string()),
    }
    out
}

/// What a record came to as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RecordOutcome {
    /// Every subrecord decoded and was consumed exactly.
    Ok,
    /// Some subrecord is unknown or has bytes left over, and none is an error.
    Partial,
    /// A subrecord is an error, or the subrecords cannot be split.
    Failed,
}

impl DecodedRecord {
    /// The outcome of the record.
    #[must_use]
    pub fn outcome(&self) -> RecordOutcome {
        if self.unreadable.is_some() || self.subs.iter().any(|sub| sub.status == SubStatus::Error) {
            RecordOutcome::Failed
        } else if self
            .subs
            .iter()
            .any(|sub| matches!(sub.status, SubStatus::Unknown | SubStatus::Trailing))
        {
            RecordOutcome::Partial
        } else {
            RecordOutcome::Ok
        }
    }
}

/// Counts of one subrecord signature in one record type.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubCoverage {
    /// All instances.
    pub total: u64,
    /// Decoded exactly.
    pub ok: u64,
    /// Of those, with a layout that is only opaque bytes.
    pub opaque: u64,
    /// No layout.
    pub unknown: u64,
    /// Decoded with bytes left over.
    pub trailing: u64,
    /// Not decodable.
    pub error: u64,
}

/// Counts of one record type.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RecordCoverage {
    /// All records.
    pub total: u64,
    /// Fully decoded.
    pub ok: u64,
    /// Decoded with unknown or trailing subrecords.
    pub partial: u64,
    /// With an error or unreadable.
    pub failed: u64,
}

/// What a set of records decoded to, as counts: the coverage statement of a schema over data.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Coverage {
    /// By record type and subrecord signature.
    pub by_sub: BTreeMap<([u8; 4], [u8; 4]), SubCoverage>,
    /// By record type.
    pub by_record: BTreeMap<[u8; 4], RecordCoverage>,
    /// Errors by kind.
    pub errors: BTreeMap<&'static str, u64>,
}

impl Coverage {
    /// Decodes one record and counts it.
    pub fn add_record(&mut self, schema: &Schema, record: &Record<'_>) -> RecordOutcome {
        let decoded = decode_record(schema, record, None);
        self.add(&decoded)
    }

    /// Counts a decoded record.
    pub fn add(&mut self, decoded: &DecodedRecord) -> RecordOutcome {
        let outcome = decoded.outcome();
        let tally = self.by_record.entry(decoded.sig).or_default();
        tally.total += 1;
        match outcome {
            RecordOutcome::Ok => tally.ok += 1,
            RecordOutcome::Partial => tally.partial += 1,
            RecordOutcome::Failed => tally.failed += 1,
        }
        if decoded.unreadable.is_some() {
            *self.errors.entry("record_unreadable").or_insert(0) += 1;
        }
        for sub in &decoded.subs {
            let entry = self.by_sub.entry((decoded.sig, sub.sig)).or_default();
            entry.total += 1;
            match sub.status {
                SubStatus::Ok => {
                    entry.ok += 1;
                    if sub.opaque {
                        entry.opaque += 1;
                    }
                }
                SubStatus::Unknown => entry.unknown += 1,
                SubStatus::Trailing => entry.trailing += 1,
                SubStatus::Error => {
                    entry.error += 1;
                    if let Some(error) = &sub.error {
                        *self.errors.entry(error.kind()).or_insert(0) += 1;
                    }
                }
            }
        }
        outcome
    }

    /// Folds another coverage into this one.
    pub fn merge(&mut self, other: &Self) {
        for (key, theirs) in &other.by_sub {
            let ours = self.by_sub.entry(*key).or_default();
            ours.total += theirs.total;
            ours.ok += theirs.ok;
            ours.opaque += theirs.opaque;
            ours.unknown += theirs.unknown;
            ours.trailing += theirs.trailing;
            ours.error += theirs.error;
        }
        for (key, theirs) in &other.by_record {
            let ours = self.by_record.entry(*key).or_default();
            ours.total += theirs.total;
            ours.ok += theirs.ok;
            ours.partial += theirs.partial;
            ours.failed += theirs.failed;
        }
        for (kind, count) in &other.errors {
            *self.errors.entry(kind).or_insert(0) += count;
        }
    }

    /// The totals over all subrecords: total, ok, unknown, trailing, error.
    #[must_use]
    pub fn totals(&self) -> (u64, u64, u64, u64, u64) {
        self.by_sub.values().fold((0, 0, 0, 0, 0), |sum, sub| {
            (
                sum.0 + sub.total,
                sum.1 + sub.ok,
                sum.2 + sub.unknown,
                sum.3 + sub.trailing,
                sum.4 + sub.error,
            )
        })
    }

    /// The statement: one line per record type with its counts, then the totals. Record types and counts only.
    #[must_use]
    pub fn statement(&self) -> String {
        let mut out = String::new();
        for (sig, tally) in &self.by_record {
            let _ = writeln!(
                out,
                "{} records={} ok={} partial={} failed={}",
                sig_text(*sig),
                tally.total,
                tally.ok,
                tally.partial,
                tally.failed
            );
        }
        let (total, ok, unknown, trailing, error) = self.totals();
        let _ = writeln!(
            out,
            "subrecords={total} ok={ok} unknown={unknown} trailing={trailing} error={error}"
        );
        out
    }

    /// The pairs of record type and subrecord whose data has bytes left over after the layout.
    #[must_use]
    pub fn trailing_fields(&self) -> Vec<([u8; 4], [u8; 4], u64)> {
        self.by_sub
            .iter()
            .filter(|(_, sub)| sub.trailing > 0)
            .map(|((rec, sub), counts)| (*rec, *sub, counts.trailing))
            .collect()
    }
}

#[cfg(test)]
mod tests;
