// SPDX-License-Identifier: GPL-3.0-only

//! Running a program to its end, for no longer and with no more output than its caller allows.

use crate::CommandLine;
use std::fmt;
use std::io::{self, Read};
use std::process::{Child, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::time::{Duration, Instant};

/// How often the program is asked whether it has ended.
const LOOK: Duration = Duration::from_millis(20);

/// How long an output that stays open after the program has ended is still read when nothing comes from it.
const LINGER: Duration = Duration::from_millis(500);

/// How much a program may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// How long it may run.
    pub time: Duration,
    /// How many bytes it may write, to standard output and standard error together.
    pub output: usize,
}

/// How long it is read at most after the program has ended.
const LINGER_AT_MOST: Duration = Duration::from_secs(2);

/// How long a program that was ended may take to be gone. One that waits for a disk that does not answer is not gone at
/// once.
const GONE: Duration = Duration::from_secs(2);

/// What a program that ended by itself left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    /// The exit code; `None` when a signal ended it.
    pub code: Option<i32>,
    /// What it wrote to standard output.
    pub stdout: Vec<u8>,
    /// What it wrote to standard error.
    pub stderr: Vec<u8>,
    /// Whether both outputs were read to their end. `false` when a program that it left behind still held one.
    pub whole: bool,
}

/// Why there is no [`Finished`].
#[derive(Debug)]
pub enum RunError {
    /// The program could not be started: there is none of that name, say.
    NotStarted(io::Error),
    /// It ran longer than this, and was stopped.
    TookTooLong(Duration),
    /// It wrote more bytes than this, and was stopped. What it wrote is dropped.
    WroteTooMuch(usize),
    /// The system did not say how it ended.
    Lost(io::Error),
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotStarted(e) => write!(f, "the program could not be started: {e}"),
            Self::TookTooLong(time) => write!(
                f,
                "the program ran longer than {} seconds and was stopped",
                time.as_secs_f64()
            ),
            Self::WroteTooMuch(bytes) => {
                write!(
                    f,
                    "the program wrote more than {bytes} bytes and was stopped"
                )
            }
            Self::Lost(e) => write!(f, "how the program ended is not known: {e}"),
        }
    }
}

impl std::error::Error for RunError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NotStarted(e) | Self::Lost(e) => Some(e),
            Self::TookTooLong(_) | Self::WroteTooMuch(_) => None,
        }
    }
}

/// Which output a piece came from.
#[derive(Debug, Clone, Copy)]
enum From {
    Out,
    Err,
}

impl CommandLine {
    /// Runs the program to its end with nothing on its input, and returns what it wrote.
    ///
    /// Both outputs are read at the same time, so a program that fills one does not wait for ever. A program that goes
    /// over a limit is stopped at once; on Linux and macOS so are the programs that it started, and on Windows only the
    /// program itself.
    ///
    /// A program may leave another one behind that keeps the output open, as a service does. That one is not stopped and
    /// not waited for: [`Finished::whole`] is `false` then. A thread waits for it until it writes or ends.
    ///
    /// On Linux and macOS the program is in a process group of its own, so Ctrl+C in the terminal reaches the caller only.
    ///
    /// # Errors
    /// [`RunError`]. An exit code other than `0` is not an error here.
    pub fn run(&self, limits: &Limits) -> Result<Finished, RunError> {
        let mut command = self.to_command();
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let started = Instant::now();
        let mut child = command.spawn().map_err(RunError::NotStarted)?;
        // Few pieces wait at a time: a program that writes faster than it is read has to wait, as with any pipe.
        let (send, pieces) = sync_channel(4);
        if let Some(out) = child.stdout.take() {
            read_in_background(out, From::Out, send.clone());
        }
        if let Some(err) = child.stderr.take() {
            read_in_background(err, From::Err, send);
        }
        let result = follow(&mut child, &pieces, started, limits);
        if result.is_err() {
            stop(&mut child);
        }
        result
    }
}

/// Sends what comes from `source` in pieces until it ends or nobody listens any more.
fn read_in_background(
    mut source: impl Read + Send + 'static,
    from: From,
    to: SyncSender<(From, Vec<u8>)>,
) {
    std::thread::spawn(move || {
        let mut piece = vec![0; 64 * 1024];
        loop {
            match source.read(&mut piece) {
                Ok(0) => return,
                Ok(n) if to.send((from, piece[..n].to_vec())).is_ok() => {}
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Ok(_) | Err(_) => return,
            }
        }
    });
}

/// Collects the pieces until the program has ended and its outputs are closed, or a limit is reached.
fn follow(
    child: &mut Child,
    pieces: &Receiver<(From, Vec<u8>)>,
    started: Instant,
    limits: &Limits,
) -> Result<Finished, RunError> {
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let mut ended = None;
    let mut last_heard = started;
    let mut ended_at = started;
    let mut whole = false;
    loop {
        if whole {
            // Both outputs are closed; only the end of the program is still to come.
            if ended.is_none() {
                std::thread::sleep(LOOK);
            }
        } else {
            match pieces.recv_timeout(LOOK) {
                Ok((from, piece)) => {
                    last_heard = Instant::now();
                    if stdout.len() + stderr.len() + piece.len() > limits.output {
                        return Err(RunError::WroteTooMuch(limits.output));
                    }
                    match from {
                        From::Out => stdout.extend_from_slice(&piece),
                        From::Err => stderr.extend_from_slice(&piece),
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => whole = true,
            }
        }
        if ended.is_none() {
            ended = child.try_wait().map_err(RunError::Lost)?;
            if ended.is_some() {
                ended_at = Instant::now();
                last_heard = ended_at;
            }
        }
        let late = started.elapsed() >= limits.time;
        let quiet = last_heard.elapsed() >= LINGER || ended_at.elapsed() >= LINGER_AT_MOST;
        match (ended, next(ended.is_some(), whole || quiet, late)) {
            (Some(status), Next::Done) => {
                return Ok(Finished {
                    code: status.code(),
                    stdout,
                    stderr,
                    whole,
                });
            }
            (_, Next::TooLong) => return Err(RunError::TookTooLong(limits.time)),
            _ => {}
        }
    }
}

/// What [`follow`] does after a look at the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Next {
    /// Nothing more is to come.
    Done,
    /// The program did not end in its time.
    TooLong,
    GoOn,
}

/// The time is for the program. What it wrote before its end is still read, for a moment, also when the time is over by
/// then.
fn next(ended: bool, read: bool, late: bool) -> Next {
    match (ended, read, late) {
        (true, true, _) => Next::Done,
        (true, false, _) | (false, _, false) => Next::GoOn,
        (false, _, true) => Next::TooLong,
    }
}

/// Ends the program, and on Linux and macOS its whole process group, and waits a moment until it is gone.
fn stop(child: &mut Child) {
    // An ended program that was waited for has given its id back, which may be another program's by now.
    if matches!(child.try_wait(), Ok(Some(_))) {
        return;
    }
    #[cfg(unix)]
    if let Ok(group) = i32::try_from(child.id()) {
        use nix::sys::signal::{Signal, killpg};
        let _ = killpg(nix::unistd::Pid::from_raw(group), Signal::SIGKILL);
    }
    let _ = child.kill();
    let asked = Instant::now();
    while matches!(child.try_wait(), Ok(None)) && asked.elapsed() < GONE {
        std::thread::sleep(LOOK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_limit_is_for_the_program_and_not_for_reading_its_answer() {
        let (over, unread) = (true, false);
        assert_eq!(next(true, unread, over), Next::GoOn);
        assert_eq!(next(true, true, over), Next::Done);
        assert_eq!(next(false, unread, over), Next::TooLong);
        assert_eq!(next(false, true, over), Next::TooLong);
    }

    #[test]
    fn within_the_time_limit_only_the_end_of_the_program_counts() {
        let (over, read) = (false, true);
        assert_eq!(next(false, read, over), Next::GoOn);
        assert_eq!(next(true, false, over), Next::GoOn);
        assert_eq!(next(true, read, over), Next::Done);
    }
}
