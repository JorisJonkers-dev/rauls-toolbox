// SPDX-License-Identifier: GPL-3.0-only

//! Where a body stands in a picture between two ticks.
//!
//! This is a rule of the picture. The simulation knows nothing of it, and nothing here goes back to it. The numbers are
//! choices of this engine and say nothing about the original game. Places have the axes and the unit of a plugin
//! file, of which a metre has 70 (claim C3 of `specs/records/placed-reference.md`).

use bevy::math::Vec3;
use nvsim_actors::rows::person::PersonRow;

/// A body that is this much further away than it can have run was put there: by a door, a script or a load. Two metres.
const LEAP: f32 = 140.0;
/// The longest tick that the setting `loop.ticks-per-second` allows, in seconds.
const LONGEST_TICK: f32 = 1.0 / 20.0;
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

#[cfg(test)]
mod tests {
    use nvsim_actors::{Look, Velocity};
    use nvsim_world::Position;

    use super::*;

    fn row(place: [f32; 3], velocity: [f32; 3], on_ground: bool) -> PersonRow {
        let mut row = PersonRow::standing(Position::new(place).unwrap(), Look::default());
        row.velocity = Velocity::new(velocity).unwrap();
        row.on_ground = on_ground;
        row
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
}
