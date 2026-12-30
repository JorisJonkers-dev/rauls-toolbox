// SPDX-License-Identifier: GPL-3.0-only
//
// How far away the far land is, where it faces and how it moved, before anything has a colour.

import bevy_pbr::render::mesh_view_bindings::view;
import nvengine_wgpu_far::look::{Corner, Passed, colour_of, faces, leave_out, passed};
@if(NORMAL_PREPASS)
import nvengine_wgpu_seam::normals::stored::to_picture;
@if(MOTION_VECTOR_PREPASS)
import nvengine_wgpu_seam::movement::corners::moved;

@vertex
fn vertex(corner: Corner) -> Passed {
    return passed(corner, corner.instance);
}

@if(PREPASS_FRAGMENT)
struct Out {
    @if(NORMAL_PREPASS)
    @location(0) normal: vec4<f32>,
    // Nothing of the far land moves by itself, so only the camera moved.
    @if(MOTION_VECTOR_PREPASS)
    @location(1) movement: vec2<f32>,
}

@if(PREPASS_FRAGMENT)
@fragment
fn fragment(in: Passed) -> Out {
    var out: Out;
    @if(NORMAL_PREPASS)
    out.normal = to_picture(faces(in, view.mip_bias));
    @if(MOTION_VECTOR_PREPASS)
    out.movement = moved(in.place, in.place);
    leave_out(in, colour_of(in, view.mip_bias).a);
    return out;
}
@else
@fragment
fn fragment(in: Passed) {
    leave_out(in, colour_of(in, view.mip_bias).a);
}
