// SPDX-License-Identifier: GPL-3.0-only

//! What the forms of this crate read out of their records.

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{FormError, FormRecord};

/// The name of a subrecord.
pub(crate) type Name = [u8; 4];

pub(crate) fn wrong(subrecord: Name, reason: impl Into<String>) -> FormError {
    let reason = reason.into();
    FormError::Value { subrecord, reason }
}

/// The path in this subrecord. One that is empty names no file.
pub(crate) fn path(record: &FormRecord<'_>, name: Name) -> Result<Option<Arc<str>>, FormError> {
    Ok(match record.value(name)? {
        Some(Value::Text(path)) if !path.is_empty() => Some(path.into()),
        _ => None,
    })
}

/// The form that this subrecord names, when it is there and names one.
pub(crate) fn form(record: &FormRecord<'_>, name: Name) -> Result<Option<FormId>, FormError> {
    let value = record.value(name)?;
    let form = value.map(|value| record.form_id(name, &value)).transpose();
    form.map(Option::flatten)
}

/// The things of a subrecord that holds a list. A record that has none has an empty list.
pub(crate) fn items(value: Option<Value>) -> Vec<Value> {
    match value {
        Some(Value::Array(items)) => items,
        _ => Vec::new(),
    }
}

/// The form that a field of `value` names.
pub(crate) fn form_in(
    record: &FormRecord<'_>,
    name: Name,
    value: &Value,
    field: &str,
) -> Result<Option<FormId>, FormError> {
    let form = value.field(field).map(|form| record.form_id(name, form));
    form.transpose().map(Option::flatten)
}

/// A whole number of `value`: the field with this name.
pub(crate) fn whole(name: Name, value: &Value, field: &str) -> Result<i64, FormError> {
    let number = match value.field(field) {
        Some(Value::Unsigned(number) | Value::Flags { value: number, .. }) => {
            i64::try_from(*number).ok()
        }
        Some(Value::Signed(number) | Value::Enum { raw: number, .. }) => Some(*number),
        _ => None,
    };
    number.ok_or_else(|| wrong(name, format!("has no number for {field}")))
}

/// A field that is one byte.
pub(crate) fn byte(name: Name, value: &Value, field: &str) -> Result<u8, FormError> {
    let number = whole(name, value, field)?;
    u8::try_from(number).map_err(|_| wrong(name, format!("has a {field} of {number}")))
}

/// A field with a fraction, which has to be a number.
pub(crate) fn fraction(name: Name, value: &Value, field: &str) -> Result<f32, FormError> {
    match value.field(field) {
        Some(Value::Float32(number)) if number.is_finite() => Ok(*number),
        _ => Err(wrong(name, format!("has no number for {field}"))),
    }
}
