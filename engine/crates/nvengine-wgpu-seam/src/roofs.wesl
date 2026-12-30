// SPDX-License-Identifier: GPL-3.0-only
//
// What is under a roof: `nvengine_wgpu_seam::roofs`. A material that asks it has the buffer `ROOFS` among its bindings, reads the
// four heights around a place itself, because no function can be given the buffer, and asks `open_sky`.

/// The numbers of `roofs.rs`.
struct Roofs {
    /// The corner in the north-west, how far two points are from each other, and how many there are in a row: 0 without roofs.
    square: vec4<f32>,
    heights: array<f32, 65536>,
}

/// The four points around a place.
struct Around {
    /// Their numbers: the north-west, the north-east, the south-west and the south-east one.
    points: vec4<u32>,
    /// How far it is from the first one to the last one, to the east and to the south.
    share: vec2<f32>,
    /// It is in the square.
    is_known: bool,
}

fn around(place: vec2<f32>, square: vec4<f32>) -> Around {
    let along = (place - square.xy) / max(square.z, 1.0e-6) - 0.5;
    if any(along < vec2(0.0)) || any(along >= vec2(square.w - 1.0)) {
        return Around(vec4(0u), vec2(0.0), false);
    }
    let first = vec2<u32>(along);
    let row = u32(square.w);
    let number = first.y * row + first.x;
    return Around(vec4(number, number + 1u, number + row, number + row + 1u), fract(along), true);
}

/// How much of the sky is open over a place at this height, from 0 under a roof to 1. `tops` are the heights of its four points. What
/// is no roof is the place itself, so it may be a little higher.
fn open_sky(at: Around, tops: vec4<f32>, height: f32) -> f32 {
    if !at.is_known {
        return 1.0;
    }
    let is_open = select(vec4(0.0), vec4(1.0), tops <= vec4(height));
    let rows = mix(is_open.xz, is_open.yw, at.share.x);
    return mix(rows.x, rows.y, at.share.y);
}
