// SPDX-License-Identifier: GPL-3.0-only
//
// The world was drawn into the upper left of the picture. This makes it as large as the whole.

import bevy_render::view::View;

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var world: texture_2d<f32>;
/// It mixes the four nearest pixels.
@group(0) @binding(2) var bilinear: sampler;

@fragment
fn fragment(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let first = view.main_pass_viewport.xy;
    let size = view.main_pass_viewport.zw;
    // At the edge it stays in the middle of the last pixel. The next one is not a part of the world.
    let place = first + clamp(uv * size, vec2(0.5), size - 0.5);
    return textureSampleLevel(world, bilinear, place / vec2<f32>(textureDimensions(world)), 0.0);
}
