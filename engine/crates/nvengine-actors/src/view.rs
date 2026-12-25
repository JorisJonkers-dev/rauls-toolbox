// SPDX-License-Identifier: GPL-3.0-only

//! Where somebody looks, finely enough for a slow mouse, and as a turn in the picture.

use std::f32::consts::TAU;

use bevy::math::{Mat3, Quat};
use nvengine_world::axes::direction_to_bevy;
use nvsim_actors::Look;

/// How many parts one step of a [`Look`] has, as a power of two. So a whole turn has as many parts as a `u32`.
const PARTS_OF_A_STEP: u32 = 16;
/// Half a step, to round to the nearest one.
const HALF: u32 = 1 << (PARTS_OF_A_STEP - 1);
/// How many parts a whole turn has.
const TURN: i64 = 1 << 32;
/// Straight up. Straight down is the same below zero.
const STRAIGHT_UP: i32 = 1 << 30;

/// Where somebody looks: a [`Look`] with 65,536 parts for each of its steps.
///
/// It exists because a slow mouse turns by less than a step at a time, and nothing of that may be lost. It is made of
/// whole numbers, so the same way of the mouse gives the same view on every machine.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct View {
    /// Like [`Look::around`]. Behind the last part comes 0 again.
    around: u32,
    /// Like [`Look::up`].
    up: i32,
}

/// How many parts so many thousandths of a degree are.
pub const fn parts(thousandths: i64) -> i64 {
    thousandths * TURN / 360_000
}

impl View {
    /// Exactly this look.
    pub fn of(look: Look) -> Self {
        Self {
            around: u32::from(look.around()) << PARTS_OF_A_STEP,
            up: i32::from(look.up()) << PARTS_OF_A_STEP,
        }
    }

    /// Between two looks, the shorter way around. `fraction` is from 0 at the first to 1 at the second.
    pub fn between(from: Look, to: Look, fraction: f32) -> Self {
        let mut view = Self::of(from);
        let around = to.around().wrapping_sub(from.around()).cast_signed();
        let up = i32::from(to.up()) - i32::from(from.up());
        let way = [i64::from(around), i64::from(up)].map(|steps| steps << PARTS_OF_A_STEP);
        view.turn(part_of(way, fraction));
        view
    }

    /// The nearest look.
    pub fn look(self) -> Look {
        let nearest = |parts: u32| parts.wrapping_add(HALF) >> PARTS_OF_A_STEP;
        let around = u16::try_from(nearest(self.around)).unwrap_or_default();
        let up = self.up.saturating_add(HALF.cast_signed()) >> PARTS_OF_A_STEP;
        let up = i16::try_from(up).unwrap_or_default();
        Look::new(around, up).expect("a view never goes beyond straight up")
    }

    /// Turns by so many parts to the right and up. Nobody looks further up than straight up.
    pub fn turn(&mut self, [right, up]: [i64; 2]) {
        let around = i64::from(self.around) + right % TURN;
        self.around = u32::try_from(around.rem_euclid(TURN)).unwrap_or_default();
        let most = i64::from(STRAIGHT_UP);
        let up = i64::from(self.up) + up.clamp(-2 * most, 2 * most);
        self.up = i32::try_from(up.clamp(-most, most)).unwrap_or_default();
    }

    /// How far it looks up, in radians.
    pub fn up_radians(self) -> f32 {
        radians(self.up.into())
    }

    /// The turn in the picture of whoever looks there. Without a turn it is along -Z, and up is Y.
    pub fn rotation(self) -> Quat {
        let (sine, cosine) = radians(self.around.into()).sin_cos();
        let (up, level) = self.up_radians().sin_cos();
        let ahead = [sine * level, cosine * level, up];
        let above = [-sine * up, -cosine * up, level];
        let right = [cosine, -sine, 0.0];
        let [ahead, above, right] = [ahead, above, right].map(direction_to_bevy);
        Quat::from_mat3(&Mat3::from_cols(right, above, -ahead))
    }

    /// The same without what goes up or down: how the body is turned.
    pub fn level(self) -> Self {
        Self { up: 0, ..self }
    }
}

/// This part of a way.
pub fn part_of(way: [i64; 2], fraction: f32) -> [i64; 2] {
    let part = whole(fraction.clamp(0.0, 1.0), 65_536.0);
    way.map(|way| way * part / 65_536)
}

/// How many of the parts a number is, when 1 has so many. A number that is none is 0.
pub fn whole(number: f32, parts: f32) -> i64 {
    // `as` gives the nearest number that there is for one that is too big, and 0 for one that is none.
    #[allow(clippy::cast_possible_truncation)]
    let whole = (number * parts).round() as i64;
    whole
}

fn radians(parts: i64) -> f32 {
    // Five digits of an angle are enough for a picture.
    #[allow(clippy::cast_precision_loss)]
    let turns = parts as f32 / TURN as f32;
    turns * TAU
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3;

    use super::*;

    fn look(around: u16, up: i16) -> Look {
        Look::new(around, up).unwrap()
    }

    fn near(one: Vec3, other: Vec3) -> bool {
        one.distance(other) < 1e-5
    }

    #[test]
    fn a_view_of_a_look_is_that_look() {
        for around in [0, 1, 16_384, 65_535] {
            for up in [-16_384, -1, 0, 1, 16_384] {
                assert_eq!(View::of(look(around, up)).look(), look(around, up));
            }
        }
    }

    #[test]
    fn a_turn_too_small_for_a_step_is_not_lost() {
        let mut view = View::default();
        // A third of a step at a time.
        let third = (1 << PARTS_OF_A_STEP) / 3;
        let around: Vec<_> = std::iter::repeat_with(|| {
            view.turn([third, -third]);
            (view.look().around(), view.look().up())
        })
        .take(6)
        .collect();
        assert_eq!(
            around,
            [(0, 0), (1, -1), (1, -1), (1, -1), (2, -2), (2, -2)]
        );
    }

    #[test]
    fn behind_a_whole_turn_comes_the_first_step_and_above_straight_up_comes_nothing() {
        let step = |steps: i64| steps << PARTS_OF_A_STEP;
        for (turn, seen) in [
            ([step(-1), 0], (65_535, 0)),
            ([step(65_536 + 7), 0], (7, 0)),
            ([0, step(20_000)], (0, 16_384)),
            ([0, step(-20_000)], (0, -16_384)),
            ([i64::MIN, i64::MIN], (0, -16_384)),
            ([i64::MAX, i64::MAX], (0, 16_384)),
        ] {
            let mut view = View::default();
            view.turn(turn);
            assert_eq!((view.look().around(), view.look().up()), seen, "{turn:?}");
        }
    }

    #[test]
    fn between_two_looks_is_the_shorter_way() {
        for (from, to, half) in [
            (look(0, 0), look(100, -50), look(50, -25)),
            (look(65_500, 10), look(100, 10), look(32, 10)),
            (look(100, 0), look(65_500, 0), look(32, 0)),
        ] {
            assert_eq!(View::between(from, to, 0.5).look(), half);
            assert_eq!(View::between(from, to, 0.0).look(), from);
            assert_eq!(View::between(from, to, 1.0).look(), to);
        }
    }

    /// The axes of the picture: X to the right, Y up, and Z towards the viewer. That north is ahead there is claim C5 of
    /// `specs/records/placed-reference.md`, which `nvengine-world` follows.
    #[test]
    fn a_view_looks_where_the_body_is_turned() {
        for (view, ahead) in [
            (look(0, 0), direction_to_bevy([0.0, 1.0, 0.0])),
            (look(16_384, 0), direction_to_bevy([1.0, 0.0, 0.0])),
            (look(32_768, 0), direction_to_bevy([0.0, -1.0, 0.0])),
            (look(12_345, 16_384), direction_to_bevy([0.0, 0.0, 1.0])),
            (look(12_345, -16_384), direction_to_bevy([0.0, 0.0, -1.0])),
        ] {
            let rotation = View::of(view).rotation();
            assert!(
                near(rotation * Vec3::NEG_Z, ahead),
                "{view:?}: {rotation:?}"
            );
            assert!((rotation * Vec3::X).y.abs() < 1e-5, "the head never leans");
        }
        let half_up = View::of(look(16_384, 8192)).rotation();
        assert!((half_up * Vec3::Y).y > 0.7 && (half_up * Vec3::NEG_Z).y > 0.7);
        // A turn grows to the right.
        let right = View::of(look(100, 0)).rotation() * Vec3::NEG_Z;
        let ahead = View::default().rotation() * Vec3::NEG_Z;
        assert!(right.dot(View::default().rotation() * Vec3::X) > ahead.dot(Vec3::X));
        assert!(near(
            View::of(look(9, 700)).level().rotation() * Vec3::Y,
            Vec3::Y
        ));
    }

    #[test]
    fn a_number_that_is_none_is_no_way() {
        assert_eq!(whole(f32::NAN, 256.0), 0);
        assert_eq!(whole(-1.5, 256.0), -384);
        assert_eq!(part_of([100, -100], f32::NAN), [0, 0]);
        assert_eq!(part_of([100, -100], 0.5), [50, -50]);
        assert_eq!(parts(360_000), TURN);
    }
}
