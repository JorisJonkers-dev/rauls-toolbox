// SPDX-License-Identifier: GPL-3.0-only
//! The one check "does this program run": three answers, a seam ([`ProcessSource`]) that lists what the system runs,
//! and a fake ([`FakeProcesses`]) for tests. The rules here are pure; reading the system is the job of the sources.

/// What a look for programs by name found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessCheck {
    /// A wanted program runs; the name is the process's, in lower case.
    Running(String),
    /// The list of processes could be read, and no wanted program is in it.
    NotRunning,
    /// The list could not be read, or this platform has none: nothing can be said either way. A caller that guards a
    /// write never takes this for [`ProcessCheck::NotRunning`].
    Unknown,
}

/// What a look for one process id found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PidCheck {
    /// The process runs.
    Running,
    /// There is no such process (or it is a zombie that its parent has not reaped, where the source says so).
    NotRunning,
    /// The system could not say. A caller that guards a write never takes this for [`PidCheck::NotRunning`].
    Unknown,
}

/// One process of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessEntry {
    /// The process id.
    pub pid: u32,
    /// The name of the program, as the system gives it.
    pub name: String,
    /// The file name of the program from its command line, when the source reads one. On Linux the name is that of the
    /// main thread, which a program can change; this one stays.
    pub program: Option<String>,
    /// Whether it has ended and waits for its parent to collect it: it does not count as running.
    pub zombie: bool,
    /// Whether the system cut the name short (the Linux kernel keeps 15 bytes): a wanted name then matches on its start.
    pub truncated: bool,
}

/// When a process started. It tells a process from a later one that the system gives the same number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Started {
    /// In seconds since the Unix epoch, a second or two off. On Linux it is worked out with the clock as it is now, so
    /// it moves when somebody sets the clock.
    pub at: u64,
    /// The same text for as long as the process runs, whatever happens to the clock, and another for every other process
    /// that has this number later. It means something on this machine only.
    pub mark: String,
}

/// Where the running programs are looked up.
pub trait ProcessSource {
    /// Every process the system lists, or `None` when it cannot be read: the platform has no list, or the list is
    /// incomplete (it lacks this process itself).
    fn snapshot(&self) -> Option<Vec<ProcessEntry>>;

    /// The state of the process `pid`. A source that can ask the system about one process overrides this; by default
    /// it is read from [`ProcessSource::snapshot`].
    fn pid_state(&self, pid: u32) -> PidCheck {
        if pid == 0 {
            return PidCheck::NotRunning;
        }
        match self.snapshot() {
            None => PidCheck::Unknown,
            Some(list) => {
                if list.iter().any(|e| e.pid == pid && !e.zombie) {
                    PidCheck::Running
                } else {
                    PidCheck::NotRunning
                }
            }
        }
    }

    /// When the process `pid` started; `None` when it does not run or the system does not say, which on Windows is so
    /// for a program of another user or of the system. By default nothing is known.
    fn started(&self, pid: u32) -> Option<Started> {
        let _ = pid;
        None
    }
}

impl<T: ProcessSource + ?Sized> ProcessSource for &T {
    fn snapshot(&self) -> Option<Vec<ProcessEntry>> {
        (**self).snapshot()
    }

    fn pid_state(&self, pid: u32) -> PidCheck {
        (**self).pid_state(pid)
    }

    fn started(&self, pid: u32) -> Option<Started> {
        (**self).started(pid)
    }
}

impl<T: ProcessSource + ?Sized> ProcessSource for Box<T> {
    fn snapshot(&self) -> Option<Vec<ProcessEntry>> {
        (**self).snapshot()
    }

    fn pid_state(&self, pid: u32) -> PidCheck {
        (**self).pid_state(pid)
    }

    fn started(&self, pid: u32) -> Option<Started> {
        (**self).started(pid)
    }
}

/// The name of the process `pid`, when `source` lists it: the file name of its program where that is known.
#[must_use]
pub fn name_of_pid(source: &dyn ProcessSource, pid: u32) -> Option<String> {
    let entry = source.snapshot()?.into_iter().find(|e| e.pid == pid)?;
    Some(entry.program.unwrap_or(entry.name))
}

/// Under which name `entry` is one of `names` (lower case), compared without regard to case. A name the system cut short
/// matches a wanted name that starts with it.
fn found_as(entry: &ProcessEntry, names: &[String]) -> Option<String> {
    let program = entry.program.as_ref().map(|p| p.to_ascii_lowercase());
    if let Some(program) = program.filter(|p| names.contains(p)) {
        return Some(program);
    }
    let have = entry.name.to_ascii_lowercase();
    names
        .iter()
        .any(|n| *n == have || (entry.truncated && n.starts_with(&have)))
        .then_some(have)
}

/// Whether one of `names` (compared without regard to case) runs. A zombie does not count.
#[must_use]
pub fn find_named(source: &dyn ProcessSource, names: &[String]) -> ProcessCheck {
    let names: Vec<String> = names.iter().map(|n| n.to_ascii_lowercase()).collect();
    let Some(list) = source.snapshot() else {
        return ProcessCheck::Unknown;
    };
    list.iter()
        .filter(|e| !e.zombie)
        .find_map(|e| found_as(e, &names))
        .map_or(ProcessCheck::NotRunning, ProcessCheck::Running)
}

/// Whether the process `pid` runs.
#[must_use]
pub fn find_pid(source: &dyn ProcessSource, pid: u32) -> PidCheck {
    source.pid_state(pid)
}

/// The state letter of a Linux `stat` line (`pid (name) S ...`; the name may itself hold parentheses), or `None` when
/// the line does not look like one.
#[must_use]
pub fn stat_state(stat: &str) -> Option<char> {
    stat.rsplit_once(')')
        .and_then(|(_, rest)| rest.trim_start().chars().next())
}

/// Whether a Linux state letter is of a process that has ended: a zombie (`Z`) or one that is dead (`X`).
#[must_use]
pub fn is_ended_state(state: char) -> bool {
    state == 'Z' || state == 'X'
}

/// What the text of `/proc/<pid>/status` says about the process `pid`: it runs, unless it has ended or `pid` is the
/// number of a thread. Linux answers for a thread too, although no list has it.
#[cfg(any(target_os = "linux", test))]
pub(crate) fn status_state(status: &str, pid: u32) -> PidCheck {
    let field = |name| {
        let mut lines = status.lines();
        lines
            .find_map(|line| line.strip_prefix(name))
            .map(str::trim)
    };
    let state = field("State:").and_then(|state| state.chars().next());
    let process = field("Tgid:").and_then(|id| id.parse::<u32>().ok());
    if state.is_some_and(is_ended_state) || process.is_some_and(|id| id != pid) {
        PidCheck::NotRunning
    } else {
        PidCheck::Running
    }
}

/// A fake [`ProcessSource`] that lists the processes a test names, and no others.
#[derive(Debug, Clone, Default)]
pub struct FakeProcesses {
    list: Option<Vec<ProcessEntry>>,
    started: Vec<(u32, Started)>,
}

impl FakeProcesses {
    /// A source that lists nothing yet; add processes with [`FakeProcesses::running`] and
    /// [`FakeProcesses::zombie`].
    #[must_use]
    pub fn new() -> FakeProcesses {
        FakeProcesses {
            list: Some(Vec::new()),
            started: Vec::new(),
        }
    }

    /// A source that cannot read its list: every answer is "unknown".
    #[must_use]
    pub fn blind() -> FakeProcesses {
        FakeProcesses {
            list: None,
            started: Vec::new(),
        }
    }

    fn with(mut self, entry: ProcessEntry) -> FakeProcesses {
        self.list.get_or_insert_with(Vec::new).push(entry);
        self
    }

    /// Adds a running process.
    #[must_use]
    pub fn running(self, pid: u32, name: &str) -> FakeProcesses {
        self.with(ProcessEntry {
            pid,
            name: name.to_owned(),
            program: None,
            zombie: false,
            truncated: false,
        })
    }

    /// Adds a running process whose name the system cut short, as the Linux kernel does at 15 bytes.
    #[must_use]
    pub fn running_cut_short(self, pid: u32, name: &str) -> FakeProcesses {
        self.with(ProcessEntry {
            pid,
            name: name.to_owned(),
            program: None,
            zombie: false,
            truncated: true,
        })
    }

    /// Says when the process `pid` started: `at` seconds after the Unix epoch, with this `mark`.
    #[must_use]
    pub fn started(mut self, pid: u32, at: u64, mark: &str) -> FakeProcesses {
        let mark = mark.to_owned();
        self.started.push((pid, Started { at, mark }));
        self
    }

    /// Adds a zombie.
    #[must_use]
    pub fn zombie(self, pid: u32, name: &str) -> FakeProcesses {
        self.with(ProcessEntry {
            pid,
            name: name.to_owned(),
            program: None,
            zombie: true,
            truncated: false,
        })
    }
}

impl ProcessSource for FakeProcesses {
    fn snapshot(&self) -> Option<Vec<ProcessEntry>> {
        self.list.clone()
    }

    fn started(&self, pid: u32) -> Option<Started> {
        let mut known = self.started.iter();
        known
            .find(|(of, _)| *of == pid)
            .map(|(_, started)| started.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn a_listed_program_is_found_without_regard_to_case_and_named_in_lower_case() {
        let source = FakeProcesses::new()
            .running(10, "bash")
            .running(11, "ModOrganizer.exe");
        assert_eq!(
            find_named(&source, &names(&["modorganizer.EXE"])),
            ProcessCheck::Running("modorganizer.exe".to_owned())
        );
    }

    #[test]
    fn a_program_that_is_not_listed_is_not_running() {
        let source = FakeProcesses::new().running(10, "bash");
        assert_eq!(
            find_named(&source, &names(&["modorganizer.exe"])),
            ProcessCheck::NotRunning
        );
        assert_eq!(
            find_named(&FakeProcesses::new(), &names(&["x"])),
            ProcessCheck::NotRunning
        );
        assert_eq!(find_named(&source, &[]), ProcessCheck::NotRunning);
    }

    #[test]
    fn a_zombie_does_not_count_but_a_live_process_of_the_same_name_does() {
        let zombie_only = FakeProcesses::new().zombie(12, "other.exe");
        assert_eq!(
            find_named(&zombie_only, &names(&["other.exe"])),
            ProcessCheck::NotRunning
        );
        let both = zombie_only.running(13, "other.exe");
        assert_eq!(
            find_named(&both, &names(&["other.exe"])),
            ProcessCheck::Running("other.exe".to_owned())
        );
    }

    #[test]
    fn a_name_the_system_cut_short_matches_on_its_start_and_a_whole_name_does_not() {
        let cut = FakeProcesses::new().running_cut_short(1, "modorganizer.ex");
        assert_eq!(
            find_named(&cut, &names(&["ModOrganizer.exe"])),
            ProcessCheck::Running("modorganizer.ex".to_owned())
        );
        let whole = FakeProcesses::new().running(1, "modorganizer.ex");
        assert_eq!(
            find_named(&whole, &names(&["ModOrganizer.exe"])),
            ProcessCheck::NotRunning
        );
        let other = FakeProcesses::new().running_cut_short(1, "something-else");
        assert_eq!(
            find_named(&other, &names(&["ModOrganizer.exe"])),
            ProcessCheck::NotRunning
        );
    }

    #[test]
    fn a_program_that_gave_itself_another_name_is_found_by_either() {
        let mut entry = FakeProcesses::new().running(1, "MainThread");
        entry.list.as_mut().unwrap()[0].program = Some("ModOrganizer.exe".to_owned());
        for (wanted, name) in [
            ("modorganizer.exe", "modorganizer.exe"),
            ("MAINTHREAD", "mainthread"),
        ] {
            assert_eq!(
                find_named(&entry, &names(&[wanted])),
                ProcessCheck::Running(name.to_owned())
            );
        }
        // Only a name that the system cut short matches on its start.
        assert_eq!(
            find_named(&entry, &names(&["modorganizer.exe.bak"])),
            ProcessCheck::NotRunning
        );
    }

    #[test]
    fn a_status_tells_a_program_from_a_thread_and_from_one_that_ended() {
        let status = |state, id| {
            format!("Name:\todd State:\tZ\nUmask:\t0022\nState:\t{state}\nTgid:\t{id}\nPid:\t7\n")
        };
        for state in ["R (running)", "S (sleeping)", "T (stopped)"] {
            assert_eq!(status_state(&status(state, 7), 7), PidCheck::Running);
        }
        for state in ["Z (zombie)", "X (dead)"] {
            assert_eq!(status_state(&status(state, 7), 7), PidCheck::NotRunning);
        }
        assert_eq!(status_state(&status("S", 5), 7), PidCheck::NotRunning);
        // A text that does not say it is no proof that the program is gone.
        assert_eq!(status_state("", 7), PidCheck::Running);
    }

    #[test]
    fn a_source_that_cannot_list_says_unknown_never_not_running() {
        let blind = FakeProcesses::blind();
        assert_eq!(find_named(&blind, &names(&["x"])), ProcessCheck::Unknown);
        assert_eq!(find_pid(&blind, 5), PidCheck::Unknown);
        // A blind source that is then given a process still lists it.
        assert_eq!(
            find_named(&blind.running(5, "x"), &names(&["x"])),
            ProcessCheck::Running("x".to_owned())
        );
    }

    #[test]
    fn a_process_id_is_found_in_the_list_and_a_zombie_or_a_missing_one_is_gone() {
        let source = FakeProcesses::new().running(10, "a").zombie(11, "b");
        assert_eq!(find_pid(&source, 10), PidCheck::Running);
        assert_eq!(find_pid(&source, 11), PidCheck::NotRunning);
        assert_eq!(find_pid(&source, 12), PidCheck::NotRunning);
    }

    #[test]
    fn the_program_with_a_number_is_named_by_its_file_when_that_is_known() {
        let mut source = FakeProcesses::new()
            .running(10, "MainThread")
            .running(11, "b");
        source.list.as_mut().unwrap()[0].program = Some("game.exe".to_owned());
        assert_eq!(name_of_pid(&source, 10).as_deref(), Some("game.exe"));
        assert_eq!(name_of_pid(&source, 11).as_deref(), Some("b"));
        assert_eq!(name_of_pid(&source, 12), None);
        assert_eq!(name_of_pid(&FakeProcesses::blind(), 10), None);
    }

    #[test]
    fn process_id_zero_is_never_a_program_that_was_started() {
        let source = FakeProcesses::new().running(0, "idle");
        assert_eq!(find_pid(&source, 0), PidCheck::NotRunning);
        assert_eq!(find_pid(&FakeProcesses::blind(), 0), PidCheck::NotRunning);
    }

    #[test]
    fn a_reference_and_a_box_of_a_source_are_sources() {
        let source = FakeProcesses::new().running(3, "x").started(3, 9, "m");
        let boxed: Box<dyn ProcessSource> = Box::new(source.clone());
        assert_eq!((&source).started(3), boxed.started(3));
        assert_eq!(boxed.started(3).unwrap().at, 9);
        assert_eq!(boxed.started(4), None);
        assert_eq!(find_pid(&&source, 3), PidCheck::Running);
        assert_eq!(find_pid(&boxed, 3), PidCheck::Running);
        assert_eq!(
            find_named(&boxed, &names(&["x"])),
            ProcessCheck::Running("x".to_owned())
        );
    }

    #[test]
    fn the_state_of_a_stat_line_follows_the_last_closing_parenthesis() {
        assert_eq!(stat_state("42 (bash) S 1 1 1"), Some('S'));
        assert_eq!(stat_state("42 (a) b) Z 1 1"), Some('Z'));
        assert_eq!(stat_state("42 (x)    R"), Some('R'));
        assert_eq!(stat_state("junk"), None);
        assert_eq!(stat_state("42 (x)"), None);
    }

    #[test]
    fn only_a_zombie_or_a_dead_state_is_an_ended_process() {
        assert!(is_ended_state('Z') && is_ended_state('X'));
        for running in ['R', 'S', 'D', 'T', 'I'] {
            assert!(!is_ended_state(running), "{running}");
        }
    }
}
