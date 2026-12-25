// SPDX-License-Identifier: GPL-3.0-only

//! From the axes and the unit of a plugin file to those of Bevy, and back.
//!
//! This is the only place that knows both. The claims are those of
//! `specs/records/placed-reference.md`. In Bevy X points to the right, Y up and Z towards the
//! viewer, and here one unit of it is one metre.

use bevy::math::Vec3;

/// Where the axes X, Y and Z of a plugin file point in Bevy, when east is to the right and north is
/// away from the viewer.
const AXES: [Vec3; 3] = [
    // X grows to the east: `[hypothesis]`, claim C5.
    Vec3::X,
    // Y grows to the north: `[hypothesis]`, claim C5.
    Vec3::NEG_Z,
    // Z grows upwards: `[documented]`, claim C4.
    Vec3::Y,
];

/// How many units of a plugin file a metre has: `[documented]` for the physics of the game, claim
/// C3.
const UNITS_PER_METRE: f32 = 70.0;

/// The place in Bevy of a position with the axes and the unit of a plugin file.
///
/// Which way X and Y point is a `[hypothesis]`. The observation request
/// `specs/observations/placed-axes-from-map-bounds.md` settles it, and then only `AXES` changes.
#[must_use]
pub fn to_bevy(position: [f32; 3]) -> Vec3 {
    direction_to_bevy(position) / UNITS_PER_METRE
}

/// The same for a direction, whose length stays.
#[must_use]
pub fn direction_to_bevy([x, y, z]: [f32; 3]) -> Vec3 {
    AXES[0] * x + AXES[1] * y + AXES[2] * z
}

/// The position with the axes and the unit of a plugin file of a place in Bevy: the reverse of
/// [`to_bevy`], for whatever points at a place on the screen.
#[must_use]
pub fn to_plugin(place: Vec3) -> [f32; 3] {
    AXES.map(|axis| axis.dot(place) * UNITS_PER_METRE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn east_is_right_north_is_away_and_up_is_up() {
        // The first two are a `[hypothesis]`: claim C5 of `specs/records/placed-reference.md`.
        assert_eq!(to_bevy([70.0, 0.0, 0.0]), Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(to_bevy([0.0, 70.0, 0.0]), Vec3::new(0.0, 0.0, -1.0));
        assert_eq!(to_bevy([0.0, 0.0, 70.0]), Vec3::new(0.0, 1.0, 0.0));
        assert_eq!(direction_to_bevy([0.0, 0.0, 1.0]), Vec3::Y);
    }

    #[test]
    fn nothing_is_seen_in_a_mirror() {
        // Both systems have the same hand: what turns left in one turns left in the other.
        let [x, y, z] = AXES;
        assert_eq!(x.cross(y), z);
    }

    #[test]
    fn the_change_of_axes_is_undone_by_its_reverse() {
        for there in [
            [0.0, 0.0, 0.0],
            [1.0, -2.0, 3.5],
            [-4096.0, 8192.25, -70.0],
            [200_000.0, -131_072.0, 12_345.6],
        ] {
            let back = to_plugin(to_bevy(there));
            for (back, there) in back.into_iter().zip(there) {
                // The last bits are lost by the division.
                let off = there.abs() * 4.0 * f32::EPSILON;
                assert!((back - there).abs() <= off, "{back} and {there}");
            }
        }
    }
}
