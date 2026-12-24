// SPDX-License-Identifier: GPL-3.0-only

//! What a command line talks to: its two streams, the person in front of it, and the token that stops it.

use std::io::{IsTerminal, Write};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

use nvbase_jobs::CancelToken;
use raul_job::Format;

use crate::progress::Screen;

/// How often a question looks whether the command was stopped.
const LOOK_EVERY: Duration = Duration::from_millis(50);

/// The surroundings of one command line.
pub struct Console<'a> {
    /// The standard output: the result of the command.
    pub out: &'a mut dyn Write,
    /// The standard error: what went wrong, questions and progress.
    pub err: &'a mut dyn Write,
    /// Whether a person sees `err` as it is written. Progress is shown only then.
    pub terminal: bool,
    /// Reads one line that a person types, or None at the end of the input. None when nobody can answer.
    pub answer: Option<fn() -> Option<String>>,
    /// Stops the command: what Ctrl-C cancels.
    pub stop: CancelToken,
}

impl<'a> Console<'a> {
    /// A console with nobody in front of it: no progress, no answers and a token of its own.
    pub fn new(out: &'a mut dyn Write, err: &'a mut dyn Write) -> Self {
        Self {
            out,
            err,
            terminal: false,
            answer: None,
            stop: CancelToken::new(),
        }
    }

    /// The console of this process, on its standard streams. Its token is the one of the whole process
    /// ([`nvbase_jobs::cancel::request`]), which the program cancels on Ctrl-C.
    pub fn of_process(out: &'a mut dyn Write, err: &'a mut dyn Write) -> Self {
        let person = std::io::stdin().is_terminal() && std::io::stderr().is_terminal();
        Self {
            terminal: std::io::stderr().is_terminal(),
            answer: person.then_some(read_line as fn() -> Option<String>),
            stop: CancelToken::current(),
            ..Self::new(out, err)
        }
    }

    /// The screen that a job reports to while it runs.
    pub(crate) fn screen(&mut self, format: Format) -> Screen<'_> {
        Screen::new(self.out, self.err, self.terminal, format, self.stop.clone())
    }
}

fn read_line() -> Option<String> {
    let mut line = String::new();
    let read = std::io::stdin().read_line(&mut line).ok()?;
    (read > 0).then_some(line)
}

/// Whether a person who was asked `y/N` said yes; any other line is a no. None when no line came: the input ended, or
/// `stop` was cancelled while waiting.
///
/// The line is read on a thread of its own, because Ctrl-C does not end a read from the terminal. The program ends
/// soon after a stop, and the thread with it.
pub fn says_yes(answer: fn() -> Option<String>, stop: &CancelToken) -> Option<bool> {
    let (send, answers) = channel();
    std::thread::spawn(move || {
        let _ = send.send(answer());
    });
    loop {
        if stop.is_cancelled() {
            return None;
        }
        match answers.recv_timeout(LOOK_EVERY) {
            Ok(line) => {
                let line = line?;
                let word = line.trim();
                return Some(word.eq_ignore_ascii_case("y") || word.eq_ignore_ascii_case("yes"));
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_yes_is_a_yes() {
        let stop = CancelToken::new();
        let says = |answer| says_yes(answer, &stop);
        assert_eq!(says(|| Some("y\n".to_owned())), Some(true));
        assert_eq!(says(|| Some(" YES \r\n".to_owned())), Some(true));
        assert_eq!(says(|| Some("\n".to_owned())), Some(false));
        assert_eq!(says(|| Some("yep\n".to_owned())), Some(false));
        assert_eq!(says(|| Some("no\n".to_owned())), Some(false));
        assert_eq!(says(|| None), None, "the end of the input");
    }

    #[test]
    fn a_stop_ends_the_wait_for_an_answer_that_never_comes() {
        let stop = CancelToken::new();
        let from_elsewhere = stop.clone();
        std::thread::spawn(move || from_elsewhere.cancel());
        let never = || loop {
            std::thread::park();
        };
        assert_eq!(says_yes(never, &stop), None);
    }

    #[test]
    fn the_console_of_the_process_has_the_token_of_the_process() {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let plain = Console::new(&mut out, &mut err);
        assert!(!plain.terminal && plain.answer.is_none() && !plain.stop.is_cancelled());
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let own = Console::of_process(&mut out, &mut err);
        nvbase_jobs::cancel::request();
        let stopped = own.stop.is_cancelled();
        nvbase_jobs::cancel::reset();
        assert!(stopped);
    }
}
