// SPDX-License-Identifier: GPL-3.0-only

//! The times in which the system had stopped the whole program, as somebody does who needs the machine for a moment.
//!
//! Nothing hangs because of that, and a frame that went on then says nothing.

use super::clock::Frame;

/// When the watch did nothing for so long, the program was stopped. The watch looks a thousand times in a second.
const STOPPED: f64 = 1000.0;

/// All by the clock of the frames, in milliseconds.
#[derive(Debug, Default)]
pub struct Pauses {
    looked: f64,
    /// From when to when.
    all: Vec<[f64; 2]>,
}

impl Pauses {
    /// The watch looks from now on.
    pub fn since(now: f64) -> Self {
        Self {
            looked: now,
            all: Vec::new(),
        }
    }

    /// The watch looks now.
    pub fn looks(&mut self, now: f64) {
        if now - self.looked > STOPPED {
            self.all.push([self.looked, now]);
        }
        self.looked = now;
    }

    /// How long all of them were until now.
    pub fn long(&self, now: f64) -> f64 {
        let all: f64 = self.all.iter().map(|[from, to]| to - from).sum();
        // The program can go on a moment before the watch does.
        let last = now - self.looked;
        if last > STOPPED { all + last } else { all }
    }

    /// Since when the system lets the program work.
    pub fn awake(&self) -> f64 {
        self.all.last().map_or(0.0, |[_, to]| *to)
    }

    /// Whether the program was stopped in this frame. The frames on both sides of a pause can touch it.
    pub fn is_in(&self, frame: &Frame) -> bool {
        let ends = frame.begins + frame.took;
        let both = |[from, to]: &[f64; 2]| ends.min(*to) - frame.begins.max(*from);
        self.all.iter().any(|pause| both(pause) > STOPPED / 2.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_in_which_the_program_was_stopped_does_not_count() {
        let mut pauses = Pauses::since(5000.0);
        for now in [5001.0, 5002.0, 5900.0] {
            pauses.looks(now);
        }
        // A look can be late.
        assert!(pauses.long(5901.0).abs() < 1e-9 && pauses.awake().abs() < 1e-9);
        // The program goes on after two minutes, and the watch some moments later.
        assert!((pauses.long(125_900.0) - 120_000.0).abs() < 1e-9);
        pauses.looks(125_902.0);
        assert!((pauses.long(125_903.0) - 120_002.0).abs() < 1e-9);
        assert!((pauses.awake() - 125_902.0).abs() < 1e-9);
        let is_in = |begins, took| pauses.is_in(&Frame::new(1, begins, took));
        assert!(is_in(5899.0, 120_001.5));
        // The one before it, those after it, and a long one that has nothing to do with it.
        assert!(!is_in(5897.0, 4.0) && !is_in(125_900.5, 2.0) && !is_in(125_902.0, 3000.0));
    }
}
