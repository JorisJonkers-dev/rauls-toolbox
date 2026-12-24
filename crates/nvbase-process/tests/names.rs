// SPDX-License-Identifier: GPL-3.0-only
//! The check against real programs with awkward names and habits. The program is this test binary itself under another
//! name: it stays until its input ends, so nothing runs on after a test, and no system has to have a program for it.

use nvbase_process::{HostProcesses, ProcessCheck, find_named};
#[cfg(target_os = "linux")]
use nvbase_process::{PidCheck, find_pid};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdout, Command, Stdio};

/// Set for the program that a test starts. Its value is the new name for the main thread, or empty.
const WAIT: &str = "NVBASE_PROCESS_TEST_WAIT";

/// No check of its own: the program that the other tests start.
#[test]
fn the_program_that_waits() {
    let Ok(rename) = std::env::var(WAIT) else {
        return;
    };
    if !rename.is_empty() {
        std::fs::write("/proc/self/comm", rename).unwrap();
    }
    // `println!` would go to the test harness.
    writeln!(std::io::stdout(), "\nready").unwrap();
    let _ = std::io::stdin().read(&mut [0]);
}

/// The running program, and the file it was started from.
struct Waiting {
    child: Child,
    /// Open until the program has ended, because it still writes something then.
    _output: BufReader<ChildStdout>,
    file: PathBuf,
}

impl Waiting {
    /// Starts this test binary as a program with the file name `name`, and waits until it runs.
    fn start(name: &str, rename: &str) -> Waiting {
        let me = std::env::current_exe().unwrap();
        let folder =
            PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(std::process::id().to_string());
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join(name);
        // A copy on Windows: a second link to a program that runs already was listed by the first name (seen with Wine).
        // A link elsewhere, because Linux does not start a file that a thread still has open for writing.
        if cfg!(windows) {
            std::fs::copy(&me, &file).unwrap();
        } else {
            std::fs::hard_link(&me, &file).unwrap();
        }
        let mut child = Command::new(&file)
            .args(["--exact", "the_program_that_waits"])
            .env(WAIT, rename)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut output = BufReader::new(child.stdout.take().unwrap());
        assert!(output.by_ref().lines().any(|line| line.unwrap() == "ready"));
        Waiting {
            child,
            _output: output,
            file,
        }
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        let _ = self.child.wait();
        let _ = std::fs::remove_file(&self.file);
        // It goes with the last program of this run.
        let _ = self.file.parent().map(std::fs::remove_dir);
    }
}

fn check(name: &str) -> ProcessCheck {
    find_named(&HostProcesses, &[name.to_owned()])
}

#[track_caller]
fn assert_runs(name: &str) {
    let answer = check(name);
    assert!(matches!(answer, ProcessCheck::Running(_)), "{answer:?}");
}

#[test]
fn a_name_that_linux_cuts_at_a_space_is_found() {
    // The kernel keeps 15 bytes, and the last of them is the space.
    let name = "nvbase process with a long name.exe";
    assert_eq!(check(name), ProcessCheck::NotRunning);
    let program = Waiting::start(name, "");
    assert_runs(name);
    assert_runs(&name.to_uppercase());
    assert_eq!(check("nvbase process.exe"), ProcessCheck::NotRunning);
    drop(program);
    #[cfg(not(windows))]
    assert_eq!(check(name), ProcessCheck::NotRunning);
}

#[test]
fn a_name_that_linux_cuts_inside_a_letter_is_found() {
    let name = "nvbase-prozess\u{f6}ffner.exe";
    let _program = Waiting::start(name, "");
    assert_runs(name);
}

/// A program can give its main thread a name, and Linux then lists the program by it.
#[cfg(target_os = "linux")]
#[test]
fn a_program_that_renamed_itself_is_found_by_its_file() {
    let name = "nvbase-renamed.exe";
    let program = Waiting::start(name, "MainThread");
    let comm = std::fs::read_to_string(format!("/proc/{}/comm", program.child.id())).unwrap();
    assert_eq!(comm, "MainThread\n");
    assert_eq!(check(name), ProcessCheck::Running(name.to_owned()));
}

/// The parent has not asked how it ended, so Linux still lists it.
#[cfg(target_os = "linux")]
#[test]
fn a_program_that_ended_and_was_not_waited_for_does_not_run() {
    let name = "nvbase-zombie-\u{f6}.exe";
    let mut program = Waiting::start(name, "");
    let pid = program.child.id();
    assert_eq!(find_pid(&HostProcesses, pid), PidCheck::Running);
    drop(program.child.stdin.take());
    let start = std::time::Instant::now();
    while find_pid(&HostProcesses, pid) == PidCheck::Running {
        assert!(start.elapsed().as_secs() < 20, "it still counts as running");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(std::path::Path::new(&format!("/proc/{pid}")).exists());
    assert_eq!(find_pid(&HostProcesses, pid), PidCheck::NotRunning);
    assert_eq!(check(name), ProcessCheck::NotRunning);
}

/// Threads have numbers of the same kind as programs, and Linux answers for them when it is asked.
#[cfg(target_os = "linux")]
#[test]
fn the_number_of_a_thread_is_no_program() {
    let thread = std::thread::spawn(|| {
        let link = std::fs::read_link("/proc/thread-self").unwrap();
        let id: u32 = link.file_name().unwrap().to_str().unwrap().parse().unwrap();
        (id, find_pid(&HostProcesses, id))
    });
    let (id, answer) = thread.join().unwrap();
    assert_ne!(id, std::process::id());
    assert_eq!(answer, PidCheck::NotRunning);
}
