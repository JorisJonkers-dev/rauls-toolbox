// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-runlog
//! One run of a command: its id, its run log, the subscriber and the panic hook.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Instant, SystemTime};

use nvdiag_contract::log::{LOG_SCHEMA_VERSION, LogHeader};
use tracing::span::EnteredSpan;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::{Registry, reload};

use crate::filter::WriteFilter;
use crate::layer::{FileLayer, KEPT_IN_MEMORY, StderrLayer};
use crate::recent::recover;
use crate::redact::Redactor;
use crate::segments::{Limits, Segments};
use crate::state::{KEEP_BYTES, KEEP_RUNS, logs_dir, prune, state_dir};
use crate::writer::{LogFile, WAIT_FOR_WRITER, Writer, on_writer_thread};

/// The module of the records about the run itself.
pub const TARGET: &str = module_path!();

static RUN_ID: OnceLock<String> = OnceLock::new();

/// The id of the current run, once [`Session::start`] has made or joined one. The runner passes it to tools as
/// `NVMOD_RUN_ID`.
#[must_use]
pub fn run_id() -> Option<&'static str> {
    RUN_ID.get().map(String::as_str)
}

/// How a run logs.
#[derive(Debug, Clone)]
pub struct Config {
    /// The command, for the `op` key (`install`, `mods reorder`, ...). Never its arguments.
    pub op: String,
    /// The version of the program, for the header.
    pub version: String,
    /// Where to write; `None` is the default state directory ([`state_dir`]).
    pub state_dir: Option<PathBuf>,
    /// Redaction of the file.
    pub redactor: Redactor,
    /// The level of the text on standard error (default `warn`).
    pub stderr_level: LevelFilter,
    /// Write a run log (false only for `--help` and `--version`).
    pub write_file: bool,
}

/// A started run. Keep it until the command is over and call [`Session::finish`].
pub struct Session {
    run_id: String,
    started: Instant,
    log_path: Option<PathBuf>,
    log: Option<Arc<LogFile>>,
    most: Option<reload::Handle<LevelFilter, Registry>>,
    stderr_level: LevelFilter,
    writer: Option<Writer>,
    _span: Option<EnteredSpan>,
}

/// The most detailed level that anything needs: the file, the memory or standard error.
fn most(filter: &WriteFilter, stderr_level: LevelFilter) -> LevelFilter {
    filter
        .most()
        .max(LevelFilter::from_level(KEPT_IN_MEMORY))
        .max(stderr_level)
}

/// The variable in which a program hands its run id to the programs it starts.
const RUN_ID_VARIABLE: &str = "NVMOD_RUN_ID";

/// The run that this program joins, when another program started it. It becomes part of the name of a file, so
/// anything that does not look like one of our ids is no id. Their order is the age of the runs.
fn joined_run(id: Option<String>) -> Option<String> {
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    id.filter(|id| {
        // `<date>T<time>-<process>`, and sometimes one more number.
        let mut parts = id.split('-');
        let time = parts.next().and_then(|time| time.split_once('T'));
        id.len() <= 64
            && time.is_some_and(|(date, time)| date.len() == 8 && digits(date) && digits(time))
            && (1..=2).contains(&id.matches('-').count())
            && parts.all(digits)
    })
}

/// The name of this program, from the name of its file.
fn program() -> String {
    let path = std::env::current_exe().unwrap_or_default();
    let name: String = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .collect();
    if name.is_empty() {
        "unknown".to_owned()
    } else {
        name
    }
}

/// Makes the first file of a log in `logs`. Returns it with its name without `.ndjson`: `base`, or that with a number
/// when there is one already.
fn create_log(logs: &Path, base: &str) -> Option<(File, String)> {
    for n in 1..100 {
        let name = if n == 1 {
            base.to_owned()
        } else {
            format!("{base}-{n:02}")
        };
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(logs.join(format!("{name}.ndjson")))
        {
            Ok(file) => return Some((file, name)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(_) => return None,
        }
    }
    None
}

impl Session {
    /// Start the run: make the run id, open `logs/<run_id>.ndjson` (after removing the oldest runs), write the
    /// header, or join the run of the program that started this one and open `logs/<run_id>.<program>-<process>.ndjson`, install the subscriber and the panic hook, and enter the root span. A log that cannot be
    /// written is skipped without a word: the command still runs.
    #[must_use]
    pub fn start(config: Config) -> Session {
        let joined = joined_run(std::env::var(RUN_ID_VARIABLE).ok());
        Self::start_in(config, joined.as_deref())
    }

    fn start_in(config: Config, joined: Option<&str>) -> Session {
        let now = SystemTime::now();
        let process = std::process::id();
        let program = program();
        let state = config.state_dir.clone().unwrap_or_else(state_dir);
        let logs = logs_dir(&state);
        let mut id = joined.map_or_else(
            || format!("{}-{process}", crate::time::compact(now)),
            str::to_owned,
        );
        let mut file = None;
        let mut first = PathBuf::new();
        if config.write_file && fs::create_dir_all(&logs).is_ok() {
            recover(&logs);
            let base = if joined.is_some() {
                format!("{id}.{program}-{process}")
            } else {
                // Only the program that begins a run removes old ones, so no run loses its start.
                prune(&logs, KEEP_RUNS - 1, KEEP_BYTES);
                id.clone()
            };
            if let Some((created, name)) = create_log(&logs, &base) {
                file = Some(created);
                first = logs.join(format!("{name}.ndjson"));
                if joined.is_none() {
                    id = name;
                }
            }
        }
        let log_path = file.is_some().then(|| first.clone());
        let segments = file.map(|file| {
            let header = LogHeader {
                log_schema: LOG_SCHEMA_VERSION,
                run_id: id.clone(),
                program,
                version: config.version,
                ts: crate::time::format_time(now),
                os: std::env::consts::OS.to_owned(),
                arch: std::env::consts::ARCH.to_owned(),
                gpu: None,
                segment: 0,
            };
            Segments::start(first.clone(), file, header, Limits::NORMAL)
        });
        let _ = RUN_ID.set(id.clone());
        let file_level = if config.stderr_level > LevelFilter::INFO {
            config.stderr_level
        } else {
            LevelFilter::INFO
        };
        let filter = WriteFilter::level(file_level);
        let max = if segments.is_some() {
            most(&filter, config.stderr_level)
        } else {
            config.stderr_level
        };
        let log = segments
            .is_some()
            .then(|| Arc::new(LogFile::new(first, id.clone(), config.redactor, filter)));
        let writer = log
            .clone()
            .zip(segments)
            .and_then(|(log, segments)| Writer::start(log, segments));
        let (max, handle) = reload::Layer::new(max);
        let subscriber = tracing_subscriber::registry()
            .with(max)
            .with(StderrLayer::new(config.stderr_level))
            .with(log.clone().map(FileLayer));
        let installed = tracing::subscriber::set_global_default(subscriber).is_ok();
        let span =
            installed.then(|| tracing::info_span!("run", run_id = %id, op = %config.op).entered());
        install_panic_hook(log_path.clone(), log.clone());
        Session {
            run_id: id,
            started: Instant::now(),
            log_path,
            log,
            most: installed.then_some(handle),
            stderr_level: config.stderr_level,
            writer,
            _span: span,
        }
    }

    /// The id of this run.
    #[must_use]
    pub fn run_id(&self) -> &str {
        &self.run_id
    }

    /// The run log, when one is being written.
    #[must_use]
    pub fn log_path(&self) -> Option<&Path> {
        self.log_path.as_deref()
    }

    /// Changes what goes into the file from now on. What standard error shows stays the same.
    pub fn set_filter(&self, filter: WriteFilter) {
        let (Some(log), Some(handle)) = (&self.log, &self.most) else {
            return;
        };
        let most = most(&filter, self.stderr_level);
        // The outer level never stands below what the file takes at that moment.
        let _ = handle.modify(|current| *current = most.max(*current));
        log.set_filter(filter);
        let _ = handle.reload(most);
    }

    /// Record the end of the command: its exit code and how long it took.
    pub fn finish(self, exit_code: u8) {
        let duration_ms = u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX);
        tracing::info!(
            exit_code = u64::from(exit_code),
            duration_ms,
            "command finished"
        );
        drop(self.writer);
    }
}

/// What a person reads after a panic of `program`: that it is a bug, where the run log is, and how to report it.
fn panic_text(program: &str, log_path: Option<&Path>) -> String {
    let log = log_path.map_or_else(String::new, |path| {
        format!("{program}: the run log is {}\n", path.display())
    });
    format!(
        "{program}: this is a bug in {program}.\n{log}{program}: `raul-legacy support-bundle` collects what a bug report needs; nothing is sent anywhere.\n"
    )
}

/// On a panic: log it, say that it is a bug, where the run log is and how to make a support bundle, then run the
/// hook that was there (the exit code stays the one a panic always had).
fn install_panic_hook(log_path: Option<PathBuf>, log: Option<Arc<LogFile>>) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        match &log {
            Some(log) if on_writer_thread() => {
                // The message of the panic may hold the very text that the redactor could not deal with.
                let place = info.location().map_or_default(ToString::to_string);
                log.write_directly(&format!("the writer of the log panicked at {place}"));
            }
            _ => tracing::error!(panic = %info, "the program panicked"),
        }
        if let Some(log) = &log
            && !on_writer_thread()
        {
            let _ = log.flush(WAIT_FOR_WRITER);
        }
        let _ = std::io::stderr()
            .lock()
            .write_all(panic_text(&program(), log_path.as_deref()).as_bytes());
        previous(info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::{LogReader, ReadItem};
    use nvdata_testkit::TempDir;
    use nvdiag_contract::log::LogLine;
    use nvdiag_testkit::{covers, ids};

    #[test]
    fn a_started_program_writes_a_log_of_its_own_in_the_run_it_joins() {
        covers(&[ids::log::run::RUN_LOG_PROGRAMS]);
        let state = TempDir::new("session-joined");
        let logs = logs_dir(state.path());
        fs::create_dir_all(&logs).unwrap();
        for n in 0..=KEEP_RUNS {
            fs::write(logs.join(format!("run-{n:02}.ndjson")), "").unwrap();
        }
        let session = Session::start_in(
            Config {
                op: "play".to_owned(),
                version: "1".to_owned(),
                state_dir: Some(state.path().to_owned()),
                redactor: Redactor::new(),
                stderr_level: LevelFilter::OFF,
                write_file: true,
            },
            Some("run-00"),
        );
        assert_eq!(session.run_id(), "run-00");
        let path = session.log_path().unwrap().to_owned();
        session.finish(0);
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let own = format!("run-00.{}-{}", program(), std::process::id());
        assert_eq!(name, own);
        let first = LogReader::open(&path).unwrap().next().unwrap().unwrap();
        let ReadItem::Line(LogLine::Header(header)) = first else {
            panic!("no header");
        };
        assert_eq!(
            (header.run_id.as_str(), header.program),
            ("run-00", program())
        );
        // Removing old runs is left to the program that began the run.
        assert_eq!(crate::state::runs(&logs).len(), KEEP_RUNS + 1);
    }

    #[test]
    fn after_a_panic_the_program_that_runs_is_named_and_the_log_only_when_there_is_one() {
        let text = panic_text("raul", Some(Path::new("/s/run.ndjson")));
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines[..2],
            [
                "raul: this is a bug in raul.",
                "raul: the run log is /s/run.ndjson"
            ]
        );
        assert!(lines[2].starts_with("raul: ") && lines.len() == 3, "{text}");
        assert!(!panic_text("raul", None).contains("run log"));
    }

    #[test]
    fn only_what_looks_like_a_run_id_is_joined() {
        for (id, joined) in [
            ("20260101T000000000-12", true),
            ("20260101T000000000-12-02", true),
            ("", false),
            ("../../etc", false),
            ("a.b", false),
            ("a b", false),
            ("zzz", false),
            ("20260101T000000000", false),
            ("20260101T000000000-", false),
            ("20260101T000000000-12/x", false),
        ] {
            assert_eq!(joined_run(Some(id.to_owned())).is_some(), joined, "{id}");
        }
        let long = format!("20260101T0-{}", "1".repeat(64));
        assert_eq!(joined_run(Some(long)), None);
        assert_eq!(joined_run(None), None);
    }
}
