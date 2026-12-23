// SPDX-License-Identifier: GPL-3.0-only

//! One line of a run log.
//!
//! A run log is a text file with one JSON object per line. The first line of a file is a
//! [`LogHeader`]; every other line is a [`LogRecord`] or a [`LateMark`]. [`LogLine::parse`] reads
//! one line and tells them apart, so a reader never has to hold a whole file.
//!
//! The layout has a version of its own, [`LOG_SCHEMA_VERSION`], stated in the header. Version 1
//! is read too: its records have no `seq`, `target`, `spans` or `fields`, and values without a
//! column of their own are part of the message there.

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use nvbase_schema::Unsupported;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The version of the layout of a run log.
pub const LOG_SCHEMA_VERSION: u32 = 2;

/// How serious a record is. The order is from the least to the most serious.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Every step, for following one thing closely.
    Trace,
    /// Detail for finding a fault.
    Debug,
    /// What the program did.
    Info,
    /// Something is wrong, and the program goes on.
    Warn,
    /// Something failed.
    Error,
}

impl Level {
    /// Every level, from the least to the most serious.
    pub const ALL: [Self; 5] = [
        Self::Trace,
        Self::Debug,
        Self::Info,
        Self::Warn,
        Self::Error,
    ];

    /// The name as it is written in a log.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Trace => "trace",
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A word that names no [`Level`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownLevel(pub String);

impl fmt::Display for UnknownLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` is not trace, debug, info, warn or error", self.0)
    }
}

impl std::error::Error for UnknownLevel {}

impl FromStr for Level {
    type Err = UnknownLevel;

    fn from_str(text: &str) -> Result<Self, UnknownLevel> {
        Self::ALL
            .into_iter()
            .find(|level| level.as_str().eq_ignore_ascii_case(text))
            .ok_or_else(|| UnknownLevel(text.to_owned()))
    }
}

/// The first line of a file of a run log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LogHeader {
    /// The version of the layout of this file.
    pub log_schema: u32,
    /// The run this file belongs to. Every program of a run has the same one.
    pub run_id: String,
    /// The program that wrote the file.
    pub program: String,
    /// The version of that program.
    pub version: String,
    /// When the file was started, in RFC 3339 with a zone.
    pub ts: String,
    /// The operating system, such as `linux`.
    pub os: String,
    /// The processor architecture, such as `x86_64`.
    pub arch: String,
    /// The graphics card and its driver, when the program uses one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gpu: Option<String>,
    /// The number of this file among the files that this program wrote in this run, from 0.
    #[serde(default)]
    pub segment: u32,
}

/// The keys with one meaning in every record of every program. A key that does not apply is
/// left out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CommonKeys {
    /// The co-op session.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// The tick of the simulation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tick: Option<u64>,
    /// The id of the mod it is about.
    #[serde(default, rename = "mod", skip_serializing_if = "Option::is_none")]
    pub mod_id: Option<String>,
    /// The form it is about, as text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub form: Option<String>,
    /// The co-op peer it is about.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer: Option<String>,
    /// The command or job, such as `mods reorder`. Never its arguments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub op: Option<String>,
    /// The step inside the job.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    /// The external program it is about.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    /// The version of that program.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_version: Option<String>,
    /// The exit code of a program or command.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i64>,
    /// How long something took, in milliseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
}

/// The keys that a value under `fields` may not have as its name, because they have a place of
/// their own in the record.
pub const RESERVED_KEYS: [&str; 21] = [
    "kind",
    "ts",
    "seq",
    "level",
    "target",
    "run_id",
    "spans",
    "msg",
    "fields",
    "repeated",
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
];

/// One thing that happened.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct LogRecord {
    /// When it happened, in RFC 3339 with a zone.
    pub ts: String,
    /// The place of the record among those of one program in one run. Absent in version 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seq: Option<u64>,
    /// How serious it is.
    pub level: Level,
    /// The module that wrote it, such as `nvsim_script::vm`. Empty in version 1.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub target: String,
    /// The run. Every program of a run has the same one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
    /// The keys with one meaning everywhere.
    #[serde(flatten)]
    pub common: CommonKeys,
    /// The names of the enclosing spans, the outermost first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub spans: Vec<String>,
    /// A constant text that says what happened. Values are under `fields`.
    pub msg: String,
    /// The values that belong to this record.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    #[schemars(with = "BTreeMap<String, Value>")]
    pub fields: Map<String, Value>,
    /// How many equal records this one stands for. Absent when it stands for itself.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeated: Option<u64>,
}

impl LogRecord {
    /// A record with a time, a level, a target and a message, and nothing else.
    #[must_use]
    pub fn new(ts: &str, level: Level, target: &str, msg: &str) -> Self {
        Self {
            ts: ts.to_owned(),
            seq: None,
            level,
            target: target.to_owned(),
            run_id: None,
            common: CommonKeys::default(),
            spans: Vec::new(),
            msg: msg.to_owned(),
            fields: Map::new(),
            repeated: None,
        }
    }

    /// How many events the record stands for: `repeated`, or 1.
    #[must_use]
    pub fn count(&self) -> u64 {
        self.repeated.unwrap_or(1)
    }
}

/// Says that the next records are older than what follows them: they were kept in memory and
/// written when something went wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LateMark {
    /// How many records belong to the block.
    pub records: u32,
}

/// One line of a run log.
#[derive(Debug, Clone, PartialEq)]
pub enum LogLine {
    /// The first line of a file.
    Header(LogHeader),
    /// Something that happened.
    Record(Box<LogRecord>),
    /// The start of a block of late records.
    Late(LateMark),
}

/// Why a line was not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineError {
    /// The text is not a JSON object. A line that a crash cut off is one of these.
    NotAnObject(String),
    /// The header has a version that this crate does not read.
    Version(Unsupported),
    /// The line has a `kind` that this crate does not know.
    UnknownKind(String),
    /// The line is an object, but not of the shape its kind has.
    Shape(String),
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnObject(detail) => write!(f, "the line is not a JSON object: {detail}"),
            Self::Version(unsupported) => unsupported.fmt(f),
            Self::UnknownKind(kind) => write!(f, "the line has the unknown kind `{kind}`"),
            Self::Shape(detail) => write!(f, "the line is malformed: {detail}"),
        }
    }
}

impl std::error::Error for LineError {}

/// The header of version 1, which only one program wrote.
#[derive(Deserialize)]
struct HeaderV1 {
    run_id: String,
    ts: String,
    nvmod_version: String,
    os: String,
    arch: String,
}

impl From<HeaderV1> for LogHeader {
    fn from(old: HeaderV1) -> Self {
        Self {
            log_schema: LOG_SCHEMA_VERSION,
            run_id: old.run_id,
            program: "nvmod".to_owned(),
            version: old.nvmod_version,
            ts: old.ts,
            os: old.os,
            arch: old.arch,
            gpu: None,
            segment: 0,
        }
    }
}

fn shape(error: &serde_json::Error) -> LineError {
    LineError::Shape(error.to_string())
}

fn header(object: Map<String, Value>) -> Result<LogHeader, LineError> {
    let found = object
        .get("log_schema")
        .and_then(Value::as_u64)
        .and_then(|version| u32::try_from(version).ok())
        .ok_or_else(|| LineError::Shape("the header has no `log_schema`".to_owned()))?;
    nvbase_schema::check(found, LOG_SCHEMA_VERSION).map_err(LineError::Version)?;
    let value = Value::Object(object);
    if found == 1 {
        serde_json::from_value::<HeaderV1>(value)
            .map(LogHeader::from)
            .map_err(|error| shape(&error))
    } else {
        serde_json::from_value(value).map_err(|error| shape(&error))
    }
}

impl LogLine {
    /// Reads one line of a run log, of the current version or the one before it.
    ///
    /// A key that this crate does not know is ignored, because a version may gain keys. A header of the version
    /// before is given in the current shape, with the current version.
    ///
    /// # Errors
    ///
    /// Returns [`LineError`] when the line is no JSON object, has a kind or a version that this
    /// crate does not read, or lacks a key that every line of its kind has.
    pub fn parse(line: &str) -> Result<Self, LineError> {
        let mut object: Map<String, Value> = serde_json::from_str(line)
            .map_err(|error| LineError::NotAnObject(error.to_string()))?;
        match object.remove("kind") {
            None => serde_json::from_value(Value::Object(object))
                .map(|record| Self::Record(Box::new(record)))
                .map_err(|error| shape(&error)),
            Some(Value::String(kind)) if kind == "header" => header(object).map(Self::Header),
            Some(Value::String(kind)) if kind == "late" => {
                serde_json::from_value(Value::Object(object))
                    .map(Self::Late)
                    .map_err(|error| shape(&error))
            }
            Some(Value::String(kind)) => Err(LineError::UnknownKind(kind)),
            Some(other) => Err(LineError::UnknownKind(other.to_string())),
        }
    }

    /// The line as JSON text, without a line break.
    ///
    /// # Panics
    ///
    /// Never: every value a line can hold has a JSON form.
    #[must_use]
    pub fn to_json(&self) -> String {
        let (kind, value) = match self {
            Self::Header(header) => (Some("header"), serde_json::to_value(header)),
            Self::Record(record) => (None, serde_json::to_value(record)),
            Self::Late(mark) => (Some("late"), serde_json::to_value(mark)),
        };
        let mut value = value.expect("a log line serialises");
        if let (Some(kind), Value::Object(object)) = (kind, &mut value) {
            object.insert("kind".to_owned(), Value::from(kind));
        }
        value.to_string()
    }
}
