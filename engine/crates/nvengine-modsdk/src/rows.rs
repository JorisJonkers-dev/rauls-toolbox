// SPDX-License-Identifier: GPL-3.0-only

//! A function for each row of the function table that a mod can call.
//!
//! They are made from the table when this crate is built. The type of what a function gives says
//! what the row does: one that reads gives its value, and one that writes gives a [`Ticket`].
//!
//! Where a row takes a form, it is a [`FormId`]. One that the function can do without is an `Option`, and
//! so is one that a function gives.

use crate::guest::{Engine, FormId, Reply, Ticket, Value};

/// A value as the type that a row says it has.
trait Is: Sized {
    fn of(value: Value) -> Option<Self>;
}

impl Is for i64 {
    fn of(value: Value) -> Option<Self> {
        match value {
            Value::Int(int) => Some(int),
            _ => None,
        }
    }
}

impl Is for f64 {
    fn of(value: Value) -> Option<Self> {
        match value {
            Value::Float(float) => Some(float),
            _ => None,
        }
    }
}

impl Is for String {
    fn of(value: Value) -> Option<Self> {
        match value {
            Value::Text(text) => Some(text),
            _ => None,
        }
    }
}

/// A row that gives a form can have none to give.
impl Is for Option<FormId> {
    fn of(value: Value) -> Option<Self> {
        match value {
            Value::Form(form) => Some(Some(form)),
            Value::Nothing => Some(None),
            _ => None,
        }
    }
}

fn read<T: Is>(
    engine: &mut dyn Engine,
    row: &str,
    always: Vec<Value>,
    maybe: &[Option<Value>],
) -> Result<T, String> {
    let value = match call(engine, row, always, maybe)? {
        Reply::Value(value) => T::of(value),
        Reply::Ticket(_) => None,
    };
    value.ok_or_else(|| another(row))
}

fn write(
    engine: &mut dyn Engine,
    row: &str,
    always: Vec<Value>,
    maybe: &[Option<Value>],
) -> Result<Ticket, String> {
    match call(engine, row, always, maybe)? {
        Reply::Ticket(ticket) => Ok(ticket),
        Reply::Value(_) => Err(another(row)),
    }
}

fn another(row: &str) -> String {
    format!("this engine has another `{row}` than the one that the mod was built for")
}

/// Calls the row with this name. The arguments that may be left out are the last ones, and none can
/// come after one that is left out.
fn call(
    engine: &mut dyn Engine,
    row: &str,
    mut arguments: Vec<Value>,
    maybe: &[Option<Value>],
) -> Result<Reply, String> {
    let given = maybe.iter().take_while(|value| value.is_some()).count();
    if maybe[given..].iter().any(Option::is_some) {
        return Err(format!(
            "an argument of `{row}` is left out before another one"
        ));
    }
    arguments.extend(maybe.iter().flatten().cloned());
    let number = engine.function_number(row);
    let number = number.ok_or_else(|| format!("this engine has no `{row}`"))?;
    engine.call(number, &arguments)
}

include!(concat!(env!("OUT_DIR"), "/rows.rs"));

#[cfg(test)]
mod tests;
