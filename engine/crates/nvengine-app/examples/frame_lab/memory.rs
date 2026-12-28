// SPDX-License-Identifier: GPL-3.0-only

//! Whether the engine needs more and more memory when somebody does the same again and again.

use nvengine_app::frames::Frame;

use crate::trip::Measured;

/// The engine keeps what it may need again, so the memory grows in the first rounds. After so many it is all there.
const WARM: usize = 2;
/// How much more than after those is still chance: this share, and so many bytes. The memory of the card is taken in blocks of up
/// to 268 MB, and one more of them is nothing.
const SHARE: f64 = 1.1;
const LEAST: f64 = 300e6;

/// A game that begins or is loaded takes the place of the one before it. The first ones still fill what the engine keeps. So from
/// the third one on the program may grow by so many bytes, and from the tenth on by fewer, however many follow.
///
/// With a large game it was 300 MB and 60 MB at most, and this is at least a third more.
const GAMES: [(usize, f64); 2] = [(3, 400e6), (10, 100e6)];

/// How the memory went, in bytes.
#[derive(Debug, Default)]
pub struct Grows {
    /// After each round: that of the program, and what it has on the card.
    rounds: [Vec<f64>; 2],
    /// That of the program after each game that began or was loaded, by the name of the place.
    anew: Vec<(String, Vec<f64>)>,
}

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

/// How much more it is after the last game than after one of [`GAMES`].
struct Since {
    game: usize,
    more: f64,
    is_too_much: bool,
}

/// The same for each of them that more games followed.
fn since(games: &[f64]) -> impl Iterator<Item = Since> {
    GAMES.into_iter().filter_map(|(game, most)| {
        let more = games.get(game..)?.last()? - games.get(game - 1)?;
        Some(Since {
            game,
            more,
            is_too_much: more > most,
        })
    })
}

/// What the program has, in bytes. What the lab itself keeps of the frames does not count.
#[expect(clippy::cast_precision_loss, reason = "a memory in gigabytes")]
fn without_frames(own: u64, all: &[Measured]) -> f64 {
    let frames: usize = all.iter().map(|place| place.frames.capacity()).sum();
    let kept = frames.saturating_mul(size_of::<Frame>());
    own.saturating_sub(u64::try_from(kept).unwrap_or(u64::MAX)) as f64
}

impl Grows {
    /// A round is over.
    pub fn adds(&mut self, all: &[Measured]) {
        let [own, card] = all.last().map_or([0; 2], |place| place.memory);
        #[expect(clippy::cast_precision_loss, reason = "a memory in gigabytes")]
        let now = [without_frames(own, all), card as f64];
        for (rounds, now) in self.rounds.iter_mut().zip(now) {
            rounds.push(now);
        }
    }

    /// A game began or was loaded at this place, and the program has so much memory now.
    pub fn begins(&mut self, place: &str, own: u64, all: &[Measured]) {
        let now = without_frames(own, all);
        match self.anew.iter_mut().find(|(name, _)| name == place) {
            Some((_, games)) => games.push(now),
            None => self.anew.push((place.to_owned(), vec![now])),
        }
    }

    /// Whether one of them does not end.
    pub fn too_much(&self) -> bool {
        let mut ends = self.rounds.iter().filter_map(|rounds| ends(rounds));
        let mut anew = self.anew.iter().flat_map(|(_, games)| since(games));
        ends.any(is_too_much) || anew.any(|since| since.is_too_much)
    }

    /// What the games at each place did with it, when they came more than once.
    fn says_anew(&self) -> impl Iterator<Item = String> {
        let again = self.anew.iter().filter(|(_, games)| games.len() > 1);
        again.map(|(name, games)| {
            let times = games.len();
            let since: Vec<_> = since(games).collect();
            if since.is_empty() {
                return format!("{name} {times} times, too few to see whether it grows");
            }
            let more = since
                .iter()
                .map(|since| format!("{:+.2} GB since time {}", gigabytes(since.more), since.game));
            let more = more.collect::<Vec<_>>().join(" and ");
            let too_much = since.iter().any(|since| since.is_too_much);
            let word = if too_much { "MORE AND MORE: " } else { "" };
            format!("{word}{name} {times} times and {more}")
        })
    }

    /// In a few words.
    pub fn says(&self) -> String {
        let words = ["of memory", "on the card"].into_iter().zip(&self.rounds);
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
        words.chain(self.says_anew()).collect::<Vec<_>>().join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rounds(rounds: [Vec<f64>; 2]) -> Grows {
        Grows {
            rounds,
            anew: Vec::new(),
        }
    }

    #[test]
    fn a_program_that_keeps_every_game_is_too_much() {
        let after = |games: &[u64]| {
            let mut grows = rounds([vec![2e9; 4], vec![1e9; 4]]);
            for (number, game) in games.iter().enumerate() {
                // Another place has a memory of its own.
                grows.begins("other", if number < 2 { 9_000_000_000 } else { 1 }, &[]);
                grows.begins("new", *game * 1_000_000, &[]);
            }
            grows
        };
        let steady = after(&[5000, 6000, 6300, 6250, 6420, 6690]);
        assert!(!steady.too_much(), "{}", steady.says());
        let says = steady.says();
        assert!(
            says.ends_with("new 6 times and +0.39 GB since time 3"),
            "{says}"
        );
        // Whoever keeps a whole game is seen at the next one.
        assert!(after(&[5000, 6000, 6300, 7400]).too_much());
        // So little more with each game is not much after twelve, and it is after thirteen.
        let slowly =
            |games: u64| after(&(0..games).map(|game| 5000 + 40 * game).collect::<Vec<_>>());
        assert!(!slowly(12).too_much(), "{}", slowly(12).says());
        let grows = slowly(13);
        assert!(grows.too_much(), "{}", grows.says());
        let says = grows.says();
        let end =
            "MORE AND MORE: new 13 times and +0.40 GB since time 3 and +0.12 GB since time 10";
        assert!(says.ends_with(end), "{says}");
        // The first three say nothing yet.
        let few = after(&[1000, 5000, 9000]);
        assert!(!few.too_much());
        let says = few.says();
        assert!(
            says.ends_with("new 3 times, too few to see whether it grows"),
            "{says}"
        );
        assert!(!after(&[1000]).says().contains("new"));
    }

    #[test]
    fn memory_that_grows_after_the_first_rounds_is_too_much() {
        let steady = rounds([vec![2e9, 3e9, 3.1e9, 3.05e9], vec![1e9; 4]]);
        assert!(!steady.too_much(), "{}", steady.says());
        // It is too much on the card alone too.
        let grows = rounds([vec![2e9; 4], vec![2e9, 3e9, 3.3e9, 3.6e9]]);
        assert!(grows.too_much(), "{}", grows.says());
        assert_eq!(
            grows.says(),
            "2.0 GB of memory after 4 rounds and 2.0 after 2, MORE AND MORE: 3.6 GB on the card after 4 rounds and 3.0 after 2"
        );
        let once = rounds([vec![2e9], vec![1e9]]);
        assert_eq!(once.says(), "2.0 GB of memory, 1.0 GB on the card");
        assert!(!once.too_much());
    }
}
