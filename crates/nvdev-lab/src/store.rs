// SPDX-License-Identifier: GPL-3.0-only

//! The lab store: what the lab keeps on disk.
//!
//! The store lives outside the repository. It holds one folder per run:
//!
//! ```text
//! runs/<yyyy-mm>/<run_id>/run.json     the run record, schema `lab.run/1`
//! runs/<yyyy-mm>/<run_id>/events.log   redacted log lines
//! fixtures/<name>.esp                  generated fixtures
//! ```
//!
//! State is on disk and nowhere else, so several lab processes can share one store. A run
//! folder is claimed by creating it, which only one process can do.

use std::ffi::OsString;
use std::fmt;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::redact::Redactor;
use crate::request::{RunSummary, Verdict};
use crate::sandbox::{Sandbox, SandboxError};

/// The schema name of a run record.
pub const RUN_SCHEMA: &str = "lab.run/1";

/// The record of one run, as stored in `run.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunRecord {
    /// Always [`RUN_SCHEMA`].
    pub schema: String,
    /// The id of the run.
    pub run_id: String,
    /// The name of the request that made the run.
    pub kind: String,
    /// When the run started, in seconds since the Unix epoch.
    pub started_at: u64,
    /// How the run ended.
    pub verdict: Verdict,
}

/// Why the store could not do something.
#[derive(Debug)]
pub enum StoreError {
    /// The store folder is inside a git repository.
    InsideRepository,
    /// No place for the store is known: neither a parameter nor the environment names one.
    NoRoot,
    /// A run id does not have the form the store gives out.
    BadRunId,
    /// No run with this id exists.
    NoSuchRun,
    /// A run record could not be read as [`RUN_SCHEMA`].
    BadRecord,
    /// No free run id was found for this second.
    Crowded,
    /// The sandbox refused a path.
    Sandbox(SandboxError),
    /// The file system refused.
    Io(io::Error),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InsideRepository => {
                f.write_str("the lab store must be outside every git repository")
            }
            Self::NoRoot => f.write_str(
                "no place for the lab store is known; set RAUL_LAB_STORE or pass a store folder",
            ),
            Self::BadRunId => f.write_str("that is not a run id"),
            Self::NoSuchRun => f.write_str("no run has that id"),
            Self::BadRecord => f.write_str("a run record in the store cannot be read"),
            Self::Crowded => f.write_str("too many runs started in the same second"),
            Self::Sandbox(error) => error.fmt(f),
            Self::Io(error) => write!(f, "the file system refused: {}", error.kind()),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<SandboxError> for StoreError {
    fn from(error: SandboxError) -> Self {
        Self::Sandbox(error)
    }
}

/// The folder of the store when no parameter names one.
///
/// `env` looks up an environment variable. The order is `RAUL_LAB_STORE`, then
/// `$XDG_STATE_HOME/raul-lab`, then `$HOME/.local/state/raul-lab`, then
/// `%LOCALAPPDATA%\\raul-lab`.
pub fn default_root(env: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let absolute = |key: &str| {
        env(key)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    absolute("RAUL_LAB_STORE")
        .or_else(|| absolute("XDG_STATE_HOME").map(|dir| dir.join("raul-lab")))
        .or_else(|| absolute("HOME").map(|dir| dir.join(".local/state/raul-lab")))
        .or_else(|| absolute("LOCALAPPDATA").map(|dir| dir.join("raul-lab")))
}

/// The lab store.
#[derive(Debug, Clone)]
pub struct Store {
    sandbox: Sandbox,
    redactor: Redactor,
}

impl Store {
    /// Opens the store at `root`, creating it when it does not exist.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::InsideRepository`] when `root` is inside a git repository, and
    /// other errors when the folder cannot be created.
    pub fn open(root: &Path, redactor: Redactor) -> Result<Self, StoreError> {
        if !root.is_absolute() {
            return Err(StoreError::NoRoot);
        }
        if root.ancestors().any(|folder| folder.join(".git").exists()) {
            return Err(StoreError::InsideRepository);
        }
        let sandbox = Sandbox::open(root)?;
        if sandbox
            .root()
            .ancestors()
            .any(|folder| folder.join(".git").exists())
        {
            return Err(StoreError::InsideRepository);
        }
        Ok(Self { sandbox, redactor })
    }

    /// The sandbox of the store.
    #[must_use]
    pub fn sandbox(&self) -> &Sandbox {
        &self.sandbox
    }

    /// Starts a run of `kind` at time `now` and returns its record.
    ///
    /// # Errors
    ///
    /// Returns an error when no run folder can be created.
    pub fn start_run(&self, kind: &str, now: u64) -> Result<RunRecord, StoreError> {
        let (year, month, day) = civil_date(now / 86_400);
        let month_folder = format!("runs/{year:04}-{month:02}");
        std::fs::create_dir_all(self.sandbox.resolve(&month_folder)?)?;
        for attempt in 0..100_u32 {
            let run_id = format!(
                "{year:04}{month:02}{day:02}-{:05}-{attempt:02}",
                now % 86_400
            );
            let folder = self.sandbox.resolve(&format!("{month_folder}/{run_id}"))?;
            match std::fs::create_dir(&folder) {
                Ok(()) => {
                    let record = RunRecord {
                        schema: RUN_SCHEMA.to_owned(),
                        run_id,
                        kind: kind.to_owned(),
                        started_at: now,
                        verdict: Verdict::Running,
                    };
                    self.write_record(&record)?;
                    return Ok(record);
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error.into()),
            }
        }
        Err(StoreError::Crowded)
    }

    /// Records how a run ended.
    ///
    /// # Errors
    ///
    /// Returns an error when the record cannot be written.
    pub fn finish_run(&self, record: &mut RunRecord, verdict: Verdict) -> Result<(), StoreError> {
        record.verdict = verdict;
        self.write_record(record)
    }

    /// Appends one line to the log of a run. The line is redacted before it is written.
    ///
    /// # Errors
    ///
    /// Returns an error when the run id is malformed or the log cannot be written.
    pub fn log(&self, run_id: &str, line: &str) -> Result<(), StoreError> {
        let path = self
            .sandbox
            .resolve(&format!("{}/events.log", run_folder(run_id)?))?;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        let redacted = self.redactor.redact(line).replace(['\n', '\r'], " ");
        writeln!(file, "{redacted}")?;
        Ok(())
    }

    /// Reads the record of one run.
    ///
    /// # Errors
    ///
    /// Returns an error when the id is malformed, the run does not exist or its record
    /// cannot be read.
    pub fn run(&self, run_id: &str) -> Result<RunRecord, StoreError> {
        let path = self
            .sandbox
            .resolve(&format!("{}/run.json", run_folder(run_id)?))?;
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Err(StoreError::NoSuchRun);
            }
            Err(error) => return Err(error.into()),
        };
        let record: RunRecord = serde_json::from_str(&text).map_err(|_| StoreError::BadRecord)?;
        if record.schema == RUN_SCHEMA && record.run_id == run_id {
            Ok(record)
        } else {
            Err(StoreError::BadRecord)
        }
    }

    /// Every run in the store, oldest first. Folders that are not runs are skipped.
    ///
    /// # Errors
    ///
    /// Returns an error when the store cannot be read.
    pub fn runs(&self) -> Result<Vec<RunSummary>, StoreError> {
        let mut ids = Vec::new();
        for month in read_dir_names(&self.sandbox.resolve("runs")?)? {
            for run_id in read_dir_names(&self.sandbox.resolve(&format!("runs/{month}"))?)? {
                if run_folder(&run_id)
                    .is_ok_and(|folder| folder == format!("runs/{month}/{run_id}"))
                {
                    ids.push(run_id);
                }
            }
        }
        ids.sort_unstable();
        let mut runs = Vec::with_capacity(ids.len());
        for run_id in ids {
            match self.run(&run_id) {
                Ok(record) => runs.push(RunSummary {
                    run_id: record.run_id,
                    kind: record.kind,
                    started_at: record.started_at,
                    verdict: record.verdict,
                }),
                Err(StoreError::NoSuchRun | StoreError::BadRecord) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(runs)
    }

    fn write_record(&self, record: &RunRecord) -> Result<(), StoreError> {
        let name = format!("{}/run.json", run_folder(&record.run_id)?);
        let mut text = serde_json::to_string_pretty(record).map_err(io::Error::other)?;
        text.push('\n');
        self.sandbox.write(&name, text.as_bytes())?;
        Ok(())
    }
}

/// The folder of a run below the store root, from its id.
fn run_folder(run_id: &str) -> Result<String, StoreError> {
    let bytes = run_id.as_bytes();
    let shape_ok = bytes.len() == 17
        && bytes.iter().enumerate().all(|(at, byte)| match at {
            8 | 14 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if shape_ok {
        Ok(format!("runs/{}-{}/{run_id}", &run_id[..4], &run_id[4..6]))
    } else {
        Err(StoreError::BadRunId)
    }
}

/// The names of the folders in `folder`. A folder that does not exist has none.
fn read_dir_names(folder: &Path) -> Result<Vec<String>, StoreError> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_dir()
            && let Ok(name) = entry.file_name().into_string()
        {
            names.push(name);
        }
    }
    Ok(names)
}

/// The calendar date of a day counted from 1970-01-01, as year, month and day.
fn civil_date(days_since_epoch: u64) -> (u64, u64, u64) {
    // The usual era arithmetic for the proleptic Gregorian calendar, for dates from 1970 on.
    let z = days_since_epoch + 719_468;
    let era = z / 146_097;
    let day_of_era = z % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-12-13 00:00:00 UTC.
    const NOW: u64 = 1_797_120_000;

    fn store() -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().unwrap();
        let redactor = Redactor::new().home(Path::new("/home/madeup"));
        let store = Store::open(&dir.path().join("store"), redactor).unwrap();
        (dir, store)
    }

    #[test]
    fn dates_come_out_right() {
        assert_eq!(civil_date(0), (1970, 1, 1));
        assert_eq!(civil_date(NOW / 86_400), (2026, 12, 13));
        assert_eq!(civil_date(19_782), (2024, 2, 29));
        assert_eq!(civil_date(19_783), (2024, 3, 1));
    }

    #[test]
    fn a_run_is_stored_listed_and_finished() {
        let (_dir, store) = store();
        let mut run = store.start_run("status", NOW + 61).unwrap();
        assert_eq!(run.run_id, "20261213-00061-00");
        assert_eq!(store.run(&run.run_id).unwrap().verdict, Verdict::Running);
        store.finish_run(&mut run, Verdict::Pass).unwrap();
        let runs = store.runs().unwrap();
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].verdict, Verdict::Pass);
        assert!(
            store
                .sandbox()
                .root()
                .join("runs/2026-12/20261213-00061-00/run.json")
                .is_file()
        );
    }

    #[test]
    fn two_runs_in_one_second_get_different_ids() {
        let (_dir, store) = store();
        let first = store.start_run("a", NOW).unwrap();
        let second = store.start_run("b", NOW).unwrap();
        assert_ne!(first.run_id, second.run_id);
        let kinds: Vec<_> = store.runs().unwrap().into_iter().map(|r| r.kind).collect();
        assert_eq!(kinds, ["a", "b"]);
    }

    #[test]
    fn log_lines_are_redacted_before_they_reach_the_disk() {
        let (_dir, store) = store();
        let run = store.start_run("a", NOW).unwrap();
        store
            .log(&run.run_id, "read /home/madeup/x\nfor 76561190000000000")
            .unwrap();
        let log = std::fs::read_to_string(
            store
                .sandbox()
                .root()
                .join("runs/2026-12")
                .join(&run.run_id)
                .join("events.log"),
        )
        .unwrap();
        assert_eq!(log, "read ~/x for <id>\n");
    }

    #[test]
    fn a_run_id_is_never_a_path() {
        let (_dir, store) = store();
        for id in ["../../x", "20261213-00061-0/", "", "2026121300061000000"] {
            assert!(matches!(store.run(id), Err(StoreError::BadRunId)), "{id}");
            assert!(store.log(id, "x").is_err());
        }
        assert!(matches!(
            store.run("20261213-00061-00"),
            Err(StoreError::NoSuchRun)
        ));
    }

    #[test]
    fn a_store_inside_a_repository_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join(".git")).unwrap();
        assert!(matches!(
            Store::open(&dir.path().join("a/store"), Redactor::new()),
            Err(StoreError::InsideRepository)
        ));
        assert!(!dir.path().join("a").exists());
    }

    #[test]
    fn the_default_root_follows_the_environment() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |key: &str| {
                pairs
                    .iter()
                    .find(|(name, _)| *name == key)
                    .map(|(_, value)| OsString::from(value))
            }
        };
        assert_eq!(default_root(env(&[])), None);
        assert_eq!(default_root(env(&[("RAUL_LAB_STORE", "relative")])), None);
        if !cfg!(windows) {
            assert_eq!(
                default_root(env(&[("HOME", "/made"), ("XDG_STATE_HOME", "/state")])),
                Some(PathBuf::from("/state/raul-lab"))
            );
            assert_eq!(
                default_root(env(&[("HOME", "/made")])),
                Some(PathBuf::from("/made/.local/state/raul-lab"))
            );
        }
    }
}
