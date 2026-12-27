// SPDX-License-Identifier: GPL-3.0-only

//! What the wind does to a thing that stands or hangs in it, in plain Rust.
//!
//! `wind.wesl` has the same rule for the graphics card. It needs nothing else of this crate, and neither does this file, so
//! that flags, cloth, signs and hanging lamps can move in the same gusts as the grass around them.
//!
//! The strength and the way of the wind are those of the weather. Everything else is a choice of this engine: how large the
//! gusts are, how fast they run, and how far a thing leans.

use std::time::Duration;

use bevy::math::Vec2;
use nvengine_render::place::WindState;

/// So many metres a second the gusts run in a wind of full strength.
const SPEED: f32 = 12.0;
/// The way of the gusts starts again after so many metres. It is a multiple of what both sizes of gusts repeat after.
const ROUND: f32 = 8192.0;
/// The seconds start again after so many. All that moves by them has a whole number of turns in that time.
const HOUR: u64 = 1024;
/// A longer pause than this is no movement: the game was loaded, or somebody waited.
const PAUSE: Duration = Duration::from_millis(250);

/// The wind at one moment.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Wind {
    /// Where it blows to, east and south. It is as long as the wind is strong, from 0 to 1.
    pub push: Vec2,
    /// How far the gusts have come by now, east and south, in metres.
    ///
    /// It is counted from frame to frame. So when the wind gets stronger or turns, the gusts go on from where they are.
    pub way: Vec2,
    /// The time of the scene.
    pub time: Duration,
}

impl Wind {
    /// The wind of the next frame.
    #[must_use]
    pub fn next(self, wind: Option<WindState>, time: Duration) -> Self {
        let push = wind.map_or(Vec2::ZERO, |wind| {
            wind.direction * wind.strength.clamp(0.0, 1.0)
        });
        let since = time.saturating_sub(self.time);
        let since = if since > PAUSE { Duration::ZERO } else { since };
        let way = self.way + push * SPEED * since.as_secs_f32();
        Self {
            push,
            way: way.map(|metres| metres.rem_euclid(ROUND)),
            time,
        }
    }

    /// The numbers of `Wind` in `wind.wesl`, in the same order.
    #[must_use]
    pub fn numbers(&self) -> [[f32; 4]; 2] {
        let Self { push, way, time } = *self;
        let round = Duration::from_secs(time.as_secs() % HOUR);
        let seconds = round + Duration::from_nanos(time.subsec_nanos().into());
        [
            [push.x, push.y, way.x, way.y],
            [seconds.as_secs_f32(), 0.0, 0.0, 0.0],
        ]
    }
}

/// The functions of `wind.wesl`. They are here for the tests, which say what a shader cannot.
#[cfg(test)]
mod rule {
    use bevy::math::{IVec2, Vec2, Vec3};

    const LARGE: f32 = 16.0;
    const SMALL: f32 = 4.0;
    const LARGE_REPEAT: i32 = 256;
    const SMALL_REPEAT: i32 = 1024;
    const BETWEEN: f32 = 0.3;

    pub fn wind_at(place: Vec2, wind: super::Wind) -> Vec2 {
        wind.push * (BETWEEN + (1.0 - BETWEEN) * gust(place, wind.way))
    }

    pub fn gust(place: Vec2, way: Vec2) -> f32 {
        let large = hills((place - way) / LARGE, LARGE_REPEAT);
        let small = hills((place - way * 0.5) / SMALL, SMALL_REPEAT);
        let share = ((large * 0.7 + small * 0.3 - 0.25) / 0.5).clamp(0.0, 1.0);
        share * share * (3.0 - 2.0 * share)
    }

    fn hills(at: Vec2, repeat: i32) -> f32 {
        let corner = at.floor();
        let within = at - corner;
        let share = within * within * (Vec2::splat(3.0) - 2.0 * within);
        let first = corner.as_ivec2();
        let chance = |x, y| chance(first + IVec2::new(x, y), repeat);
        let mix = |one: f32, other: f32, share: f32| one + (other - one) * share;
        let north = mix(chance(0, 0), chance(1, 0), share.x);
        let south = mix(chance(0, 1), chance(1, 1), share.x);
        mix(north, south, share.y)
    }

    #[expect(clippy::cast_precision_loss, reason = "it has 16 bits")]
    fn chance(corner: IVec2, repeat: i32) -> f32 {
        let at = (corner & IVec2::splat(repeat - 1)).as_uvec2();
        let mixed = at.x + at.y * repeat.unsigned_abs() + 1;
        let mixed = mixed.wrapping_mul(0x9e37_79b9);
        let mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x9e37_79b9);
        let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(0x9e37_79b9);
        (mixed >> 16) as f32 / 65535.0
    }

    pub fn sway(push: Vec2, turn: f32, own: f32) -> Vec2 {
        let along = ((turn + own) * std::f32::consts::TAU).sin();
        let across = ((turn * 2.0 + own * 3.0) * std::f32::consts::TAU).sin();
        push * (0.7 + 0.3 * along) + push.perp() * 0.15 * across
    }

    pub fn bend(at: Vec3, normal: Vec3, height: f32, lean: Vec2) -> (Vec3, Vec3) {
        let whole = lean.length();
        if whole < 0.0001 || height <= 0.0 {
            return (at, normal);
        }
        let way = lean / whole;
        let angle = whole * at.y.max(0.0) / height;
        let radius = height / whole;
        let (sin, cos) = angle.sin_cos();
        let half = (angle * 0.5).sin();
        let flat = |of: Vec3| Vec2::new(of.x, of.z);
        let along = flat(at).dot(way);
        let out = flat(at) - way * along + way * (radius * 2.0 * half * half + along * cos);
        let high = radius * sin - along * sin + at.y.min(0.0);
        let leaning = flat(normal).dot(way);
        let side = flat(normal) - way * leaning + way * (leaning * cos + normal.y * sin);
        let normal = Vec3::new(side.x, normal.y * cos - leaning * sin, side.y);
        (Vec3::new(out.x, high, out.y), normal)
    }

    pub fn flutter(place: Vec3, time: f32, own: f32) -> Vec3 {
        let at = Vec3::new(
            place.dot(Vec3::new(1.7, 2.3, 0.9)) + time * 2.25,
            place.dot(Vec3::new(-1.1, 1.9, 2.1)) + time * 2.875,
            place.dot(Vec3::new(2.5, -0.7, 1.3)) + time * 3.625,
        );
        let sin = ((at + own) * std::f32::consts::TAU).map(f32::sin);
        sin * Vec3::new(0.5, 0.3, 0.5)
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3;

    use super::rule::{bend, flutter, gust, sway, wind_at};
    use super::*;

    fn blowing(direction: Vec2, strength: f32) -> WindState {
        WindState {
            direction,
            strength,
        }
    }

    /// Places all over a square kilometre.
    fn places() -> impl Iterator<Item = Vec2> {
        let along = |n: u16| f32::from(n) * 7.3 - 500.0;
        (0..137).flat_map(move |x| (0..137).map(move |y| Vec2::new(along(x), along(y))))
    }

    #[test]
    fn gusts_have_calm_between_them_and_reach_the_full_strength() {
        let gusts: Vec<f32> = places().map(|place| gust(place, Vec2::ZERO)).collect();
        assert!(gusts.iter().all(|gust| (0.0..=1.0).contains(gust)));
        let share = |is: fn(f32) -> bool| {
            let count = gusts.iter().filter(|gust| is(**gust)).count();
            count * 100 / gusts.len()
        };
        assert!(share(|gust| gust < 0.1) > 5, "there is calm between them");
        assert!(share(|gust| gust > 0.9) > 5, "some are strong");
    }

    #[test]
    fn what_stands_side_by_side_moves_together() {
        for place in places() {
            let there = gust(place, Vec2::ZERO);
            let beside = gust(place + Vec2::new(0.1, 0.1), Vec2::ZERO);
            assert!((there - beside).abs() < 0.12, "{there} and {beside}");
        }
    }

    /// The large gusts are at a place what they were before where the wind came from.
    #[test]
    fn gusts_run_with_the_wind_and_go_on_from_where_they_are_when_it_changes() {
        let step = Duration::from_millis(125);
        let mut wind = Wind::default();
        for n in 1..=8 {
            wind = wind.next(Some(blowing(Vec2::X, 0.5)), step * n);
        }
        assert!(wind.way.distance(Vec2::new(6.0, 0.0)) < 1e-4, "{wind:?}");
        // In the next frame it blows to another side, twice as strong.
        let turned = wind.next(Some(blowing(Vec2::Y, 1.0)), step * 9);
        assert!(turned.way.distance(Vec2::new(6.0, 1.5)) < 1e-4);
        assert_eq!(turned.push, Vec2::Y);
        for place in places() {
            let moved = gust(place, turned.way) - gust(place, wind.way);
            assert!(moved.abs() < 0.8, "{place} jumps by {moved}");
        }
    }

    #[test]
    fn a_long_pause_and_a_game_from_before_move_no_gust() {
        let second = Duration::from_secs(1);
        let wind = Wind::default().next(Some(blowing(Vec2::X, 1.0)), Duration::from_millis(100));
        assert!(wind.way.x > 1.0);
        for time in [second * 3600, Duration::ZERO] {
            let after = wind.next(Some(blowing(Vec2::X, 1.0)), time);
            assert_eq!((after.way, after.time), (wind.way, time));
        }
    }

    #[test]
    fn nothing_jumps_when_the_way_and_the_seconds_start_again() {
        let near = |one: f32, other: f32| (one - other).abs() < 0.01;
        for place in places() {
            let (end, start) = (Vec2::splat(ROUND), Vec2::ZERO);
            assert!(near(gust(place, end), gust(place, start)), "{place}");
        }
        #[expect(clippy::cast_precision_loss, reason = "it is 1024")]
        let hour = HOUR as f32;
        for own in [0.0, 0.3, 0.7] {
            let place = Vec3::new(1.0, 2.0, 3.0);
            let far = flutter(place, hour, own).distance(flutter(place, 0.0, own));
            assert!(far < 0.01, "it jumps by {far}");
            assert!(sway(Vec2::X, 1.0, own).distance(sway(Vec2::X, 0.0, own)) < 0.01);
        }
        let numbers = |time| {
            Wind {
                time,
                ..Wind::default()
            }
            .numbers()[1][0]
                .to_bits()
        };
        let half = Duration::from_millis(500);
        assert_eq!(
            numbers(Duration::from_secs(HOUR * 5) + half),
            0.5_f32.to_bits()
        );
    }

    #[test]
    fn without_wind_nothing_moves() {
        for still in [None, Some(blowing(Vec2::X, 0.0))] {
            let wind = Wind::default().next(still, Duration::from_millis(100));
            assert_eq!((wind.push, wind.way), (Vec2::ZERO, Vec2::ZERO));
            for place in places().step_by(50) {
                let lean = sway(wind_at(place, wind), 0.3, 0.6);
                assert_eq!(lean, Vec2::ZERO);
                let at = Vec3::new(0.2, 0.7, 0.1);
                assert_eq!(bend(at, Vec3::X, 1.0, lean), (at, Vec3::X));
            }
        }
    }

    #[test]
    fn the_strength_of_the_weather_counts_and_a_broken_one_does_no_harm() {
        let push = |strength| {
            let wind = Wind::default().next(Some(blowing(Vec2::X, strength)), Duration::ZERO);
            wind_at(Vec2::new(3.0, 9.0), wind).x
        };
        assert!(0.0 < push(0.2) && push(0.2) < push(0.8) && push(0.8) < push(1.0));
        assert_eq!(push(7.0).to_bits(), push(1.0).to_bits());
        assert_eq!(push(-1.0).to_bits(), push(0.0).to_bits());
    }

    #[test]
    fn a_blade_bends_from_its_root_and_keeps_its_length() {
        let height = 0.8;
        for lean in [0.01, 0.4, 1.2].map(|lean| Vec2::new(0.6, 0.8) * lean) {
            let point = |share: f32| bend(Vec3::Y * height * share, Vec3::X, height, lean).0;
            assert_eq!(point(0.0), Vec3::ZERO);
            let points: Vec<Vec3> = (0..=100_u8).map(|n| point(f32::from(n) / 100.0)).collect();
            let long: f32 = points.windows(2).map(|two| two[0].distance(two[1])).sum();
            assert!((long - height).abs() < 1e-3, "{long} metres");
            // It goes with the wind, the more the higher, and never into the ground.
            for two in points.windows(2) {
                let out = |point: Vec3| Vec2::new(point.x, point.z).dot(lean);
                assert!(out(two[1]) > out(two[0]) && two[1].y > two[0].y);
            }
        }
    }

    #[test]
    fn the_width_of_a_blade_stays_and_its_normal_stands_on_it() {
        let height = 1.0;
        for lean in [
            Vec2::new(0.9, 0.0),
            Vec2::new(0.0, -0.5),
            Vec2::new(-0.4, 0.6),
        ] {
            for high in [0.0, 0.3, 1.0] {
                let of = |x: f32, y: f32| bend(Vec3::new(x, y, 0.0), Vec3::Z, height, lean);
                let ((left, _), (right, normal)) = (of(-0.1, high), of(0.1, high));
                assert!((left.distance(right) - 0.2).abs() < 1e-5);
                assert!((normal.length() - 1.0).abs() < 1e-5);
                assert!(normal.dot(right - left).abs() < 1e-5);
                let along = of(0.0, high + 0.001).0 - of(0.0, high).0;
                assert!(normal.dot(along.normalize()).abs() < 2e-3);
            }
        }
        // What is below the foot does not move.
        let below = Vec3::new(0.1, -0.2, 0.3);
        let bent = bend(below, Vec3::Z, height, Vec2::X).0;
        assert!(bent.distance(below) < 1e-6);
    }
}
