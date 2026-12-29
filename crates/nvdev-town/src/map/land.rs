// SPDX-License-Identifier: GPL-3.0-only

//! The land: flat where the town is, with a hole at its end, low dunes around it and table mountains at the horizon. A rule
//! makes every height.
//!
//! A plugin has a height for each point of a grid, in steps of 8 units. The heights here are the ones of that grid, so a
//! thing that is put on the ground touches what is drawn.

use super::noise::{hills, noise, smooth};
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

/// How the ground looks at a place: how much gravel and sand lies on the dry earth, from 0 to 1, and its colour, which the
/// pictures are multiplied with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    /// Gravel.
    pub gravel: f32,
    /// Sand.
    pub sand: f32,
    /// Light and dark over a long way.
    pub tint: [f32; 3],
}

/// How far a place is outside a rectangle, and 0 in it.
fn outside([x, z]: [f32; 2], west: f32, east: f32, north: f32, south: f32) -> f32 {
    let aside = (west - x).max(x - east).max(0.0);
    let away = (north - z).max(z - south).max(0.0);
    (aside * aside + away * away).sqrt()
}

/// How far a place is from the town and its roads.
fn from_town(at: [f32; 2]) -> f32 {
    let second = road::SECOND;
    [
        // The lots with a little around them, and the road stop with the tower.
        outside(at, -46.0, 46.0, -222.0, 14.0),
        outside(at, -56.0, 92.0, -56.0, 14.0),
        // Second Street, and the county road to both ends of the world.
        outside(at, -92.0, 92.0, second - 12.0, second + 12.0),
        outside(at, -1000.0, 1000.0, -12.0, 12.0),
    ]
    .into_iter()
    .fold(f32::MAX, f32::min)
}

/// How high the land would be without a grid, in metres.
fn rule(x: f32, z: f32) -> f32 {
    let from = from_town([x, z]);
    let dunes = 2.6 * noise([x / 34.0, z / 21.0], 11) + 0.9 * noise([x / 9.0, z / 7.0], 12) - 1.2;
    // Table mountains: steep sides with a flat top, and rubble at their feet.
    let far = (x * x + (z + 110.0) * (z + 110.0)).sqrt();
    let table = hills([x / 120.0, z / 120.0], 3, 13);
    let table = smooth(table, 0.50, 0.58) * 24.0 + smooth(table, 0.40, 0.52) * 7.0;
    let wild = dunes + table * smooth(far, 165.0, 260.0);
    let land = wild * smooth(from, 4.0, 60.0);
    // The road and what it goes through stay flat, and the hole is dug last.
    let hole = {
        let [east, south] = [x - SINKHOLE[0], z - SINKHOLE[1]];
        let rough = 3.0 * (noise([x / 6.0, z / 6.0], 14) - 0.5);
        let away = (east * east + south * south).sqrt() + rough;
        smooth(RIM - away, 0.0, 13.0)
    };
    land * (1.0 - hole) - 5.5 * hole
}

/// The height of a point of the grid in steps, by its number to the east and to the north.
fn point(east: i16, north: i16) -> i16 {
    let [x, z] = [f32::from(east) * STEP, f32::from(-north) * STEP];
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the land is lower than 40 metres"
    )]
    let steps = (rule(x, z) / RISE).round() as i16;
    steps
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
fn below_a_street(east: i16, north: i16) -> bool {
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

pub(super) fn ground(x: f32, z: f32) -> Ground {
    let from = from_town([x, z]);
    let patches = noise([x / 13.0, z / 13.0], 21);
    let rough = noise([x / 4.0, z / 4.0], 22) - 0.5;
    // The yards of the road stop, the shoulders of the county road, and the rubble below the mountains.
    let yards = [
        outside([x, z], -50.0, -12.0, -48.0, -5.0),
        outside([x, z], 12.0, 50.0, -48.0, -5.0),
        outside([x, z], -400.0, 400.0, -8.0, 8.0),
    ];
    let yard = yards.into_iter().fold(f32::MAX, f32::min);
    let gravel = 1.0 - smooth(yard + 3.0 * rough, 0.0, 4.0);
    let steep = (rule(x + 1.0, z) - rule(x, z)).abs() + (rule(x, z + 1.0) - rule(x, z)).abs();
    let gravel = gravel.max(smooth(steep, 0.35, 0.8));
    // The wind brings sand from the desert, and it lies in patches in the town.
    let sand = smooth(
        patches + 0.3 * rough + 0.45 * smooth(from, 0.0, 40.0),
        0.62,
        0.92,
    );
    let sand = sand * (1.0 - 0.8 * gravel);
    let light = 0.80 + 0.22 * noise([x / 41.0, z / 41.0], 23) + 0.10 * rough;
    let warm = noise([x / 90.0, z / 90.0], 24);
    Ground {
        gravel,
        sand,
        tint: [1.0, 0.94 + 0.05 * warm, 0.86 + 0.10 * warm].map(|part| (part * light).min(1.0)),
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
