// SPDX-License-Identifier: GPL-3.0-only

//! The print-out of a run: one line per row, numbers and ids only, and the verdict that compares
//! the lines with what the request expects.
//!
//! A line is `observe <request> <step> <key>=<value> …`. The values are whole numbers in decimal,
//! ids as eight hexadecimal digits, floats as the script printed them (the requests calibrate
//! exactly how exact that printing is), and flags as 0 or 1: numbers and ids only, no text from
//! the game. After its last line each script prints `done <request> start=<name>`, naming the
//! start of the game the file belongs to, and a documented function ends the game then
//! (`Con_QuitGame`, specs/script/xnvse-debugging.md C30).

use std::fmt;

/// One value of a line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    /// A whole number, in decimal.
    Int(i64),
    /// A form id, as eight hexadecimal digits.
    Id(u32),
    /// A float, as the script printed it.
    Float(f64),
    /// A flag, as 0 or 1.
    Bool(bool),
}

impl Value {
    /// The value as the line writes it.
    #[must_use]
    pub fn text(self) -> String {
        match self {
            Self::Int(value) => value.to_string(),
            Self::Id(value) => format!("{value:08X}"),
            Self::Float(value) => format!("{value}"),
            Self::Bool(value) => {
                if value {
                    "1".to_owned()
                } else {
                    "0".to_owned()
                }
            }
        }
    }

    /// The value as the table prints it.
    #[must_use]
    pub fn table(self) -> String {
        match self {
            Self::Id(value) => format!("0x{value:08X}"),
            other => other.text(),
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.table())
    }
}

/// The type of a key, which says how its value is written and read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyType {
    /// A whole number.
    Int,
    /// A form id, eight hexadecimal digits.
    Id,
    /// A float.
    Float,
    /// A flag, 0 or 1.
    Bool,
}

impl KeyType {
    /// Reads the text of a value of this type.
    fn read(self, text: &str) -> Option<Value> {
        match self {
            Self::Int => text.parse::<i64>().ok().map(Value::Int),
            Self::Id => u32::from_str_radix(text, 16).ok().map(Value::Id),
            Self::Float => text.parse::<f64>().ok().map(Value::Float),
            Self::Bool => match text {
                "0" => Some(Value::Bool(false)),
                "1" => Some(Value::Bool(true)),
                _ => None,
            },
        }
    }
}

/// What a key of a row must show.
#[derive(Debug, Clone, PartialEq)]
pub enum Check {
    /// The value must equal this one.
    Eq(Value),
    /// The value must equal the value of another key of the same line.
    EqKey(&'static str),
    /// The value must be one of these.
    AnyOf(Vec<Value>),
    /// The value must not equal this one.
    NotEq(Value),
    /// The key must be there, whatever it holds.
    Present,
}

impl Check {
    /// Whether the value passes the check. `line` is needed for [`Check::EqKey`].
    #[must_use]
    pub fn passes(&self, value: Value, line: &Line) -> bool {
        match self {
            Self::Eq(expected) => value == *expected,
            Self::EqKey(other) => line.get(other) == Some(value),
            Self::AnyOf(options) => options.contains(&value),
            Self::NotEq(forbidden) => value != *forbidden,
            Self::Present => true,
        }
    }

    /// The check as the table prints it.
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::Eq(value) => format!("= {value}"),
            Self::EqKey(other) => format!("= the value of `{other}`"),
            Self::AnyOf(options) => {
                let list = options
                    .iter()
                    .map(|value| value.table())
                    .collect::<Vec<_>>()
                    .join(" or ");
                format!("= {list}")
            }
            Self::NotEq(value) => format!("!= {value}"),
            Self::Present => "present".to_owned(),
        }
    }
}

/// One parsed line of the print-out.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    /// The request the line belongs to.
    pub request: String,
    /// The step token.
    pub step: String,
    /// The keys and values, in the order of the line.
    pub values: Vec<(String, Value)>,
}

impl Line {
    /// The value of a key, when the line has it.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<Value> {
        self.values
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| *value)
    }

    /// Writes the line as the scripts print it.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = format!("observe {} {}", self.request, self.step);
        for (key, value) in &self.values {
            out.push(' ');
            out.push_str(key);
            out.push('=');
            out.push_str(&value.text());
        }
        out
    }
}

/// The result of reading one line of a console output file.
#[derive(Debug, Clone, PartialEq)]
pub enum Parsed {
    /// A line of the print-out.
    Line(Line),
    /// The end marker `done <request> start=<name>`. `start` is None when the marker does not
    /// read as that shape.
    Done {
        /// The request the marker names.
        id: String,
        /// The start the marker names, when it reads.
        start: Option<String>,
    },
    /// A line that begins with the prefix of the tool (`observe ` or `done `) but does not read
    /// as a line of the print-out: the reason, with the line in it.
    Fault(String),
    /// A line that is not part of the print-out (the console prints other things too).
    Other,
}

/// Parses one line of the console output file. The types of the keys come from the request, so
/// the request is needed. A line that does not begin with `observe ` or `done ` reads as
/// [`Parsed::Other`].
#[must_use]
pub fn parse_line(request: &crate::observe::Request, text: &str) -> Parsed {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix("done ") {
        let mut words = rest.split_whitespace();
        let id = words.next().unwrap_or("").to_owned();
        let start = match (words.next(), words.next()) {
            (Some(word), None) => word
                .strip_prefix("start=")
                .filter(|name| !name.is_empty())
                .map(str::to_owned),
            _ => None,
        };
        return Parsed::Done { id, start };
    }
    let Some(rest) = text.strip_prefix("observe ") else {
        return Parsed::Other;
    };
    let mut words = rest.split_whitespace();
    let Some(name) = words.next() else {
        return Parsed::Fault(format!("the line `{text}` names no request"));
    };
    if name != request.id {
        return Parsed::Fault(format!(
            "the line `{text}` names the request `{name}`, not `{}`",
            request.id
        ));
    }
    let Some(step) = words.next() else {
        return Parsed::Fault(format!("the line `{text}` names no step"));
    };
    let mut values = Vec::new();
    for word in words {
        let Some((key, value)) = word.split_once('=') else {
            return Parsed::Fault(format!(
                "the line `{text}` holds the word `{word}` without a value"
            ));
        };
        if value.is_empty() {
            return Parsed::Fault(format!(
                "the line `{text}` holds the key `{key}` without a value"
            ));
        }
        if values.iter().any(|(name, _)| name == key) {
            return Parsed::Fault(format!("the line `{text}` holds the key `{key}` twice"));
        }
        let Some(ty) = request.key_type(step, key) else {
            return Parsed::Fault(format!(
                "the line `{text}` holds the key `{key}`, which no row of the step `{step}` declares"
            ));
        };
        let Some(value) = ty.read(value) else {
            return Parsed::Fault(format!(
                "the line `{text}` holds the value `{value}` of `{key}`, which does not read as its type"
            ));
        };
        values.push((key.to_owned(), value));
    }
    Parsed::Line(Line {
        request: name.to_owned(),
        step: step.to_owned(),
        values,
    })
}

/// The verdict of a run against one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Every row is there and holds what the hypothesis expects.
    AsExpected,
    /// A row holds something else: the hypothesis is refuted by that row.
    Refuted {
        /// The row that refutes the hypothesis, as its step and name keys.
        row: String,
        /// What the row holds instead of what was expected.
        detail: String,
    },
    /// The run does not decide the request: a row is missing, the print-out is cut off, or a
    /// calibration row failed.
    NotDecided {
        /// Why the run does not decide the request.
        why: String,
    },
}

impl fmt::Display for Verdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AsExpected => f.write_str("as expected"),
            Self::Refuted { row, detail } => write!(f, "refuted by the row {row}: {detail}"),
            Self::NotDecided { why } => write!(f, "not decided: {why}"),
        }
    }
}
