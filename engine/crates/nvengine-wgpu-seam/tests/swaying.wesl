// SPDX-License-Identifier: GPL-3.0-only
//
// A surface that moves its corners by itself: by the time and by the wind. Both for the picture and for what is drawn before it.

@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{Vertex, VertexOutput};
@if(!PREPASS_PIPELINE)
import bevy_pbr::render::forward_io::{Vertex, VertexOutput};
import bevy_pbr::render::{
    mesh_functions::{get_world_from_local, mesh_normal_local_to_world}, view_transformations::position_world_to_clip,
};
@if(MOTION_VECTOR_PREPASS)
import nvengine_wgpu_seam::movement::corners::as_before;
import nvengine_wgpu_seam::place::ViewValues;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> values: ViewValues;

/// It goes up by the time, and to the east by the wind.
fn swayed(corner: vec3<f32>, values: ViewValues) -> vec3<f32> {
    return corner + vec3(values.wind.x, values.around.w * 0.1, 0.0);
}

@vertex
fn vertex(in: Vertex) -> VertexOutput {
    let corner = (get_world_from_local(in.instance_index) * vec4(in.position, 1.0)).xyz;
    var out: VertexOutput;
    out.world_position = vec4(swayed(corner, values), 1.0);
    out.position = position_world_to_clip(out.world_position.xyz);
    @if(NORMAL_PREPASS)
    out.world_normal = mesh_normal_local_to_world(in.normal, in.instance_index);
    @if(MOTION_VECTOR_PREPASS)
    out.previous_world_position = vec4(swayed(corner, as_before(values)), 1.0);
    return out;
}

@if(!PREPASS_PIPELINE)
@fragment
fn fragment() -> @location(0) vec4<f32> {
    return vec4(1.0);
}
