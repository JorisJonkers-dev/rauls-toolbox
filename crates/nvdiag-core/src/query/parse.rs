// SPDX-License-Identifier: GPL-3.0-only

//! From text to [`Expr`].

use std::fmt;

use nvdiag_contract::log::Level;
use regex::RegexBuilder;
use serde_json::Number;

use super::{Expr, Literal, Moment, NumberKey, Op, Path, Pattern, TextKey};

/// The most parts that may be nested. It keeps a hostile query from using up the stack.
const MAX_DEPTH: usize = 64;
/// The most parts of one query, so that a long flat chain stays bounded as well.
const MAX_PARTS: usize = 512;
/// The most memory of one compiled pattern, in bytes.
const MAX_PATTERN: usize = 1 << 20;

/// Why a text is not a query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryError {
    /// Where it goes wrong, in bytes from the start. It is always at the start of a character.
    pub at: usize,
    /// The same place as a person counts it: in characters, from 1.
    pub column: usize,
    /// What was expected there, or what is wrong with what stands there.
    pub problem: String,
}

impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at position {}: {}", self.column, self.problem)
    }
}

impl std::error::Error for QueryError {}

struct Parser<'a> {
    text: &'a str,
    at: usize,
    depth: usize,
    parts: usize,
}

/// Reads the whole of `text` with `read`, and counts the column when it is wrong.
fn whole<'a, T>(
    text: &'a str,
    end: &str,
    read: impl FnOnce(&mut Parser<'a>) -> Result<T, QueryError>,
) -> Result<T, QueryError> {
    let mut parser = Parser {
        text,
        at: 0,
        depth: 0,
        parts: 0,
    };
    let result = read(&mut parser).and_then(|value| {
        parser.space();
        if parser.rest().is_empty() {
            Ok(value)
        } else {
            Err(parser.expected(end))
        }
    });
    result.map_err(|error| QueryError {
        column: text[..error.at].chars().count() + 1,
        ..error
    })
}

pub(super) fn parse(text: &str) -> Result<Expr, QueryError> {
    whole(text, "`and`, `or` or the end", Parser::any)
}

pub(super) fn path(text: &str) -> Result<Path, QueryError> {
    whole(text, "the end of the key", Parser::path)
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | ':' | '+' | '/')
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn space(&mut self) {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start().len();
    }

    fn fail<T>(at: usize, problem: impl Into<String>) -> Result<T, QueryError> {
        Err(QueryError {
            at,
            column: 0,
            problem: problem.into(),
        })
    }

    fn expected(&self, what: &str) -> QueryError {
        QueryError {
            at: self.at,
            column: 0,
            problem: format!("expected {what}"),
        }
    }

    /// Takes `symbol` when it comes next.
    fn symbol(&mut self, symbol: &str) -> bool {
        self.space();
        let found = self.rest().starts_with(symbol);
        if found {
            self.at += symbol.len();
        }
        found
    }

    /// Takes the keyword when it comes next as a whole word, in any case.
    fn keyword(&mut self, keyword: &str) -> bool {
        self.space();
        let rest = self.rest();
        let len = rest.find(|c| !is_word(c)).unwrap_or(rest.len());
        let found = rest[..len].eq_ignore_ascii_case(keyword);
        if found {
            self.at += len;
        }
        found
    }

    fn count(&mut self) -> Result<(), QueryError> {
        self.parts += 1;
        if self.parts > MAX_PARTS {
            return Self::fail(
                self.at,
                format!("the query has more than {MAX_PARTS} parts"),
            );
        }
        Ok(())
    }

    fn any(&mut self) -> Result<Expr, QueryError> {
        let mut left = self.all()?;
        while self.keyword("or") {
            self.count()?;
            left = Expr::Or(Box::new(left), Box::new(self.all()?));
        }
        Ok(left)
    }

    fn all(&mut self) -> Result<Expr, QueryError> {
        let mut left = self.one()?;
        while self.keyword("and") {
            self.count()?;
            left = Expr::And(Box::new(left), Box::new(self.one()?));
        }
        Ok(left)
    }

    fn one(&mut self) -> Result<Expr, QueryError> {
        self.space();
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Self::fail(
                self.at,
                format!("the query is nested more than {MAX_DEPTH} deep"),
            );
        }
        let expr = if self.keyword("not") {
            Expr::Not(Box::new(self.one()?))
        } else if self.symbol("(") {
            let inner = self.any()?;
            if !self.symbol(")") {
                return Err(self.expected("`and`, `or` or `)`"));
            }
            inner
        } else {
            self.test()?
        };
        self.depth -= 1;
        Ok(expr)
    }

    fn test(&mut self) -> Result<Expr, QueryError> {
        self.count()?;
        if self.keyword("has") {
            return self.path().map(Expr::Has);
        }
        let path = self.path()?;
        self.space();
        if self.symbol(":") {
            return if path == Path::Text(TextKey::Target) {
                self.space();
                let start = self.at;
                let module = self.text_value()?;
                if module.is_empty() {
                    return Self::fail(start, "expected the name of a module");
                }
                Ok(Expr::Below(module))
            } else {
                Self::fail(self.at - 1, "`:` works on `target` only; use `=`")
            };
        }
        if self.symbol("~") {
            return self.pattern(path);
        }
        if self.keyword("in") {
            return self.range(path);
        }
        let op = self.operator()?;
        let literal = self.literal(&path)?;
        Ok(Expr::Compare(path, op, literal))
    }

    fn operator(&mut self) -> Result<Op, QueryError> {
        // The longer ones first, so that `<=` is not read as `<`.
        for (symbol, op) in [
            ("!=", Op::NotEqual),
            ("<=", Op::AtMost),
            (">=", Op::AtLeast),
            ("=", Op::Equal),
            ("<", Op::Less),
            (">", Op::Greater),
        ] {
            if self.symbol(symbol) {
                return Ok(op);
            }
        }
        Err(self.expected("`=`, `!=`, `<`, `<=`, `>`, `>=`, `~`, `:` or `in`"))
    }

    fn path(&mut self) -> Result<Path, QueryError> {
        self.space();
        let start = self.at;
        let rest = self.rest();
        let len = rest
            .find(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | '.')))
            .unwrap_or(rest.len());
        let word = &rest[..len];
        if word == "fields." && rest[len..].starts_with('"') {
            self.at += len;
            return Ok(Path::Field(self.quoted()?.unwrap_or_default()));
        }
        let path = match word {
            "level" => Path::Level,
            "ts" => Path::Ts,
            "spans" => Path::Spans,
            "seq" => Path::Number(NumberKey::Seq),
            "tick" => Path::Number(NumberKey::Tick),
            "exit_code" => Path::Number(NumberKey::ExitCode),
            "duration_ms" => Path::Number(NumberKey::DurationMs),
            "repeated" => Path::Number(NumberKey::Repeated),
            "target" => Path::Text(TextKey::Target),
            "run_id" => Path::Text(TextKey::RunId),
            "msg" => Path::Text(TextKey::Msg),
            "session" => Path::Text(TextKey::Session),
            "mod" => Path::Text(TextKey::Mod),
            "form" => Path::Text(TextKey::Form),
            "peer" => Path::Text(TextKey::Peer),
            "op" => Path::Text(TextKey::Op),
            "step" => Path::Text(TextKey::Step),
            "tool" => Path::Text(TextKey::Tool),
            "tool_version" => Path::Text(TextKey::ToolVersion),
            "" => return Err(self.expected("a key, `has`, `not` or `(`")),
            _ => match word.strip_prefix("fields.") {
                Some(name) if !name.is_empty() => Path::Field(name.to_owned()),
                _ => {
                    return Self::fail(
                        start,
                        format!("`{word}` is not a key; a value of a record is `fields.<name>`"),
                    );
                }
            },
        };
        self.at += len;
        Ok(path)
    }

    /// A text in double quotes, where `\"` and `\\` stand for `"` and `\`.
    fn quoted(&mut self) -> Result<Option<String>, QueryError> {
        self.space();
        let start = self.at;
        if !self.symbol("\"") {
            return Ok(None);
        }
        let mut value = String::new();
        let mut chars = self.rest().char_indices();
        while let Some((offset, c)) = chars.next() {
            match c {
                '"' => {
                    self.at += offset + 1;
                    return Ok(Some(value));
                }
                '\\' => match chars.next() {
                    Some((_, escaped @ ('"' | '\\'))) => value.push(escaped),
                    // Anything else stays as written, so that a pattern can say `\d`.
                    Some((_, other)) => value.extend(['\\', other]),
                    None => break,
                },
                c => value.push(c),
            }
        }
        Self::fail(start, "the text has no closing `\"`")
    }

    /// A word without quotes. It ends before `..`, which separates the ends of a range.
    fn word(&mut self) -> Result<&'a str, QueryError> {
        self.space();
        let rest = self.rest();
        let mut len = rest.find(|c| !is_word(c)).unwrap_or(rest.len());
        if let Some(dots) = rest[..len].find("..") {
            len = dots;
        }
        if len == 0 {
            return Err(self.expected("a value"));
        }
        self.at += len;
        Ok(&rest[..len])
    }

    fn text_value(&mut self) -> Result<String, QueryError> {
        match self.quoted()? {
            Some(text) => Ok(text),
            None => self.word().map(str::to_owned),
        }
    }

    fn literal(&mut self, path: &Path) -> Result<Literal, QueryError> {
        self.space();
        let start = self.at;
        match path {
            Path::Level => {
                let word = self.text_value()?;
                word.parse::<Level>()
                    .map(Literal::Level)
                    .or_else(|error| Self::fail(start, error.to_string()))
            }
            Path::Ts => {
                let word = self.text_value()?;
                Moment::parse(&word).map(Literal::Time).map_or_else(
                    || {
                        Self::fail(
                            start,
                            format!("`{word}` is not a time like 2026-12-23T14:02:11Z"),
                        )
                    },
                    Ok,
                )
            }
            Path::Number(_) => {
                let word = self.word()?;
                number(word).map(Literal::Number).map_or_else(
                    || Self::fail(start, format!("`{word}` is not a number")),
                    Ok,
                )
            }
            Path::Text(_) | Path::Spans => self.text_value().map(Literal::Text),
            Path::Field(_) => {
                if let Some(text) = self.quoted()? {
                    return Ok(Literal::Text(text));
                }
                let word = self.word()?;
                Ok(match word {
                    "true" => Literal::Bool(true),
                    "false" => Literal::Bool(false),
                    word => {
                        number(word).map_or_else(|| Literal::Text(word.to_owned()), Literal::Number)
                    }
                })
            }
        }
    }

    fn range(&mut self, path: Path) -> Result<Expr, QueryError> {
        let low = self.literal(&path)?;
        if !self.symbol("..") {
            return Err(self.expected("`..` and the end of the range"));
        }
        self.space();
        let start = self.at;
        let high = self.literal(&path)?;
        if std::mem::discriminant(&low) != std::mem::discriminant(&high) {
            return Self::fail(start, "the two ends of the range have different types");
        }
        Ok(Expr::Range(path, low, high))
    }

    fn pattern(&mut self, path: Path) -> Result<Expr, QueryError> {
        self.space();
        let start = self.at;
        if !matches!(path, Path::Text(_) | Path::Spans | Path::Field(_)) {
            return Self::fail(start, "`~` works on texts only");
        }
        let text = self.text_value()?;
        if text.is_empty() {
            return Self::fail(start, "expected a pattern; an empty one matches everything");
        }
        RegexBuilder::new(&text)
            .size_limit(MAX_PATTERN)
            .build()
            .map(|regex| Expr::Matches(path, Pattern(regex)))
            .or_else(|error| {
                // The last line of the message says what is wrong; the others draw the pattern.
                let message = error.to_string();
                let reason = message.lines().last().unwrap_or_default().trim();
                Self::fail(start, format!("the pattern is not valid: {reason}"))
            })
    }
}

/// A number as JSON writes it. `nan` and `inf` are words.
fn number(word: &str) -> Option<Number> {
    if !word.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '+') {
        return None;
    }
    let word = word.strip_prefix('+').unwrap_or(word);
    word.parse::<i64>()
        .map(Number::from)
        .ok()
        .or_else(|| word.parse::<u64>().map(Number::from).ok())
        .or_else(|| Number::from_f64(word.parse().ok()?))
}
