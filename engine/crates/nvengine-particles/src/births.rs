// SPDX-License-Identifier: GPL-3.0-only

//! When the particles of an emitter are born.
//!
//! Every particle has a number, from 1 on, and the time of its birth follows from that number alone. So which particles there
//! are after an hour is known without going through the hour.

use nvdata_nif::motion::{Movement, Repeat};
use nvdata_nif::surface::Timing;

use crate::clock::{number, rests, round, switch, time};

/// The births of one emitter as a sum over one round of its controller.
#[derive(Debug, Clone, PartialEq)]
pub struct Births {
    /// How long a round is, in seconds.
    round: f64,
    /// How many particles were born by the end of each of so many equal pieces of the first round.
    sums: Vec<f64>,
    /// How many are born in each second after the first round, when the round does not come again.
    after: Option<f64>,
}

/// So many pieces a second of a round has, and the most of a whole round.
const PIECES: f64 = 30.0;
const MOST_PIECES: u16 = 4096;
/// A rate that has no end is followed for so long, and stays as it is then.
const FOLLOWED: f64 = 60.0;
/// No emitter makes more in a second.
const MOST: f32 = 1e6;

impl Births {
    /// Those of an emitter without a controller.
    pub fn none() -> Self {
        Self {
            round: 1.0,
            sums: vec![0.0],
            after: None,
        }
    }

    /// Those of an emitter with this controller. The rate is a number of particles for each second: claim C38 of
    /// `specs/nif/particles.md`, a `[hypothesis]`. Without a rate nothing is born.
    pub fn of(timing: Timing, rate: Option<&Movement>, runs: Option<&Movement>) -> Self {
        let rate_at = |seconds: f64| {
            let time = time(timing, seconds);
            let is_on = runs.and_then(|runs| switch(runs, time)).unwrap_or(true);
            let rate = rate.and_then(|rate| number(rate, time));
            f64::from(rate.filter(|_| is_on).unwrap_or(0.0).clamp(0.0, MOST))
        };
        if rate.is_none_or(rests) && runs.is_none_or(rests) {
            return Self {
                round: 1.0,
                sums: vec![rate_at(0.0)],
                after: None,
            };
        }
        let round = round(timing);
        let (round, comes_again) = match round {
            Some(round) if timing.repeat() != Repeat::Stay => (round, true),
            Some(round) => (round, false),
            None => (FOLLOWED, false),
        };
        let pieces = (round * PIECES).ceil().clamp(1.0, f64::from(MOST_PIECES));
        let piece = round / pieces;
        let mut sum = 0.0;
        let mut sums = Vec::new();
        let mut at = 0.5;
        while at < pieces {
            sum += rate_at(at * piece) * piece;
            sums.push(sum);
            at += 1.0;
        }
        Self {
            round,
            sums,
            after: (!comes_again).then(|| rate_at(round)),
        }
    }

    /// How many are born in one round.
    fn in_a_round(&self) -> f64 {
        self.sums.last().copied().unwrap_or(0.0)
    }

    /// How many are born up to a moment.
    pub fn until(&self, seconds: f64) -> f64 {
        let seconds = seconds.max(0.0);
        let all = self.in_a_round();
        let (before, left) = match self.after {
            Some(after) if seconds >= self.round => {
                return all + (seconds - self.round) * after;
            }
            Some(_) => (0.0, seconds),
            None => {
                let rounds = (seconds / self.round).floor();
                (rounds * all, seconds - rounds * self.round)
            }
        };
        let pieces = f64::from(u32::try_from(self.sums.len()).unwrap_or(u32::MAX));
        let at = (left / self.round * pieces).clamp(0.0, pieces);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is from 0 to the number of pieces"
        )]
        let piece = (at.floor() as usize).min(self.sums.len() - 1);
        let from = if piece == 0 {
            0.0
        } else {
            self.sums[piece - 1]
        };
        #[allow(clippy::cast_precision_loss, reason = "there are few pieces")]
        let part = at - piece as f64;
        before + from + (self.sums[piece] - from) * part
    }

    /// When so many are born: the other way round. Nothing when it never comes to that.
    pub fn when(&self, count: f64) -> Option<f64> {
        let all = self.in_a_round();
        let (before, left) = match self.after {
            Some(after) if count > all => {
                return (after > 0.0).then(|| self.round + (count - all) / after);
            }
            Some(_) => (0.0, count),
            None if all <= 0.0 => return None,
            None => {
                let rounds = (count / all).floor();
                (rounds * self.round, count - rounds * all)
            }
        };
        let piece = self.sums.partition_point(|sum| *sum < left);
        let to = self.sums.get(piece)?;
        let from = if piece == 0 {
            0.0
        } else {
            self.sums[piece - 1]
        };
        let part = if *to > from {
            (left - from) / (to - from)
        } else {
            0.0
        };
        #[allow(clippy::cast_precision_loss, reason = "there are few pieces")]
        let [piece, pieces] = [piece, self.sums.len()].map(|number| number as f64);
        Some(before + (piece + part) / pieces * self.round)
    }

    /// The most that are born in any stretch of so many seconds.
    pub fn most_in(&self, seconds: f64) -> f64 {
        #[allow(clippy::cast_precision_loss, reason = "there are few pieces")]
        let piece = self.round / self.sums.len() as f64;
        let mut from = 0.0;
        let mut most: f64 = self.after.unwrap_or(0.0) * seconds;
        for _ in &self.sums {
            most = most.max(self.until(from + seconds) - self.until(from));
            from += piece;
        }
        most
    }

    /// The same with a share of all births.
    pub fn times(mut self, share: f64) -> Self {
        for sum in &mut self.sums {
            *sum *= share;
        }
        self.after = self.after.map(|after| after * share);
        self
    }
}

#[cfg(test)]
mod tests {
    use nvdata_nif::motion::{Channel, Curve, Key, Switch};

    use super::*;

    fn steady(rate: f32) -> Movement {
        Movement::Number(Channel {
            rest: Some([rate]),
            curve: None,
        })
    }

    fn timing(repeat: u16) -> Timing {
        Timing {
            flags: 1 << 3 | repeat << 1,
            start: Some(0.0),
            stop: Some(2.0),
            ..Timing::default()
        }
    }

    /// Both ways give each other's answer at every particle.
    fn fits(births: &Births, up_to: u32) {
        for number in 1..=up_to {
            let count = f64::from(number) - 0.25;
            let when = births.when(count).unwrap();
            assert!((births.until(when) - count).abs() < 1e-6, "{number}");
        }
    }

    #[test]
    fn a_steady_rate_goes_on_for_ever() {
        let births = Births::of(timing(0), Some(&steady(10.0)), None);
        assert_eq!(births.until(0.0), 0.0);
        assert!((births.until(3.25) - 32.5).abs() < 1e-9);
        assert!((births.until(36_000.0) - 360_000.0).abs() < 1e-6);
        assert!((births.most_in(1.5) - 15.0).abs() < 1e-9);
        fits(&births, 100);
    }

    #[test]
    fn a_rate_that_rises_in_every_round_is_summed_up() {
        let key = |time, value| Key {
            time,
            value: [value],
        };
        let rising = Movement::Number(Channel {
            rest: None,
            curve: Some(Curve::Linear(vec![key(0.0, 0.0), key(2.0, 20.0)])),
        });
        // Half of 2 seconds times 20.
        let again = Births::of(timing(0), Some(&rising), None);
        let sums = [2.0, 3.0, 20.0].map(|at| again.until(at));
        for (sum, expected) in sums.into_iter().zip([20.0, 25.0, 200.0]) {
            assert!((sum - expected).abs() < 1e-3, "{sum} for {expected}");
        }
        fits(&again, 60);
        // It stays at 20 for each second.
        let once = Births::of(timing(2), Some(&rising), None);
        assert!((once.until(4.0) - 60.0).abs() < 1e-3);
        assert!((once.most_in(1.0) - 20.0).abs() < 1e-3);
        fits(&once, 60);
        // There and back again.
        let back = Births::of(timing(1), Some(&rising), None);
        assert!((back.until(3.0) - 35.0).abs() < 1e-3);
        fits(&back, 60);
    }

    #[test]
    fn an_emitter_that_is_off_for_a_while_makes_none_then() {
        let on = Movement::Switch(Switch {
            rest: None,
            keys: vec![(0.0, true), (1.0, false)],
        });
        let births = Births::of(timing(0), Some(&steady(10.0)), Some(&on));
        let sums = [1.0, 1.9, 3.0].map(|at| births.until(at));
        for (sum, expected) in sums.into_iter().zip([10.0, 10.0, 20.0]) {
            assert!((sum - expected).abs() < 1e-6);
        }
        assert!((births.most_in(1.5) - 10.0).abs() < 1e-6);
        fits(&births, 45);
        // The one with the number 11 is born when it is on again.
        assert!(births.when(10.5).unwrap() > 2.0);
    }

    #[test]
    fn without_a_rate_nothing_is_born() {
        for rate in [None, Some(steady(0.0)), Some(steady(-5.0))] {
            let births = Births::of(timing(0), rate.as_ref(), None);
            assert_eq!(births.until(100.0), 0.0);
            assert_eq!(births.when(0.5), None);
        }
        let ends = Movement::Switch(Switch {
            rest: None,
            keys: vec![(0.0, true), (1.0, false)],
        });
        let births = Births::of(timing(2), Some(&steady(10.0)), Some(&ends));
        assert!((births.until(1e6) - 10.0).abs() < 1e-6);
        assert_eq!(births.when(11.0), None);
    }
}
