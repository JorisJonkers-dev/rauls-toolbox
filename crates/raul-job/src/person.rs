// SPDX-License-Identifier: GPL-3.0-only

//! The person at a terminal who answers what a job asks before it has a plan ([`crate::Job::ask`]).

/// Someone who reads what a job says and types an answer. Only a command line on a terminal has one.
pub trait Person {
    /// Shows `text`.
    fn tell(&mut self, text: &str);

    /// Shows `question` and waits for a line. None when none comes: the input ended, or the command was stopped.
    fn answer(&mut self, question: &str) -> Option<String>;
}
