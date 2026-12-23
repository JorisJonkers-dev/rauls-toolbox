// SPDX-License-Identifier: GPL-3.0-only

//! The query language for run logs.
//!
//! A [`LogQuery`] is parsed once from text and then asked about one record at a time:
//!
//! ```
//! use nvdiag_contract::log::{Level, LogRecord};
//! use nvdiag_core::query::LogQuery;
//!
//! let query = LogQuery::parse(r#"level >= warn and mod = "better-doors""#).unwrap();
//! let mut record = LogRecord::new("2026-01-01T00:00:00Z", Level::Error, "nvsim", "stuck");
//! assert!(!query.matches(&record));
//! record.common.mod_id = Some("better-doors".to_owned());
//! assert!(query.matches(&record));
//! ```
//!
//! | Form | Example |
//! | --- | --- |
//! | Compare: `=`, `!=`, `<`, `<=`, `>`, `>=` | `level >= warn`, `fields.spent_us > 300` |
//! | Below a target | `target: nvsim_script` |
//! | Range, both ends included | `tick in 88000..88200` |
//! | Pattern, found anywhere | `msg ~ "budget"` |
//! | Present | `has peer` |
//! | Combine | `and`, `or`, `not`, parentheses |
//!
//! `and` binds tighter than `or`. Comparing a key that the record lacks is false, whatever the
//! operator, and so is comparing values of different types. So `mod != "a"` finds the records of
//! other mods, and `not mod = "a"` also finds those without a mod.
//!
//! A field with an unusual name is written in quotes: `fields."cpu/ms"`.

mod parse;
mod time;

use std::cmp::Ordering;

use nvdiag_contract::log::{Level, LogRecord};
use regex::Regex;
use serde_json::{Number, Value};

pub use parse::QueryError;
pub use time::Moment;

/// The keys that a query can name, besides `fields.<name>`.
pub const KEYS: [&str; 19] = [
    "level",
    "ts",
    "seq",
    "target",
    "run_id",
    "msg",
    "spans",
    "session",
    "tick",
    "mod",
    "form",
    "peer",
    "op",
    "step",
    "tool",
    "tool_version",
    "exit_code",
    "duration_ms",
    "repeated",
];

/// A key of a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Path {
    /// How serious the record is.
    Level,
    /// When it happened.
    Ts,
    /// A key with a number.
    Number(NumberKey),
    /// A key with a text.
    Text(TextKey),
    /// The names of the enclosing spans. A comparison holds when it holds for one of them.
    Spans,
    /// A value under `fields`.
    Field(String),
}

/// The keys of a record that hold a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum NumberKey {
    Seq,
    Tick,
    ExitCode,
    DurationMs,
    Repeated,
}

/// The keys of a record that hold a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum TextKey {
    Target,
    RunId,
    Msg,
    Session,
    Mod,
    Form,
    Peer,
    Op,
    Step,
    Tool,
    ToolVersion,
}

/// A comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// `=`
    Equal,
    /// `!=`
    NotEqual,
    /// `<`
    Less,
    /// `<=`
    AtMost,
    /// `>`
    Greater,
    /// `>=`
    AtLeast,
}

impl Op {
    fn holds(self, ordering: Ordering) -> bool {
        match self {
            Self::Equal => ordering.is_eq(),
            Self::NotEqual => ordering.is_ne(),
            Self::Less => ordering.is_lt(),
            Self::AtMost => ordering.is_le(),
            Self::Greater => ordering.is_gt(),
            Self::AtLeast => ordering.is_ge(),
        }
    }
}

/// A value written in a query.
#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    /// A level by its name.
    Level(Level),
    /// A time with a zone.
    Time(Moment),
    /// A number.
    Number(Number),
    /// `true` or `false`.
    Bool(bool),
    /// A text.
    Text(String),
}

/// A pattern. Two patterns are equal when their text is.
#[derive(Debug, Clone)]
pub struct Pattern(Regex);

impl PartialEq for Pattern {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_str() == other.0.as_str()
    }
}

/// The parts of a query.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// Both sides hold.
    And(Box<Expr>, Box<Expr>),
    /// One side holds, or both.
    Or(Box<Expr>, Box<Expr>),
    /// The inner part does not hold.
    Not(Box<Expr>),
    /// A key compares with a value.
    Compare(Path, Op, Literal),
    /// A key lies between two values, or is one of them.
    Range(Path, Literal, Literal),
    /// The pattern is found in the text of a key.
    Matches(Path, Pattern),
    /// The target is this module or one below it.
    Below(String),
    /// The record has the key.
    Has(Path),
}

/// A parsed query.
#[derive(Debug, Clone, PartialEq)]
pub struct LogQuery(Expr);

/// A value of a record, borrowed.
enum Found<'a> {
    Level(Level),
    Time(Moment),
    Number(Number),
    Bool(bool),
    Text(&'a str),
    Texts(&'a [String]),
    /// A list, an object or `null`: present, and equal to nothing.
    Other,
}

impl Path {
    /// Reads a key by its name, as a query writes it: `mod`, `msg` or `fields.hook`.
    ///
    /// # Errors
    ///
    /// Returns [`QueryError`] when the text is not exactly one key.
    pub fn parse(text: &str) -> Result<Self, QueryError> {
        parse::path(text)
    }

    /// The value of the key in a record as text, `None` when the record lacks it. Spans are joined with `/`.
    #[must_use]
    pub fn text(&self, record: &LogRecord) -> Option<String> {
        if matches!(self, Self::Ts) {
            return Some(record.ts.clone());
        }
        Some(match find(self, record)? {
            Found::Level(level) => level.to_string(),
            // The key of a time is `ts`, which is answered above.
            Found::Time(_) => return None,
            Found::Number(number) => number.to_string(),
            Found::Bool(value) => value.to_string(),
            Found::Text(text) => text.to_owned(),
            Found::Texts(texts) => texts.join("/"),
            Found::Other => match self {
                Self::Field(name) => record.fields.get(name)?.to_string(),
                _ => return None,
            },
        })
    }
}

impl LogQuery {
    /// Reads a query.
    ///
    /// # Errors
    ///
    /// Returns [`QueryError`] with the position of the first thing that is wrong and what was
    /// expected there.
    pub fn parse(text: &str) -> Result<Self, QueryError> {
        parse::parse(text).map(Self)
    }

    /// The parts of the query.
    #[must_use]
    pub fn expr(&self) -> &Expr {
        &self.0
    }

    /// Whether the query holds for a record.
    #[must_use]
    pub fn matches(&self, record: &LogRecord) -> bool {
        holds(&self.0, record)
    }
}

fn holds(expr: &Expr, record: &LogRecord) -> bool {
    match expr {
        Expr::And(left, right) => holds(left, record) && holds(right, record),
        Expr::Or(left, right) => holds(left, record) || holds(right, record),
        Expr::Not(inner) => !holds(inner, record),
        Expr::Compare(path, op, literal) => find(path, record)
            .is_some_and(|found| compares(&found, literal, |ordering| op.holds(ordering))),
        Expr::Range(path, low, high) => find(path, record).is_some_and(|found| {
            let within = |found: &Found<'_>| {
                compares(found, low, Ordering::is_ge) && compares(found, high, Ordering::is_le)
            };
            // One span has to satisfy both ends, not one each.
            match found {
                Found::Texts(texts) => texts.iter().any(|text| within(&Found::Text(text))),
                found => within(&found),
            }
        }),
        Expr::Matches(path, pattern) => match find(path, record) {
            Some(Found::Text(text)) => pattern.0.is_match(text),
            Some(Found::Texts(texts)) => texts.iter().any(|text| pattern.0.is_match(text)),
            _ => false,
        },
        Expr::Below(module) => is_below(&record.target, module),
        Expr::Has(path) => find(path, record).is_some(),
    }
}

/// Whether `target` is `module` or inside it: `a::b` is below `a`, and `ab` is not.
fn is_below(target: &str, module: &str) -> bool {
    target
        .strip_prefix(module)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
}

fn find<'a>(path: &Path, record: &'a LogRecord) -> Option<Found<'a>> {
    let common = &record.common;
    match path {
        Path::Level => Some(Found::Level(record.level)),
        Path::Ts => Moment::parse(&record.ts).map(Found::Time),
        Path::Number(key) => match key {
            NumberKey::Seq => record.seq.map(Number::from),
            NumberKey::Tick => common.tick.map(Number::from),
            NumberKey::ExitCode => common.exit_code.map(Number::from),
            NumberKey::DurationMs => common.duration_ms.map(Number::from),
            NumberKey::Repeated => record.repeated.map(Number::from),
        }
        .map(Found::Number),
        Path::Text(key) => match key {
            TextKey::Target => (!record.target.is_empty()).then_some(record.target.as_str()),
            TextKey::RunId => record.run_id.as_deref(),
            TextKey::Msg => Some(record.msg.as_str()),
            TextKey::Session => common.session.as_deref(),
            TextKey::Mod => common.mod_id.as_deref(),
            TextKey::Form => common.form.as_deref(),
            TextKey::Peer => common.peer.as_deref(),
            TextKey::Op => common.op.as_deref(),
            TextKey::Step => common.step.as_deref(),
            TextKey::Tool => common.tool.as_deref(),
            TextKey::ToolVersion => common.tool_version.as_deref(),
        }
        .map(Found::Text),
        Path::Spans => (!record.spans.is_empty()).then_some(Found::Texts(&record.spans)),
        Path::Field(name) => record.fields.get(name).map(|value| match value {
            Value::Bool(value) => Found::Bool(*value),
            Value::Number(value) => Found::Number(value.clone()),
            Value::String(value) => Found::Text(value),
            Value::Null | Value::Array(_) | Value::Object(_) => Found::Other,
        }),
    }
}

fn compares(found: &Found<'_>, literal: &Literal, holds: impl Fn(Ordering) -> bool) -> bool {
    match (found, literal) {
        (Found::Level(found), Literal::Level(wanted)) => holds(found.cmp(wanted)),
        (Found::Time(found), Literal::Time(wanted)) => holds(found.cmp(wanted)),
        (Found::Number(found), Literal::Number(wanted)) => {
            compare_numbers(found, wanted).is_some_and(holds)
        }
        (Found::Bool(found), Literal::Bool(wanted)) => holds(found.cmp(wanted)),
        (Found::Text(found), Literal::Text(wanted)) => holds((*found).cmp(wanted.as_str())),
        (Found::Texts(found), Literal::Text(wanted)) => {
            found.iter().any(|text| holds(text.as_str().cmp(wanted)))
        }
        _ => false,
    }
}

/// Compares two numbers. Whole numbers compare exactly, also above 2^53. A number with a fraction is the nearest
/// double, as it is in JSON.
fn compare_numbers(left: &Number, right: &Number) -> Option<Ordering> {
    let whole = |number: &Number| {
        number
            .as_i64()
            .map(i128::from)
            .or_else(|| number.as_u64().map(i128::from))
    };
    match (whole(left), whole(right)) {
        (Some(left), Some(right)) => Some(left.cmp(&right)),
        (Some(left), None) => whole_with_fraction(left, right.as_f64()?),
        (None, Some(right)) => whole_with_fraction(right, left.as_f64()?).map(Ordering::reverse),
        (None, None) => left.as_f64()?.partial_cmp(&right.as_f64()?),
    }
}

/// Compares without turning the whole number into a float, which would round it.
#[allow(clippy::cast_possible_truncation)] // a float beyond the range of i128 becomes its end, which orders right
fn whole_with_fraction(whole: i128, fraction: f64) -> Option<Ordering> {
    if fraction.is_nan() {
        return None;
    }
    let floor = fraction.floor();
    Some(whole.cmp(&(floor as i128)).then(if fraction > floor {
        Ordering::Less
    } else {
        Ordering::Equal
    }))
}

#[cfg(test)]
mod tests;
