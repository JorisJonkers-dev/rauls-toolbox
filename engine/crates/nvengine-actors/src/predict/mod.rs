// SPDX-License-Identifier: GPL-3.0-only

//! What the player asked for and the simulation has not answered.
//!
//! On the machine of a guest the simulation hears a wish late, because the host has to put it into a batch first. [`Ahead`]
//! knows no Bevy, no clock and no network: numbers go in.

#[cfg(test)]
mod tests;

use std::collections::VecDeque;

/// How many wishes are kept at most: those of ten seconds, after which a session goes on without a machine that is silent.
/// Whoever gets no answer for longer sees what the simulation says.
const KEPT: usize = 600;

/// Every wish that the simulation has not answered.
#[derive(Debug, Clone, Default)]
pub struct Ahead {
    /// The numbers of their commands, the oldest first.
    waiting: VecDeque<u64>,
}

impl Ahead {
    /// The player wants something in one more tick. The simulation will answer with this number.
    pub fn ask(&mut self, number: u64) {
        if self.waiting.len() == KEPT {
            self.waiting.clear();
        }
        self.waiting.push_back(number);
    }

    /// The simulation made a tick, which answered the wishes up to this one.
    pub fn tick(&mut self, answered: Option<u64>) {
        let is_answered = |number: &u64| answered.is_some_and(|answered| *number <= answered);
        let done = self.waiting.partition_point(is_answered);
        self.waiting.drain(..done);
    }
}
