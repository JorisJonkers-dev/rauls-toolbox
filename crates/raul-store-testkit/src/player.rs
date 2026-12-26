// SPDX-License-Identifier: GPL-3.0-only

//! Somebody who answers from a list.

use std::collections::VecDeque;
use std::time::Duration;

use raul_store::{Answer, Player, Private, Step};

/// A player who gives one answer after another, and for whom no time passes. When the list is at its end, nobody answers any
/// more.
#[derive(Debug, Default)]
pub struct MadeUpPlayer {
    answers: VecDeque<Answer>,
    /// What was shown, in order.
    pub shown: Vec<Step>,
    /// How much time would have passed between the looks at a sign-in.
    pub waited: Duration,
}

impl MadeUpPlayer {
    /// One who types `lines`.
    #[must_use]
    pub fn typing<'a>(lines: impl IntoIterator<Item = &'a str>) -> Self {
        Self::answering(
            lines
                .into_iter()
                .map(|line| Answer::Typed(Private::new(line))),
        )
    }

    /// One who gives `answers`.
    #[must_use]
    pub fn answering(answers: impl IntoIterator<Item = Answer>) -> Self {
        Self {
            answers: answers.into_iter().collect(),
            ..Self::default()
        }
    }
}

impl Player for MadeUpPlayer {
    fn show(&mut self, step: &Step) {
        self.shown.push(step.clone());
    }

    fn typed(&mut self, _limit: Duration) -> Answer {
        self.answers.pop_front().unwrap_or(Answer::Nobody)
    }

    fn wait(&mut self, time: Duration) {
        self.waited += time;
    }
}
