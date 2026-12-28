// SPDX-License-Identifier: GPL-3.0-only
//
// A square of one colour. When a value of the view is another one than in `part.rs` it has none, and shows what the light
// around and the fog make of a white surface.

import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::view};
import nvengine_wgpu_seam::place::{Pixel, ViewValues, in_place};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> values: ViewValues;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<uniform> colour: vec3<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let expected = all(values.around == vec4(1.0, 2.0, 3.0, 1.5))
        && all(values.fog == vec4(4.0, 5.0, 6.0, 9.0))
        && all(values.fog_range == vec4(7.0, 8.0, 10.0, 1.0))
        && all(values.wind == vec4(0.5, 0.0, 1.0, 0.0))
        && all(values.near == vec4(11.0, 12.0, 13.0, 14.0));
    let own = select(vec3(0.0), colour, expected);
    let gives_back = select(vec3(1.0), vec3(0.0), expected);
    let pixel = Pixel(own, gives_back, in.world_position.xyz, 0.0);
    return vec4(in_place(pixel, view.world_position, values), 1.0);
}
