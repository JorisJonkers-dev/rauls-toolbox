// SPDX-License-Identifier: GPL-3.0-only

//! What a trait holds, and what each operator does with it.

use std::cmp::Ordering;
use std::fmt;
use std::sync::{Arc, LazyLock};

use nvdata_menu::{Operator, number};

/// The value of a trait `[documented]` (C6): a number, a text or a word of the program.
#[derive(Clone, PartialEq)]
pub enum Value {
    /// A number. A tree keeps no infinite one and nothing that is no number.
    Number(f32),
    /// A text. One that reads as a number counts as that number, and is shown as it was written.
    Text(Arc<str>),
    /// A word of the program.
    Word(Word),
}

/// A word of the program, which a file writes as an entity `[documented]` (C2).
#[derive(Clone, PartialEq)]
pub enum Word {
    /// True, which stands for the number 1 (C54).
    True,
    /// False, which stands for the number 0 (C54).
    False,
    /// Any other. It is kept by its name, and has a number only when somebody gave one.
    Other(Arc<str>, Option<f32>),
}

/// How long a text is, for a log, which must not hold the text of a game.
pub(crate) struct Length<'a>(pub &'a str);

impl fmt::Debug for Length<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} bytes", self.0.len())
    }
}

impl fmt::Debug for Value {
    /// Without the text, so that no text of a game gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(number) => write!(f, "Number({number})"),
            Self::Text(text) => write!(f, "Text({:?})", Length(text)),
            Self::Word(word) => write!(f, "Word({word:?})"),
        }
    }
}

impl fmt::Debug for Word {
    /// Without the name of a word that this crate does not know.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::True => f.write_str("True"),
            Self::False => f.write_str("False"),
            Self::Other(name, number) => write!(f, "Other({:?}, {number:?})", Length(name)),
        }
    }
}

impl Word {
    /// Its name in a file.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            Self::True => "true",
            Self::False => "false",
            Self::Other(name, _) => name,
        }
    }
}

impl From<f32> for Value {
    /// Zero for what is no number.
    fn from(number: f32) -> Self {
        Self::Number(if number.is_finite() { number } else { 0.0 })
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Text(text.into())
    }
}

impl From<bool> for Value {
    fn from(yes: bool) -> Self {
        Self::Word(if yes { Word::True } else { Word::False })
    }
}

impl Value {
    /// The standard value of most traits of the format (C6).
    pub(crate) const ZERO: Self = Self::Number(0.0);

    /// The empty text, which counts as 0 where a number is asked for: what a trait of the file's own is worth that nobody gave (C6).
    pub(crate) fn nothing() -> Self {
        static EMPTY: LazyLock<Arc<str>> = LazyLock::new(|| "".into());
        Self::Text(Arc::clone(&EMPTY))
    }

    /// The value as a number. A text counts as the number that it begins with, and as 0 when it begins with none; a
    /// word without a number counts as 0 `[hypothesis]`.
    #[must_use]
    pub fn number(&self) -> f32 {
        self.whole_number()
            .or_else(|| match self {
                Self::Text(text) => leading_number(text),
                _ => None,
            })
            .unwrap_or(0.0)
    }

    /// The value as a number, when all of it is one. An empty text is 0, as the standard value is "0 or the empty text".
    pub(crate) fn whole_number(&self) -> Option<f32> {
        match self {
            Self::Number(number) => Some(*number),
            Self::Text(text) if text.is_empty() => Some(0.0),
            Self::Text(text) => number(text),
            Self::Word(Word::True) => Some(1.0),
            Self::Word(Word::False) => Some(0.0),
            Self::Word(Word::Other(_, number)) => number.filter(|number| number.is_finite()),
        }
    }

    /// The value as a text: a number without needless digits, a word by its name.
    #[must_use]
    pub fn text(&self) -> Arc<str> {
        match self {
            Self::Number(number) if equal(*number, 0.0) => "0".into(),
            Self::Number(number) => number.to_string().into(),
            Self::Text(text) => Arc::clone(text),
            Self::Word(word) => word.name().into(),
        }
    }

    /// Whether the value means yes, for an operator that asks and for a switch that the program reads, such as
    /// `visible`.
    ///
    /// Only 0 means no `[hypothesis]` (C41): the word false is 0 and true is 1 in the files of the games (C54), and the
    /// program and scripts write 1 for yes too (C13, `specs/mcm/menu-protocol.md`). The tutorial has 2 for true and 1 for
    /// false (C22). The request `menu-screen-units` measures it.
    #[must_use]
    pub fn holds(&self) -> bool {
        match self {
            // A text that is no number and begins with none is a yes, as the name of a key is in the files of both games
            // [observed] (C63). True and false without the marks of an entity are a slip of the hand with one meaning
            // [hypothesis].
            Self::Text(text) if !text.is_empty() && leading_number(text).is_none() => {
                !text.eq_ignore_ascii_case("false")
            }
            _ => !equal(self.number(), 0.0),
        }
    }

    /// Whether two values are equal: as numbers when both are, else by what they say.
    fn same(&self, other: &Self) -> bool {
        match (self.whole_number(), other.whole_number()) {
            (Some(one), Some(two)) => equal(one, two),
            _ => self.text() == other.text(),
        }
    }
}

/// Whether two numbers are the same one.
pub(crate) fn equal(one: f32, two: f32) -> bool {
    one.partial_cmp(&two) == Some(Ordering::Equal)
}

/// The number that a text begins with, for a value such as `10 px`.
fn leading_number(text: &str) -> Option<f32> {
    let digits = text
        .char_indices()
        .take_while(|(at, letter)| {
            letter.is_ascii_digit() || *letter == '.' || (*at == 0 && matches!(letter, '-' | '+'))
        })
        .count();
    // One mark too many, such as the dot at the end of a sentence, does not spoil the digits before it.
    (0..=digits.min(40))
        .rev()
        .find_map(|end| number(&text[..end]))
}

/// What an operator makes of the value so far, or nothing when the step has no effect: when there is nothing to work
/// with, or when the result would be no number, as after a division by zero. What the original does then is not
/// published; leaving the step out loses the least `[hypothesis]`.
///
/// `with` is the content of the operator. `chance` gives a number from 0 up to and without 1.
pub(crate) fn apply(
    operator: Operator,
    so_far: &Value,
    with: Option<&Value>,
    chance: impl FnOnce() -> f32,
) -> Option<Value> {
    let number = |work: fn(f32, f32) -> f32| {
        let result = work(so_far.number(), with?.number());
        result.is_finite().then_some(Value::Number(result))
    };
    let alone = |work: fn(f32) -> f32| Some(Value::Number(work(so_far.number())));
    // A question always has an answer: what is not there is worth 0 (C6).
    let nothing = Value::ZERO;
    let value = with.unwrap_or(&nothing);
    let compare = |holds: fn(Ordering) -> bool| {
        let order = so_far.number().partial_cmp(&value.number());
        Some(Value::from(order.is_some_and(holds)))
    };
    match operator {
        Operator::Copy => with.cloned(),
        Operator::Add => number(|a, b| a + b),
        Operator::Sub => number(|a, b| a - b),
        Operator::Mul | Operator::Mult => number(|a, b| a * b),
        Operator::Div => number(|a, b| a / b),
        Operator::Mod => number(|a, b| a % b),
        // What is written behind them says nothing [hypothesis]. One that comes first has its content as the value so far (C75).
        Operator::Floor => alone(f32::floor),
        Operator::Ceil => alone(f32::ceil),
        Operator::Round => alone(f32::round),
        Operator::Abs => alone(f32::abs),
        Operator::Rand => with.map(|most| Value::Number(most.number() * chance())),
        Operator::Min => number(f32::min),
        Operator::Max => number(f32::max),
        Operator::Lt => compare(Ordering::is_lt),
        Operator::Lte => compare(Ordering::is_le),
        Operator::Gt => compare(Ordering::is_gt),
        Operator::Gte => compare(Ordering::is_ge),
        Operator::Eq => Some(so_far.same(value).into()),
        Operator::Neq => Some((!so_far.same(value)).into()),
        Operator::And => Some((so_far.holds() && value.holds()).into()),
        Operator::Or => Some((so_far.holds() || value.holds()).into()),
        // The tutorial gives it a content like the others. Without one it turns the value so far around [hypothesis].
        Operator::Not => Some((!with.unwrap_or(so_far).holds()).into()),
        // These two take a step back and are done where the steps are.
        Operator::OnlyIf | Operator::OnlyIfNot => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Value, Word, apply};
    use nvdata_menu::Operator;

    fn of(operator: Operator, so_far: impl Into<Value>, with: impl Into<Value>) -> Value {
        let so_far = so_far.into();
        apply(operator, &so_far, Some(&with.into()), || 0.5).unwrap_or(so_far)
    }

    #[test]
    fn every_operator_does_what_its_name_says() {
        for (operator, so_far, with, is) in [
            (Operator::Copy, 7.0, 3.0, 3.0),
            (Operator::Add, 7.0, 3.0, 10.0),
            (Operator::Sub, 7.0, 3.0, 4.0),
            (Operator::Mul, 7.0, 3.0, 21.0),
            (Operator::Div, 7.0, 2.0, 3.5),
            (Operator::Mod, 7.0, 3.0, 1.0),
            (Operator::Mod, -7.0, 3.0, -1.0),
            (Operator::Rand, 7.0, 3.0, 1.5),
            (Operator::Min, 7.0, 3.0, 3.0),
            (Operator::Max, 7.0, 3.0, 7.0),
        ] {
            assert_eq!(
                of(operator, so_far, with),
                Value::Number(is),
                "{operator:?}"
            );
        }
        for (operator, below, same, above) in [
            (Operator::Lt, true, false, false),
            (Operator::Lte, true, true, false),
            (Operator::Gt, false, false, true),
            (Operator::Gte, false, true, true),
            (Operator::Eq, false, true, false),
            (Operator::Neq, true, false, true),
        ] {
            assert_eq!(of(operator, 1.0, 2.0), below.into(), "{operator:?}");
            assert_eq!(of(operator, 2.0, 2.0), same.into(), "{operator:?}");
            assert_eq!(of(operator, 3.0, 2.0), above.into(), "{operator:?}");
        }
    }

    #[test]
    fn a_join_asks_both_values() {
        for (one, two) in [(true, true), (true, false), (false, true), (false, false)] {
            assert_eq!(of(Operator::And, one, two), (one && two).into());
            assert_eq!(of(Operator::Or, one, two), (one || two).into());
        }
        assert_eq!(of(Operator::And, 1.0, "2"), true.into());
        assert_eq!(of(Operator::And, 1.0, 0.0), false.into());
        assert_eq!(of(Operator::Not, 5.0, true), false.into());
        assert_eq!(of(Operator::Not, 5.0, false), true.into());
        assert_eq!(
            apply(Operator::Not, &true.into(), None, || 0.0),
            Some(false.into())
        );
    }

    #[test]
    fn a_step_without_a_result_is_left_out() {
        for operator in [Operator::Div, Operator::Mod] {
            let result = apply(operator, &7.0.into(), Some(&0.0.into()), || 0.0);
            assert_eq!(result, None);
        }
        let large = Value::Number(f32::MAX);
        assert_eq!(apply(Operator::Mul, &large, Some(&large), || 0.0), None);
        // A chance is below 1 and no value counts as an infinite number, so `rand` always has a result.
        let word = Value::Word(Word::Other("far".into(), Some(f32::INFINITY)));
        for (most, is) in [(large, f32::MAX * 0.5), (word, 0.0), ("1e99".into(), 0.5)] {
            let result = apply(Operator::Rand, &7.0.into(), Some(&most), || 0.5);
            assert_eq!(result, Some(Value::Number(is)));
        }
        for operator in [Operator::Copy, Operator::Add, Operator::Mul, Operator::Rand] {
            assert_eq!(apply(operator, &7.0.into(), None, || 0.0), None);
        }
        assert_eq!(
            apply(Operator::Eq, &0.0.into(), None, || 0.0),
            Some(true.into())
        );
    }

    #[test]
    fn a_text_counts_as_the_number_that_it_begins_with() {
        for (text, is) in [
            ("007", 7.0),
            ("10 px", 10.0),
            ("-2.5;", -2.5),
            ("5..", 5.0),
            ("made up", 0.0),
            ("", 0.0),
            ("-", 0.0),
            ("\u{e9}5", 0.0),
        ] {
            let number = Value::Number(Value::from(text).number());
            assert_eq!(number, Value::Number(is), "{text}");
        }
        assert_eq!(&*Value::from("007").text(), "007");
        assert_eq!(&*Value::Number(-0.0).text(), "0");
        assert_eq!(&*Value::Number(1.5).text(), "1.5");
        assert_eq!(Value::from(f32::NAN), Value::Number(0.0));
    }

    #[test]
    fn values_are_equal_as_numbers_or_by_what_they_say() {
        let left = Value::Word(Word::Other("left".into(), None));
        let five = Value::Word(Word::Other("five".into(), Some(5.0)));
        let equal = |one: &Value, two: &Value| one.same(two) && two.same(one);
        assert!(equal(&"1.0".into(), &1.0.into()));
        assert!(equal(&"".into(), &0.0.into()));
        assert!(equal(&true.into(), &1.0.into()));
        assert!(equal(&false.into(), &0.0.into()));
        assert!(equal(&five, &5.0.into()));
        assert!(equal(&left, &left.clone()));
        assert!(!equal(&left, &0.0.into()));
        assert!(!equal(&"3 of 5".into(), &"3 of 6".into()));
    }

    #[test]
    fn every_number_but_zero_means_yes_and_the_word_false_means_no() {
        for (value, yes) in [
            (Value::Number(1.0), true),
            (Value::Number(2.0), true),
            (Value::Number(-0.5), true),
            (Value::Number(0.0), false),
            (true.into(), true),
            (false.into(), false),
            ("True".into(), true),
            ("false".into(), false),
            ("0".into(), false),
            ("".into(), false),
            // The name of a key.
            ("E".into(), true),
            ("Left mouse".into(), true),
            ("0.0 of 5".into(), false),
            (Value::Word(Word::Other("left".into(), None)), false),
        ] {
            assert_eq!(value.holds(), yes, "{value:?}");
        }
    }
}
