// SPDX-License-Identifier: GPL-3.0-only
//
// The same picture in another size: each pixel is the middle of those of the larger one that lie in it.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var larger: texture_2d<f32>;
@group(0) @binding(1) var between: sampler;

/// How bright a pixel of the image is at most, in whites. The flames of a fire lie on each other and add up to much more, and even the
/// small part of them that a wave shows would be white then. So a fire on the other shore would have a white field before it.
const AT_MOST: f32 = 10.0;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let colour = textureSampleLevel(larger, between, in.uv, 0.0);
    let brightest = max(colour.r, max(colour.g, colour.b));
    return vec4(colour.rgb * min(1.0, AT_MOST / max(brightest, 1.0e-6)), colour.a);
}
