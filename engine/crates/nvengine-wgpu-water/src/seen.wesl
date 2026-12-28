// SPDX-License-Identifier: GPL-3.0-only
//
// Where the water is that nothing stands before: counts its pixels, and copies what is seen there without it.

import bevy_render::view::View;

/// One sheet of water.
struct Sheet {
    /// From where to where it goes, east and south.
    area: vec4<f32>,
    height: f32,
    /// The number of the water that it belongs to.
    water: u32,
    free: vec2<f32>,
}

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<storage, read> sheets: array<Sheet>;
@group(0) @binding(2) var<storage, read_write> pixels: array<atomic<u32>>;
@if(!MULTISAMPLED)
@group(0) @binding(3) var depths: texture_depth_2d;
@if(MULTISAMPLED)
@group(0) @binding(3) var depths: texture_depth_multisampled_2d;
@group(0) @binding(4) var picture: texture_2d<f32>;

/// The sheet that is laid here is so many metres larger than that of the surface, and so much nearer, as a part of how far away it is.
/// The numbers of the two are not the same to the last bit, and a pixel of the surface that has no copy would be black.
const LARGER: f32 = 0.05;
const NEARER: f32 = 0.001;

struct Corner {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, either) water: u32,
}

@vertex
fn vertex(@builtin(vertex_index) index: u32, @builtin(instance_index) number: u32) -> Corner {
    let sheet = sheets[number];
    let side = vec2(f32(array(0u, 1u, 0u, 0u, 1u, 1u)[index]), f32(array(0u, 0u, 1u, 1u, 0u, 1u)[index]));
    let at = mix(sheet.area.xy - LARGER, sheet.area.zw + LARGER, side);
    return Corner(view.clip_from_world * vec4(at.x, sheet.height, at.y, 1.0), sheet.water);
}

/// The depth of what is farthest away in a pixel. The nearer, the larger is the number.
fn depth_behind(pixel: vec2<i32>) -> f32 {
    @if(MULTISAMPLED) {
        var farthest = 1.0;
        for (var i = 0; i < i32(textureNumSamples(depths)); i++) {
            farthest = min(farthest, textureLoad(depths, pixel, i));
        }
        return farthest;
    }
    @if(!MULTISAMPLED) {
        return textureLoad(depths, pixel, 0);
    }
}

@fragment
fn fragment(in: Corner) -> @location(0) vec4<f32> {
    let pixel = vec2<i32>(in.position.xy);
    if depth_behind(pixel) > in.position.z * (1.0 + NEARER) {
        discard;
    }
    // One pixel of four counts for all of them.
    if all((pixel & vec2(1)) == vec2(0)) {
        atomicAdd(&pixels[in.water], 4u);
    }
    return textureLoad(picture, pixel, 0);
}
