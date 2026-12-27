// SPDX-License-Identifier: GPL-3.0-only
//
// What a material says of its movement. Only one that moves its corners by itself has to: the picture of a thing that is carried
// or turned, and of a body with bones, is right without a word of its material.
//
// Such a material asks its own function for the place of a corner twice, the second time with `as_before(values)`:
//
//     let place = swayed(corner, values);
//     @if(MOTION_VECTOR_PREPASS)
//     let before = swayed(corner, as_before(values));
//
// With Bevy's `VertexOutput` of `prepass::io` the second one goes to `previous_world_position`, and Bevy's shader for the pixels
// does the rest. A shader for the pixels of its own writes `moved(place, before)`.

import bevy_pbr::{prepass::bindings::previous_view_uniforms, render::mesh_view_bindings::view};
import nvengine_wgpu_seam::place::ViewValues;

/// The values of the last picture, for what moves things. The rest is that of this one.
fn as_before(values: ViewValues) -> ViewValues {
    var last = values;
    last.around.w = values.before.x;
    last.wind = vec4(values.before.yz, values.wind.zw);
    return last;
}

/// How far a pixel came since the last picture, as the picture of the movement has it: what it shows is at `now`, and was at
/// `before`, both in the world.
@if(MOTION_VECTOR_PREPASS)
fn moved(now: vec3<f32>, before: vec3<f32>) -> vec2<f32> {
    let here = view.unjittered_clip_from_world * vec4(now, 1.0);
    let there = previous_view_uniforms.unjittered_clip_from_world * vec4(before, 1.0);
    // The picture is 1 wide and high where these are 2, and its first row is at the top.
    return (here.xy / here.w - there.xy / there.w) * vec2(0.5, -0.5);
}
