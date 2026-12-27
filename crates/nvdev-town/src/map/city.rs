// SPDX-License-Identifier: GPL-3.0-only

//! The ground of the city behind the sinkhole: three blocks in a row along an avenue, with two streets between them. It is
//! counted in modules from the middle of the avenue.

use crate::kit::MODULE;

/// Where the middle of the avenue is, in metres to the south.
pub(crate) const AVENUE: f32 = -268.0 * MODULE;
/// Half of a street between its kerbs, and from there to the walls, in modules.
pub(crate) const HALF: f32 = 4.5;
pub(crate) const WALK: f32 = 3.5;
/// Where the middle of the two streets is, to the east and to the west, in modules.
pub(crate) const SIDE: f32 = 23.0;
/// The end of the avenue on both sides, in modules.
pub(crate) const ENDS: f32 = 79.0;

/// The blocks: the corner in the north-west and the size of what stands on each, without its walk.
pub(crate) const BLOCKS: [[f32; 4]; 6] = [
    [-67.0, -56.0, 36.0, 48.0],
    [-15.0, -56.0, 30.0, 48.0],
    [31.0, -56.0, 36.0, 48.0],
    [-67.0, 8.0, 36.0, 24.0],
    [-15.0, 8.0, 30.0, 24.0],
    [31.0, 8.0, 36.0, 24.0],
];

/// How high the ground is above that around the city: the gutter, the middle of a road, the kerb and the walls.
pub(crate) const GUTTER: f32 = 0.03;
pub(crate) const CROWN: f32 = 0.14;
pub(crate) const KERB: f32 = 0.19;
pub(crate) const FLOOR: f32 = 0.21;

/// The land is flat between these: from the west to the east and from the north to the south, in metres.
pub(super) const FLAT: [f32; 4] = [
    -80.0 * MODULE,
    80.0 * MODULE,
    AVENUE - 60.0 * MODULE,
    AVENUE + 45.0 * MODULE,
];

/// How high the roads of the kit `streets` are laid here: their middle is 0.03 metres below 0 as they are made.
pub(crate) const LAID: f32 = CROWN + 0.03;

/// The height of a street or a walk of the city, and None beside them.
pub(super) fn height(x: f32, z: f32) -> Option<f32> {
    let [x, z] = [x / MODULE, (z - AVENUE) / MODULE];
    for [west, north, wide, deep] in BLOCKS {
        let aside = (west - x).max(x - west - wide).max(0.0);
        let away = (north - z).max(z - north - deep).max(0.0);
        // The kerb goes round a corner of the walls 3 modules from a point that lies half a module before it.
        let round = [aside - 0.5, away - 0.5].map(|n| n.max(0.0));
        let from = aside.max(away);
        if from <= WALK && round[0] * round[0] + round[1] * round[1] <= 9.0 {
            return Some(FLOOR + (KERB - FLOOR) * from / WALK);
        }
    }
    // The road goes on round the corners of the walks.
    let on = |from: f32, along: bool| {
        (along && from.abs() < HALF + WALK).then_some((from.abs() / HALF).min(1.0))
    };
    let streets = [
        on(z, x.abs() < ENDS),
        on(x.abs() - SIDE, (-60.0..45.0).contains(&z)),
    ];
    let lane = |part: f32| CROWN + (GUTTER - CROWN) * part * part;
    streets.into_iter().flatten().map(lane).reduce(f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, z: f32) -> Option<f32> {
        height(x * MODULE, AVENUE + z * MODULE)
    }

    #[test]
    fn a_road_is_round_a_walk_lies_higher_and_beside_them_is_the_land() {
        let near = |found: Option<f32>, high: f32| {
            assert!((found.expect("a street") - high).abs() < 1e-3, "{found:?}");
        };
        near(at(0.0, 0.0), CROWN);
        near(at(50.0, 4.49), GUTTER);
        near(at(50.0, 4.51), KERB);
        near(at(50.0, 8.0), FLOOR);
        near(at(SIDE, 0.0), CROWN);
        near(at(SIDE, 20.0), CROWN);
        assert_eq!(at(80.0, 0.0), None);
        assert_eq!(at(0.0, 80.0), None);
    }
}
