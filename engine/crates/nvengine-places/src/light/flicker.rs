// SPDX-License-Identifier: GPL-3.0-only

//! How a lamp flickers and pulses. The request `lamp-flicker` asks for it, and its answer changes this file alone.
//!
//! That a flicker has no pattern that repeats, that a pulse goes up and down evenly, that the slow marks do the same more
//! slowly, and that a lamp is never brighter than without a mark is a `[hypothesis]`: claim C17 of
//! `specs/light/rooms-and-lamps.md`. Every number here is a choice of this engine.

use std::f64::consts::TAU;

use nvdata_resolve::FormId;
use nvsim_light::{LampMark, Marks};

/// What is left of the light when a lamp is darkest.
const FLICKER_LEAST: f32 = 0.55;
const PULSE_LEAST: f32 = 0.35;
/// How many times in a second a flicker goes for another brightness, fast and slow.
const FLICKERS: [f64; 2] = [12.0, 3.5];
/// How many times in a second a pulse goes up and down, fast and slow.
const PULSES: [f64; 2] = [1.0, 0.3];

/// Whether the light of a lamp with these marks is another one at another moment.
#[must_use]
pub fn changes(marks: Marks) -> bool {
    [
        LampMark::Flicker,
        LampMark::FlickerSlow,
        LampMark::Pulse,
        LampMark::PulseSlow,
    ]
    .into_iter()
    .any(|mark| mark.is_in(marks))
}

/// How much of its light a lamp gives after so many seconds of the game, from 0 to 1.
///
/// It is the same for the same lamp at the same moment, on every machine and after a load. Two lamps that hang beside each
/// other do not go together. With several marks each takes its share away.
#[must_use]
pub fn share(lamp: FormId, marks: Marks, seconds: f64) -> f32 {
    let of_its_own = mix(u64::from(lamp.slot().get()) << 32 | u64::from(lamp.local().get()));
    let mut share = 1.0;
    for (mark, times) in [LampMark::Flicker, LampMark::FlickerSlow]
        .into_iter()
        .zip(FLICKERS)
    {
        if mark.is_in(marks) {
            share *= flicker(of_its_own, seconds * times);
        }
    }
    for (mark, times) in [LampMark::Pulse, LampMark::PulseSlow]
        .into_iter()
        .zip(PULSES)
    {
        if mark.is_in(marks) {
            share *= pulse(of_its_own, seconds * times);
        }
    }
    share
}

/// Goes softly from one brightness to the next. Each is worked out from its number, so none has to be kept.
fn flicker(of_its_own: u64, steps: f64) -> f32 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a game lasts less than so many steps, and never goes back before its start"
    )]
    let number = steps as u64;
    let goes_for = |number: u64| unit(mix(of_its_own.wrapping_add(number)));
    #[expect(clippy::cast_possible_truncation, reason = "it is below 1")]
    let along = steps.fract() as f32;
    let soft = along * along * (3.0 - 2.0 * along);
    let [from, to] = [goes_for(number), goes_for(number + 1)];
    1.0 - (1.0 - FLICKER_LEAST) * (from + (to - from) * soft)
}

/// Goes up and down in an even wave.
fn pulse(of_its_own: u64, times: f64) -> f32 {
    let along = (times + f64::from(unit(of_its_own))).fract();
    #[expect(clippy::cast_possible_truncation, reason = "it is from 0 to 1")]
    let down = (0.5 - 0.5 * (along * TAU).cos()) as f32;
    1.0 - (1.0 - PULSE_LEAST) * down
}

/// A number from 0 to 1 from the upper bits, which are the best mixed ones.
fn unit(bits: u64) -> f32 {
    let bits = u16::try_from(bits >> 48).expect("sixteen bits are left");
    f32::from(bits) / f32::from(u16::MAX)
}

/// Makes numbers that lie side by side into numbers that have nothing in common: it multiplies by the golden ratio, as a whole
/// number of 64 bits, and folds the upper half on the lower one.
const fn mix(number: u64) -> u64 {
    const RATIO: u64 = 0x9e37_79b9_7f4a_7c15;
    let number = number.wrapping_add(1).wrapping_mul(RATIO);
    let number = (number ^ (number >> 32)).wrapping_mul(RATIO);
    let number = (number ^ (number >> 32)).wrapping_mul(RATIO);
    number ^ (number >> 32)
}

#[cfg(test)]
mod tests {
    use nvsim_testkit::id;

    use super::*;

    fn marks(marks: &[LampMark]) -> Marks {
        marks
            .iter()
            .fold(Marks::default(), |all, mark| all.with(*mark as u8, true))
    }

    /// The light of a lamp in every hundredth of ten seconds.
    fn ten_seconds(local: u32, mark: LampMark) -> Vec<f32> {
        let moments = (0..1000_u16).map(|moment| f64::from(moment) / 100.0);
        moments
            .map(|seconds| share(id(0, local), marks(&[mark]), seconds))
            .collect()
    }

    /// How often it goes from up to down and back in these ten seconds.
    fn turns(light: &[f32]) -> usize {
        let ways: Vec<bool> = light
            .windows(2)
            .filter(|pair| (pair[1] - pair[0]).abs() > 1e-5)
            .map(|pair| pair[1] > pair[0])
            .collect();
        ways.windows(2).filter(|pair| pair[0] != pair[1]).count()
    }

    #[test]
    fn a_lamp_without_a_mark_shines_evenly() {
        assert!(!changes(marks(&[LampMark::Dynamic, LampMark::Spot])));
        assert_eq!(share(id(0, 1), marks(&[LampMark::Dynamic]), 12.3), 1.0);
    }

    #[test]
    fn every_mark_takes_light_away_and_never_adds_some_or_jumps() {
        for (mark, least) in [
            (LampMark::Flicker, FLICKER_LEAST),
            (LampMark::FlickerSlow, FLICKER_LEAST),
            (LampMark::Pulse, PULSE_LEAST),
            (LampMark::PulseSlow, PULSE_LEAST),
        ] {
            assert!(changes(marks(&[mark])));
            let light = ten_seconds(1, mark);
            let within = |light: &&f32| (least - 1e-6..=1.0).contains(*light);
            assert_eq!(light.iter().filter(within).count(), light.len());
            let most = light.windows(2).map(|pair| (pair[1] - pair[0]).abs());
            assert!(most.fold(0.0, f32::max) < 0.12, "{mark:?}");
            // It really goes up and down, and not a little around one value.
            let (low, high) = light.iter().fold((1.0_f32, 0.0_f32), |(low, high), light| {
                (low.min(*light), high.max(*light))
            });
            assert!(high - low > 0.7 * (1.0 - least), "{mark:?} {low} {high}");
        }
    }

    #[test]
    fn a_slow_mark_does_the_same_more_slowly() {
        let turns = |mark| turns(&ten_seconds(1, mark));
        assert_eq!(turns(LampMark::Pulse), 20);
        assert_eq!(turns(LampMark::PulseSlow), 6);
        let [fast, slow] = [LampMark::Flicker, LampMark::FlickerSlow].map(turns);
        assert!(fast > 2 * slow && slow > 5, "{fast} {slow}");
    }

    #[test]
    fn a_pulse_repeats_and_a_flicker_does_not() {
        let same_after = |mark, moments: usize| {
            let light = ten_seconds(1, mark);
            let off = light.iter().zip(&light[moments..]);
            off.map(|(one, other)| (one - other).abs())
                .fold(0.0, f32::max)
                < 1e-3
        };
        assert!(same_after(LampMark::Pulse, 100));
        assert!((1..990).all(|moments| !same_after(LampMark::Flicker, moments)));
    }

    #[test]
    fn a_lamp_is_the_same_at_the_same_moment_and_its_neighbour_is_another() {
        for mark in [LampMark::Flicker, LampMark::Pulse] {
            assert_eq!(ten_seconds(1, mark), ten_seconds(1, mark));
            assert_ne!(ten_seconds(1, mark), ten_seconds(2, mark));
        }
        // After a hundred hours it still goes softly.
        let late = 360_000.0;
        let [one, other] = [late, late + 0.001].map(|seconds| {
            share(
                id(0, 1),
                marks(&[LampMark::Flicker, LampMark::Pulse]),
                seconds,
            )
        });
        assert!((one - other).abs() < 0.02 && one > 0.0);
    }
}
