// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the shapes that are made of a picture.
//!
//! The first eight bytes say how wide and high the picture is, which part of it the card shows, how large the card is and from
//! which solidity on a pixel is seen. The bits after them are the pixels, one bit each, again and again until all have one. So
//! a small input can hold a large picture. Whatever it is, the limits stay and every number can be used.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nvdata_shapes::tuft::{MOST_TRIANGLES, tuft};
use nvdata_shapes::{Picture, Shape, bent_card, tree};

fn check(shape: &Shape, most: usize) {
    assert!(shape.triangles.len() <= most);
    let count = shape.corners.len();
    assert!(
        shape
            .triangles
            .as_flattened()
            .iter()
            .all(|corner| (*corner as usize) < count)
    );
    for corner in &shape.corners {
        let shares = [
            corner.loose,
            corner.own,
            corner.picture[0],
            corner.picture[1],
        ];
        assert!(
            shares.iter().all(|share| (0.0..=1.0).contains(share)),
            "{corner:?}"
        );
        let long: f32 = corner.normal.iter().map(|side| side * side).sum();
        assert!((long - 1.0).abs() < 1e-2, "{corner:?}");
        assert!(
            corner
                .place
                .iter()
                .chain(&corner.tint)
                .all(|number| number.is_finite()),
            "{corner:?}"
        );
        assert!(
            corner.from_root.is_finite() && corner.from_root >= 0.0,
            "{corner:?}"
        );
    }
}

fuzz_target!(|bytes: &[u8]| {
    let Some(([wide, high, left, top, right, bottom, form, cutoff], bits)) =
        bytes.split_first_chunk::<8>()
    else {
        return;
    };
    let (width, height) = (u32::from(*wide) + 1, u32::from(*high) + 1);
    let is_solid = |pixel: usize| match bits.len() {
        0 => false,
        count => bits[pixel / 8 % count] >> (pixel % 8) & 1 == 1,
    };
    let mut rgba = Vec::new();
    for pixel in 0..(width * height) as usize {
        let colour = bits.get(pixel % bits.len().max(1)).copied().unwrap_or(0);
        rgba.extend([
            colour,
            !colour,
            colour / 2,
            if is_solid(pixel) { 255 } else { 0 },
        ]);
    }
    let share = |byte: &u8| f32::from(*byte) / 255.0;
    let part = [
        share(left),
        share(top),
        1.0 - share(right),
        1.0 - share(bottom),
    ];
    let picture = Picture {
        cutoff: *cutoff,
        ..Picture::new(width, height, &rgba).part(part)
    };
    // From a card that is much wider than high to one that is much higher than wide.
    let size = [f32::from(*form) / 16.0, 1.0];
    if let Ok(made) = tuft(&picture, size) {
        check(&made.shape, MOST_TRIANGLES);
        assert!((0.95..=1.0).contains(&made.covered));
    }
    if let Ok(made) = bent_card(&picture, size) {
        check(&made, 32);
    }
    for leaves in [None, Some(&picture)] {
        if let Ok(made) = tree(&picture, leaves, size) {
            check(&made.wood, nvdata_shapes::tree::MOST_TRIANGLES);
            check(
                &made.leaves,
                nvdata_shapes::tree::MOST_TRIANGLES - made.wood.triangles.len(),
            );
        }
    }
});
