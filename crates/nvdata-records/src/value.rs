// SPDX-License-Identifier: GPL-3.0-only

//! The typed value of a decoded subrecord.

use nvdata_resolve::RawFormId;

/// What a layout makes of the bytes of a subrecord.
///
/// A form id stays as the file stores it ([`RawFormId`]); a caller resolves it with a `MasterMap` of
/// `nvdata-resolve`. Floats keep their bits, so a NaN comes back as the bytes it came from.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// An unsigned integer of any width up to 64 bits.
    Unsigned(u64),
    /// A signed integer of any width up to 64 bits.
    Signed(i64),
    /// A 32-bit float.
    Float32(f32),
    /// A 64-bit float.
    Float64(f64),
    /// A form id as the file stores it.
    FormId(RawFormId),
    /// A string (Windows-1252 text).
    Text(String),
    /// A list of strings.
    TextList(Vec<String>),
    /// Opaque bytes.
    Bytes(Vec<u8>),
    /// Named fields in layout order.
    Struct(Vec<(String, Value)>),
    /// Elements in order.
    Array(Vec<Value>),
    /// An enum: the number as read and the name the layout gives it, if any.
    Enum {
        /// The number as read (a 64-bit base is read as signed).
        raw: i64,
        /// The name of that number, when the layout has one.
        name: Option<String>,
    },
    /// Flags: the whole number, the names of its named set bits and the set bits that have no name.
    Flags {
        /// The number as read.
        value: u64,
        /// Names of the named bits that are set, in bit order.
        set: Vec<String>,
        /// The set bits that have no name.
        unknown_bits: u64,
    },
}

impl Value {
    /// The field of a struct value by name.
    #[must_use]
    pub fn field(&self, name: &str) -> Option<&Value> {
        match self {
            Self::Struct(fields) => fields
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    /// Every form id inside the value, in order.
    pub fn form_ids(&self, into: &mut Vec<RawFormId>) {
        match self {
            Self::FormId(id) => into.push(*id),
            Self::Struct(fields) => fields.iter().for_each(|(_, value)| value.form_ids(into)),
            Self::Array(items) => items.iter().for_each(|value| value.form_ids(into)),
            _ => {}
        }
    }
}
