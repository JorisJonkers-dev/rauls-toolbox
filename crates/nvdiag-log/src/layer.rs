// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-runlog
//! The two `tracing` layers a program installs: human text on standard error, and the redacted NDJSON run log.

use std::collections::BTreeMap;
use std::fmt::{Debug, Write as _};
use std::io::Write;
use std::sync::Arc;

use nvdiag_contract::log::{CommonKeys, Level};
use serde_json::{Value, json};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Record};
use tracing::{Event, Id, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::Context;
use tracing_subscriber::registry::LookupSpan;

use crate::redact::{KEY_MASK, for_screen, names_a_secret};
use crate::writer::{self, LogFile};

/// The most detailed level that is kept in memory when the filter leaves it out of the file.
pub const KEPT_IN_MEMORY: tracing::Level = tracing::Level::DEBUG;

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
pub struct Collected {
    pub spans: Vec<String>,
    pub message: String,
    pub fields: BTreeMap<String, Value>,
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
pub fn take_common(fields: &mut BTreeMap<String, Value>) -> CommonKeys {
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
        c.message = for_screen(&c.message);
        for (key, value) in &c.fields {
            let sep = if c.message.is_empty() { "" } else { " " };
            let value = match value {
                Value::Bool(_) => text(value),
                _ if names_a_secret(key) => KEY_MASK.to_owned(),
                _ => for_screen(&text(value)),
            };
            let _ = write!(c.message, "{sep}{key}={value}");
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

/// The layer that hands events to the writer of the run log.
pub struct FileLayer(pub Arc<LogFile>);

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
        if writer::on_writer_thread() {
            // The writer would wait for itself.
            return;
        }
        let metadata = event.metadata();
        let (target, level) = (metadata.target(), *metadata.level());
        let (write, off) = self.0.asks(target, level);
        // A module that is off stays off, also when an error follows.
        if !write && (off || level > KEPT_IN_MEMORY) {
            return;
        }
        self.0
            .push(level_of(level), target, collect(&ctx, event), write);
    }
}
