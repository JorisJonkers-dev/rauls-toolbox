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

/// One run in the folder of the logs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    /// The id of the run.
    pub id: String,
    /// Its files, in the order in which they were written.
    pub files: Vec<PathBuf>,
}

/// The runs in the folder `logs`, the oldest first. Run ids start with a UTC timestamp, so the name order is
/// the age order. A folder that is missing or cannot be read holds none.
#[must_use]
pub fn runs(logs: &Path) -> Vec<Run> {
    let mut found: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for path in fs::read_dir(logs)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
    {
        // `<run>.ndjson` and then `<run>.0001.ndjson` and so on. The id has no dot.
        if path.extension().is_some_and(|x| x == "ndjson")
            && let Some(name) = path.file_name().and_then(|name| name.to_str())
            && let Some((id, _)) = name.split_once('.')
        {
            found.entry(id.to_owned()).or_default().push(path);
        }
    }
    found
        .into_iter()
        .map(|(id, mut files)| {
            // The name without its extension, so that the first file comes before the numbered ones.
            files.sort_by(|a, b| a.file_stem().cmp(&b.file_stem()));
            Run { id, files }
        })
        .collect()
}

/// Delete the oldest runs in `logs` until at most `keep_runs` runs and `keep_bytes` bytes are left (the newest
/// run always stays). Failures are ignored: a log that cannot be removed is not a reason to fail a command.
pub fn prune(logs: &Path, keep_runs: usize, keep_bytes: u64) {
    let runs: Vec<(Run, u64)> = runs(logs)
        .into_iter()
        .map(|run| {
            let bytes = run
                .files
                .iter()
                .map(|file| fs::metadata(file).map_or(0, |m| m.len()))
                .sum();
            (run, bytes)
        })
        .collect();
    let mut total: u64 = runs.iter().map(|(_, bytes)| bytes).sum();
    let mut count = runs.len();
    for (run, bytes) in &runs {
        if count <= keep_runs.max(1) && total <= keep_bytes || count <= 1 {
            break;
        }
        // The first file goes last: it says which run the others belong to.
        if run
            .files
            .iter()
            .rev()
            .all(|file| fs::remove_file(file).is_ok())
        {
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
            "a-1.ndjson",
            "notes.txt",
        ] {
            fs::write(dir.path().join(name), "x").unwrap();
        }
        let names: Vec<_> = runs(dir.path())
            .iter()
            .map(|run| (run.id.clone(), run.files.len()))
            .collect();
        let expected = [("a-1", 3), ("a-1-02", 1), ("b-1", 1)];
        assert_eq!(names, expected.map(|(id, files)| (id.to_owned(), files)));
        let first = &runs(dir.path())[0].files;
        assert!(first[0].ends_with("a-1.ndjson") && first[2].ends_with("a-1.0002.ndjson"));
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
}
