// SPDX-License-Identifier: GPL-3.0-only

//! What closing the window means for the runs. The first request asks them to stop at a safe point, and the window stays
//! until they have ended. The game is not stopped by it: the player would lose what they played since the last save.

use std::time::{Duration, Instant};

/// How long a run may take to stop before the window says that it does not, and before another request ends it.
const PATIENCE: Duration = Duration::from_secs(10);

/// How long a run that changes nothing is waited for. It leaves nothing half done.
const READERS: Duration = Duration::from_secs(2);

/// A request this soon after one is part of it: a double click, or a system that asks twice.
const ONE_REQUEST: Duration = Duration::from_secs(1);

/// The jobs that last as long as the player plays, or uses a program.
const PLAYS: [&str; 2] = ["play", "run"];

/// What the window needs to know of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Running {
    command: String,
    writes: bool,
    plays: bool,
}

impl Running {
    /// The run of `job`, which `writes` when it may change something.
    #[must_use]
    pub fn new(job: &str, writes: bool) -> Self {
        Self {
            command: format!("raul {}", job.replace('_', " ")),
            writes,
            plays: writes && PLAYS.contains(&job),
        }
    }
}

/// A window that was asked to close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Closing {
    /// When the runs were asked.
    since: Instant,
    /// Whether the game is left alone.
    gentle: bool,
}

/// What the window does while it closes.
#[derive(Debug, PartialEq, Eq)]
pub enum Next {
    /// It goes.
    Go,
    /// It stays, and its title says this.
    Say(String),
}

impl Closing {
    /// The first request, at `now`.
    pub(crate) fn first<'a>(now: Instant, mut running: impl Iterator<Item = &'a Running>) -> Self {
        Self {
            since: now,
            gentle: running.any(|run| run.plays),
        }
    }

    /// One that leaves the game alone.
    pub(crate) fn gentle(now: Instant) -> Self {
        Self {
            since: now,
            gentle: true,
        }
    }

    /// Whether `run` is left alone.
    pub(crate) fn spares(self, run: &Running) -> bool {
        self.gentle && run.plays
    }

    /// Another request, at `now`, when it means more than this one: that the game is to stop too.
    pub(crate) fn again(self, now: Instant) -> Option<Self> {
        let is_new = now.duration_since(self.since) >= ONE_REQUEST;
        (self.gentle && is_new).then_some(Self {
            since: now,
            gentle: false,
        })
    }

    /// Whether the runs had their time, so that another request ends the program.
    pub(crate) fn is_over(self, now: Instant) -> bool {
        !self.gentle && now.duration_since(self.since) >= PATIENCE
    }

    /// What to do at `now` while these runs go on.
    pub(crate) fn next<'a>(self, now: Instant, running: impl Iterator<Item = &'a Running>) -> Next {
        let waited = now.duration_since(self.since);
        let left: Vec<&Running> = running
            .filter(|run| run.writes || waited < READERS)
            .collect();
        // The game last: it is what the window waits for when the others have ended.
        let Some(run) = left.iter().find(|run| !self.spares(run)).or(left.first()) else {
            return Next::Go;
        };
        let command = &run.command;
        Next::Say(if self.spares(run) {
            format!("closes when `{command}` has ended. Close again to stop it now")
        } else if self.is_over(now) {
            format!("`{command}` has not stopped yet. Close again to end it where it is")
        } else {
            format!("waiting for `{command}` to stop at a safe point")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn say(closing: Closing, now: Instant, running: &[Running]) -> String {
        match closing.next(now, running.iter()) {
            Next::Go => "go".to_owned(),
            Next::Say(text) => text,
        }
    }

    #[test]
    fn a_run_that_changes_something_is_waited_for_and_after_a_while_another_request_ends_it() {
        let start = Instant::now();
        let runs = [Running::new("mods_install", true)];
        let closing = Closing::first(start, runs.iter());
        assert!(!closing.spares(&runs[0]));
        assert!(say(closing, start, &runs).contains("waiting for `raul mods install`"));
        assert!(!closing.is_over(start + PATIENCE / 2));
        assert_eq!(closing.again(start + PATIENCE), None);
        let late = start + PATIENCE;
        assert!(closing.is_over(late));
        assert!(say(closing, late, &runs).contains("Close again to end it"));
        assert_eq!(say(closing, start, &[]), "go");
    }

    #[test]
    fn a_run_that_changes_nothing_holds_the_window_for_a_moment_only() {
        let start = Instant::now();
        let runs = [Running::new("doctor", false)];
        let closing = Closing::first(start, runs.iter());
        assert!(say(closing, start, &runs).contains("raul doctor"));
        assert_eq!(say(closing, start + READERS, &runs), "go");
    }

    #[test]
    fn the_game_goes_on_until_the_window_is_closed_again() {
        let start = Instant::now();
        let runs = [Running::new("play", true), Running::new("sort", true)];
        let closing = Closing::first(start, runs.iter());
        assert!(closing.spares(&runs[0]) && !closing.spares(&runs[1]));
        assert!(say(closing, start, &runs).contains("`raul sort` to stop"));
        let text = say(closing, start + PATIENCE, &runs[..1]);
        assert!(text.contains("closes when `raul play` has ended"), "{text}");
        assert!(!closing.is_over(start + PATIENCE));
        assert_eq!(closing.again(start + ONE_REQUEST / 2), None);
        let harder = closing.again(start + ONE_REQUEST).unwrap();
        assert!(!harder.spares(&runs[0]));
        assert!(!harder.is_over(start + PATIENCE), "it has its time to stop");
        assert!(harder.is_over(start + ONE_REQUEST + PATIENCE));
        // The plan of a start is no game.
        assert!(!closing.spares(&Running::new("play", false)));
    }
}
