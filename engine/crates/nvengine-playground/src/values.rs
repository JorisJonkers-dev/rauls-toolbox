// SPDX-License-Identifier: GPL-3.0-only

//! The values of the SDK, which a test and a mod have, as those of the engine, and back.

use nvdata_resolve::FormId;
use nvengine_codemod::{BadValue, form};
use nvengine_modsdk::guest;
use nvsim_script::Value;

pub fn to_guest(value: Value) -> guest::Value {
    match value {
        Value::Form(None) | Value::Nothing => guest::Value::Nothing,
        Value::Form(Some(form)) => guest::Value::Form(to_guest_form(form)),
        Value::Int(int) => guest::Value::Int(int),
        Value::Float(float) => guest::Value::Float(float),
        Value::Text(text) => guest::Value::Text(text),
    }
}

pub fn to_guest_form(form: FormId) -> guest::FormId {
    guest::FormId(form.as_u64())
}

pub fn to_host(value: guest::Value) -> Result<Value, BadValue> {
    Ok(match value {
        guest::Value::Nothing => Value::Nothing,
        guest::Value::Int(int) => Value::Int(int),
        guest::Value::Float(float) => Value::Float(float),
        guest::Value::Text(text) => Value::Text(text),
        guest::Value::Form(guest::FormId(number)) => Value::Form(Some(form(number)?)),
    })
}
