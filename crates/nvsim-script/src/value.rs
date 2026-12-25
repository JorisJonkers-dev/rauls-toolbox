// SPDX-License-Identifier: GPL-3.0-only

//! The values a script function takes and returns.

use nvdata_resolve::FormId;
use nvdata_script::ValueType;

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
}
