// SPDX-License-Identifier: GPL-3.0-only
//
// The surface of a water.

import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::view};
import bevy_pbr::prepass::utils::prepass_depth;
import nvengine_wgpu_seam::place::{Pixel, ViewValues, in_place};
import nvengine_wgpu_water::water::{DEEPEST, Water, depth_of, hides, light_on_level};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> values: ViewValues;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<storage, read> water: Water;

/// How much of the way is made slower in water than in air.
const DENSE: f32 = 1.33;

/// How deep the ground is below the surface in the direction in which the pixel looks.
fn depth_below(place: vec3<f32>, position: vec4<f32>) -> f32 {
    @if(DEPTH_PREPASS) {
        let ground = prepass_depth(position, 0u);
        if ground > 0.0 {
            // The depth in the picture is one over the distance, so the two give how much longer the way to the ground is.
            let longer = position.z / ground - 1.0;
            return clamp((view.world_position.y - place.y) * longer, 0.0, DEEPEST);
        }
    }
    return DEEPEST;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let place = in.world_position.xyz;
    let to_eye = normalize(view.world_position - place);
    let deep = depth_below(place, in.position);
    // Light goes steeper through water than through the air.
    let across = (1.0 - to_eye.y * to_eye.y) / (DENSE * DENSE);
    let way = deep / sqrt(1.0 - across);
    let hidden = hides(water.shallow.a, water.above, way);
    let colour = mix(water.shallow.rgb, water.deep.rgb, depth_of(water.above, way));
    let lit = colour * light_on_level(values.around.rgb);
    let seen = in_place(Pixel(lit, vec3(0.0), place), view.world_position, values);
    return vec4(seen * hidden, hidden);
}
