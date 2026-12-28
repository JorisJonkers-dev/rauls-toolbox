// SPDX-License-Identifier: GPL-3.0-only
//
// The stars of the original game. The names are those of `NightNumbers` in `dome.rs`.

import bevy_pbr::render::mesh_view_bindings::view;
import nvengine_wgpu_seam::{numbers::{to_light, to_number}, place::{ViewValues, added_to_sky}};

struct Night {
    /// The number by which the picture is multiplied.
    stars: vec4<f32>,
    /// The direction of the moon, and the cosine of half of its width.
    moon: vec4<f32>,
    /// The numbers of the sky behind the stars, high up and at the horizon.
    overhead: vec4<f32>,
    horizon: vec4<f32>,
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
    // The games add numbers, so this adds as much light as makes the sum of the two on a screen.
    let sky = mix(night.overhead.rgb, night.horizon.rgb, pow(1.0 - saturate(to.y), 4.5));
    let light = to_light(sky + star) - to_light(sky);
    return vec4(added_to_sky(light, to.y, values), 0.0);
}
