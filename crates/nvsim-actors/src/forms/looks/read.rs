// SPDX-License-Identifier: GPL-3.0-only

//! What the forms of a look read in the same way.

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{FormError, FormRecord};

/// The folders that the paths in a record count from. `[hypothesis]`, claim C16.
const MODELS: &str = "meshes";
const TEXTURES: &str = "textures";

/// The path of a model, when the subrecord names one.
pub fn model(record: &FormRecord<'_>, name: [u8; 4]) -> Result<Option<Arc<str>>, FormError> {
    Ok(model_of(record.value(name)?.as_ref()))
}

/// The path of a texture, when the subrecord names one.
pub fn texture(record: &FormRecord<'_>, name: [u8; 4]) -> Result<Option<Arc<str>>, FormError> {
    Ok(texture_of(record.value(name)?.as_ref()))
}

pub fn model_of(value: Option<&Value>) -> Option<Arc<str>> {
    path(MODELS, value)
}

pub fn texture_of(value: Option<&Value>) -> Option<Arc<str>> {
    path(TEXTURES, value)
}

fn path(folder: &str, value: Option<&Value>) -> Option<Arc<str>> {
    match value {
        Some(Value::Text(path)) if !path.is_empty() => Some(format!("{folder}\\{path}").into()),
        _ => None,
    }
}

/// The form that a subrecord names. One of a plugin that is not there is nobody: whoever has a hair of a missing plugin has
/// a look all the same.
pub fn form(record: &FormRecord<'_>, name: [u8; 4]) -> Result<Option<FormId>, FormError> {
    let value = record.value(name)?;
    Ok(value.and_then(|value| found(record, name, &value)))
}

/// The forms of every subrecord with this name.
pub fn forms(record: &FormRecord<'_>, name: [u8; 4]) -> Result<Vec<FormId>, FormError> {
    let mut all = Vec::new();
    for subrecord in record.subrecords().iter().filter(|sub| sub.sig == name) {
        all.extend(found(record, name, &record.decode(subrecord)?));
    }
    Ok(all)
}

pub fn found(record: &FormRecord<'_>, name: [u8; 4], value: &Value) -> Option<FormId> {
    record.form_id(name, value).ok().flatten()
}

/// The bits of a field of marks.
pub fn marks(value: Option<&Value>) -> u64 {
    match value {
        Some(Value::Flags { value, .. } | Value::Unsigned(value)) => *value,
        _ => 0,
    }
}

/// A number with a fraction. One that is infinite or no number at all is none.
pub fn number(value: Option<&Value>) -> Option<f32> {
    match value {
        Some(Value::Float32(number)) if number.is_finite() => Some(*number),
        _ => None,
    }
}
