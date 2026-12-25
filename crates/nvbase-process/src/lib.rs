// SPDX-License-Identifier: GPL-3.0-only

//! Fixed command lines for running other programs, and the one check whether a program runs.
//!
//! A [`CommandLine`] keeps the program and each argument as separate values. Nothing is ever
//! joined into one string and handed to a shell, so an argument cannot become a command. [`CommandLine::run`] runs it to
//! its end, within the [`Limits`] of its caller.
//!
//! On Windows a console tool that a window program starts opens no console window, unless the caller asks for one with
//! [`CommandLine::with_console_window`].
//!
//! The check ([`find_named`], [`find_pid`]) answers [`ProcessCheck`] or [`PidCheck`]: running, not running, or
//! unknown. It takes its list of processes from a [`ProcessSource`]: [`HostProcesses`] on Linux, macOS and Windows,
//! [`ProcFolder`] for a folder a test writes, [`FakeProcesses`] for a test that needs no folder.

#![forbid(unsafe_code)]

mod check;
mod folder;
mod host;
mod run;

pub use check::{
    FakeProcesses, PidCheck, ProcessCheck, ProcessEntry, ProcessSource, Started, find_named,
    find_pid, is_ended_state, name_of_pid, stat_state,
};
pub use folder::ProcFolder;
pub use host::{HostProcesses, source_from_env};
pub use run::{Finished, Limits, RunError};

use std::ffi::OsString;
use std::process::Command;

/// A program and its arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandLine {
    program: OsString,
    args: Vec<OsString>,
    console_window: bool,
}

/// `CREATE_NO_WINDOW` of the Windows API: a console tool gets a console that has no window. A program that opens windows
/// of its own, such as a game or an editor, opens them all the same.
#[cfg(any(windows, test))]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// The creation flags of a program on Windows. A console tool takes part in the console of the program that starts it, so
/// nothing opens when there is one, and what the tool writes there is seen. It opens a console window of its own only when
/// there is none: then the flag keeps it closed, unless the window is `wanted`.
#[cfg(any(windows, test))]
fn creation_flags(wanted: bool, our_console: bool) -> u32 {
    if wanted || our_console {
        0
    } else {
        CREATE_NO_WINDOW
    }
}

/// Whether this program has a console. A window program has none, and then there is no output of one to open.
#[cfg(windows)]
fn has_console() -> bool {
    std::fs::OpenOptions::new()
        .write(true)
        .open("CONOUT$")
        .is_ok()
}

impl CommandLine {
    /// A command line that runs `program` with no arguments.
    #[must_use]
    pub fn new(program: impl Into<OsString>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            console_window: false,
        }
    }

    /// Lets a console tool open its console window on Windows when this program has no console: for a tool that the player
    /// is to see or to type into. A program with windows of its own does not need this.
    #[must_use]
    pub fn with_console_window(mut self) -> Self {
        self.console_window = true;
        self
    }

    /// Adds one argument. It is passed as one value, whatever characters it holds.
    #[must_use]
    pub fn arg(mut self, arg: impl Into<OsString>) -> Self {
        self.args.push(arg.into());
        self
    }

    /// The command line as text for a log: each part quoted, so the parts stay distinct.
    #[must_use]
    pub fn display(&self) -> String {
        std::iter::once(&self.program)
            .chain(&self.args)
            .map(|part| format!("{:?}", part.to_string_lossy()))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The command, ready to spawn. On Windows its creation flags are set (see [`CommandLine::with_console_window`]); a
    /// caller that sets flags of its own replaces them.
    #[must_use]
    pub fn to_command(&self) -> Command {
        let mut command = Command::new(&self.program);
        command.args(&self.args);
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(
            &mut command,
            creation_flags(self.console_window, has_console()),
        );
        command
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_argument_with_spaces_and_shell_characters_stays_one_argument() {
        let line = CommandLine::new("tool").arg("a b; rm -rf /").arg("--flag");
        let command = line.to_command();
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args, ["a b; rm -rf /", "--flag"]);
        assert_eq!(line.display(), r#""tool" "a b; rm -rf /" "--flag""#);
    }

    #[test]
    fn a_console_window_opens_only_when_the_caller_asks_for_one() {
        let (wanted, our_console) = (true, true);
        assert_eq!(creation_flags(!wanted, !our_console), CREATE_NO_WINDOW);
        assert_eq!(creation_flags(wanted, !our_console), 0);
    }

    #[test]
    fn a_tool_shares_the_console_that_its_starter_has() {
        assert_eq!(creation_flags(false, true), 0);
        assert_eq!(creation_flags(true, true), 0);
    }

    #[test]
    fn a_command_line_asks_for_no_window_unless_it_is_told_to() {
        let line = CommandLine::new("tool");
        assert!(!line.console_window);
        assert!(line.with_console_window().arg("x").console_window);
    }

    /// Starting programs as a window program does. The program is this test binary itself, started again with a role.
    #[cfg(windows)]
    mod without_a_console {
        use super::*;
        use std::os::windows::process::CommandExt;
        use std::time::Duration;

        /// `DETACHED_PROCESS` of the Windows API: the program has no console, as a window program has none.
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const PLENTY: Limits = Limits {
            time: Duration::from_secs(120),
            output: 1 << 20,
        };

        fn this_test_as(role: &str) -> CommandLine {
            CommandLine::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "tests::without_a_console::the_program_with_a_role",
                ])
                .args(["--nocapture", "--skip", role])
        }

        impl CommandLine {
            fn args<const N: usize>(self, args: [&str; N]) -> Self {
                args.into_iter().fold(self, Self::arg)
            }
        }

        /// No check of its own: the program that the other test starts.
        #[test]
        fn the_program_with_a_role() {
            let is = |role: &str| std::env::args().any(|a| a == role);
            if is("role=window program") {
                println!("console: {}", has_console());
                let tool = this_test_as("role=tool").run(&PLENTY).unwrap();
                println!("{}", String::from_utf8_lossy(&tool.stdout));
            } else if is("role=tool") {
                println!("the tool is heard, console: {}", has_console());
            } else if is("role=window program with powershell") {
                // The system says which window a process has; 0 is none.
                let tool = CommandLine::new("powershell.exe")
                    .args(["-NoProfile", "-NonInteractive", "-Command"])
                    .arg("(Get-Process -Id $PID).MainWindowHandle.ToInt64()");
                let tool = tool.run(&PLENTY).unwrap();
                println!("window: {}", String::from_utf8_lossy(&tool.stdout));
                eprintln!("{}", String::from_utf8_lossy(&tool.stderr));
            }
        }

        #[test]
        fn what_the_tool_of_a_window_program_writes_arrives() {
            let mut command = this_test_as("role=window program").to_command();
            let done = command.creation_flags(DETACHED_PROCESS).output().unwrap();
            let heard = String::from_utf8_lossy(&done.stdout);
            assert!(heard.contains("console: false"), "{heard}");
            // The tool has a console, so that the programs that it starts open no window either.
            assert!(
                heard.contains("the tool is heard, console: true"),
                "{heard}"
            );
        }

        #[test]
        fn the_tool_of_a_window_program_has_no_window() {
            if std::env::var_os("WINEPREFIX").is_some() {
                return; // Wine has no PowerShell to ask.
            }
            let mut command = this_test_as("role=window program with powershell").to_command();
            let done = command.creation_flags(DETACHED_PROCESS).output().unwrap();
            let heard = String::from_utf8_lossy(&done.stdout);
            assert!(
                heard.lines().any(|line| line.trim() == "window: 0"),
                "{heard}\n{}",
                String::from_utf8_lossy(&done.stderr)
            );
        }
    }
}
