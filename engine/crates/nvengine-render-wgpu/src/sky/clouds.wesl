// SPDX-License-Identifier: GPL-3.0-only
//
// One layer of clouds. The names are those of `CloudNumbers` in `clouds.rs`.

import bevy_pbr::render::mesh_view_bindings::view;
import nvengine_wgpu_seam::{numbers::{to_light, to_number}, place::{TO_AN_EYE, ViewValues, sky_in_fog}};

/// Two pictures, because one weather goes over into another.
struct Clouds {
    /// The number by which each picture is multiplied, and how much of it there is.
    colours: array<vec4<f32>, 2>,
    /// How far each picture moves in a second, as a part of its width and of its height.
    speeds: vec4<f32>,
    /// The colours of the sky behind the clouds, straight up and at the horizon.
    overhead: vec4<f32>,
    horizon: vec4<f32>,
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
    /// The root of how bright the sky behind it is.
    @location(3) behind: f32,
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
    // As in `sky.wesl`, without what is around the sun and the moon.
    let up = normalize(to).y;
    let air = mix(clouds.overhead.rgb, clouds.horizon.rgb, pow(1.0 - saturate(up), 4.5));
    out.behind = sqrt(dot(sky_in_fog(up, air, air, values), TO_AN_EYE));
    return out;
}

/// The number that a picture shows times how thick it is, and how thick it is.
fn picture(seen: vec4<f32>, colour: vec4<f32>) -> vec4<f32> {
    let thick = seen.a * colour.a;
    return vec4(to_number(seen.rgb) * colour.rgb * thick, thick);
}

/// How much of a cloud is mixed with the light of the sky, so that the screen shows the mixture of their two numbers.
///
/// The games mix numbers `[hypothesis]`, and here light is mixed, which makes a thin bright cloud look thicker. The number of a
/// light is nearly its root, and with that nothing else has to be known than how bright the two are. A cloud that is thick, or as
/// bright as the sky, stays as it is.
fn by_numbers(thick: f32, colour: vec3<f32>, behind: f32) -> f32 {
    let own = sqrt(dot(colour, TO_AN_EYE));
    return thick * ((2.0 - thick) * behind + thick * own) / max(own + behind, 1.0e-6);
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
    return vec4(colour, by_numbers(both.a * in.thick, colour, in.behind) * above);
}
