// SPDX-License-Identifier: GPL-3.0-only

//! The colour by how much water is below.

use std::f32::consts::FRAC_PI_2;

use bevy::math::{Quat, Vec3};
use bevy::transform::components::Transform;
use nvengine_wgpu_seam::alone::SIDE;

use crate::lake::{Lake, at, level, still};

const GROUND: [f32; 3] = [0.5, 0.25, 0.1];

/// Straight down.
fn down() -> Quat {
    Quat::from_rotation_x(-FRAC_PI_2)
}

/// The expected colours are worked out by hand for a camera that looks straight down.
///
/// Through half a metre of water, the way to the thickest fog of 4 m is gone by an eighth. So of 1 the opacity leaves
/// 1 - 0.5 (1 - e^(-0.5 / 0.35)) = 0.620, the fog 1 - 0.9 / 8 = 0.888, and the ground is seen with 0.550 of its colour. The rest is
/// the colour between shallow and deep, (0.175, 0.538, 0.463), in a light of 0.8. Together that is (0.338, 0.331, 0.222), which is
/// 157, 156 and 130 on a screen.
pub fn by_depth() {
    let mut lake = Lake::new().with(level(0.0, still()));
    let depths = [
        (0.5, [157, 156, 130]),
        (2.0, [122, 142, 132]),
        (8.0, [44, 84, 110]),
    ];
    let mut x = 0.0;
    for (depth, _) in depths {
        let at = Transform::from_xyz(x, -depth - 0.5, 0.0);
        lake.block(Vec3::new(20.0, 1.0, 20.0), at, GROUND);
        x += 20.0;
    }
    let middle = |lake: &mut Lake, x| {
        let picture = lake.picture(Vec3::new(x, 10.0, 0.0), down());
        at(&picture, SIDE / 2, SIDE / 2)
    };
    let mut x = 0.0;
    for (depth, expected) in depths {
        let seen = middle(&mut lake, x);
        let near = seen.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 1);
        assert!(near, "{seen:?} through {depth} m, and not {expected:?}");
        x += 20.0;
    }
}

/// The ground comes out of the water at a slope of one to four.
pub fn at_the_shore() {
    let mut lake = Lake::new().with(level(0.0, still()));
    let slope = Quat::from_rotation_z(0.25_f32.atan());
    let ground = Transform::from_rotation(slope) * Transform::from_xyz(0.0, -0.5, 0.0);
    lake.block(Vec3::new(40.0, 1.0, 40.0), ground, GROUND);
    let picture = lake.picture(Vec3::new(0.0, 10.0, 0.0), down());
    let row: Vec<_> = (0..SIDE).map(|x| at(&picture, x, SIDE / 2)).collect();
    let (wet, dry) = (row[0], row[SIDE as usize - 1]);
    assert_eq!(dry[1..], [137, 89], "the ground itself");
    assert!(wet[0] < dry[0] - 40, "there is water: {wet:?}");
    let step = |pair: &[[u8; 3]]| {
        let both = pair[0].iter().zip(pair[1]);
        both.map(|(a, b)| a.abs_diff(b)).max().unwrap()
    };
    let steps: Vec<_> = row.windows(2).map(step).collect();
    assert!(steps.iter().all(|step| *step <= 4), "{steps:?}");
}
