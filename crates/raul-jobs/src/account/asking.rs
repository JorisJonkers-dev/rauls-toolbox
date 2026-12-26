// SPDX-License-Identifier: GPL-3.0-only

//! The person who signs in to a store, at a terminal or in the window: what they are told, and what they type.
//!
//! What is typed never becomes a request, an event or a line of a log. It goes from the terminal, or from a call of the
//! window that carries nothing else, straight to the store.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use nvbase_jobs::{CancelToken, Part, ProgressSink};
use raul_store::{Answer, Player, Private, Step, Store, name, qr_rows};
use serde::Serialize;

use crate::seams::Typing;

/// How often somebody who waits looks whether the sign-in was cancelled.
const LOOK_EVERY: Duration = Duration::from_millis(50);

/// Where the answers of the window go in.
#[derive(Debug, Clone)]
pub struct Answers(Sender<Private>);

impl Answers {
    /// Gives `text`, which the player typed, to the sign-in. Nothing happens when that has ended.
    pub fn give(&self, text: impl Into<String>) {
        let _ = self.0.send(Private::new(text));
    }
}

/// Where the lines of the player come from.
pub(super) enum Lines {
    /// The standard input. The line that somebody is asked for comes through the receiver.
    Terminal(Arc<dyn Typing>, Option<Receiver<Option<Private>>>),
    /// The window.
    Window(Receiver<Private>),
    /// Nobody can answer.
    Nobody,
}

impl std::fmt::Debug for Lines {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Terminal(..) => "Terminal",
            Self::Window(_) => "Window",
            Self::Nobody => "Nobody",
        })
    }
}

/// The lines of a window, and what puts them in.
pub(super) fn of_window() -> (Answers, Lines) {
    let (answers, lines) = channel();
    (Answers(answers), Lines::Window(lines))
}

/// A line out of `lines`, or None when no more comes. Waits for `limit` at most.
fn within<T>(lines: &Receiver<T>, limit: Duration, cancel: &CancelToken) -> Result<T, Answer> {
    let start = Instant::now();
    loop {
        let left = limit.saturating_sub(start.elapsed());
        if cancel.is_cancelled() {
            return Err(Answer::NotYet);
        }
        match lines.recv_timeout(left.min(LOOK_EVERY)) {
            Ok(line) => return Ok(line),
            Err(RecvTimeoutError::Disconnected) => return Err(Answer::Nobody),
            Err(RecvTimeoutError::Timeout) if left.is_zero() => return Err(Answer::NotYet),
            Err(RecvTimeoutError::Timeout) => {}
        }
    }
}

impl Lines {
    fn next(&mut self, hidden: bool, limit: Duration, cancel: &CancelToken) -> Answer {
        match self {
            Self::Nobody => Answer::Nobody,
            Self::Window(lines) => within(lines, limit, cancel).map_or_else(|a| a, Answer::Typed),
            Self::Terminal(typing, asked) => {
                // On a thread of its own, because nothing ends a read from a terminal. A line that comes later than the
                // time that was given answers the next question.
                let lines = asked.get_or_insert_with(|| {
                    let (send, lines) = channel();
                    let typing = Arc::clone(typing);
                    std::thread::spawn(move || send.send(typing.line(hidden).map(Private::new)));
                    lines
                });
                // A program that ends while the terminal hides what is typed leaves it so. Ctrl-C ends this line.
                let limit = if hidden { Duration::MAX } else { limit };
                match within(lines, limit, cancel) {
                    Ok(Some(line)) => {
                        *asked = None;
                        Answer::Typed(line)
                    }
                    Ok(None) => {
                        *self = Self::Nobody;
                        Answer::Nobody
                    }
                    Err(answer) => answer,
                }
            }
        }
    }
}

/// A step of a sign-in, as `--json` and the window get it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub(super) struct Shown {
    /// Which step it is.
    step: &'static str,
    /// What the player has to do, in words.
    says: String,
    /// An address to open.
    address: Option<String>,
    /// The rows of a QR code.
    rows: Vec<String>,
    /// Whether an answer is typed.
    asks: bool,
    /// Whether that answer must not be seen on the screen.
    hidden: bool,
}

impl Shown {
    /// `hidden` is whether the answer before must not be seen: after a wrong one the same question counts again.
    fn of(step: &Step, store: Store, hidden: bool) -> Self {
        let name = name(store);
        let plain = |step, says: String, asks| Self {
            step,
            says,
            address: None,
            rows: Vec::new(),
            asks,
            hidden: false,
        };
        match step {
            Step::Open { address } => Self {
                address: Some(address.clone()),
                ..plain(
                    "open",
                    format!(
                        "Open this address in your browser and sign in to {name} there. The page after it is empty. Copy \
                         its address from the bar of the browser and paste it here"
                    ),
                    true,
                )
            },
            Step::Scan { address } => Self {
                rows: qr_rows(address).unwrap_or_default(),
                address: Some(address.clone()),
                ..plain(
                    "scan",
                    format!(
                        "Scan this code with the {name} app on your phone, and say yes there. Opening the address on the \
                         phone does the same"
                    ),
                    false,
                )
            },
            Step::Name => plain("name", format!("The name of your {name} account"), true),
            Step::Password => Self {
                hidden: true,
                ..plain(
                    "password",
                    format!("Its password. It goes to {name} only, encrypted, and is not kept"),
                    true,
                )
            },
            Step::CodeOfApp { or_approve: true } => plain(
                "code",
                format!("Say yes in the {name} app on your phone, or type the code that it shows"),
                true,
            ),
            Step::CodeOfApp { or_approve: false } => plain(
                "code",
                format!("The code that the {name} app on your phone shows"),
                true,
            ),
            Step::CodeOfMail { domain } => {
                let whose = domain.as_ref();
                let whose = whose.map_or(String::new(), |domain| format!(" at {domain}"));
                let says = format!("{name} sent a code to your mail address{whose}. The code");
                plain("code", says, true)
            }
            Step::Approve => plain(
                "approve",
                format!("Say yes in the {name} app on your phone, or in the mail that {name} sent"),
                false,
            ),
            Step::Again => Self {
                hidden,
                ..plain(
                    "again",
                    "That is wrong or too old. Try once more".to_owned(),
                    true,
                )
            },
        }
    }

    fn text(&self) -> String {
        let end = if self.asks { ":" } else { "." };
        let mut lines = vec![format!("{}{end}", self.says)];
        lines.extend(self.address.clone());
        lines.extend(self.rows.iter().cloned());
        lines.join("\n")
    }
}

/// The person in front of a job.
pub(super) struct Asking<'a> {
    pub store: Store,
    pub lines: Lines,
    pub progress: &'a mut dyn ProgressSink,
    pub cancel: &'a CancelToken,
    /// Whether the answer to the last question must not be seen.
    pub hidden: bool,
}

impl Player for Asking<'_> {
    fn show(&mut self, step: &Step) {
        let shown = Shown::of(step, self.store, self.hidden);
        self.hidden = shown.hidden;
        let json = serde_json::to_string(&shown).unwrap_or_default();
        self.progress.part(Part {
            text: &shown.text(),
            json: &json,
        });
    }

    fn typed(&mut self, limit: Duration) -> Answer {
        self.lines.next(self.hidden, limit, self.cancel)
    }

    fn wait(&mut self, time: Duration) {
        let start = Instant::now();
        while !self.cancel.is_cancelled() {
            let left = time.saturating_sub(start.elapsed());
            if left.is_zero() {
                return;
            }
            std::thread::sleep(left.min(LOOK_EVERY));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_that_comes_again_stays_as_hidden_as_it_was() {
        let hidden = |step: &Step, before| Shown::of(step, Store::Steam, before).hidden;
        assert!(hidden(&Step::Password, false));
        assert!(hidden(&Step::Again, true));
        assert!(!hidden(&Step::Again, false) && !hidden(&Step::Name, true));
    }
}
