// SPDX-License-Identifier: GPL-3.0-only

//! The colour by how much water is below.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use bevy::math::{Quat, Vec3};
use bevy::transform::components::Transform;
use nvengine_render::place::WaterLook;
use nvengine_wgpu_seam::alone::SIDE;

use crate::lake::{Lake, QUALITIES, QUALITY, at, level, still};

const GROUND: [f32; 3] = [0.5, 0.25, 0.1];

/// Straight down.
fn down() -> Quat {
    Quat::from_rotation_x(-FRAC_PI_2)
}

/// The expected colours are worked out by hand for a camera that looks straight down.
///
/// Through half a metre of water, the way to the thickest fog of 4 m is gone by an eighth, so the water is 1/8 (2 - 1/8) = 0.234 of
/// the way from shallow to deep. The opacity leaves 1 - 0.5 (1 - e^(-0.5 / 0.35)) = 0.620, the fog 1 - 0.9 * 0.234 = 0.789, and
/// the ground is seen with 0.489 of its colour. The rest is the colour between shallow and deep, (0.153, 0.483, 0.430), in a light
/// of 0.8. Together that is (0.307, 0.320, 0.225), which is 150, 153 and 130 on a screen.
///
/// The lowest quality has no copy of the ground. The graphics card mixes it with the ground, and by their numbers, as everything that
/// is seen through: 0.489 of 188, 137 and 89 with the rest of 98, 167 and 159, which is 142, 152 and 124.
pub fn by_depth() {
    let mut lake = Lake::new().with(level(0.0, still()));
    let depths = [
        (0.5, [142, 152, 124], [150, 153, 130]),
        (2.0, [78, 121, 123], [95, 121, 124]),
        (8.0, [9, 83, 110], [44, 84, 110]),
    ];
    let mut x = 0.0;
    for (depth, ..) in depths {
        let at = Transform::from_xyz(x, -depth - 0.5, 0.0);
        lake.block(Vec3::new(20.0, 1.0, 20.0), at, GROUND);
        x += 20.0;
    }
    let middle = |lake: &mut Lake, x| {
        let picture = lake.picture(Vec3::new(x, 10.0, 0.0), down());
        at(&picture, SIDE / 2, SIDE / 2)
    };
    for quality in QUALITIES {
        lake.set(QUALITY, quality);
        let mut x = 0.0;
        for (depth, by_number, by_light) in depths {
            let expected = if quality == "low" {
                by_number
            } else {
                by_light
            };
            let seen = middle(&mut lake, x);
            let near = seen.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 1);
            assert!(
                near,
                "{quality}: {seen:?} through {depth} m, and not {expected:?}"
            );
            x += 20.0;
        }
    }
}

/// Deep black water mirrors all light, and there is no sky, so its image is black too. What is left is the water's own colour of the
/// mirror in a light of 0.8: all of it, half of it beside half of the image, and nothing.
pub fn of_the_mirror() {
    for (image, expected) in [(0.0, [170, 124, 80]), (0.5, [124, 89, 56]), (1.0, [0; 3])] {
        let look = WaterLook {
            shallow: Vec3::ZERO,
            deep: Vec3::ZERO,
            mirror: Vec3::from(GROUND),
            image,
            opacity: 1.0,
            mirrored: 1.0,
            ..still()
        };
        let mut lake = Lake::new().with(level(0.0, look));
        let bottom = Transform::from_xyz(0.0, -8.5, 0.0);
        lake.block(Vec3::new(20.0, 1.0, 20.0), bottom, GROUND);
        let picture = lake.picture(Vec3::Y * 10.0, down());
        let seen = at(&picture, SIDE / 2, SIDE / 2);
        let near = seen.iter().zip(expected).all(|(a, b)| a.abs_diff(b) <= 1);
        assert!(
            near,
            "{seen:?} with {image} of the image, and not {expected:?}"
        );
    }
}

/// The ground lies one metre deep. From here on it is red: so far ahead light comes out of the water that goes on at 45 degrees to
/// an eye 2 metres over the water. In the water it goes at 32.1 degrees, whose sine is 1.33 times smaller.
const EDGE: f32 = 2.0 + 0.628;

/// Clear water bends what lies in it, except at the lowest quality. The camera looks 45 degrees down, so the red ground begins in
/// the middle of the picture, in row 64. Straight ahead it would begin 48.8 degrees down, which is row 74.
pub fn bent() {
    let mut look = still();
    look.opacity = 0.0;
    look.fog_above.amount = 0.0;
    let mut lake = Lake::new().with(level(0.0, look));
    for (from, to, colour) in [
        (-20.0, EDGE, [0.0, 0.0, 0.7]),
        (EDGE, 60.0, [0.7, 0.0, 0.0]),
    ] {
        let at = Transform::from_xyz(0.0, -1.5, -(from + to) / 2.0);
        lake.block(Vec3::new(60.0, 1.0, to - from), at, colour);
    }
    // Somebody who stands before the lake is not seen in it, and does not make it shallow.
    let before = Transform::from_xyz(0.5, 0.75, -1.2);
    lake.block(Vec3::new(0.2, 0.5, 0.01), before, [0.0, 0.7, 0.0]);
    let mut seen = |quality: &str| {
        lake.set(QUALITY, quality);
        lake.picture(Vec3::Y * 2.0, Quat::from_rotation_x(-FRAC_PI_4))
    };
    let green =
        |picture: &[[u8; 4]]| -> Vec<bool> { picture.iter().map(|pixel| pixel[1] > 100).collect() };
    let person = green(&seen("low"));
    assert!(person.iter().filter(|is_there| **is_there).count() > 100);
    for quality in QUALITIES {
        let picture = seen(quality);
        let red = (0..SIDE).filter(|row| at(&picture, 20, *row)[0] > 100);
        let edge = red.max().unwrap() + 1;
        let expected: u32 = if quality == "low" { 74 } else { 64 };
        assert!(edge.abs_diff(expected) <= 1, "{quality}: {edge}");
        assert!(green(&picture) == person, "{quality}: the person");
        let black = picture.iter().filter(|pixel| pixel[..3] == [0; 3]).count();
        assert_eq!(
            black, 0,
            "{quality}: there is ground or a person everywhere"
        );
    }
}

/// The ground comes out of the water at a slope of one to four.
pub fn at_the_shore() {
    let mut lake = Lake::new().with(level(0.0, still()));
    let slope = Quat::from_rotation_z(0.25_f32.atan());
    let ground = Transform::from_rotation(slope) * Transform::from_xyz(0.0, -0.5, 0.0);
    lake.block(Vec3::new(40.0, 1.0, 40.0), ground, GROUND);
    for quality in QUALITIES {
        lake.set(QUALITY, quality);
        shore(&mut lake);
    }
}

fn shore(lake: &mut Lake) {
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
    // From somebody on the beach who looks along it, 15 degrees down: from the wet side to the dry one there is no edge, and no
    // band in which the water is suddenly deeper.
    let picture = lake.picture(Vec3::new(1.0, 1.8, 0.0), Quat::from_rotation_x(-0.26));
    for row in [80, 100, 120] {
        let row: Vec<_> = (0..SIDE).map(|x| at(&picture, x, row)).collect();
        let steps: Vec<_> = row.windows(2).map(step).collect();
        assert!(steps.iter().all(|step| *step <= 6), "{steps:?}");
    }
}
