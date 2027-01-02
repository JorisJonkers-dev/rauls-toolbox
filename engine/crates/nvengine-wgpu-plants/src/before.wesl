// SPDX-License-Identifier: GPL-3.0-only
//
// How far away a plant is and how it moved, before anything has a colour. The shadows are drawn by it too.

import bevy_pbr::{
    prepass::bindings::previous_view_uniforms,
    render::{mesh_view_bindings::view, view_transformations::position_world_to_clip},
};
import nvengine_wgpu_plants::stand::{Corner, leaf, standing, stood};

struct Passed {
    @invariant @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) place: vec3<f32>,
    @location(3) before: vec3<f32>,
    @location(4) left: f32,
}

@vertex
fn vertex(corner: Corner) -> Passed {
    let at = standing(corner, corner.instance);
    var out: Passed;
    out.position = position_world_to_clip(at.place);
    // What is on this side of where the shadows of the sun begin still throws one.
    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.position.z = min(out.position.z, 1.0);
    out.uv = at.uv;
    out.left = at.left;
    // The normal of the file goes along only for a face whose own normal cannot be derived, because it is seen edge-on or
    // is very small. The fragment takes the normal of the face itself from the derivatives of the place, which no file can
    // change.
    out.normal = at.normal;
    out.place = at.place;
    out.before = at.place;
    @if(MOTION_VECTOR_PREPASS)
    out.before = stood(corner, corner.instance);
    return out;
}

@if(PREPASS_FRAGMENT || SEVERAL_SAMPLES)
struct Out {
    @if(SEVERAL_SAMPLES)
    @builtin(sample_mask) samples: u32,
    @if(NORMAL_PREPASS)
    @location(0) normal: vec4<f32>,
    @if(MOTION_VECTOR_PREPASS)
    @location(1) movement: vec2<f32>,
}

@if(PREPASS_FRAGMENT || SEVERAL_SAMPLES)
@fragment
fn fragment(in: Passed) -> Out {
    // The derivatives of the place are taken before `leaf`, which discards where the picture has a hole: a derivative is
    // whole only where no pixel of its quad has gone.
    @if(NORMAL_PREPASS)
    let face = cross(dpdx(in.place), dpdy(in.place));
    let here = leaf(in.uv, in.left);
    var out: Out;
    @if(SEVERAL_SAMPLES)
    out.samples = here.samples;
    @if(NORMAL_PREPASS) {
        // The normal of the face itself, which no file of a model can change: from the derivatives of its place in the world,
        // not from the normal the file gives, which may point up to light the grass softly and would make the shade take the
        // card's own pixels for something that covers it. A face seen edge-on or a very small one gives a cross product of no
        // length; the normal of the file is kept then, so that no NaN is written. Turned to the viewer, as `plants.wesl` turns
        // it for the light: a leaf is seen from both sides. Only the shade and the pane that shows the normals read what is
        // written here.
        let square = dot(face, face);
        let facing = select(normalize(in.normal), face * inverseSqrt(max(square, 1e-30)), square > 1e-20);
        let to_eye = normalize(view.world_position - in.place);
        let side = facing * select(-1.0, 1.0, dot(facing, to_eye) >= 0.0);
        out.normal = vec4(side * 0.5 + 0.5, 1.0);
    }
    @if(MOTION_VECTOR_PREPASS) {
        let now = view.unjittered_clip_from_world * vec4(in.place, 1.0);
        let before = previous_view_uniforms.unjittered_clip_from_world * vec4(in.before, 1.0);
        // A picture has its first row at the top, and is 1 high where these are 2.
        out.movement = (now.xy / now.w - before.xy / before.w) * vec2(0.5, -0.5);
    }
    return out;
}
@else
@fragment
fn fragment(in: Passed) {
    leaf(in.uv, in.left);
}
