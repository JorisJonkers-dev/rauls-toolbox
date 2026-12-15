// SPDX-License-Identifier: GPL-3.0-only
//! A process list read from a folder laid out like Linux's `/proc`: one folder per process id, holding `comm` (the
//! name) and `stat`. It is `/proc` itself on Linux, and a folder a test writes anywhere else.

use crate::check::{ProcessEntry, ProcessSource, is_ended_state, stat_state};
use std::fs;
use std::path::{Path, PathBuf};

/// The most characters of a program's name the Linux kernel keeps in `comm`.
const COMM_LEN: usize = 15;

/// The processes listed in a folder like `/proc`. A folder that is not there lists no process.
#[derive(Debug, Clone)]
pub struct ProcFolder(PathBuf);

impl ProcFolder {
    /// The folder `path`.
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> ProcFolder {
        ProcFolder(path.into())
    }

    /// Where the folder is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }
}

/// One process folder, or `None` when it is not a process (no numeric name, no `comm`).
fn entry_of(dir: &Path, file_name: &str) -> Option<ProcessEntry> {
    let pid = file_name.parse().ok()?;
    let comm = fs::read_to_string(dir.join("comm")).ok()?;
    let name = comm.trim().to_owned();
    let zombie = fs::read_to_string(dir.join("stat"))
        .ok()
        .and_then(|stat| stat_state(&stat))
        .is_some_and(is_ended_state);
    Some(ProcessEntry {
        pid,
        truncated: name.chars().count() == COMM_LEN,
        name,
        zombie,
    })
}

impl ProcessSource for ProcFolder {
    fn snapshot(&self) -> Option<Vec<ProcessEntry>> {
        let mut list = Vec::new();
        for entry in fs::read_dir(&self.0).into_iter().flatten().flatten() {
            let file_name = entry.file_name().to_string_lossy().into_owned();
            if !file_name.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            list.extend(entry_of(&entry.path(), &file_name));
        }
        Some(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::{PidCheck, ProcessCheck, find_named, find_pid};

    /// A folder of this test's own under the system's temporary folder.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(tag: &str) -> Scratch {
            let dir =
                std::env::temp_dir().join(format!("nvbase-process-{tag}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Scratch(dir)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn proc_entry(root: &Path, pid: &str, comm: &str, state: &str) {
        let dir = root.join(pid);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("comm"), format!("{comm}\n")).unwrap();
        fs::write(dir.join("stat"), format!("{pid} ({comm}) {state} 1 1 1")).unwrap();
    }

    fn wanted(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn a_process_folder_names_the_running_programs_and_skips_zombies() {
        let dir = Scratch::new("names");
        proc_entry(&dir.0, "10", "bash", "S");
        proc_entry(&dir.0, "11", "ModOrganizer.exe", "S");
        proc_entry(&dir.0, "12", "other.exe", "Z");
        let source = ProcFolder::new(&dir.0);
        assert_eq!(
            find_named(&source, &wanted(&["modorganizer.exe", "other.exe"])),
            ProcessCheck::Running("modorganizer.exe".to_owned())
        );
        assert_eq!(
            find_named(&source, &wanted(&["other.exe"])),
            ProcessCheck::NotRunning
        );
        assert_eq!(find_pid(&source, 10), PidCheck::Running);
        assert_eq!(find_pid(&source, 12), PidCheck::NotRunning);
        assert_eq!(find_pid(&source, 13), PidCheck::NotRunning);
    }

    #[test]
    fn a_folder_that_is_not_there_lists_nothing_and_is_not_a_panic() {
        let dir = Scratch::new("missing");
        let source = ProcFolder::new(dir.0.join("none"));
        assert_eq!(source.snapshot(), Some(Vec::new()));
        assert_eq!(
            find_named(&source, &wanted(&["x"])),
            ProcessCheck::NotRunning
        );
    }

    #[test]
    fn a_name_of_fifteen_characters_is_taken_as_cut_short() {
        let dir = Scratch::new("long");
        proc_entry(&dir.0, "13", "modorganizer.ex", "S");
        let source = ProcFolder::new(&dir.0);
        assert_eq!(
            find_named(&source, &wanted(&["ModOrganizer.exe"])),
            ProcessCheck::Running("modorganizer.ex".to_owned())
        );
        let short = Scratch::new("short");
        proc_entry(&short.0, "13", "modorganizer", "S");
        assert_eq!(
            find_named(&ProcFolder::new(&short.0), &wanted(&["ModOrganizer.exe"])),
            ProcessCheck::NotRunning
        );
    }

    #[test]
    fn entries_that_are_not_processes_are_left_out() {
        let dir = Scratch::new("odd");
        proc_entry(&dir.0, "10", "x", "S");
        proc_entry(&dir.0, "self", "y", "S");
        fs::create_dir_all(dir.0.join("11")).unwrap();
        fs::write(dir.0.join("12"), "a file, not a folder").unwrap();
        fs::write(dir.0.join("99999999999"), "x").unwrap();
        let list = ProcFolder::new(&dir.0).snapshot().unwrap();
        assert_eq!(list.len(), 1, "{list:?}");
        assert_eq!(list[0].pid, 10);
    }
}
