// SPDX-License-Identifier: GPL-3.0-only

//! Whether the engine needs more and more memory when somebody does the same again and again.

use nvengine_app::frames::Frame;

use crate::trip::Measured;

/// The engine keeps what it may need again, so the memory grows in the first rounds. After so many it is all there.
const WARM: usize = 2;
/// How much more than after those is still chance: this share, and so many bytes.
const SHARE: f64 = 1.1;
const LEAST: f64 = 200e6;

/// The memory after each round, in bytes: that of the program, and what it has on the card.
#[derive(Debug, Default)]
pub struct Grows([Vec<f64>; 2]);

fn gigabytes(bytes: f64) -> f64 {
    bytes / 1e9
}

/// From the round in which everything was there to the last one.
fn ends(rounds: &[f64]) -> Option<[f64; 2]> {
    let warm = rounds.get(WARM - 1)?;
    let last = rounds.get(WARM..)?.last()?;
    Some([*warm, *last])
}

/// Whether it does not end.
fn is_too_much([warm, last]: [f64; 2]) -> bool {
    last > (warm * SHARE).max(warm + LEAST)
}

impl Grows {
    /// A round is over. What the lab itself keeps of the frames does not count.
    pub fn adds(&mut self, all: &[Measured]) {
        let [own, card] = all.last().map_or([0; 2], |place| place.memory);
        let frames: usize = all.iter().map(|place| place.frames.capacity()).sum();
        let kept = frames.saturating_mul(size_of::<Frame>());
        let kept = u64::try_from(kept).unwrap_or(u64::MAX);
        for (rounds, now) in self.0.iter_mut().zip([own.saturating_sub(kept), card]) {
            #[expect(clippy::cast_precision_loss, reason = "a memory in gigabytes")]
            rounds.push(now as f64);
        }
    }

    /// Whether one of the two does not end.
    pub fn too_much(&self) -> bool {
        let mut ends = self.0.iter().filter_map(|rounds| ends(rounds));
        ends.any(is_too_much)
    }

    /// In a few words.
    pub fn says(&self) -> String {
        let words = ["of memory", "on the card"].into_iter().zip(&self.0);
        let words = words.filter_map(|(what, rounds)| {
            let last = gigabytes(*rounds.last()?);
            Some(match ends(rounds) {
                Some(both) => format!(
                    "{}{last:.1} GB {what} after {} rounds and {:.1} after {WARM}",
                    if is_too_much(both) {
                        "MORE AND MORE: "
                    } else {
                        ""
                    },
                    rounds.len(),
                    gigabytes(both[0]),
                ),
                None => format!("{last:.1} GB {what}"),
            })
        });
        words.collect::<Vec<_>>().join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_that_grows_after_the_first_rounds_is_too_much() {
        let steady = Grows([vec![2e9, 3e9, 3.1e9, 3.05e9], vec![1e9; 4]]);
        assert!(!steady.too_much(), "{}", steady.says());
        // It is too much on the card alone too.
        let grows = Grows([vec![2e9; 4], vec![2e9, 3e9, 3.3e9, 3.6e9]]);
        assert!(grows.too_much(), "{}", grows.says());
        assert_eq!(
            grows.says(),
            "2.0 GB of memory after 4 rounds and 2.0 after 2, MORE AND MORE: 3.6 GB on the card after 4 rounds and 3.0 after 2"
        );
        let once = Grows([vec![2e9], vec![1e9]]);
        assert_eq!(once.says(), "2.0 GB of memory, 1.0 GB on the card");
        assert!(!once.too_much());
    }
}
