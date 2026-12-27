// SPDX-License-Identifier: GPL-3.0-only

//! Chance that is the same on every machine: a number that follows from who asks and for what.

use crate::maths::{Vector, sine_and_cosine};

/// Who asks: a particle, by all that makes it another one than the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key(u64);

/// For what a particle asks. Each gives another number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u64)]
pub enum For {
    Life = 1,
    Speed,
    Declination,
    PlanarAngle,
    Radius,
    PlaceOnShape,
    PlaceAcross,
    PlaceAlong,
    PlaceUp,
    Way,
    WayAround,
    Angle,
    TurnSpeed,
    TurnSide,
    Picture,
    PictureLoop,
    PictureCount,
    Children,
    Numbers,
    Offset,
    Shake,
    ShakeAround,
}

/// The odd whole number nearest to 2 to the power of 64 divided by the golden ratio.
const GOLDEN: u64 = 0x9e37_79b9_7f4a_7c15;

/// Mixes the bits of a number, so that two that are close to each other give two that are not: the last step of `SplitMix64`
/// (Steele, Lea and Flood, 2014).
const fn mixed(number: u64) -> u64 {
    let number = (number ^ (number >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let number = (number ^ (number >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    number ^ (number >> 31)
}

/// The first 24 bits as a number from 0 up to 1, which an `f32` holds exactly.
#[allow(clippy::cast_precision_loss, reason = "24 bits lose nothing")]
const fn part(bits: u64) -> f32 {
    (bits >> 40) as f32 / 16_777_216.0
}

impl Key {
    pub const fn new(seed: u64) -> Self {
        Self(mixed(seed.wrapping_add(GOLDEN)))
    }

    /// One of those that come from this one.
    pub const fn with(self, number: u64) -> Self {
        Self(mixed(self.0 ^ mixed(number.wrapping_add(GOLDEN))))
    }

    /// A number from 0 up to 1.
    pub const fn share(self, what: For) -> f32 {
        part(self.with(what as u64).0)
    }

    /// A number from `value - variation` to `value + variation`: claims C18, C31 and C32 of `specs/nif/particles.md`.
    pub fn spread(self, value: f32, variation: f32, what: For) -> f32 {
        value + variation * (2.0 * self.share(what) - 1.0)
    }

    /// Any direction, each as likely as every other one.
    pub fn any_way(self, [up, around]: [For; 2]) -> Vector {
        let up = 2.0 * self.share(up) - 1.0;
        let [sine, cosine] = sine_and_cosine(self.share(around) * std::f32::consts::TAU);
        let wide = (1.0 - up * up).max(0.0).sqrt();
        [wide * cosine, wide * sine, up]
    }
}

/// Where the particle with this number is in the order in which they go when there are too many, from 0 up to 1. The numbers go
/// round by the golden ratio, so of any that follow each other the same share stays, and evenly.
pub const fn rank(number: u64) -> f32 {
    part(number.wrapping_mul(GOLDEN))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_question_has_an_answer_of_its_own_and_always_the_same() {
        let one = Key::new(7).with(1);
        assert_eq!(one.share(For::Life), one.share(For::Life));
        assert_ne!(one.share(For::Life), one.share(For::Speed));
        assert_ne!(one.share(For::Life), Key::new(7).with(2).share(For::Life));
        assert_ne!(one.share(For::Life), Key::new(8).with(1).share(For::Life));
    }

    #[test]
    fn the_numbers_are_spread_evenly() {
        let mut tenths = [0_u32; 10];
        for number in 0..10_000 {
            let share = Key::new(3).with(number).share(For::Speed);
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let tenth = (share * 10.0) as usize;
            tenths[tenth] += 1;
        }
        assert!(
            tenths.iter().all(|count| (900..1100).contains(count)),
            "{tenths:?}"
        );
    }

    #[test]
    fn of_any_that_follow_each_other_the_same_share_stays() {
        for from in [0, 17, 1_000_000_007] {
            let kept = (from..from + 100).filter(|number| rank(*number) < 0.25);
            assert!((23..=27).contains(&kept.count()));
        }
    }
}
