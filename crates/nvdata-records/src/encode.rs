// Ported-From: nvforever/nvforever-records-schema
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! Schema-driven encoding: the reverse of [`crate::decode`]. A value in the form `decode_type` gives is written back
//! to subrecord bytes, so a record decoded, edited and encoded keeps every byte it did not change.
//!
//! Where decoding loses information the encoder cannot restore it, and says so instead of guessing: an enum whose
//! number has two names writes the number (the name is for reading), and a string that has a character the code page
//! cannot hold is refused. The decoder keeps floats as bits and refuses a string whose bytes after the NUL would be
//! lost, so what decodes writes back the same bytes.

use std::fmt;

use nvdata_esm::container::{Record, Subrecord, write_subrecords};
use nvdata_resolve::RawFormId;
use nvdata_text::encode_windows_1252;

use crate::decode::{SubStatus, decode_sub};
use crate::schema::{Count, MAX_TYPE_DEPTH, Prim, Schema, TypeDef, sig_text};
use crate::value::Value;

/// Why a value cannot be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodeError {
    /// The fields from the outside in.
    pub path: String,
    /// What went wrong.
    pub message: String,
}

impl EncodeError {
    fn new(message: impl Into<String>) -> Self {
        Self {
            path: String::new(),
            message: message.into(),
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
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.path.is_empty() {
            f.write_str(&self.message)
        } else {
            write!(f, "{}: {}", self.path, self.message)
        }
    }
}

impl std::error::Error for EncodeError {}

fn int_of(value: &Value) -> Result<i128, EncodeError> {
    match value {
        Value::Unsigned(n) => Ok(i128::from(*n)),
        Value::Signed(n) => Ok(i128::from(*n)),
        other => Err(EncodeError::new(format!(
            "expected an integer, got {}",
            kind(other)
        ))),
    }
}

fn kind(value: &Value) -> &'static str {
    match value {
        Value::Unsigned(_) => "an unsigned integer",
        Value::Signed(_) => "a signed integer",
        Value::Float32(_) => "a 32-bit float",
        Value::Float64(_) => "a 64-bit float",
        Value::FormId(_) => "a form id",
        Value::Text(_) => "text",
        Value::TextList(_) => "a list of text",
        Value::Bytes(_) => "bytes",
        Value::Struct(_) => "a struct",
        Value::Array(_) => "an array",
        Value::Enum { .. } => "an enum",
        Value::Flags { .. } => "flags",
    }
}

/// Writes `n` as the integer type `prim`, refusing a value that does not fit.
fn write_int(prim: Prim, n: i128, out: &mut Vec<u8>) -> Result<(), EncodeError> {
    macro_rules! put {
        ($ty:ty) => {{
            let value = <$ty>::try_from(n)
                .map_err(|_| EncodeError::new(format!("{n} does not fit in {prim:?}")))?;
            out.extend_from_slice(&value.to_le_bytes());
            Ok(())
        }};
    }
    match prim {
        Prim::U8 => put!(u8),
        Prim::U16 => put!(u16),
        Prim::U32 | Prim::FormId => put!(u32),
        Prim::U64 => put!(u64),
        Prim::I8 => put!(i8),
        Prim::I16 => put!(i16),
        Prim::I32 => put!(i32),
        Prim::I64 => put!(i64),
        _ => Err(EncodeError::new("base is not an integer")),
    }
}

/// An enum's number or a flag's value as the decoder read it: a 64-bit unsigned base arrives as signed.
fn write_base(prim: Prim, n: i128, out: &mut Vec<u8>) -> Result<(), EncodeError> {
    if prim == Prim::U64 && n < 0 {
        write_int(prim, n + (1_i128 << 64), out)
    } else {
        write_int(prim, n, out)
    }
}

fn text(value: &str) -> Result<Vec<u8>, EncodeError> {
    encode_windows_1252(value).ok_or_else(|| {
        let fits = |c: char| encode_windows_1252(c.encode_utf8(&mut [0; 4])).is_some();
        let place = value.chars().take_while(|c| fits(*c)).count() + 1;
        EncodeError::new(format!(
            "character {place} of the text is not one that Windows-1252 has"
        ))
    })
}

/// The bytes of a string that a NUL ends: a NUL in the text would end it early.
fn terminated_text(value: &str) -> Result<Vec<u8>, EncodeError> {
    if value.contains('\0') {
        return Err(EncodeError::new(
            "text has a NUL and cannot be written as a zero-terminated string",
        ));
    }
    text(value)
}

fn write_prim(
    prim: Prim,
    value: &Value,
    out: &mut Vec<u8>,
    map: &mut dyn FnMut(RawFormId) -> RawFormId,
) -> Result<(), EncodeError> {
    let mismatch =
        |wanted: &str| EncodeError::new(format!("expected {wanted}, got {}", kind(value)));
    match prim {
        Prim::U8
        | Prim::U16
        | Prim::U32
        | Prim::U64
        | Prim::I8
        | Prim::I16
        | Prim::I32
        | Prim::I64 => write_int(prim, int_of(value)?, out),
        Prim::F32 => match value {
            Value::Float32(f) => {
                out.extend_from_slice(&f.to_le_bytes());
                Ok(())
            }
            _ => Err(mismatch("a 32-bit float")),
        },
        Prim::F64 => match value {
            Value::Float64(f) => {
                out.extend_from_slice(&f.to_le_bytes());
                Ok(())
            }
            _ => Err(mismatch("a 64-bit float")),
        },
        Prim::FormId => match value {
            Value::FormId(id) => {
                out.extend_from_slice(&map(*id).as_u32().to_le_bytes());
                Ok(())
            }
            _ => Err(mismatch("a form id")),
        },
        Prim::ZString => match value {
            Value::Text(s) => {
                out.extend(terminated_text(s)?);
                out.push(0);
                Ok(())
            }
            _ => Err(mismatch("text")),
        },
        Prim::ZStringArray => match value {
            Value::TextList(items) => {
                // Each string and its NUL, then the NUL that closes the list; an empty list is no bytes.
                for item in items {
                    out.extend(terminated_text(item)?);
                    out.push(0);
                }
                if !items.is_empty() {
                    out.push(0);
                }
                Ok(())
            }
            _ => Err(mismatch("a list of text")),
        },
        Prim::String => match value {
            Value::Text(s) => {
                out.extend(text(s)?);
                Ok(())
            }
            _ => Err(mismatch("text")),
        },
        Prim::LString => match value {
            Value::Text(s) => {
                let bytes = text(s)?;
                let len =
                    u32::try_from(bytes.len()).map_err(|_| EncodeError::new("string too long"))?;
                out.extend_from_slice(&len.to_le_bytes());
                out.extend(bytes);
                Ok(())
            }
            _ => Err(mismatch("text")),
        },
        Prim::Bytes => match value {
            Value::Bytes(bytes) => {
                out.extend_from_slice(bytes);
                Ok(())
            }
            _ => Err(mismatch("bytes")),
        },
    }
}

/// Appends the bytes of `value`, a value of type `ty` in the form `decode_type` gives.
///
/// # Errors
/// [`EncodeError`] with the path of the field that cannot be written.
pub fn encode_type(
    schema: &Schema,
    ty: &TypeDef,
    value: &Value,
    out: &mut Vec<u8>,
) -> Result<(), EncodeError> {
    encode_type_mapped(schema, ty, value, out, &mut |id| id)
}

/// [`encode_type`], writing every form id through `map`: a record copied into another plugin has the master indexes
/// of its form ids rewritten.
///
/// # Errors
/// [`EncodeError`] with the path of the field that cannot be written.
pub fn encode_type_mapped(
    schema: &Schema,
    ty: &TypeDef,
    value: &Value,
    out: &mut Vec<u8>,
    map: &mut dyn FnMut(RawFormId) -> RawFormId,
) -> Result<(), EncodeError> {
    encode_inner(schema, ty, value, out, map, 0)
}

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-esm/src/encode.rs: encode_type_mapped
fn encode_inner(
    schema: &Schema,
    ty: &TypeDef,
    value: &Value,
    out: &mut Vec<u8>,
    map: &mut dyn FnMut(RawFormId) -> RawFormId,
    depth: usize,
) -> Result<(), EncodeError> {
    if depth > 2 * MAX_TYPE_DEPTH {
        return Err(EncodeError::new("types nested too deep"));
    }
    match schema.resolve(ty) {
        TypeDef::Prim(prim) => write_prim(*prim, value, out, map),
        TypeDef::FormRef(_) => write_prim(Prim::FormId, value, out, map),
        TypeDef::Named(name) => Err(EncodeError::new(format!("unknown type {name:?}"))),
        TypeDef::Union(variants) => {
            // Decoding chose by the bytes left: the first variant whose size matched, else the first without a size.
            // Encoding tries the sized variants in order and keeps the first that comes out at its own size, else the
            // fallback.
            for variant in variants.iter().filter(|variant| variant.size.is_some()) {
                let mut scratch = Vec::new();
                let fits =
                    encode_inner(schema, &variant.ty, value, &mut scratch, map, depth + 1).is_ok();
                if fits && Some(scratch.len()) == variant.size {
                    out.extend(scratch);
                    return Ok(());
                }
            }
            let fallback = variants
                .iter()
                .find(|variant| variant.size.is_none())
                .ok_or_else(|| EncodeError::new("no union variant fits the value"))?;
            encode_inner(schema, &fallback.ty, value, out, map, depth + 1)
        }
        TypeDef::Struct(fields) => {
            let Value::Struct(given) = value else {
                return Err(EncodeError::new(format!(
                    "expected a struct, got {}",
                    kind(value)
                )));
            };
            let mut ended: Option<&str> = None;
            for field in fields {
                match given.iter().find(|(name, _)| *name == field.name) {
                    Some((_, field_value)) => {
                        if let Some(gap) = ended {
                            return Err(EncodeError::new(format!(
                                "present after the absent optional field {gap}"
                            ))
                            .within(&field.name));
                        }
                        encode_inner(schema, &field.ty, field_value, out, map, depth + 1)
                            .map_err(|error| error.within(&field.name))?;
                    }
                    None if field.optional => ended = ended.or(Some(field.name.as_str())),
                    None => return Err(EncodeError::new("missing").within(&field.name)),
                }
            }
            Ok(())
        }
        TypeDef::Array { elem, count } => {
            let Value::Array(items) = value else {
                return Err(EncodeError::new(format!(
                    "expected an array, got {}",
                    kind(value)
                )));
            };
            match count {
                Count::Prefix(prim) => {
                    write_int(*prim, i128::try_from(items.len()).unwrap_or(i128::MAX), out)?;
                }
                Count::Fixed(n) if items.len() != *n => {
                    return Err(EncodeError::new(format!(
                        "{} elements where the layout has {n}",
                        items.len()
                    )));
                }
                Count::Fixed(_) | Count::Rest => {}
            }
            for (index, item) in items.iter().enumerate() {
                encode_inner(schema, elem, item, out, map, depth + 1)
                    .map_err(|error| error.within(&format!("[{index}]")))?;
            }
            Ok(())
        }
        TypeDef::Enum { base, .. } => match value {
            Value::Enum { raw, .. } => write_base(*base, i128::from(*raw), out),
            other => write_base(*base, int_of(other)?, out),
        },
        TypeDef::Flags { base, .. } => match value {
            // The decoded form keeps the whole number; the names are for reading.
            Value::Flags { value, .. } => write_base(*base, i128::from(*value), out),
            other => write_base(*base, int_of(other)?, out),
        },
    }
}

/// The bytes of a subrecord `sig` of a `rec` record holding `value`.
///
/// # Errors
/// [`EncodeError`] when the schema has no layout for the subrecord or the value does not fit it.
pub fn encode_sub(
    schema: &Schema,
    rec: [u8; 4],
    sig: [u8; 4],
    value: &Value,
) -> Result<Vec<u8>, EncodeError> {
    let Some(def) = schema.lookup(rec, sig) else {
        return Err(EncodeError::new(format!(
            "no layout for {} in {}",
            sig_text(sig),
            sig_text(rec)
        )));
    };
    let mut out = Vec::new();
    encode_type(schema, &def.ty, value, &mut out)?;
    Ok(out)
}

/// How a subrecord came back through decode and encode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoundTrip {
    /// The encoded bytes (and the trailing bytes kept) equal the subrecord's.
    Same,
    /// Not decoded (unknown or an error): nothing to encode; such bytes stay raw.
    NotDecoded,
    /// Encoding refused the value.
    Refused(String),
    /// Encoded to other bytes: the first differing offset and the encoded length.
    Differs(usize, usize),
}

/// Decodes `sub` with the schema, encodes the value and compares with the source bytes.
#[must_use]
pub fn round_trip(schema: &Schema, rec: [u8; 4], sub: &Subrecord) -> RoundTrip {
    let decoded = decode_sub(schema, rec, sub, None);
    let Some(value) = decoded
        .value
        .filter(|_| matches!(decoded.status, SubStatus::Ok | SubStatus::Trailing))
    else {
        return RoundTrip::NotDecoded;
    };
    let mut got = match encode_sub(schema, rec, sub.sig, &value) {
        Ok(bytes) => bytes,
        Err(error) => return RoundTrip::Refused(error.to_string()),
    };
    got.extend_from_slice(&decoded.trailing);
    if got == sub.data {
        RoundTrip::Same
    } else {
        let at = got
            .iter()
            .zip(&sub.data)
            .position(|(a, b)| a != b)
            .unwrap_or_else(|| got.len().min(sub.data.len()));
        RoundTrip::Differs(at, got.len())
    }
}

/// Counts of how the subrecords of records came back.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RoundTripCounts {
    /// Subrecords that came back as the same bytes.
    pub same: u64,
    /// Subrecords with nothing to encode.
    pub not_decoded: u64,
    /// Subrecords the encoder refused.
    pub refused: u64,
    /// Subrecords that encoded to other bytes.
    pub differs: u64,
    /// Records whose whole payload came back as the same bytes.
    pub records_same: u64,
    /// Records whose payload came back different, or that could not be split.
    pub records_differ: u64,
}

impl RoundTripCounts {
    /// Folds another count in.
    pub fn merge(&mut self, other: &Self) {
        self.same += other.same;
        self.not_decoded += other.not_decoded;
        self.refused += other.refused;
        self.differs += other.differs;
        self.records_same += other.records_same;
        self.records_differ += other.records_differ;
    }
}

/// Decodes every subrecord of `record`, writes each decoded one back (the bytes of one that was not decoded are kept)
/// and returns the payload that comes out. For a record that decodes exactly this is the payload it came from.
///
/// # Errors
/// A text for a record whose subrecords cannot be split, or that cannot be written.
pub fn reencode_payload(schema: &Schema, record: &Record<'_>) -> Result<Vec<u8>, String> {
    let subs = record.subrecords().map_err(|error| error.to_string())?;
    let mut out = Vec::with_capacity(subs.len());
    for sub in subs {
        let decoded = decode_sub(schema, record.header.sig, &sub, None);
        let data = match (decoded.status, &decoded.value) {
            (SubStatus::Ok | SubStatus::Trailing, Some(value)) => {
                match encode_sub(schema, record.header.sig, sub.sig, value) {
                    Ok(mut bytes) => {
                        bytes.extend_from_slice(&decoded.trailing);
                        bytes
                    }
                    Err(_) => sub.data.clone(),
                }
            }
            _ => sub.data.clone(),
        };
        out.push(Subrecord {
            sig: sub.sig,
            data,
            extended: sub.extended,
        });
    }
    write_subrecords(&out).map_err(|error| error.to_string())
}

/// Counts how the subrecords and the payload of `record` come back, adding to `into`.
pub fn count_round_trip(schema: &Schema, record: &Record<'_>, into: &mut RoundTripCounts) {
    let Ok(subs) = record.subrecords() else {
        into.records_differ += 1;
        return;
    };
    for sub in &subs {
        match round_trip(schema, record.header.sig, sub) {
            RoundTrip::Same => into.same += 1,
            RoundTrip::NotDecoded => into.not_decoded += 1,
            RoundTrip::Refused(_) => into.refused += 1,
            RoundTrip::Differs(..) => into.differs += 1,
        }
    }
    let same = match (reencode_payload(schema, record), record.payload()) {
        (Ok(again), Ok(original)) => again == *original,
        _ => false,
    };
    if same {
        into.records_same += 1;
    } else {
        into.records_differ += 1;
    }
}

#[cfg(test)]
mod tests;
