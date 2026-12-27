// SPDX-License-Identifier: GPL-3.0-only

//! What may cross the border between a mod and the engine, in both directions.

use std::fmt;

use nvdata_resolve::FormId;
use nvdata_script::{Function, ValueType};
use nvsim_script::{CallError, Value};

/// The longest text that crosses the border, in bytes. It is far more than a message holds, and a
/// mod cannot fill the memory of the engine with the texts it sends.
pub const MOST_TEXT_BYTES: usize = 64 * 1024;

/// A value that does not cross the border.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadValue {
    /// It is no number. Two machines can disagree on what follows from it.
    NotANumber,
    /// It is a text longer than [`MOST_TEXT_BYTES`].
    TooLong,
    /// It has another type than its row, or than the value it takes the place of.
    WrongType {
        /// The type that belongs there.
        expected: ValueType,
        /// The type of the value.
        found: ValueType,
    },
    /// It is a form with this number, and there is none: it is gone, or the mod made the number up.
    NoForm(u64),
}

impl fmt::Display for BadValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotANumber => f.write_str("a value is not a number (NaN)"),
            Self::TooLong => write!(f, "a text is longer than {MOST_TEXT_BYTES} bytes"),
            Self::WrongType { expected, found } => {
                write!(f, "a value is {found:?} and should be {expected:?}")
            }
            Self::NoForm(number) => write!(f, "there is no form with the id {number:08X}"),
        }
    }
}

/// The form with this number, as a program hands it in. Whether it is there is for the host to see.
///
/// # Errors
///
/// Returns [`BadValue::NoForm`] for a number that no form can have.
pub fn form(number: u64) -> Result<FormId, BadValue> {
    FormId::from_u64(number).map_err(|_| BadValue::NoForm(number))
}

/// The value as it is on the other side: `-0.0` becomes `0.0`, so that no machine can tell the two
/// apart.
pub fn cross(value: Value) -> Result<Value, BadValue> {
    match value {
        Value::Float(number) if number.is_nan() => Err(BadValue::NotANumber),
        // Adding 0.0 changes no other number.
        Value::Float(number) => Ok(Value::Float(number + 0.0)),
        Value::Text(text) if text.len() > MOST_TEXT_BYTES => Err(BadValue::TooLong),
        value => Ok(value),
    }
}

/// The value as it is on the other side, when it has this type. Every value has the type `any`.
pub fn cross_as(expected: ValueType, value: Value) -> Result<Value, BadValue> {
    let found = value.ty();
    if expected == ValueType::Any || found == expected {
        cross(value)
    } else {
        Err(BadValue::WrongType { expected, found })
    }
}

/// All of the values as they are on the other side.
pub fn cross_all(values: impl IntoIterator<Item = Value>) -> Result<Vec<Value>, BadValue> {
    values.into_iter().map(cross).collect()
}

/// Whether the arguments fit the row, in number and type.
///
/// The function table of the simulation checks its own calls in the same way. A mod is checked here
/// too, because a call that writes, and one of a function of a mod, never gets there.
pub fn check_args(row: &Function, args: &[Value]) -> Result<(), CallError> {
    let rest = row.rest.as_ref().map_or(0, |rest| rest.most);
    let allowed = (row.required_params(), row.params.len() + rest);
    if args.len() < allowed.0 || args.len() > allowed.1 {
        return Err(CallError::ArgumentCount {
            function: row.name.clone(),
            allowed,
            found: args.len(),
        });
    }
    let more = row
        .rest
        .iter()
        .flat_map(|rest| std::iter::repeat_n((&rest.name, rest.ty), rest.most));
    let params = row.params.iter().map(|param| (&param.name, param.ty));
    let wrong = params
        .chain(more)
        .zip(args)
        .find(|((_, ty), arg)| *ty != ValueType::Any && arg.ty() != *ty);
    match wrong {
        Some(((name, expected), arg)) => Err(CallError::ArgumentType {
            function: row.name.clone(),
            param: name.clone(),
            expected,
            found: arg.ty(),
        }),
        None => Ok(()),
    }
}

/// The empty value of a type, which a caller gets when a mod gives none.
pub fn empty(ty: ValueType) -> Value {
    match ty {
        ValueType::Int => Value::Int(0),
        ValueType::Float => Value::Float(0.0),
        ValueType::Text => Value::Text(String::new()),
        ValueType::Form => Value::Form(None),
        // No function of a mod can return anything else.
        _ => Value::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::parse_manifest;
    use crate::manifest::tests::with;

    #[test]
    fn nan_is_refused_and_the_negative_zero_becomes_the_other() {
        assert_eq!(cross(Value::Float(f64::NAN)), Err(BadValue::NotANumber));
        assert_eq!(cross(Value::Float(-f64::NAN)), Err(BadValue::NotANumber));
        let Ok(Value::Float(zero)) = cross(Value::Float(-0.0)) else {
            panic!("a number")
        };
        assert!(zero.is_sign_positive());
        for number in [1.5, -1.5, f64::MIN_POSITIVE, f64::INFINITY, -f64::MAX] {
            assert_eq!(cross(Value::Float(number)), Ok(Value::Float(number)));
        }
        let some = [Value::Int(1), Value::Float(f64::NAN)];
        assert_eq!(cross_all(some), Err(BadValue::NotANumber));
    }

    #[test]
    fn a_long_text_and_a_value_of_another_type_are_refused() {
        let text = |bytes| Value::Text("x".repeat(bytes));
        assert_eq!(cross(text(MOST_TEXT_BYTES)), Ok(text(MOST_TEXT_BYTES)));
        assert_eq!(cross(text(MOST_TEXT_BYTES + 1)), Err(BadValue::TooLong));
        assert_eq!(cross_as(ValueType::Int, Value::Int(3)), Ok(Value::Int(3)));
        let wrong = cross_as(ValueType::Int, Value::Nothing).unwrap_err();
        assert_eq!(wrong.to_string(), "a value is Nothing and should be Int");
    }

    #[test]
    fn a_number_that_is_too_large_for_a_form_is_none() {
        let largest = FormId::MAX.as_u64();
        assert_eq!(form(largest), Ok(FormId::MAX));
        for number in [largest + 1, u64::MAX] {
            assert_eq!(form(number), Err(BadValue::NoForm(number)));
        }
        let words = BadValue::NoForm(0x99).to_string();
        assert_eq!(words, "there is no form with the id 00000099");
    }

    #[test]
    fn arguments_are_counted_and_have_the_types_of_the_row() {
        let more = "[[function]]\nname = \"Add\"\nsummary = \"\"\nreturns = \"int\"\nparams = [\n\
                    { name = \"to\", type = \"int\" },\n\
                    { name = \"note\", type = \"text\", optional = true },\n]\n";
        let manifest = parse_manifest(&with(more)).unwrap();
        let add = &manifest.functions[0];
        let words = |args: &[Value]| check_args(add, args).map_err(|error| error.to_string());
        let note = Value::Text("a".to_owned());
        assert_eq!(words(&[Value::Int(1)]), Ok(()));
        assert_eq!(words(&[Value::Int(1), note.clone()]), Ok(()));
        for (args, error) in [
            (vec![], "`made-up-mod:Add` takes 1 to 2 arguments, not 0"),
            (
                vec![Value::Nothing; 3],
                "`made-up-mod:Add` takes 1 to 2 arguments, not 3",
            ),
            (vec![note], "`made-up-mod:Add`: `to` is Int, not Text"),
        ] {
            assert_eq!(words(&args), Err(error.to_owned()));
        }
    }

    #[test]
    fn the_empty_value_has_the_type_it_stands_for() {
        use ValueType::{Float, Form, Int, Nothing, Text};
        for ty in [Int, Float, Text, Form, Nothing] {
            assert_eq!(empty(ty).ty(), ty);
        }
    }
}
