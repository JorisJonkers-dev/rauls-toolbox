// SPDX-License-Identifier: GPL-3.0-only
//
// One layer of clouds. The names are those of `CloudNumbers` in `clouds.rs`.

import bevy_pbr::render::mesh_view_bindings::view;
import nvengine_wgpu_seam::{mixture::mixture::mixed, numbers::{to_light, to_number}, place::{ViewValues, sky_in_fog}};

/// Two pictures, because one weather goes over into another.
struct Clouds {
    /// The number by which each picture is multiplied, and how much of it there is.
    colours: array<vec4<f32>, 2>,
    /// How far each picture moves in a second, as a part of its width and of its height.
    speeds: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> clouds: Clouds;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var first: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var first_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var second: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var second_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var<storage, read> values: ViewValues;

struct Corner {
    @builtin(position) position: vec4<f32>,
    /// From the camera to this place of the layer.
    @location(0) to: vec3<f32>,
    @location(1) place: vec2<f32>,
    /// The edges of a layer are thinner than its middle.
    @location(2) thick: f32,
}

@vertex
fn vertex(
    @location(0) to: vec3<f32>,
    @location(1) place: vec2<f32>,
    @if(VERTEX_COLORS) @location(2) colour: vec4<f32>,
) -> Corner {
    // It is infinitely far away, so only its direction counts, and its depth is 0.
    let seen = view.view_from_world * vec4(to, 0.0);
    let clip = view.clip_from_view * vec4(seen.xyz, 0.0);
    var out: Corner;
    out.position = vec4(clip.xy, 0.0, clip.w);
    out.to = to;
    out.place = place;
    out.thick = 1.0;
    @if(VERTEX_COLORS)
    out.thick = colour.a;
    return out;
}

/// The number that a picture shows times how thick it is, and how thick it is.
fn picture(seen: vec4<f32>, colour: vec4<f32>) -> vec4<f32> {
    let thick = seen.a * colour.a;
    return vec4(to_number(seen.rgb) * colour.rgb * thick, thick);
}

@fragment
fn fragment(in: Corner) -> @location(0) vec4<f32> {
    let moved = fract(clouds.speeds * values.around.w);
    let both = picture(textureSample(first, first_sampler, in.place + moved.xy), clouds.colours[0])
        + picture(textureSample(second, second_sampler, in.place + moved.zw), clouds.colours[1]);
    let up = normalize(in.to).y;
    // The earth is in front of what is below the horizon.
    let above = saturate(up / max(fwidth(up), 1.0e-6) + 0.5);
    let light = to_light(both.rgb / max(both.a, 1.0e-6));
    let colour = sky_in_fog(up, light, light, values);
    return vec4(mixed(colour), both.a * in.thick * above);
}
