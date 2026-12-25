// SPDX-License-Identifier: GPL-3.0-only

//! The values a script function takes and returns.

use nvdata_resolve::FormId;
use nvdata_script::ValueType;

use crate::CallError;

/// One value. The set follows [`ValueType`] and grows with it.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A whole number.
    Int(i64),
    /// A number with a fraction.
    Float(f64),
    /// Text.
    Text(String),
    /// A form, or none where a variable holds no form.
    Form(Option<FormId>),
    /// Nothing.
    Nothing,
}

impl Value {
    /// The type of the value.
    #[must_use]
    pub fn ty(&self) -> ValueType {
        match self {
            Self::Int(_) => ValueType::Int,
            Self::Float(_) => ValueType::Float,
            Self::Text(_) => ValueType::Text,
            Self::Form(_) => ValueType::Form,
            Self::Nothing => ValueType::Nothing,
        }
    }

    /// The number, when the value is a whole number.
    #[must_use]
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Self::Int(number) => Some(*number),
            _ => None,
        }
    }
}

/// The form in this place of the arguments, for a body that cannot do without it. `what` says what it should be.
///
/// # Errors
///
/// Returns [`CallError::Failed`] when the script gives none, such as a variable that holds nothing.
pub fn form_at(args: &[Value], at: usize, what: &str) -> Result<FormId, CallError> {
    match args.get(at) {
        Some(Value::Form(Some(form))) => Ok(*form),
        _ => Err(CallError::Failed(format!("the script names no {what}"))),
    }
}

/// The whole number in this place of the arguments, or nothing when the script leaves it out.
#[must_use]
pub fn int_at(args: &[Value], at: usize) -> Option<i64> {
    args.get(at).and_then(Value::as_int)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_knows_its_type() {
        assert_eq!(Value::Int(1).ty(), ValueType::Int);
        assert_eq!(Value::Float(1.5).ty(), ValueType::Float);
        assert_eq!(Value::Text("a".to_owned()).ty(), ValueType::Text);
        assert_eq!(Value::Form(None).ty(), ValueType::Form);
        assert_eq!(Value::Nothing.ty(), ValueType::Nothing);
        assert_eq!(Value::Int(7).as_int(), Some(7));
        assert_eq!(Value::Nothing.as_int(), None);
    }

    #[test]
    fn a_body_that_needs_a_form_is_told_when_there_is_none() {
        let form = FormId::from_parts(0, 7).unwrap();
        let args = [Value::Form(Some(form)), Value::Form(None), Value::Int(3)];
        assert_eq!(form_at(&args, 0, "quest"), Ok(form));
        for at in [1, 2, 3] {
            let refused = form_at(&args, at, "quest").unwrap_err();
            assert_eq!(refused.to_string(), "the script names no quest");
        }
        assert_eq!([0, 2, 3].map(|at| int_at(&args, at)), [None, Some(3), None]);
    }
}
