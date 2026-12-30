// SPDX-License-Identifier: GPL-3.0-only
//
// The stars of the original game. The names are those of `NightNumbers` in `dome.rs`.

import bevy_pbr::render::mesh_view_bindings::view;
import nvengine_wgpu_seam::{mixture::mixture::mixed, numbers::{to_light, to_number}, place::{ViewValues, hidden_sky}};

struct Night {
    /// The number by which the picture is multiplied.
    stars: vec4<f32>,
    /// The direction of the moon, and the cosine of half of its width.
    moon: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> night: Night;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var picture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var picture_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var<storage, read> values: ViewValues;

struct Corner {
    @builtin(position) position: vec4<f32>,
    /// From the camera to this place of the sky.
    @location(0) to: vec3<f32>,
    @location(1) place: vec2<f32>,
}

@vertex
fn vertex(@location(0) to: vec3<f32>, @location(1) place: vec2<f32>) -> Corner {
    // It is infinitely far away, so only its direction counts, and its depth is 0.
    let seen = view.view_from_world * vec4(to, 0.0);
    let clip = view.clip_from_view * vec4(seen.xyz, 0.0);
    return Corner(vec4(clip.xy, 0.0, clip.w), to, place);
}

@fragment
fn fragment(in: Corner) -> @location(0) vec4<f32> {
    let seen = textureSample(picture, picture_sampler, in.place);
    let to = normalize(in.to);
    // The earth and the moon are in front of them.
    let is_seen = to.y > 0.0 && dot(to, night.moon.xyz) < night.moon.w;
    let star = to_number(seen.rgb) * seen.a * night.stars.rgb * select(0.0, 1.0, is_seen);
    // The games add numbers, and so does the pass that this is drawn in. Without it, on a camera that keeps no number above 1,
    // the light of the stars is added to the light of the sky, and their number comes out smaller than the games show. The fog
    // hides a part of the number.
    let left = 1.0 - hidden_sky(to.y, values);
    return vec4(mixed(to_light(star * left)), 0.0);
}
