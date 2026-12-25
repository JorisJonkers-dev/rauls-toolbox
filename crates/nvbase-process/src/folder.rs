// SPDX-License-Identifier: GPL-3.0-only
//! A process list read from a folder laid out like Linux's `/proc`: one folder per process id, holding `comm` (the
//! name), `stat` and `cmdline`, and next to them `stat` and `sys/kernel/random/boot_id` of the system. It is `/proc`
//! itself on Linux, and a folder a test writes anywhere else.

use crate::check::{ProcessEntry, ProcessSource, Started, is_ended_state, stat_state};
use std::fs;
use std::path::{Path, PathBuf};

/// The most bytes of a program's name the Linux kernel keeps in `comm`.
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

/// The name in a `comm` file, and whether the kernel cut it short. The cut can fall behind a space, which then belongs to
/// the name, and inside a letter, which is then left out.
fn name_of(comm: &[u8]) -> (String, bool) {
    let comm = comm.strip_suffix(b"\n").unwrap_or(comm);
    let truncated = comm.len() == COMM_LEN;
    let whole = match std::str::from_utf8(comm) {
        Err(e) if truncated && e.error_len().is_none() => &comm[..e.valid_up_to()],
        _ => comm,
    };
    (String::from_utf8_lossy(whole).into_owned(), truncated)
}

/// The file name of the program in a `cmdline` file, whose words end in a zero byte. A Windows program that Wine runs has a
/// Windows path there. A program that has ended has nothing there, and neither has a part of the kernel.
fn program_of(cmdline: &[u8]) -> Option<String> {
    let path = cmdline.split(|b| *b == 0).next()?;
    let name = path.rsplit(|b| matches!(b, b'/' | b'\\')).next()?;
    (!name.is_empty()).then(|| String::from_utf8_lossy(name).into_owned())
}

/// One process folder, or `None` when it is not a process (no numeric name, no `comm`).
fn entry_of(dir: &Path, file_name: &str) -> Option<ProcessEntry> {
    let pid = file_name.parse().ok()?;
    let (name, truncated) = name_of(&fs::read(dir.join("comm")).ok()?);
    let program = fs::read(dir.join("cmdline")).ok();
    let zombie = fs::read(dir.join("stat"))
        .ok()
        .and_then(|stat| stat_state(&String::from_utf8_lossy(&stat)))
        .is_some_and(is_ended_state);
    Some(ProcessEntry {
        pid,
        name,
        program: program.and_then(|p| program_of(&p)),
        zombie,
        truncated,
    })
}

/// How many times a second the clock of the kernel ticks in the times that it shows to programs, on every machine that
/// this project is built for.
const TICKS_PER_SECOND: u64 = 100;

/// When a process started, in ticks after the start of the system, from its `stat` line: the field with number 22. The name
/// before it can hold spaces and parentheses.
fn start_ticks(stat: &str) -> Option<u64> {
    let (_, after_name) = stat.rsplit_once(')')?;
    after_name.split_ascii_whitespace().nth(19)?.parse().ok()
}

/// When the system started, in seconds since the Unix epoch, from the `stat` file of the whole system.
fn boot_time(stat: &str) -> Option<u64> {
    let line = stat.lines().find_map(|line| line.strip_prefix("btime "))?;
    line.trim().parse().ok()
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

    fn started(&self, pid: u32) -> Option<Started> {
        // As bytes, because the line holds the name of the program, which need not be text.
        let stat = fs::read(self.0.join(pid.to_string()).join("stat")).ok()?;
        let ticks = start_ticks(&String::from_utf8_lossy(&stat))?;
        let boot = boot_time(&fs::read_to_string(self.0.join("stat")).ok()?)?;
        let boot_id = fs::read_to_string(self.0.join("sys/kernel/random/boot_id")).ok()?;
        Some(Started {
            at: boot + ticks / TICKS_PER_SECOND,
            mark: format!("{ticks} {}", boot_id.trim()),
        })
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
    fn a_name_of_fifteen_bytes_is_taken_as_cut_short() {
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
    fn a_name_is_cut_after_fifteen_bytes_whatever_they_are() {
        for (comm, name, cut) in [
            ("bash\n".as_bytes(), "bash", false),
            (b"bash", "bash", false),
            (b"two words\n", "two words", false),
            // A space at the end is where the kernel cut, and belongs to the name.
            (b"fourteen bytes \n", "fourteen bytes ", true),
            // Seven letters of two bytes, and half of the next one.
            (
                b"\xc3\xb6\xc3\xb6\xc3\xb6\xc3\xb6\xc3\xb6\xc3\xb6\xc3\xb6\xc3\n",
                "\u{f6}\u{f6}\u{f6}\u{f6}\u{f6}\u{f6}\u{f6}",
                true,
            ),
            // Not text at all: still a program.
            (b"a\xffb\n", "a\u{fffd}b", false),
        ] {
            assert_eq!(name_of(comm), (name.to_owned(), cut), "{comm:?}");
        }
    }

    #[test]
    fn the_program_is_the_file_name_of_the_first_word() {
        for (cmdline, name) in [
            (&b"/usr/bin/sleep\x0030\0"[..], Some("sleep")),
            (b"sleep\0", Some("sleep")),
            (
                b"C:\\Modding\\MO 2\\ModOrganizer.exe\0--pick\0\0\0",
                Some("ModOrganizer.exe"),
            ),
            (b"Z:\\games/tools\\a b.exe", Some("a b.exe")),
            (b"", None),
            (b"/\0x\0", None),
        ] {
            assert_eq!(program_of(cmdline).as_deref(), name, "{cmdline:?}");
        }
    }

    #[test]
    fn a_program_is_found_by_the_name_in_its_command_line() {
        let dir = Scratch::new("cmdline");
        proc_entry(&dir.0, "20", "MainThread", "S");
        fs::write(
            dir.0.join("20/cmdline"),
            "C:\\MO2\\ModOrganizer.exe\0-p\0Test\0",
        )
        .unwrap();
        let source = ProcFolder::new(&dir.0);
        assert_eq!(
            find_named(&source, &wanted(&["ModOrganizer.exe"])),
            ProcessCheck::Running("modorganizer.exe".to_owned())
        );
        assert_eq!(
            find_named(&source, &wanted(&["Test"])),
            ProcessCheck::NotRunning
        );
    }

    #[test]
    fn a_process_has_the_time_and_the_mark_of_its_start() {
        let dir = Scratch::new("started");
        let source = ProcFolder::new(&dir.0);
        let rest = "S 1 1 1 0 -1 4194304 1 2 3 4 5 6 7 8 20 0 1 0 1234 9 9";
        fs::create_dir_all(dir.0.join("7")).unwrap();
        fs::write(dir.0.join("7/stat"), format!("7 (a) b) {rest}")).unwrap();
        assert_eq!(
            source.started(7),
            None,
            "nothing tells when the system started"
        );
        fs::write(dir.0.join("stat"), "cpu 1 2\nbtime 1000\nprocesses 5\n").unwrap();
        fs::create_dir_all(dir.0.join("sys/kernel/random")).unwrap();
        fs::write(dir.0.join("sys/kernel/random/boot_id"), "ab-cd\n").unwrap();
        let started = source.started(7).unwrap();
        assert_eq!((started.at, started.mark.as_str()), (1012, "1234 ab-cd"));
        assert_eq!(source.started(8), None);
        fs::write(dir.0.join("7/stat"), "7 (a) S 1 1").unwrap();
        assert_eq!(source.started(7), None);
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
