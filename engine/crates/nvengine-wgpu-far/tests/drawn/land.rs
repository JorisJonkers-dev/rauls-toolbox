// SPDX-License-Identifier: GPL-3.0-only

//! The land, and how the near cells are cut out of it.

use bevy::math::{Rect, Vec3};
use nvengine_render::CameraState;
use nvengine_wgpu_far::NearGround;
use nvengine_wgpu_seam::alone::{self, SIDE};

use crate::plain::{ALL, CELL, Door, FLAT, HIGH, Plain, block, cells, count};

/// The four cells of the block from its south-west corner, which is at zero: east, and south.
fn whole() -> Rect {
    cells([0.0, -4.0], [4.0, 0.0])
}

pub fn where_its_file_says() {
    let mut plain = Plain::new();
    plain.land(block(0, 0), Some(FLAT));
    // Twice as much is seen as the block has along a side, so it is a quarter of the picture.
    let picture = plain.seen_from_above(whole().center().into(), 8.0 * CELL);
    let [white, .., black, _] = count(&picture);
    assert!(white.abs_diff(ALL / 4) <= SIDE as usize, "{white}");
    assert_eq!(white + black, ALL);
    assert_eq!(
        count(&plain.seen_from_above([6.0 * CELL, 0.0], CELL))[3],
        ALL
    );

    plain.land(block(0, 0), None);
    let picture = plain.seen_from_above(whole().center().into(), 8.0 * CELL);
    assert_eq!(count(&picture)[3], ALL, "it goes with the scene");
}

pub fn without_the_near_cells() {
    let mut plain = Plain::new();
    plain.land(block(0, 0), Some(FLAT));
    let middle: [f32; 2] = whole().center().into();
    let metres = 4.0 * CELL;
    // The near cells go over the block, one cell further each time, and off it again.
    for step in 0..7_i8 {
        plain.near([step - 2, 1], 2, None);
        let near = plain.place().near.expect("it was just laid");
        let picture = plain.seen_from_above(middle, metres);
        for (at, [red, ..]) in ground_of(&picture) {
            assert_eq!(*red < 100, near.contains(at.into()), "{step}: {at:?}");
        }
    }
    plain.near([0, 0], 0, None);
    assert_eq!(count(&plain.seen_from_above(middle, metres))[0], ALL);
}

/// The place on the ground of each pixel of a picture that shows one block and nothing else.
fn ground_of(picture: &[[u8; 4]]) -> impl Iterator<Item = ([f32; 2], &[u8; 4])> {
    (0..).zip(picture).map(|(n, pixel): (u32, _)| {
        let at = |n: u32| (f64::from(n) + 0.5) / f64::from(SIDE) * 4.0;
        #[allow(clippy::cast_possible_truncation, reason = "it is below 4")]
        let at = [at(n % SIDE), at(n / SIDE) - 4.0].map(|at| at as f32 * CELL);
        (at, pixel)
    })
}

/// The backend draws no ground without its pictures, so there would be a hole for as long as the disk takes.
pub fn until_the_near_ground_is_drawn() {
    let mut plain = Plain::new();
    plain.land(block(0, 0), Some(FLAT));
    let middle: [f32; 2] = whole().center().into();
    let metres = 4.0 * CELL;
    assert_eq!(count(&plain.seen_from_above(middle, metres))[0], ALL);

    let closed = Door::closed();
    plain.near([0, 0], 2, Some("textures/made/white.dds"));
    let waits = |plain: &Plain| plain.app.world().resource::<NearGround>().waiting();
    for _ in 0..3 {
        assert_eq!(count(&alone::picture(&mut plain.app))[0], ALL);
        assert_eq!(waits(&plain), 16, "four cells have four quarters each");
    }

    drop(closed);
    let holes = count(&plain.seen_from_above(middle, metres))[3];
    assert_eq!(waits(&plain), 0);
    assert!(holes.abs_diff(ALL / 4) <= SIDE as usize, "{holes}");
}

/// Somebody in the near cells looks to the east. The land beyond them lies higher than his eyes.
pub fn with_walls_below_its_edges() {
    let mut plain = Plain::new();
    plain.near([-2, 0], 4, None);
    plain.land(block(0, 0), Some(HIGH));
    let camera = CameraState {
        place: Vec3::new(CELL, 5.0, -2.0 * CELL),
        rotation: bevy::math::Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2),
        field_of_view: 0.04,
    };
    assert_eq!(count(&plain.from(camera))[1], ALL, "a wall is there");

    // And where a block ends, he sees the wall of the next one.
    plain.near([0, 0], 0, None);
    plain.land(block(0, 0), None);
    plain.land(block(4, 0), Some(HIGH));
    assert_eq!(count(&plain.from(camera))[1], ALL);
}
