// SPDX-License-Identifier: GPL-3.0-only

//! The sizes of a street and its heights across, in metres above the lots beside it. Every piece takes its ends from here, so
//! two pieces that meet have the same edge.
//!
//! From the middle of a street of the town: the road with a crown, the kerb, a strip of earth, the walk. From the middle of
//! the county road: a lane, a shoulder of gravel, a ditch.

use super::net::mix;
use crate::kit::MODULE;
use crate::map::noise::smooth;

pub(super) const INCH: f32 = 0.0254;
/// How long most pieces are.
pub(super) const LONG: f32 = 4.0 * MODULE;
/// From the middle of a street to the face of its kerb: half of two lanes of 11 feet and two rows of parked cars of 7.
pub(super) const HALF: f32 = 4.5 * MODULE;
/// From the middle to the row of parked cars: a lane of 11 feet.
pub(super) const LANE: f32 = 11.0 * 12.0 * INCH;
/// The radius of a kerb around a corner: 12 feet.
pub(super) const RADIUS: f32 = 3.0 * MODULE;
/// How much of the kerb stands above the gutter: 6 inches when it was new, and half an inch less since the last asphalt.
pub(super) const REVEAL: f32 = 5.5 * INCH;
/// How wide the kerb is on top.
pub(super) const KERB: f32 = 6.0 * INCH;
/// How far the concrete goes into the street in front of the kerb: a foot.
pub(super) const PAN: f32 = 12.0 * INCH;
/// From the face of the kerb to the walk: the strip of 5 feet, with the kerb.
pub(super) const STRIP: f32 = 1.25 * MODULE;
/// From there to the lots: 10 feet.
pub(super) const WALK: f32 = 2.5 * MODULE;
/// A lane of the county road: 12 feet.
pub(super) const WIDE: f32 = 3.0 * MODULE;
/// From the middle of the county road to the end of its shoulder of 6 feet.
pub(super) const SHOULDER: f32 = 4.5 * MODULE;
/// From there to the bottom of the ditch, and to its far side.
pub(super) const DITCH: [f32; 2] = [1.83, 3.66];

/// The road of a street of the town, so far from its middle.
pub(super) fn street(from_middle: f32) -> f32 {
    let part = (from_middle / HALF).abs().min(1.0);
    -0.03 - 0.11 * part * part
}

/// What lies beside the road of the town, so far from the face of the kerb.
pub(super) fn beside(from_kerb: f32) -> f32 {
    match from_kerb {
        far if far < STRIP => mix(0.0, 0.01, (far / STRIP).max(0.0)),
        far if far < WALK => mix(0.01, 0.04, (far - STRIP) / (WALK - STRIP)),
        far => {
            // The earth of the lot, which goes below that of the land.
            let down = -0.10 * smooth(far, WALK + 0.55, WALK + 1.0);
            mix(0.03, 0.01, ((far - WALK) / 0.6).min(1.0)) + down
        }
    }
}

/// The road of the county road, so far from its middle.
pub(super) fn county(from_middle: f32) -> f32 {
    let part = (from_middle / WIDE).abs().min(1.0);
    0.16 - 0.073 * part * part
}

/// What lies beside its lanes, from the edge of the lane on: the shoulder and the ditch.
pub(super) fn verge(from_lane: f32, ditch: bool) -> f32 {
    let shoulder = SHOULDER - WIDE;
    let out = from_lane - shoulder;
    if out <= 0.0 {
        return mix(0.087, 0.015, (from_lane / shoulder).max(0.0));
    }
    if !ditch {
        return mix(0.015, 0.0, (out / DITCH[1]).min(1.0));
    }
    let [bottom, far] = DITCH;
    if out < bottom {
        mix(0.015, -0.27, smooth(out / bottom, 0.0, 1.0))
    } else {
        let rise = smooth((out - bottom) / (far - bottom), 0.0, 1.0);
        mix(-0.27, 0.0, rise)
    }
}

/// From here on an arm of a crossing is like a street. Its lines lie there.
pub(super) const ARM: f32 = 6.2;

/// Where two streets of the town cross: each one's own height at its arms, and one round top in the middle. The places count
/// from the middle of the crossing.
pub(super) fn crossing(x: f32, z: f32) -> f32 {
    let far = |at: f32| smooth(at.abs(), 0.0, ARM);
    let (east, south) = (far(x) * (1.0 - far(z)), far(z) * (1.0 - far(x)));
    let part = if east + south > 0.0 {
        east / (east + south)
    } else {
        0.5
    };
    mix(street(x), street(z), part)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heights_across_are_those_of_the_map() {
        // The other kits put their things where `Map::height` says.
        assert!((street(0.0) + 0.03).abs() < 1e-6 && (street(-HALF) + 0.14).abs() < 1e-6);
        assert!((beside(0.0) - street(HALF) - 0.14).abs() < 1e-4);
        assert!((REVEAL - 0.14).abs() < 1e-3);
        assert!((beside(WALK - 1e-4) - 0.04).abs() < 1e-3);
        assert!((county(0.0) - 0.16).abs() < 1e-6);
        assert!((county(WIDE) - verge(0.0, true)).abs() < 1e-3);
        assert!((verge(SHOULDER - WIDE + DITCH[0], true) + 0.27).abs() < 1e-3);
        assert!(verge(SHOULDER - WIDE + DITCH[1], false).abs() < 1e-3);
    }

    #[test]
    fn a_crossing_is_as_high_at_its_arms_as_the_streets_that_come() {
        for (step, arm) in (-10_i8..=10).zip([ARM, HALF + RADIUS].into_iter().cycle()) {
            let aside = f32::from(step) * 0.1 * HALF;
            assert!((crossing(arm, aside) - street(aside)).abs() < 1e-5);
            assert!((crossing(aside, -arm) - street(aside)).abs() < 1e-5);
        }
        // Along the round kerb the water runs to the gutter, and no place is lower than it.
        assert!((crossing(HALF, HALF) - street(HALF)).abs() < 1e-3);
    }
}
