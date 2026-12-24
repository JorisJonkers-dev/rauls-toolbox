// SPDX-License-Identifier: GPL-3.0-only
//! The run log and the thread that writes it. The thread that logs only collects the values; redaction, formatting
//! and the disk are the writer's work.

use std::cell::Cell;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use nvdiag_contract::log::{Level, LogLine, LogRecord, RESERVED_KEYS};
use serde_json::{Map, Value, json};

use crate::filter::WriteFilter;
use crate::layer::{Collected, take_common};
use crate::queue::{Lost, MAX_BYTES, Queue};
use crate::recent::{Recent, SYNC_EVERY, SideFile};
use crate::redact::Redactor;
use crate::repeats::Repeats;
use crate::segments::Segments;
use crate::state::runs;

/// How long the end of a program and a panic wait for the writer.
pub const WAIT_FOR_WRITER: Duration = Duration::from_secs(2);
/// The most bytes of one text in a record. A tool's output is cut to the same size before it gets here.
const TEXT_CAP: usize = crate::STDERR_CAP;
/// What stands at the end of a text that was cut.
const CUT_MARK: &str = " [cut]";
/// What an event costs in the queue besides its texts.
const EVENT_BYTES: usize = 256;

thread_local! {
    static IS_WRITER: Cell<bool> = const { Cell::new(false) };
}

/// Whether this thread is the one that writes the log.
pub fn on_writer_thread() -> bool {
    IS_WRITER.get()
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

/// An event on its way to the file.
struct LogEvent {
    ts: String,
    seq: u64,
    level: Level,
    target: String,
    collected: Collected,
    /// The filter lets it into the file. Otherwise it waits in memory for an error.
    write: bool,
}

/// What a value takes in memory, roughly.
fn size(value: &Value) -> usize {
    match value {
        Value::String(text) => text.len(),
        _ => 8,
    }
}

/// The run log, for the threads that log into it. An event that the filter leaves out stays in memory for a while when
/// it is `debug` or above, and is written after all when an `error` follows.
pub struct LogFile {
    queue: Queue<LogEvent>,
    filter: RwLock<WriteFilter>,
    first: PathBuf,
    redact: RecordRedactor,
}

impl LogFile {
    /// The log of the run `run_id`, whose first file is `first`.
    pub fn new(first: PathBuf, run_id: String, redactor: Redactor, filter: WriteFilter) -> Self {
        Self {
            queue: Queue::new(MAX_BYTES),
            filter: RwLock::new(filter),
            first,
            redact: RecordRedactor { run_id, redactor },
        }
    }

    /// Whether the filter lets an event into the file, and whether its module is off.
    pub fn asks(&self, target: &str, level: tracing::Level) -> (bool, bool) {
        self.filter.read().map_or((false, true), |filter| {
            (
                filter.takes(target, level),
                !filter.takes(target, tracing::Level::ERROR),
            )
        })
    }

    /// Replaces the filter.
    pub fn set_filter(&self, filter: WriteFilter) {
        if let Ok(mut current) = self.filter.write() {
            *current = filter;
        }
    }

    /// Hands an event to the writer.
    pub fn push(&self, level: Level, target: &str, collected: Collected, write: bool) {
        let bytes = EVENT_BYTES
            + collected.message.len()
            + collected
                .fields
                .iter()
                .map(|(key, value)| key.len() + size(value))
                .sum::<usize>();
        self.queue.push(level, bytes, |seq| LogEvent {
            ts: crate::time::now(),
            seq,
            level,
            target: target.to_owned(),
            collected,
            write,
        });
    }

    /// Waits until everything logged so far is in the file, or until `limit` is over.
    pub fn flush(&self, limit: Duration) -> bool {
        self.queue.flush(limit)
    }

    /// Writes one error past the writer, which cannot do it any more.
    pub fn write_directly(&self, message: &str) {
        let record = self.redact.record(
            Level::Error,
            module_path!(),
            Collected {
                spans: Vec::new(),
                message: message.to_owned(),
                fields: std::collections::BTreeMap::new(),
            },
        );
        let line = line_of(LogRecord {
            ts: crate::time::now(),
            ..record
        });
        // The newest file of this log.
        let folder = self.first.parent().unwrap_or(&self.first);
        let last = runs(folder)
            .into_iter()
            .flat_map(|run| run.logs)
            .find(|log| log.files.first() == Some(&self.first))
            .and_then(|mut log| log.files.pop())
            .unwrap_or_else(|| self.first.clone());
        if let Ok(mut file) = std::fs::OpenOptions::new().append(true).open(last) {
            // The writer may have stopped in the middle of a line.
            let _ = file.write_all(format!("\n{line}\n").as_bytes());
        }
    }
}

/// Makes records out of events: every text that a program or a mod made goes through the redactor.
#[derive(Clone)]
struct RecordRedactor {
    run_id: String,
    redactor: Redactor,
}

impl RecordRedactor {
    /// A text for the file: redacted first, so that no cut can hide the start of a secret, and then cut.
    fn text(&self, text: &str) -> String {
        cut(self.redactor.apply(text))
    }

    /// The record of an event, still without its time and number.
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
}

/// A record as a line for the file, without the end of the line.
fn line_of(mut record: LogRecord) -> String {
    let line = LogLine::Record(Box::new(record.clone())).to_json();
    if line.len() <= crate::MAX_LINE {
        return line;
    }
    // No reader takes a line this long; what happened matters more than its values.
    record.fields = Map::new();
    record.fields.insert("fields_cut".to_owned(), json!(true));
    LogLine::Record(Box::new(record)).to_json()
}

/// What the writer thread owns.
struct Output {
    segments: Segments,
    recent: Recent,
    repeats: Repeats,
    side: SideFile,
    redact: RecordRedactor,
}

impl Output {
    /// Writes a record or keeps it. A failing disk never fails the program.
    fn add(&mut self, event: LogEvent) {
        let record = LogRecord {
            ts: event.ts,
            seq: Some(event.seq),
            ..self
                .redact
                .record(event.level, &event.target, event.collected)
        };
        let now = Instant::now();
        if !event.write {
            self.recent.push(now, line_of(record));
            return;
        }
        if !self.repeats.is_new(now, &record) {
            return;
        }
        if event.level == Level::Error || record.target == crate::session::TARGET {
            // It is, or may be, the last thing this program says.
            let counted = self.repeats.all(now);
            self.write(counted);
        }
        if event.level == Level::Error {
            let late = self.recent.take_block(now);
            let _ = self.segments.write(&(late + &line_of(record) + "\n"));
        } else {
            self.write([record]);
        }
    }

    /// Writes records as they are.
    fn write(&mut self, records: impl IntoIterator<Item = LogRecord>) {
        for record in records {
            let _ = self.segments.write(&(line_of(record) + "\n"));
        }
    }

    /// Says how many records had no room in the queue.
    fn say_lost(&mut self, seq: u64, lost: Lost) {
        let mut record = LogRecord::new(
            &crate::time::now(),
            Level::Warn,
            module_path!(),
            "records were lost because the log could not be written fast enough",
        );
        record.seq = Some(seq);
        record.run_id = Some(self.redact.run_id.clone());
        record.fields = lost
            .into_iter()
            .map(|(level, count)| (level.to_owned(), json!(count)))
            .collect();
        self.write([record]);
    }

    fn run(mut self, queue: &Queue<LogEvent>) {
        let mut sync = Instant::now() + SYNC_EVERY;
        loop {
            let until = self.repeats.next_due().map_or(sync, |due| due.min(sync));
            let batch = queue.take(until.saturating_duration_since(Instant::now()));
            for event in batch.items {
                self.add(event);
            }
            if let Some((seq, lost)) = batch.lost {
                self.say_lost(seq, lost);
            }
            let now = Instant::now();
            let counted = if batch.last {
                self.repeats.all(now)
            } else {
                self.repeats.due(now)
            };
            self.write(counted);
            if now >= sync {
                if let Some(text) = self.recent.changed(now) {
                    let _ = self.side.write(&text);
                }
                sync = now + SYNC_EVERY;
            }
            queue.done();
            if batch.last {
                return;
            }
        }
    }
}

/// Lets nobody wait for a writer that has ended, also when it ended in a panic.
struct Abandon(Arc<LogFile>);

impl Drop for Abandon {
    fn drop(&mut self) {
        self.0.queue.abandon();
    }
}

/// The writer thread. When this is dropped, the rest is written and the thread ends.
pub struct Writer {
    log: Arc<LogFile>,
    thread: Option<JoinHandle<()>>,
}

impl Writer {
    /// Starts the thread that writes the events of `log` to `segments`.
    pub fn start(log: Arc<LogFile>, segments: Segments) -> Option<Self> {
        let output = Output {
            segments,
            recent: Recent::default(),
            repeats: Repeats::default(),
            side: SideFile::of(&log.first),
            redact: log.redact.clone(),
        };
        let guard = Abandon(log.clone());
        let thread = std::thread::Builder::new()
            .name("run-log".to_owned())
            .spawn(move || {
                IS_WRITER.set(true);
                output.run(&guard.0.queue);
            })
            .ok()?;
        Some(Self {
            log,
            thread: Some(thread),
        })
    }
}

impl Drop for Writer {
    fn drop(&mut self) {
        self.log.queue.close();
        // A disk that hangs must not keep the program from ending.
        if self.log.flush(WAIT_FOR_WRITER)
            && let Some(thread) = self.thread.take()
        {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::{LogReader, ReadItem};
    use nvdata_testkit::TempDir;

    #[test]
    fn an_error_past_the_writer_is_a_record_in_the_newest_file() {
        let dir = TempDir::new("writer-direct");
        let first = dir.path().join("run.ndjson");
        std::fs::write(&first, "").unwrap();
        let last = dir.path().join("run.0001.ndjson");
        std::fs::write(&last, "half a li").unwrap();
        let filter = WriteFilter::level(tracing::level_filters::LevelFilter::INFO);
        let log = LogFile::new(first.clone(), "run".to_owned(), Redactor::new(), filter);
        log.write_directly("the writer stopped");
        assert_eq!(std::fs::read_to_string(first).unwrap(), "");
        let items: Vec<_> = LogReader::open(&last)
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let [
            ReadItem::Malformed { .. },
            ReadItem::Line(LogLine::Record(record)),
        ] = &items[..]
        else {
            panic!("{items:?}");
        };
        assert_eq!(record.msg, "the writer stopped");
    }

    #[test]
    fn nobody_waits_for_a_writer_that_panicked() {
        let filter = WriteFilter::level(tracing::level_filters::LevelFilter::INFO);
        let log = Arc::new(LogFile::new(
            PathBuf::from("none"),
            "run".to_owned(),
            Redactor::new(),
            filter,
        ));
        let event = || Collected {
            spans: Vec::new(),
            message: "m".to_owned(),
            fields: std::collections::BTreeMap::new(),
        };
        log.push(Level::Info, "a", event(), true);
        assert!(!log.flush(Duration::from_millis(1)));
        let guard = Abandon(log.clone());
        let ended = std::thread::spawn(move || {
            let _guard = guard;
            panic!("a fault in the writer");
        });
        assert!(ended.join().is_err());
        log.push(Level::Error, "a", event(), true);
        assert!(log.flush(Duration::from_millis(1)));
    }
}
