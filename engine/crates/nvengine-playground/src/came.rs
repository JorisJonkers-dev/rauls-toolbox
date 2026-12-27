// SPDX-License-Identifier: GPL-3.0-only

//! What came out, with what a test says about it when it is something else.

use std::fmt;

use nvengine_modsdk::guest::{FormId, Value};

/// A value that a test asked for. It remembers what was asked and at which tick, so that a test which fails says so.
///
/// ```should_panic
/// # use nvengine_playground::Playground;
/// let mut w = Playground::without_mod();
/// let lamp = w.place("lamp", &[("radius", 100.0)]);
/// w.call("GetRadius", &[lamp.into()]).equals(337.5);
/// ```
#[derive(Clone)]
pub struct Came {
    /// The question.
    pub(crate) asked: String,
    /// The last tick that was made then.
    pub(crate) tick: u64,
    /// The answer.
    pub(crate) value: Value,
    /// The words for the answer, when it is a thing.
    pub(crate) thing: Option<String>,
    /// What the mod and the game said until then.
    pub(crate) said: String,
}

impl Came {
    /// The value itself.
    #[must_use]
    pub const fn value(&self) -> &Value {
        &self.value
    }

    /// The thing, for a function that gives one.
    ///
    /// # Panics
    ///
    /// Panics when something else came out.
    #[must_use]
    #[track_caller]
    pub fn thing(&self) -> FormId {
        match self.value {
            Value::Form(form) => form,
            _ => panic!("{self:?}\nexpected: a thing{}", self.said),
        }
    }

    /// Ends the test when something else came out. A whole number is the same as one with a fraction of the same size.
    ///
    /// # Panics
    ///
    /// Panics with the question, the tick, what came out, what was expected, and what the mod said until then. The line
    /// before it is that of the test.
    #[track_caller]
    pub fn equals(&self, expected: impl Into<Value>) {
        if let Err(why) = self.is(&expected.into()) {
            panic!("{why}");
        }
    }

    /// The same without the end of the test: why this is something else.
    pub(crate) fn is(&self, expected: &Value) -> Result<(), String> {
        if is_same(&self.value, expected) {
            return Ok(());
        }
        let (wanted, said) = (in_words(expected), &self.said);
        Err(format!("{self:?}\nexpected: {wanted}{said}"))
    }
}

/// For `assert_eq!`, which compares the types too.
impl PartialEq<Value> for Came {
    fn eq(&self, expected: &Value) -> bool {
        self.value == *expected
    }
}

impl fmt::Debug for Came {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = in_words(&self.value);
        let value = self.thing.as_ref().unwrap_or(&value);
        write!(f, "tick {}: {}\ncame out: {value}", self.tick, self.asked)
    }
}

/// Languages without a type for whole numbers write the same number for both.
pub fn is_same(one: &Value, other: &Value) -> bool {
    match (one, other) {
        (Value::Int(int), Value::Float(float)) | (Value::Float(float), Value::Int(int)) => {
            #[expect(
                clippy::cast_precision_loss,
                clippy::float_cmp,
                reason = "a test names small numbers, and exactly the one that has to come out"
            )]
            let same = *int as f64 == *float;
            same
        }
        _ => one == other,
    }
}

/// A value as an author would write it.
pub fn in_words(value: &Value) -> String {
    match value {
        Value::Nothing => "nothing".to_owned(),
        Value::Int(int) => int.to_string(),
        // With the point, also when there is nothing behind it.
        Value::Float(float) => format!("{float:?}"),
        Value::Text(text) => format!("{text:?}"),
        Value::Form(form) => format!("the form {form}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_number_is_the_same_with_and_without_a_fraction_and_a_text_is_no_number() {
        assert!(is_same(&Value::Int(3), &Value::Float(3.0)));
        assert!(is_same(&Value::Float(3.0), &Value::Int(3)));
        assert!(!is_same(&Value::Int(3), &Value::Float(3.5)));
        assert!(!is_same(&Value::Int(3), &"3".into()));
        assert!(is_same(&Value::Nothing, &Value::Nothing));
    }

    #[test]
    fn a_value_is_written_as_an_author_would() {
        let values = [Value::Nothing, 3.into(), 337.0.into(), "a \"b\"".into()];
        assert_eq!(
            values.map(|value| in_words(&value)),
            ["nothing", "3", "337.0", "\"a \\\"b\\\"\""]
        );
        assert_eq!(in_words(&FormId(0x801).into()), "the form 00000801");
    }
}
