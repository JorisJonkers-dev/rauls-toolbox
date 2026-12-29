// SPDX-License-Identifier: GPL-3.0-only

//! How high one stands on a street and beside it. The kit `streets` lays its roads to these heights, and everybody else puts
//! cars, benches and people on them.

use super::land::STEP;
use crate::kit::MODULE;

/// Half of the way between the kerbs of a street of the town, and half of the county road with its shoulders.
const PAVED: f32 = 5.4864;
/// Half of the two lanes of the county road.
const LANE: f32 = 3.6576;
/// Where the strip beside a street of the town ends and the walk begins, and where the walk ends.
const STRIP: f32 = 7.0104;
const WALK: f32 = 8.5344;
/// Where the ground is that of the lots again.
const EDGE: f32 = 9.15;
/// The middle of a ditch: a line of points of the land.
const DITCH: f32 = 4.0 * STEP;

/// The end of Alder Street in the north. It begins at the county road.
pub(super) const ALDER_ENDS: f32 = -218.0;
/// Where Second Street is, and its end on both sides.
pub(super) const SECOND: f32 = super::tamarisk::SECOND * MODULE;
pub(super) const SECOND_ENDS: f32 = 90.0;
/// The end of the county road on both sides.
pub(super) const COUNTY_ENDS: f32 = 220.0;

/// From `a` at `from` to `b` at `to`.
fn between(at: f32, [from, to]: [f32; 2], [a, b]: [f32; 2]) -> f32 {
    a + (b - a) * ((at - from) / (to - from)).clamp(0.0, 1.0)
}

/// How much of a ditch there is beside the county road: 1 for all of it.
pub(super) fn ditch(x: f32, south: bool) -> f32 {
    let along = x.abs() / STEP;
    // The yards of the road stop are at the road without a ditch, and so is Alder Street.
    let begins = if south { 7.0 } else { 31.0 };
    between(along, [begins, begins + 1.0], [0.0, 1.0]) * between(along, [118.0, 119.0], [1.0, 0.0])
}

/// The height of a street at this place, and None where the land goes on.
pub(super) fn height(x: f32, z: f32) -> Option<f32> {
    let on = |along: bool, from: f32| along.then_some(from.abs()).filter(|from| *from < EDGE);
    let town = [
        on((ALDER_ENDS..0.0).contains(&z), x),
        on(x.abs() < SECOND_ENDS, z - SECOND),
    ];
    let county = on(x.abs() < COUNTY_ENDS, z);

    // Where two cross, the road goes through and the walk stops.
    let lanes = town.iter().flatten().filter(|from| **from < PAVED);
    let lanes = lanes.map(|from| -0.03 - 0.11 * (from / PAVED) * (from / PAVED));
    let lanes = lanes.chain(county.filter(|from| *from < PAVED).map(|from| {
        if from < LANE {
            0.16 - 0.073 * (from / LANE) * (from / LANE)
        } else {
            between(from, [LANE, PAVED], [0.087, 0.015])
        }
    }));
    if let Some(lane) = lanes.reduce(f32::max) {
        return Some(lane);
    }
    let walks = town.iter().flatten().map(|from| {
        if *from < STRIP {
            between(*from, [PAVED, STRIP], [0.0, 0.01])
        } else if *from < WALK {
            between(*from, [STRIP, WALK], [0.01, 0.04])
        } else {
            between(*from, [WALK, EDGE], [0.04, 0.0])
        }
    });
    if let Some(walk) = walks.reduce(f32::max) {
        return Some(walk);
    }
    let from = county?;
    let flat = between(from, [PAVED, EDGE], [0.015, 0.0]);
    let deep = if from < DITCH {
        between(from, [PAVED, DITCH], [0.015, -0.27])
    } else {
        between(from, [DITCH, EDGE], [-0.27, 0.0])
    };
    let ditch = ditch(x, z > 0.0);
    Some(flat * (1.0 - ditch) + deep * ditch)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(found: Option<f32>, expected: f32) {
        let found = found.expect("a street");
        assert!(
            (found - expected).abs() < 0.002,
            "{found} and not {expected}"
        );
    }

    #[test]
    fn a_street_is_round_and_its_walk_lies_higher() {
        near(height(0.0, -60.0), -0.03);
        near(height(5.48, -60.0), -0.14);
        near(height(-5.49, -60.0), 0.0);
        near(height(8.53, -60.0), 0.04);
        near(height(60.0, SECOND + 8.53), 0.04);
        assert_eq!(height(9.2, -60.0), None);
    }

    #[test]
    fn the_county_road_has_a_ditch_where_nothing_opens_to_it() {
        near(height(30.0, 0.0), 0.16);
        near(height(30.0, 3.65), 0.087);
        near(height(100.0, -DITCH), -0.27);
        near(height(30.0, DITCH), -0.27);
        near(height(30.0, -DITCH), 0.0075);
        near(height(0.0, DITCH), 0.0075);
    }

    #[test]
    fn a_road_goes_through_where_two_cross() {
        near(height(0.0, SECOND), -0.03);
        // In the lane of Alder Street beside Second Street there is no walk.
        near(height(0.0, SECOND + 8.0), -0.03);
        near(height(0.0, -1.0), 0.155);
    }
}
