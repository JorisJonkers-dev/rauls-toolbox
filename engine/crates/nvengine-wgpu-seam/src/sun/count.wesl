// SPDX-License-Identifier: GPL-3.0-only
//
// How much of the sun is seen: some places of its disc are looked up in the depths of the picture. The names are those of
// `Places` in `mod.rs`.

import nvengine_wgpu_seam::sun::seen::Seen;

/// Half as many places as are looked up. `mod.rs` has the same number.
const HALF: u32 = 8u;

struct Places {
    /// Two pixels in each. One that hides the sun wherever it is has -1.
    pixels: array<vec4<i32>, HALF>,
    /// How much of the glare is left of a sun of which hardly anything is seen.
    least: f32,
    /// By how much a number changes in this frame at the most.
    most: f32,
}

@group(0) @binding(0) var<uniform> places: Places;
@if(!MULTISAMPLED) @group(0) @binding(1) var depths: texture_depth_2d;
@if(MULTISAMPLED) @group(0) @binding(1) var depths: texture_depth_multisampled_2d;
@group(0) @binding(2) var<storage, read_write> seen: Seen;

/// 1 where nothing is before the sky. Nothing is farther away than a depth of 0.
fn is_free(pixel: vec2<i32>, number: u32) -> f32 {
    if pixel.x < 0 {
        return 0.0;
    }
    // With several depths for a pixel each place gives another one of them.
    @if(MULTISAMPLED) let sample = i32(number % textureNumSamples(depths));
    @if(!MULTISAMPLED) let sample = 0;
    return select(0.0, 1.0, textureLoad(depths, pixel, sample) <= 0.0);
}

fn towards(before: f32, now: f32) -> f32 {
    return before + clamp(now - before, -places.most, places.most);
}

@compute @workgroup_size(1)
fn count() {
    var free = 0.0;
    for (var number = 0u; number < HALF; number++) {
        let two = places.pixels[number];
        free += is_free(two.xy, 2u * number) + is_free(two.zw, 2u * number + 1u);
    }
    let share = free / f32(2u * HALF);
    let glare = select(0.0, mix(places.least, 1.0, share), free > 0.0);
    seen.share = towards(seen.share, share);
    seen.glare = towards(seen.glare, glare);
}
