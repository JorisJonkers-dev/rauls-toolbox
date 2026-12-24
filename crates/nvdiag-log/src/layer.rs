// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-runlog
//! The two `tracing` layers nvmod installs: human text on standard error, and the redacted NDJSON run log.

use std::collections::BTreeMap;
use std::fmt::{Debug, Write as _};
use std::fs::File;
use std::io::Write;
use std::sync::{Arc, Mutex, RwLock};
use std::time::Instant;

use nvdiag_contract::log::{CommonKeys, Level, LogLine, LogRecord, RESERVED_KEYS};
use serde_json::{Map, Value, json};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Record};
use tracing::{Event, Id, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::Context;
use tracing_subscriber::registry::LookupSpan;

use crate::filter::WriteFilter;
use crate::recent::Recent;
use crate::redact::Redactor;

/// The most detailed level that is kept in memory when the filter leaves it out of the file.
pub const KEPT_IN_MEMORY: tracing::Level = tracing::Level::DEBUG;
/// The most bytes of one text in a record. A tool's output is cut to the same size before it gets here.
const TEXT_CAP: usize = crate::STDERR_CAP;
/// What stands at the end of a text that was cut.
const CUT_MARK: &str = " [cut]";

/// The fields of one span or event.
#[derive(Default)]
struct Fields(BTreeMap<String, Value>);

impl Visit for Fields {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        self.0
            .insert(field.name().to_owned(), Value::String(format!("{value:?}")));
    }
    fn record_str(&mut self, field: &Field, value: &str) {
        self.0
            .insert(field.name().to_owned(), Value::String(value.to_owned()));
    }
    fn record_i64(&mut self, field: &Field, value: i64) {
        self.0.insert(field.name().to_owned(), json!(value));
    }
    fn record_u64(&mut self, field: &Field, value: u64) {
        self.0.insert(field.name().to_owned(), json!(value));
    }
    fn record_bool(&mut self, field: &Field, value: bool) {
        self.0.insert(field.name().to_owned(), json!(value));
    }
    fn record_f64(&mut self, field: &Field, value: f64) {
        // JSON has no NaN and no infinity; as text they stay visible.
        let value = if value.is_finite() {
            json!(value)
        } else {
            json!(value.to_string())
        };
        self.0.insert(field.name().to_owned(), value);
    }
}

fn text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// What the layers keep about an event: the names of its spans, its message, and the fields of the spans with the
/// event's own over them.
struct Collected {
    spans: Vec<String>,
    message: String,
    fields: BTreeMap<String, Value>,
}

fn collect<S>(ctx: &Context<'_, S>, event: &Event<'_>) -> Collected
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    let mut spans = Vec::new();
    let mut fields: BTreeMap<String, Value> = BTreeMap::new();
    if let Some(scope) = ctx.event_scope(event) {
        for span in scope.from_root() {
            spans.push(span.name().to_owned());
            if let Some(own) = span.extensions().get::<Fields>() {
                fields.extend(own.0.clone());
            }
        }
    }
    let mut own = Fields::default();
    event.record(&mut own);
    let message = own.0.remove("message").map_or_default(|v| text(&v));
    fields.extend(own.0);
    Collected {
        spans,
        message,
        fields,
    }
}

/// Moves the fields that every program knows to their keys. A value of the wrong type stays where it is.
fn take_common(fields: &mut BTreeMap<String, Value>) -> CommonKeys {
    fn string(fields: &mut BTreeMap<String, Value>, key: &str) -> Option<String> {
        match fields.remove(key)? {
            Value::String(value) => Some(value),
            other => {
                fields.insert(key.to_owned(), other);
                None
            }
        }
    }
    fn number<T>(
        fields: &mut BTreeMap<String, Value>,
        key: &str,
        read: fn(&Value) -> Option<T>,
    ) -> Option<T> {
        let value = read(fields.get(key)?)?;
        fields.remove(key);
        Some(value)
    }
    CommonKeys {
        session: string(fields, "session"),
        tick: number(fields, "tick", Value::as_u64),
        mod_id: string(fields, "mod"),
        form: string(fields, "form"),
        peer: string(fields, "peer"),
        op: string(fields, "op"),
        step: string(fields, "step"),
        tool: string(fields, "tool"),
        tool_version: string(fields, "tool_version"),
        exit_code: number(fields, "exit_code", Value::as_i64),
        duration_ms: number(fields, "duration_ms", Value::as_u64),
    }
}

/// The name of a field under `fields`: without a dot, and never one that has a place of its own in the record.
fn field_name(name: &str) -> String {
    let mut name = name.replace('.', "_");
    if RESERVED_KEYS.contains(&name.as_str()) {
        name.push('_');
    }
    name
}

/// The text cut to [`TEXT_CAP`] bytes at the start of a character, with a mark where it was cut.
fn cut(mut text: String) -> String {
    if text.len() > TEXT_CAP {
        text.truncate(text.floor_char_boundary(TEXT_CAP));
        text.push_str(CUT_MARK);
    }
    text
}

fn level_of(level: tracing::Level) -> Level {
    match level {
        tracing::Level::ERROR => Level::Error,
        tracing::Level::WARN => Level::Warn,
        tracing::Level::INFO => Level::Info,
        tracing::Level::DEBUG => Level::Debug,
        tracing::Level::TRACE => Level::Trace,
    }
}

fn remember_span<S>(attrs: &Attributes<'_>, id: &Id, ctx: &Context<'_, S>)
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    // Both layers remember the span's fields; the first one to see the span stores them.
    if let Some(span) = ctx.span(id) {
        let mut extensions = span.extensions_mut();
        if extensions.get_mut::<Fields>().is_none() {
            let mut fields = Fields::default();
            attrs.record(&mut fields);
            extensions.insert(fields);
        }
    }
}

fn update_span<S>(id: &Id, values: &Record<'_>, ctx: &Context<'_, S>)
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    // Recorded twice when both layers are installed, which is harmless: the values are overwritten.
    if let Some(span) = ctx.span(id)
        && let Some(fields) = span.extensions_mut().get_mut::<Fields>()
    {
        values.record(fields);
    }
}

/// Human text on standard error for events at or above `level` (default `warn`).
pub struct StderrLayer {
    level: LevelFilter,
}

impl StderrLayer {
    /// A layer printing events up to `level`.
    #[must_use]
    pub fn new(level: LevelFilter) -> StderrLayer {
        StderrLayer { level }
    }
}

impl<S> Layer<S> for StderrLayer
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(&self, attrs: &Attributes<'_>, id: &Id, ctx: Context<'_, S>) {
        remember_span(attrs, id, &ctx);
    }
    fn on_record(&self, id: &Id, values: &Record<'_>, ctx: Context<'_, S>) {
        update_span(id, values, &ctx);
    }
    fn on_event(&self, event: &Event<'_>, ctx: Context<'_, S>) {
        if *event.metadata().level() > self.level {
            return;
        }
        let mut c = collect(&ctx, event);
        let common = take_common(&mut c.fields);
        let context = [common.tool, common.step]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");
        // The run's id is in the file and says nothing on a terminal.
        c.fields.remove("run_id");
        for (key, value) in &c.fields {
            let sep = if c.message.is_empty() { "" } else { " " };
            let _ = write!(c.message, "{sep}{key}={}", text(value));
        }
        let level = event.metadata().level().as_str().to_ascii_lowercase();
        let context = if context.is_empty() {
            String::new()
        } else {
            format!(" [{context}]")
        };
        let _ = writeln!(
            std::io::stderr().lock(),
            "nvmod: {level}{context}: {}",
            c.message
        );
    }
}

/// The file, the number of the next record, and the records that wait in memory. All are behind one lock, so the
/// numbers rise in the file.
struct Output {
    file: File,
    next: u64,
    recent: Recent,
}

/// The run log: one redacted [`LogRecord`] per line, written as the events happen. An event that the filter leaves out
/// stays in memory for a while when it is `debug` or above, and is written after all when an `error` follows.
pub struct LogFile {
    output: Mutex<Output>,
    filter: RwLock<WriteFilter>,
    run_id: String,
    redactor: Redactor,
}

/// The layer over a [`LogFile`].
pub struct FileLayer(pub Arc<LogFile>);

impl LogFile {
    /// The log of the run `run_id` in `file`, through `redactor`, with what `filter` takes.
    #[must_use]
    pub fn new(file: File, run_id: String, redactor: Redactor, filter: WriteFilter) -> Self {
        Self {
            output: Mutex::new(Output {
                file,
                next: 0,
                recent: Recent::default(),
            }),
            filter: RwLock::new(filter),
            run_id,
            redactor,
        }
    }

    /// Replaces the filter.
    pub fn set_filter(&self, filter: WriteFilter) {
        if let Ok(mut current) = self.filter.write() {
            *current = filter;
        }
    }

    /// The lines that wait in memory, when they changed since the last call.
    pub fn changed(&self) -> Option<String> {
        self.output.lock().ok()?.recent.changed(Instant::now())
    }

    /// A text for the file: redacted first, so that no cut can hide the start of a secret, and then cut.
    fn text(&self, text: &str) -> String {
        cut(self.redactor.apply(text))
    }

    /// The record of an event: every text that a program or a mod made goes through the redactor.
    fn record(&self, level: Level, target: &str, mut c: Collected) -> LogRecord {
        // The span of the run carries the id too; the layer knows it for threads outside that span as well.
        c.fields.remove("run_id");
        let mut common = take_common(&mut c.fields);
        for value in [
            &mut common.session,
            &mut common.mod_id,
            &mut common.form,
            &mut common.peer,
            &mut common.op,
            &mut common.step,
            &mut common.tool,
            &mut common.tool_version,
        ]
        .into_iter()
        .flatten()
        {
            *value = self.text(value);
        }
        let mut record = LogRecord::new("", level, target, &self.text(&c.message));
        record.run_id = Some(self.run_id.clone());
        record.common = common;
        record.spans = c.spans;
        for (name, value) in c.fields {
            let mut name = field_name(&name);
            let value = match self.redactor.apply_field(&name, value) {
                Value::String(text) => Value::String(cut(text)),
                other => other,
            };
            // `a.b` and `a_b` get the same name; both are kept.
            while record.fields.contains_key(&name) {
                name.push('_');
            }
            record.fields.insert(name, value);
        }
        record
    }

    /// Gives a record its time and number, and writes it or keeps it. A failing disk never fails the command.
    fn add(&self, mut record: LogRecord, write: bool) {
        let Ok(mut output) = self.output.lock() else {
            return;
        };
        record.ts = crate::time::now();
        record.seq = Some(output.next);
        output.next += 1;
        let error = record.level == Level::Error;
        let mut line = LogLine::Record(Box::new(record.clone())).to_json();
        if line.len() > crate::MAX_LINE {
            // No reader takes a line this long; what happened matters more than its values.
            record.fields = Map::new();
            record.fields.insert("fields_cut".to_owned(), json!(true));
            line = LogLine::Record(Box::new(record)).to_json();
        }
        if write {
            if error {
                let block = output.recent.take_block(Instant::now());
                let _ = output.file.write_all(block.as_bytes());
            }
            let _ = writeln!(output.file, "{line}");
        } else {
            output.recent.push(Instant::now(), line);
        }
    }
}

impl<S> Layer<S> for FileLayer
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(&self, attrs: &Attributes<'_>, id: &Id, ctx: Context<'_, S>) {
        remember_span(attrs, id, &ctx);
    }
    fn on_record(&self, id: &Id, values: &Record<'_>, ctx: Context<'_, S>) {
        update_span(id, values, &ctx);
    }
    fn on_event(&self, event: &Event<'_>, ctx: Context<'_, S>) {
        let metadata = event.metadata();
        let (target, level) = (metadata.target(), *metadata.level());
        let (write, off) = match self.0.filter.read() {
            Ok(filter) => (
                filter.takes(target, level),
                !filter.takes(target, tracing::Level::ERROR),
            ),
            Err(_) => return,
        };
        // A module that is off stays off, also when an error follows.
        if !write && (off || level > KEPT_IN_MEMORY) {
            return;
        }
        let record = self.0.record(level_of(level), target, collect(&ctx, event));
        self.0.add(record, write);
    }
}
