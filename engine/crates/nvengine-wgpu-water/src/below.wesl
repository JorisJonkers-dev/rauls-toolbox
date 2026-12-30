// SPDX-License-Identifier: GPL-3.0-only
//
// The water between a camera that is in it and what the camera sees, on one triangle over the whole picture.

import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::prepass::utils::prepass_depth;
import nvengine_wgpu_seam::{mixture::mixture::mixed, place::ViewValues};
import nvengine_wgpu_water::water::{DEEPEST, Water, around_in_water, depth_of};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> values: ViewValues;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<storage, read> water: Water;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> height: f32;

struct Corner {
    @builtin(position) position: vec4<f32>,
}

@vertex
fn vertex(@location(0) corner: vec3<f32>) -> Corner {
    return Corner(vec4(corner, 1.0));
}

@fragment
fn fragment(in: Corner) -> @location(0) vec4<f32> {
    let part = (in.position.xy - view.main_pass_viewport.xy) / view.main_pass_viewport.zw;
    let clip = vec2(part.x * 2.0 - 1.0, 1.0 - part.y * 2.0);
    // The way to the place that is one metre ahead.
    let ahead = vec3(clip.x / view.clip_from_view[0][0], clip.y / view.clip_from_view[1][1], -1.0);
    let way = (view.world_from_view * vec4(ahead, 0.0)).xyz;
    // The picture begins this far ahead. What of it is over the water shows the surface from above, if it shows water at all.
    let near = view.clip_from_view[3][2];
    let over = height - view.world_position.y;
    if way.y * near > over {
        discard;
    }
    var far = DEEPEST;
    @if(DEPTH_PREPASS) {
        far = min(near / max(prepass_depth(in.position, 0u), 1.0e-6), DEEPEST);
    }
    if way.y > 0.0 {
        // Up there the water ends.
        far = min(far, over / way.y);
    }
    let through = max(far - near, 0.0) * length(way);
    let hidden = water.below.z * depth_of(water.below, through);
    let colour = around_in_water(water, normalize(way), values.around.rgb + values.above.rgb);
    return vec4(mixed(colour) * hidden, hidden);
}
