// SPDX-License-Identifier: GPL-3.0-only

//! The land: flat where the town is, with a hole at its end, and the [desert](super::desert) around it. A rule makes every
//! height.
//!
//! A plugin has a height for each point of a grid, in steps of 8 units. The heights here are the ones of that grid, so a
//! thing that is put on the ground touches what is drawn.

use std::sync::LazyLock;

use super::desert::{self, Desert};
use super::noise::{noise, smooth};
use super::road;

/// The way between two points of the grid, in metres: 128 units.
pub const STEP: f32 = 128.0 / 70.0;
/// A step of the heights, in metres: 8 units.
const RISE: f32 = 8.0 / 70.0;
/// How many of these steps the land lies lower below a street.
const BELOW: i16 = 3;

/// The middle of the sinkhole, and how far its edge is from there, in metres.
pub(super) const SINKHOLE: [f32; 2] = [0.0, -245.0];
const RIM: f32 = 24.0;

/// How the ground looks at a place: how much of what lies on the dry earth, from 0 to 1, each over those before it, and its
/// colour, which the pictures are multiplied with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    /// Earth between the bushes, on which the plants that are sown grow.
    pub scrub: f32,
    /// Small dark stones side by side, as they lie on old ground from which the wind took what is fine.
    pub pavement: f32,
    /// Gravel.
    pub gravel: f32,
    /// Sand.
    pub sand: f32,
    /// Mud that dried and split.
    pub mud: f32,
    /// Light and dark over a long way.
    pub tint: [f32; 3],
}

/// How far a place is outside a rectangle, and 0 in it.
fn outside([x, z]: [f32; 2], west: f32, east: f32, north: f32, south: f32) -> f32 {
    let aside = (west - x).max(x - east).max(0.0);
    let away = (north - z).max(z - south).max(0.0);
    (aside * aside + away * away).sqrt()
}

/// Flat ground behind the hole, from the west to the east and from the north to the south, where a city is to stand.
pub(super) const CITY: [f32; 4] = [-97.6, 97.6, -400.0, -271.8];

/// How far a place is from the town and its roads.
pub(super) fn from_town(at: [f32; 2]) -> f32 {
    let second = road::SECOND;
    [
        // The lots with a little around them, and the road stop with the tower.
        outside(at, -46.0, 46.0, -222.0, 14.0),
        outside(at, -56.0, 92.0, -56.0, 14.0),
        // Second Street, and the county road to both ends of the world.
        outside(at, -92.0, 92.0, second - 12.0, second + 12.0),
        outside(at, -1000.0, 1000.0, -12.0, 12.0),
        outside(at, CITY[0], CITY[1], CITY[2], CITY[3]),
    ]
    .into_iter()
    .fold(f32::MAX, f32::min)
}

/// How far a place is from the middle of the hole.
fn from_hole([x, z]: [f32; 2]) -> f32 {
    let [east, south] = [x - SINKHOLE[0], z - SINKHOLE[1]];
    (east * east + south * south).sqrt()
}

/// How high the land would be without a grid, in metres.
pub(super) fn rule(x: f32, z: f32) -> f32 {
    let land = desert::land([x, z], from_town([x, z]));
    // The road and what it goes through stay flat, and the hole is dug last.
    let hole = {
        let [east, south] = [x - SINKHOLE[0], z - SINKHOLE[1]];
        let rough = 3.0 * (noise([x / 6.0, z / 6.0], 14) - 0.5);
        let away = (east * east + south * south).sqrt() + rough;
        smooth(RIM - away, 0.0, 13.0)
    };
    land * (1.0 - hole) - 5.5 * hole
}

/// The points of the grid that are asked for again and again: from the first to the last to the east, and to the north.
const KEPT: [[i16; 2]; 2] = [[-226, 226], [-130, 322]];

static HEIGHTS: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let [[west, east], [south, north]] = KEPT;
    let rows = south..=north;
    rows.flat_map(|north| (west..=east).map(move |east| ruled(east, north)))
        .collect()
});

fn ruled(east: i16, north: i16) -> f32 {
    rule(f32::from(east) * STEP, f32::from(-north) * STEP)
}

/// The height of a point of the grid as the rule has it, in metres, by its number to the east and to the north.
pub(super) fn exact(east: i16, north: i16) -> f32 {
    let [[west, last], [south, _]] = KEPT;
    let column = usize::try_from(east - west).ok().filter(|_| east <= last);
    let row = usize::try_from(north - south).ok();
    let wide = usize::from((last - west).unsigned_abs()) + 1;
    let kept = column.zip(row);
    let kept = kept.and_then(|(column, row)| HEIGHTS.get(row * wide + column));
    kept.copied().unwrap_or_else(|| ruled(east, north))
}

/// The same in steps.
fn point(east: i16, north: i16) -> i16 {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the land is lower than 60 metres"
    )]
    let steps = (exact(east, north) / RISE).round() as i16;
    steps
}

/// How steep the land is around the point of the grid that is next to a place, in metres for each metre, and how many metres
/// lower it is than what is around it.
fn steep(x: f32, z: f32) -> [f32; 2] {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the town is smaller than 2^15 steps"
    )]
    let [east, north] = [x / STEP, -z / STEP].map(|at| at.round() as i16);
    let across = exact(east + 1, north) - exact(east - 1, north);
    let along = exact(east, north + 1) - exact(east, north - 1);
    let around = [[3, 0], [-3, 0], [0, 3], [0, -3]].map(|[e, n]| exact(east + e, north + n));
    [
        (across * across + along * along).sqrt() / (2.0 * STEP),
        around.iter().sum::<f32>() / 4.0 - exact(east, north),
    ]
}

/// The height of a place on the grid of this rule, as it is drawn: each square is cut in two triangles, one way and then the
/// other.
fn on_grid(x: f32, z: f32, point: impl Fn(i16, i16) -> i16) -> f32 {
    let [east, north] = [x / STEP, -z / STEP];
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the town is smaller than 2^15 steps"
    )]
    let [west, south] = [east.floor() as i16, north.floor() as i16];
    let [right, up] = [east - f32::from(west), north - f32::from(south)];
    let at = |right: i16, up: i16| f32::from(point(west + right, south + up));
    let [sw, se, nw, ne] = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
    let steps = if (west + south) % 2 == 0 {
        if right > up {
            sw + (se - sw) * right + (ne - se) * up
        } else {
            sw + (nw - sw) * up + (ne - nw) * right
        }
    } else if right + up < 1.0 {
        sw + (se - sw) * right + (nw - sw) * up
    } else {
        ne + (nw - ne) * (1.0 - right) + (se - ne) * (1.0 - up)
    };
    steps * RISE
}

/// Where things stand beside the streets. The lots are at 0.
pub(super) fn height(x: f32, z: f32) -> f32 {
    on_grid(x, z, point)
}

/// Whether a street covers a point of the grid, so that the land lies lower there.
pub(super) fn below_a_street(east: i16, north: i16) -> bool {
    let [x, z] = [f32::from(east) * STEP, f32::from(-north) * STEP];
    let second = z - road::SECOND;
    let alder = x.abs() < 7.4 && (-219.0..0.0).contains(&z);
    let county = x.abs() < 219.0 && z.abs() < 3.8;
    let ditch = north.abs() == 4 && road::ditch(x, north < 0) > 0.5;
    alder || county || ditch || (x.abs() < 89.0 && second.abs() < 7.4)
}

/// The height of a point of the grid as it is drawn, in steps of 8 units.
pub(super) fn drawn(east: i16, north: i16) -> i16 {
    let steps = point(east, north);
    if below_a_street(east, north) {
        steps - BELOW
    } else {
        steps
    }
}

/// What the desert is there.
pub(super) fn desert(x: f32, z: f32) -> Desert {
    desert::desert([x, z], from_town([x, z]))
}

pub(super) fn ground(x: f32, z: f32) -> Ground {
    let from = from_town([x, z]);
    let patches = noise([x / 13.0, z / 13.0], 21);
    let rough = noise([x / 4.0, z / 4.0], 22) - 0.5;
    // The yards of the road stop, and the shoulders of the county road.
    let yards = [
        outside([x, z], -50.0, -12.0, -48.0, -5.0),
        outside([x, z], 12.0, 50.0, -48.0, -5.0),
        outside([x, z], -400.0, 400.0, -8.0, 8.0),
    ];
    let yard = yards.into_iter().fold(f32::MAX, f32::min);
    let gravel = 1.0 - smooth(yard + 3.0 * rough, 0.0, 4.0);
    // The wind brings sand from the desert, and it lies in patches in the town.
    let sand = smooth(patches + 0.3 * rough, 0.62, 0.92) * (1.0 - 0.8 * gravel);
    let light = 0.80 + 0.22 * noise([x / 41.0, z / 41.0], 23) + 0.10 * rough;
    let warm = noise([x / 90.0, z / 90.0], 24);
    let town = Ground {
        scrub: 0.0,
        pavement: 0.0,
        gravel,
        sand,
        mud: 0.0,
        tint: [1.0, 0.94 + 0.05 * warm, 0.86 + 0.10 * warm].map(|part| (part * light).min(1.0)),
    };
    // Where the lots end the desert begins, over some metres.
    let out = smooth(from + 5.0 * rough, 1.5, 15.0);
    if out <= 0.0 {
        return town;
    }
    let there = desert::ground([x, z], &desert(x, z), steep(x, z), town.tint);
    let mix = |one: f32, other: f32| one + (other - one) * out;
    Ground {
        // The edge of the hole still slides, so nothing took root on it.
        scrub: there.scrub * out * smooth(from_hole([x, z]), RIM + 5.0, RIM + 16.0),
        pavement: there.pavement * out,
        gravel: mix(town.gravel, there.gravel.max(town.gravel)),
        sand: mix(town.sand, there.sand),
        mud: there.mud * out,
        tint: [0, 1, 2].map(|n| mix(town.tint[n], there.tint[n])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::Map;

    #[test]
    fn the_town_is_flat_and_the_hole_goes_below_its_water() {
        let map = Map::tamarisk();
        for lot in map.lots() {
            for part in [0.0, 0.3, 0.5, 1.0] {
                let [x, z] = [0, 1].map(|n| lot.corner[n] + lot.size[n] * part);
                // The walk ends on the first steps of a lot.
                let high = map.height(x, z);
                assert!(
                    (0.0..0.05).contains(&high),
                    "lot {} at {part}: {high}",
                    lot.number
                );
                assert!(height(x, z).abs() < 1e-6, "lot {} at {part}", lot.number);
            }
        }
        assert!(map.height(0.0, -245.0) < Map::WATER - 1.5);
    }

    /// A file has one byte for the step from a point to the next one, and what does not fit is lost, with a crack in the land.
    #[test]
    fn no_step_of_the_land_is_too_large_for_the_file() {
        let [[west, east], [south, north]] = KEPT;
        let mut most = [0_i16; 3];
        for n in south + 1..=north {
            for e in west + 1..=east {
                let here = point(e, n);
                let step = (here - point(e - 1, n)).abs();
                let step = step.max((here - point(e, n - 1)).abs());
                if step > most[0] {
                    most = [step, e, n];
                }
            }
        }
        assert!(most[0] <= 127, "{most:?}");
    }

    #[test]
    fn the_land_goes_on_at_every_edge_of_a_triangle() {
        // On both sides of a line the height is nearly the same, along it and across it.
        for number in 0..4000_u16 {
            let x = f32::from(number % 80) * 3.7 - 150.0;
            let z = f32::from(number / 80) * 5.3 - 250.0;
            let here = height(x, z);
            for [east, south] in [[0.002, 0.0], [0.0, 0.002], [0.002, 0.002]] {
                let there = height(x + east, z + south);
                assert!((here - there).abs() < 0.02, "{x} {z}: {here} and {there}");
            }
        }
        let at_a_point = height(40.0 * STEP, 30.0 * STEP);
        assert!((at_a_point - f32::from(point(40, -30)) * RISE).abs() < 1e-3);
    }

    #[test]
    fn a_step_of_the_land_fits_into_the_byte_of_a_plugin() {
        let mut most = 0;
        for north in -80..200 {
            for east in -170..170 {
                let here = drawn(east, north);
                most = most.max((drawn(east + 1, north) - here).abs());
                most = most.max((drawn(east, north + 1) - here).abs());
            }
        }
        assert!((10..100).contains(&most), "{most}");
    }

    #[test]
    fn the_land_below_a_street_is_lower_and_that_beside_it_is_not() {
        assert_eq!([drawn(0, 30), drawn(4, 30), drawn(5, 30)], [-3, -3, 0]);
        assert_eq!([drawn(60, 2), drawn(60, 3)], [-3, 0]);
        // The ditch, and the yard of the road stop, which has none.
        assert_eq!([drawn(60, 4), drawn(60, -4), drawn(20, -4)], [-3; 3]);
        assert_eq!([drawn(20, 4), drawn(2, -5), drawn(119, 4)], [0; 3]);
    }

    #[test]
    fn gravel_lies_in_the_yard_of_the_station_and_sand_in_the_desert() {
        assert!(ground(-30.0, -20.0).gravel > 0.9);
        let desert = (0..40_u8).map(|n| ground(90.0 + f32::from(n) * 3.0, 70.0).sand);
        assert!(desert.sum::<f32>() > 12.0);
    }
}
