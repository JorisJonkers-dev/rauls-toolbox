// SPDX-License-Identifier: GPL-3.0-only
//
// A card of one colour for `mixture.rs`: glass, a flame, or a lamp or a wall that nothing is seen through.

import bevy_pbr::render::forward_io::VertexOutput;
import nvengine_wgpu_seam::{mixture::mixture::mixed, numbers::to_light, own_light::{added, mark}, place::ViewValues};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> values: ViewValues;
/// Its number on a screen, and its alpha.
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> number: vec4<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let light = to_light(number.rgb);
    @if(FLAME)
    return added(light, number.a, values);
    @elif(LAMP)
    return vec4(light, 1.0 + mark(light, values));
    @elif(WALL)
    return vec4(light, 1.0);
    @else
    return vec4(mixed(light), number.a);
}
