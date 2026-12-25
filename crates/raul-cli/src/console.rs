// SPDX-License-Identifier: GPL-3.0-only

//! What a command line talks to: its two streams, the person in front of it, and the token that stops it.

use std::borrow::Cow;
use std::io::{IsTerminal, Write};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

use nvbase_jobs::CancelToken;
use raul_job::{Format, Person};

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

    /// The person in front of it, or None when nobody can answer.
    pub(crate) fn person(&mut self) -> Option<AtTerminal<'_>> {
        Some(AtTerminal {
            answer: self.answer?,
            err: self.err,
            stop: self.stop.clone(),
        })
    }

    /// The screen that a job reports to while it runs.
    pub(crate) fn screen(&mut self, format: Format) -> Screen<'_> {
        Screen::new(self.out, self.err, self.terminal, format, self.stop.clone())
    }
}

/// The person at the terminal of a [`Console`]. Questions go to the standard error, like the plan and its question.
pub(crate) struct AtTerminal<'a> {
    err: &'a mut dyn Write,
    answer: fn() -> Option<String>,
    stop: CancelToken,
}

/// `text` for the screen of a terminal: without control characters except for the end of a line and a tab. Names out of
/// Mods, lists and files are in it, and none of them may move the cursor or change what stands there already.
pub(crate) fn on_screen(text: &str) -> Cow<'_, str> {
    let controls = |c: char| c.is_control() && !matches!(c, '\n' | '\t');
    if text.contains(controls) {
        text.replace(controls, "").into()
    } else {
        text.into()
    }
}

impl Person for AtTerminal<'_> {
    fn tell(&mut self, text: &str) {
        let _ = writeln!(self.err, "{}", on_screen(text));
    }

    fn answer(&mut self, question: &str) -> Option<String> {
        let _ = write!(self.err, "{}", on_screen(question));
        let _ = self.err.flush();
        let line = line(self.answer, &self.stop);
        if line.is_none() {
            // Nobody pressed Enter, so the question still stands on its line.
            let _ = writeln!(self.err);
        }
        line
    }
}

fn read_line() -> Option<String> {
    let mut line = String::new();
    let read = std::io::stdin().read_line(&mut line).ok()?;
    (read > 0).then_some(line)
}

/// Whether `line`, what a person typed who was asked `y/N`, is a yes. Anything else is a no.
pub fn is_yes(line: &str) -> bool {
    let word = line.trim();
    word.eq_ignore_ascii_case("y") || word.eq_ignore_ascii_case("yes")
}

/// The line that a person types. None when none came: the input ended, or `stop` was cancelled while waiting.
///
/// The line is read on a thread of its own, because Ctrl-C does not end a read from the terminal. The program ends
/// soon after a stop, and the thread with it.
fn line(answer: fn() -> Option<String>, stop: &CancelToken) -> Option<String> {
    let (send, answers) = channel();
    std::thread::spawn(move || {
        let _ = send.send(answer());
    });
    loop {
        if stop.is_cancelled() {
            return None;
        }
        match answers.recv_timeout(LOOK_EVERY) {
            Ok(line) => return line,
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
        assert!(is_yes("y\n") && is_yes(" YES \r\n"));
        assert!(!is_yes("\n") && !is_yes("yep\n") && !is_yes("no\n"));
        let stop = CancelToken::new();
        assert_eq!(line(|| None, &stop), None, "the end of the input");
    }

    #[test]
    fn a_stop_ends_the_wait_for_an_answer_that_never_comes() {
        let stop = CancelToken::new();
        let from_elsewhere = stop.clone();
        std::thread::spawn(move || from_elsewhere.cancel());
        let never = || loop {
            std::thread::park();
        };
        assert_eq!(line(never, &stop), None);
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
