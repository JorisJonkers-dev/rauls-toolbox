// SPDX-License-Identifier: GPL-3.0-only
//! The plants that code draws, a look at what becomes of them, and what is true of each shape.

pub mod look;
pub mod made;

use nvdata_shapes::Shape;

/// What is true of each shape: numbers that can be used, places in the picture, and triangles that look to their normals.
pub fn check(shape: &Shape) {
    for corner in &shape.corners {
        let numbers = [corner.from_root, corner.loose, corner.own];
        let all = corner
            .place
            .iter()
            .chain(&corner.normal)
            .chain(&corner.tint)
            .chain(&numbers);
        assert!(
            all.into_iter().all(|number| number.is_finite()),
            "{corner:?}"
        );
        assert!(
            corner.picture.iter().all(|side| (0.0..=1.0).contains(side)),
            "{corner:?}"
        );
        let long: f32 = corner.normal.iter().map(|side| side * side).sum();
        assert!((long - 1.0).abs() < 1e-3, "{corner:?}");
        assert!((0.0..=1.0).contains(&corner.loose) && (0.0..=1.0).contains(&corner.own));
        assert!(corner.from_root >= 0.0, "{corner:?}");
    }
    let mut is_used = vec![false; shape.corners.len()];
    for triangle in &shape.triangles {
        for corner in triangle {
            is_used[*corner as usize] = true;
        }
    }
    assert!(is_used.into_iter().all(|is_used| is_used));
}

/// Which share of the triangles is seen from the side to which the normals of its corners look.
pub fn turned_right(shape: &Shape) -> f64 {
    let is_right = |triangle: &&[u32; 3]| {
        let [one, two, three] = triangle.map(|corner| shape.corners[corner as usize]);
        let way = |to: [f32; 3]| {
            [
                to[0] - one.place[0],
                to[1] - one.place[1],
                to[2] - one.place[2],
            ]
        };
        let (a, b) = (way(two.place), way(three.place));
        let out = [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ];
        let sum = |side: usize| one.normal[side] + two.normal[side] + three.normal[side];
        out[0] * sum(0) + out[1] * sum(1) + out[2] * sum(2) >= 0.0
    };
    let right = shape.triangles.iter().filter(is_right).count();
    f64::from(u32::try_from(right).unwrap())
        / f64::from(u32::try_from(shape.triangles.len()).unwrap())
}

/// One number for all bits of a shape. It is the same on every machine, or the shape is not.
pub fn print(shape: &Shape) -> u64 {
    let corners = shape.corners.iter().flat_map(|corner| {
        let numbers = [corner.from_root, corner.loose, corner.own];
        let sides = corner
            .place
            .into_iter()
            .chain(corner.normal)
            .chain(corner.tint);
        sides.chain(corner.picture).chain(numbers).map(f32::to_bits)
    });
    let all = corners.chain(shape.triangles.iter().copied().flatten());
    all.fold(0xcbf2_9ce4_8422_2325, |sum, bits| {
        (sum ^ u64::from(bits)).wrapping_mul(0x0100_0000_01b3)
    })
}
