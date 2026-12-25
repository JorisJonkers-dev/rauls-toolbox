// SPDX-License-Identifier: GPL-3.0-only

//! Where a body stands in a picture between two ticks, and what makes the way of the eyes soft.
//!
//! These are rules of the picture. The simulation knows nothing of them, and nothing here goes back to it. All numbers
//! are choices of this engine and say nothing about the original game. Places have the axes and the unit of a plugin
//! file, of which a metre has 70 (claim C3 of `specs/records/placed-reference.md`).

use bevy::math::Vec3;
use nvsim_actors::rows::person::PersonRow;

/// A body that is this much further away than it can have run was put there: by a door, a script or a load. Two metres.
const LEAP: f32 = 140.0;
/// The longest tick that the setting `loop.ticks-per-second` allows, in seconds.
const LONGEST_TICK: f32 = 1.0 / 20.0;
/// How quickly the eyes come back to where the body has them. Of a step they have made up half after a ninth of a second,
/// and nineteen parts of twenty after a third.
const QUICKNESS: f32 = 15.0;
/// The hardest landing that still pushes the eyes down further, in units per second. It takes them down by thirty
/// centimetres. It is a fall from about eight metres.
const HARDEST: f32 = 860.0;

/// Whether a body was put somewhere else between these two rows and did not go there. Nothing is shown between the two.
pub fn leaps(before: &PersonRow, after: &PersonRow) -> bool {
    let [from, to] = [before, after].map(|row| Vec3::from(row.position.xyz()));
    let [was, is] = [before, after].map(|row| Vec3::from(row.velocity.xyz()).length());
    from.distance(to) > LEAP + was.max(is) * LONGEST_TICK
}

/// Where a body stands this far between two ticks.
pub fn between(before: &PersonRow, after: &PersonRow, fraction: f32) -> Vec3 {
    let [from, to] = [before, after].map(|row| Vec3::from(row.position.xyz()));
    if leaps(before, after) {
        to
    } else {
        from.lerp(to, fraction)
    }
}

/// How far something is from where it belongs, and how fast it goes. It comes back without swinging over.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Soft {
    off: Vec3,
    speed: Vec3,
}

impl Soft {
    /// The same after so many seconds. It is worked out and not stepped, so it does not depend on the frames.
    fn after(self, seconds: f32) -> Self {
        let left = (-QUICKNESS * seconds).exp();
        let push = self.speed + self.off * QUICKNESS;
        Self {
            off: (self.off + push * seconds) * left,
            speed: (self.speed - push * QUICKNESS * seconds) * left,
        }
    }
}

/// Where the player's own feet are in the picture, for the eyes above them.
///
/// The body goes as its velocity says, and the eyes go with it. What it moves without a velocity is a step of a stair, or
/// a repair that the host sent: the eyes make up for that softly. After a fall they go down a little further than the
/// body. Somebody who walks up a hill or falls has a velocity, so the eyes are never behind on a hill or in a fall.
///
/// Everything follows from the rows and the fraction, so pictures between the ticks change nothing.
#[derive(Debug, Clone, Copy)]
pub struct Eyes {
    /// The row after the last tick.
    now: PersonRow,
    /// How far the body went by itself in that tick.
    went: Vec3,
    /// How far the eyes were from the body when that tick began.
    soft: Soft,
    /// How fast the body came down onto the ground at the end of that tick. The eyes feel it from then on.
    lands: f32,
}

impl Eyes {
    /// The eyes of a body that has just come. They are where it is.
    pub fn new(row: &PersonRow) -> Self {
        Self {
            now: *row,
            went: Vec3::ZERO,
            soft: Soft::default(),
            lands: 0.0,
        }
    }

    /// The row after the last tick.
    pub const fn row(&self) -> &PersonRow {
        &self.now
    }

    /// A tick of so many seconds went by. It gives the row when that is another one. Without one the body is at rest.
    pub fn tick(&mut self, changed: Option<&PersonRow>, seconds: f32) {
        self.soft = self.soft.after(seconds);
        self.soft.speed.z -= std::mem::take(&mut self.lands);
        self.went = Vec3::ZERO;
        let Some(row) = changed else {
            return;
        };
        let before = std::mem::replace(&mut self.now, *row);
        if leaps(&before, row) {
            self.soft = Soft::default();
            return;
        }
        let way = Vec3::from(row.position.xyz()) - Vec3::from(before.position.xyz());
        self.went = Vec3::from(row.velocity.xyz()) * seconds;
        self.soft.off -= way - self.went;
        if row.on_ground && !before.on_ground {
            let [_, _, upwards] = before.velocity.xyz();
            self.lands = (-upwards).clamp(0.0, HARDEST);
        }
        // Many repairs in a row are a leap too.
        if self.soft.off.length() > LEAP {
            self.soft = Soft::default();
        }
    }

    /// Where the feet are for the eyes, this far after the last tick when a tick has so many seconds.
    pub fn feet(&self, fraction: f32, seconds: f32) -> Vec3 {
        let body = Vec3::from(self.now.position.xyz()) - self.went * (1.0 - fraction);
        body + self.soft.after(fraction * seconds).off
    }
}

#[cfg(test)]
mod tests {
    use nvsim_actors::{Look, Velocity};
    use nvsim_world::Position;

    use super::*;

    const TICK: f32 = 1.0 / 60.0;

    fn row(place: [f32; 3], velocity: [f32; 3], on_ground: bool) -> PersonRow {
        let mut row = PersonRow::standing(Position::new(place).unwrap(), Look::default());
        row.velocity = Velocity::new(velocity).unwrap();
        row.on_ground = on_ground;
        row
    }

    fn near(one: Vec3, other: Vec3) -> bool {
        one.distance(other) < 0.05
    }

    /// The heights of the eyes in pictures at a quarter of each tick, while the body has these rows, and then for half a
    /// second.
    fn heights(rows: &[PersonRow]) -> Vec<f32> {
        let mut eyes = Eyes::new(&rows[0]);
        let mut heights = Vec::new();
        let rest = std::iter::repeat_n(None, 30);
        for row in rows[1..].iter().map(Some).chain(rest) {
            eyes.tick(row, TICK);
            heights.extend([0.0, 0.25, 0.5, 0.75].map(|part| eyes.feet(part, TICK).z));
        }
        heights
    }

    /// The most that two pictures beside each other differ.
    fn roughest(heights: &[f32]) -> f32 {
        let steps = heights.windows(2).map(|pair| (pair[1] - pair[0]).abs());
        steps.fold(0.0, f32::max)
    }

    #[test]
    fn a_body_that_walks_or_falls_has_its_eyes_right_above_it() {
        // Up a hill, and then over an edge into the air.
        let (hill, fall) = ([240.0, 0.0, 120.0], [240.0, 0.0, -600.0]);
        let mut place = Vec3::new(1000.0, 5.0, 70.0);
        let mut eyes = Eyes::new(&row(place.into(), hill, true));
        for (velocity, on_ground) in [(hill, true), (hill, true), (fall, false), (fall, false)] {
            let before = place;
            place += Vec3::from(velocity) * TICK;
            eyes.tick(Some(&row(place.into(), velocity, on_ground)), TICK);
            for fraction in [0.0, 0.25, 0.9] {
                let feet = eyes.feet(fraction, TICK);
                assert!(near(feet, before.lerp(place, fraction)), "{feet}");
            }
        }
        // It stands still, and so do they.
        eyes.tick(None, TICK);
        assert!(near(eyes.feet(0.0, TICK), place) && near(eyes.feet(0.8, TICK), place));
    }

    #[test]
    fn a_step_of_a_stair_is_soft() {
        // 35 units are half a metre. The mover lifts the body in one tick, without a velocity upwards.
        let walks = [240.0, 0.0, 0.0];
        for step in [35.0, -35.0] {
            let rows = [
                row([0.0; 3], walks, true),
                row([4.0, 0.0, step], walks, true),
            ];
            let heights = heights(&rows);
            // The first picture of the tick is where the last one was, and nothing jumps after it.
            assert!(heights[0].abs() < 0.01, "{heights:?}");
            assert!(roughest(&heights) < 2.0, "{heights:?}");
            // It comes up without going over it, and is there soon.
            let up = |height: &f32| height * step.signum();
            assert!(
                heights
                    .iter()
                    .all(|height| (-0.01..35.01).contains(&up(height)))
            );
            let after = |seconds: f32| up(&heights[whole_ticks(seconds) * 4]);
            assert!((16.0..20.0).contains(&after(0.117)), "{}", after(0.117));
            assert!(after(0.35) > 33.0);
        }
    }

    fn whole_ticks(seconds: f32) -> usize {
        usize::try_from(crate::view::whole(seconds, 60.0)).unwrap()
    }

    #[test]
    fn a_landing_takes_the_eyes_down_a_little_further_and_they_come_back() {
        let lands = |speed: f32| {
            let way = -speed * TICK;
            let rows = [
                row([0.0, 0.0, -2.0 * way], [0.0, 0.0, -speed], false),
                row([0.0, 0.0, -way], [0.0, 0.0, -speed], false),
                row([0.0; 3], [0.0, 0.0, -speed], true),
                row([0.0; 3], [0.0; 3], true),
            ];
            heights(&rows)
        };
        let lowest = |heights: &[f32]| heights.iter().copied().fold(f32::MAX, f32::min);
        // A fall from a metre and a half, and one from very high.
        for (speed, down) in [
            (380.0, 9.0..10.0),
            (860.0, 20.0..22.0),
            (5000.0, 20.0..22.0),
        ] {
            let heights = lands(speed);
            assert!(
                down.contains(&-lowest(&heights)),
                "{speed}: {}",
                lowest(&heights)
            );
            assert!(heights.last().unwrap().abs() < 0.5);
            // Nothing of it is seen before the feet are on the ground.
            assert!(heights[..8].iter().all(|height| *height > -0.01));
        }
        // Without a fall there is nothing: a body that steps from the ground into the air and stands again.
        assert!(lowest(&lands(0.0)).abs() < 0.01);
    }

    #[test]
    fn a_repair_of_the_host_is_soft_in_every_direction() {
        let stands = |place| row(place, [0.0; 3], true);
        let mut eyes = Eyes::new(&stands([0.0; 3]));
        eyes.tick(Some(&stands([60.0, -30.0, 20.0])), TICK);
        assert!(near(eyes.feet(0.0, TICK), Vec3::ZERO));
        for _ in 0..60 {
            eyes.tick(None, TICK);
        }
        assert!(near(eyes.feet(0.5, TICK), Vec3::new(60.0, -30.0, 20.0)));
    }

    #[test]
    fn a_leap_to_another_place_is_not_soft() {
        let stands = |x| row([x, 0.0, 0.0], [0.0; 3], true);
        let mut eyes = Eyes::new(&stands(0.0));
        // A repair is still on its way when the door opens.
        eyes.tick(Some(&stands(40.0)), TICK);
        eyes.tick(Some(&stands(9000.0)), TICK);
        for fraction in [0.0, 0.5] {
            assert_eq!(eyes.feet(fraction, TICK), Vec3::new(9000.0, 0.0, 0.0));
        }
        // Repairs that add up to more than a leap are one.
        for x in [9100.0, 9200.0] {
            eyes.tick(Some(&stands(x)), TICK);
        }
        assert_eq!(eyes.feet(0.0, TICK).x.to_bits(), 9200.0_f32.to_bits());
    }

    #[test]
    fn only_what_is_too_far_for_its_speed_is_a_leap() {
        for (way, speed, leaps_there) in [
            (139.0, 0.0, false),
            (141.0, 0.0, true),
            // The deepest fall at the slowest rate of ticks.
            (300.0, 6000.0, false),
            (500.0, 6000.0, true),
        ] {
            let (before, after) = (
                row([0.0; 3], [0.0; 3], true),
                row([0.0, 0.0, -way], [0.0, 0.0, -speed], false),
            );
            assert_eq!(leaps(&before, &after), leaps_there, "{way} at {speed}");
            let half = between(&before, &after, 0.5).z;
            let wanted = if leaps_there { -way } else { -way / 2.0 };
            assert!((half - wanted).abs() < 0.01);
        }
    }

    #[test]
    fn what_is_soft_does_not_depend_on_the_length_of_the_frames() {
        let soft = Soft {
            off: Vec3::new(3.0, -20.0, 35.0),
            speed: Vec3::new(0.0, 10.0, -300.0),
        };
        let at_once = soft.after(0.1);
        let in_parts = (0..10).fold(soft, |soft, _| soft.after(0.01));
        assert!(near(at_once.off, in_parts.off), "{at_once:?} {in_parts:?}");
        assert!((at_once.speed - in_parts.speed).length() < 0.1);
        assert_eq!(soft.after(0.0), soft);
        assert_eq!(Soft::default().after(1.0), Soft::default());
    }
}
