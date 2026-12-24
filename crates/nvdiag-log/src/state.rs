// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-runlog
//! Where the run logs live, and how many are kept.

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

/// The run logs in the folder `logs`, the oldest first. Run ids start with a UTC timestamp, so the name order is
/// the age order. A folder that is missing or cannot be read holds none.
#[must_use]
pub fn runs(logs: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(logs) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "ndjson"))
        .collect();
    // By run id (the name without its extension), so `x-pid` comes before its `x-pid-02`.
    files.sort_by(|a, b| a.file_stem().cmp(&b.file_stem()));
    files
}

/// Delete the oldest run logs in `logs` until at most `keep_runs` files and `keep_bytes` bytes are left (the newest
/// file always stays). Failures are ignored: a log that cannot be removed is not a reason to fail a command.
pub fn prune(logs: &Path, keep_runs: usize, keep_bytes: u64) {
    let files: Vec<(PathBuf, u64)> = runs(logs)
        .into_iter()
        .map(|p| {
            let bytes = fs::metadata(&p).map_or(0, |m| m.len());
            (p, bytes)
        })
        .collect();
    let mut total: u64 = files.iter().map(|(_, n)| n).sum();
    let mut count = files.len();
    for (path, size) in &files {
        if count <= keep_runs.max(1) && total <= keep_bytes || count <= 1 {
            break;
        }
        if fs::remove_file(path).is_ok() {
            total -= size;
        }
        count -= 1;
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
        for name in ["b-1.ndjson", "a-1-02.ndjson", "a-1.ndjson", "notes.txt"] {
            fs::write(dir.path().join(name), "x").unwrap();
        }
        let names: Vec<_> = runs(dir.path())
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["a-1.ndjson", "a-1-02.ndjson", "b-1.ndjson"]);
        assert_eq!(runs(&dir.path().join("none")), Vec::<PathBuf>::new());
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
