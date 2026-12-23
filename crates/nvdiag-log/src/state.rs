// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-runlog
//! Where the run logs live, and how many are kept.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The most run logs kept.
pub const KEEP_RUNS: usize = 20;
/// The most bytes of run logs kept.
pub const KEEP_BYTES: u64 = 50 * 1024 * 1024;

/// The state directory of nvmod: `NVMOD_STATE_DIR`; else `$XDG_STATE_HOME/nvmod`, or `~/.local/state/nvmod`;
/// on Windows `%LOCALAPPDATA%\nvmod`. The run logs are in its `logs` folder.
#[must_use]
pub fn state_dir() -> PathBuf {
    let var = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if let Some(dir) = var("NVMOD_STATE_DIR") {
        return dir;
    }
    if cfg!(windows) {
        return var("LOCALAPPDATA")
            .unwrap_or_else(|| PathBuf::from("."))
            .join("nvmod");
    }
    var("XDG_STATE_HOME")
        .or_else(|| var("HOME").map(|h| h.join(".local").join("state")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("nvmod")
}

/// The folder of the run logs inside the state directory `state`.
#[must_use]
pub fn logs_dir(state: &Path) -> PathBuf {
    state.join("logs")
}

/// One run in the folder of the logs. Raul and the programs it starts are one run, and each writes a log of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// The id of the run.
    pub id: String,
    /// The log of each program, the program that began the run first.
    pub logs: Vec<ProgramLog>,
}

/// The files that one program wrote in one run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramLog {
    /// The name of its first file, without `.ndjson`: the id of the run, and for a program that another one started
    /// also its own name and process id.
    pub name: String,
    /// Its files, in the order in which they were written.
    pub files: Vec<PathBuf>,
}

/// Takes the name of a file apart: the run, and the name of the log it belongs to. The names are `<run>.ndjson` and
/// `<run>.<program>-<process>.ndjson`, and with `.0001` and so on before the end for the files that follow. No part
/// has a dot in it.
fn parts(name: &str) -> Option<(&str, &str)> {
    let log = name.strip_suffix(".ndjson")?;
    let log = match log.rsplit_once('.') {
        Some((before, number)) if number.bytes().all(|b| b.is_ascii_digit()) => before,
        _ => log,
    };
    let run = log.split('.').next()?;
    (!run.is_empty()).then_some((run, log))
}

/// The runs in the folder `logs`, the oldest first. Run ids start with a UTC timestamp, so the name order is
/// the age order. A folder that is missing or cannot be read holds none.
#[must_use]
pub fn runs(logs: &Path) -> Vec<Run> {
    let mut found: BTreeMap<String, BTreeMap<String, Vec<PathBuf>>> = BTreeMap::new();
    for path in fs::read_dir(logs)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
    {
        if let Some(name) = path.file_name().and_then(|name| name.to_str())
            && let Some((run, log)) = parts(name)
        {
            let logs = found.entry(run.to_owned()).or_default();
            logs.entry(log.to_owned()).or_default().push(path);
        }
    }
    found
        .into_iter()
        .map(|(id, logs)| Run {
            id,
            logs: logs
                .into_iter()
                .map(|(name, mut files)| {
                    // The name without its extension, so that the first file comes before the numbered ones.
                    files.sort_by(|a, b| a.file_stem().cmp(&b.file_stem()));
                    ProgramLog { name, files }
                })
                .collect(),
        })
        .collect()
}

/// Delete the oldest runs in `logs` until at most `keep_runs` runs and `keep_bytes` bytes are left. The newest run
/// always stays, and so does one that a program still writes. Failures are ignored: a log that cannot be removed is
/// not a reason to fail a command.
pub fn prune(logs: &Path, keep_runs: usize, keep_bytes: u64) {
    let runs: Vec<(Run, u64)> = runs(logs)
        .into_iter()
        .map(|run| {
            let files = run.logs.iter().flat_map(|log| &log.files);
            let bytes = files.map(|file| fs::metadata(file).map_or(0, |m| m.len()));
            let bytes = bytes.sum();
            (run, bytes)
        })
        .collect();
    let mut total: u64 = runs.iter().map(|(_, bytes)| bytes).sum();
    let mut count = runs.len();
    for (run, bytes) in &runs[..runs.len().saturating_sub(1)] {
        if count <= keep_runs.max(1) && total <= keep_bytes {
            break;
        }
        let going_on = |log: &ProgramLog| logs.join(format!("{}.live", log.name)).exists();
        if run.logs.iter().any(going_on) {
            continue;
        }
        // The first file goes last: it says which run the others belong to.
        let mut files = run.logs.iter().flat_map(|log| &log.files).rev();
        if files.all(|file| fs::remove_file(file).is_ok()) {
            total -= bytes;
            count -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;

    #[test]
    fn the_oldest_runs_go_first() {
        let dir = TempDir::new("prune-count");
        for n in 0..5 {
            fs::write(dir.path().join(format!("2026010{n}T000000-1.ndjson")), "x").unwrap();
        }
        fs::write(dir.path().join("20260101T000000-1.0001.ndjson"), "x").unwrap();
        fs::write(dir.path().join("keep.txt"), "x").unwrap();
        prune(dir.path(), 3, u64::MAX);
        let mut left: Vec<String> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(
            left,
            [
                "20260102T000000-1.ndjson",
                "20260103T000000-1.ndjson",
                "20260104T000000-1.ndjson",
                "keep.txt"
            ]
        );
    }

    #[test]
    fn the_runs_are_listed_by_age_and_nothing_else_is() {
        let dir = TempDir::new("runs-order");
        for name in [
            "b-1.ndjson",
            "a-1.0002.ndjson",
            "a-1-02.ndjson",
            "a-1.0001.ndjson",
            "a-1.game-7.0001.ndjson",
            "a-1.game-7.ndjson",
            ".ndjson",
            "a-1.ndjson",
            "notes.txt",
        ] {
            fs::write(dir.path().join(name), "x").unwrap();
        }
        let names: Vec<_> = runs(dir.path())
            .into_iter()
            .flat_map(|run| run.logs)
            .map(|log| (log.name, log.files.len()))
            .collect();
        let expected = [("a-1", 3), ("a-1.game-7", 2), ("a-1-02", 1), ("b-1", 1)];
        assert_eq!(names, expected.map(|(log, files)| (log.to_owned(), files)));
        let first = &runs(dir.path())[0];
        assert_eq!((first.id.as_str(), first.logs.len()), ("a-1", 2));
        let files = &first.logs[0].files;
        assert!(files[0].ends_with("a-1.ndjson") && files[2].ends_with("a-1.0002.ndjson"));
        assert_eq!(runs(&dir.path().join("none")), []);
    }

    #[test]
    fn the_size_cap_removes_old_runs_but_never_the_newest() {
        let dir = TempDir::new("prune-bytes");
        for n in 0..3 {
            fs::write(
                dir.path().join(format!("2026010{n}T000000-1.ndjson")),
                "0123456789",
            )
            .unwrap();
        }
        prune(dir.path(), 20, 15);
        let left = fs::read_dir(dir.path()).unwrap().count();
        assert_eq!(left, 1);
        assert!(dir.path().join("20260102T000000-1.ndjson").exists());
        prune(dir.path(), 20, 0);
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn a_run_that_goes_on_is_never_removed() {
        let dir = TempDir::new("prune-live");
        for n in 0..4 {
            fs::write(dir.path().join(format!("2026010{n}T000000-1.ndjson")), "x").unwrap();
        }
        fs::write(dir.path().join("20260101T000000-1.game-7.ndjson"), "x").unwrap();
        fs::write(dir.path().join("20260101T000000-1.game-7.live"), "").unwrap();
        prune(dir.path(), 1, 0);
        let left: Vec<String> = runs(dir.path()).into_iter().map(|run| run.id).collect();
        assert_eq!(left, ["20260101T000000-1", "20260103T000000-1"]);
    }
}
