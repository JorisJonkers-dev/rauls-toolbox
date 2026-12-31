// SPDX-License-Identifier: GPL-3.0-only
//
// The air of the original game with the sun and the moon on it. The names are those of `DomeNumbers` in `dome.rs`. Everything
// is mixed in the numbers of a screen: claims C45 and C47 of `specs/weather/weather-climate-and-day.md`.

import bevy_pbr::render::mesh_view_bindings::view;
import nvengine_wgpu_seam::{numbers::{to_light, to_number}, place::{ViewValues, sky_in_fog}, sun::seen::Seen};

struct Disc {
    /// The last one is 1 for light that comes on top of the sky.
    middle: vec4<f32>,
    /// Each is as long as one over half of the width of the picture at a distance of 1. The first one has 1 more for a glare.
    right: vec4<f32>,
    up: vec4<f32>,
    /// The number by which the picture is multiplied, and how much of it is there.
    colour: vec4<f32>,
}

struct Dome {
    above: vec4<f32>,
    low: vec4<f32>,
    horizon: vec4<f32>,
    discs: array<Disc, 4>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> dome: Dome;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var first: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var second: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var third: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var fourth: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var pictures: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var<storage, read> values: ViewValues;
@group(constants::MATERIAL_BIND_GROUP) @binding(7) var<storage, read> sun: Seen;

struct Corner {
    @builtin(position) position: vec4<f32>,
    /// From the camera to this place of the dome.
    @location(0) to: vec3<f32>,
    /// How much of the colour at the horizon, of the low one and of the one above is here.
    @location(1) shares: vec3<f32>,
}

@vertex
fn vertex(@location(0) to: vec3<f32>, @location(1) colour: vec4<f32>) -> Corner {
    // It is infinitely far away, so only its direction counts, and its depth is 0.
    let seen = view.view_from_world * vec4(to, 0.0);
    let clip = view.clip_from_view * vec4(seen.xyz, 0.0);
    // The corners come as light, and the shares are their numbers.
    return Corner(vec4(clip.xy, 0.0, clip.w), to, to_number(colour.rgb));
}

/// A place in the picture of a disc, from 0 to 1 inside of it. Behind the camera of the disc it is far outside.
fn place_on(disc: Disc, to: vec3<f32>) -> vec2<f32> {
    let ahead = dot(to, disc.middle.xyz);
    let off = to / max(ahead, 1.0e-3);
    let place = vec2(dot(off, disc.right.xyz), -dot(off, disc.up.xyz));
    return select(vec2(9.0), 0.5 + 0.5 * place, ahead > 1.0e-3);
}

/// The number of the sky with a picture on it.
fn with_disc(number: vec3<f32>, disc: Disc, place: vec2<f32>, seen: vec4<f32>) -> vec3<f32> {
    let is_inside = all(place > vec2(0.0)) && all(place < vec2(1.0));
    // Of a sun that is hidden there is no glare: claim C53.
    let left = select(1.0, sun.glare, disc.right.w > 0.0);
    let thick = select(0.0, seen.a * disc.colour.a * left, is_inside);
    let own = to_number(seen.rgb) * disc.colour.rgb;
    return number * (1.0 - thick * (1.0 - disc.middle.w)) + own * thick;
}

@fragment
fn fragment(in: Corner) -> @location(0) vec4<f32> {
    let to = normalize(in.to);
    let shares = in.shares;
    let air = dome.horizon.rgb * shares.r + dome.low.rgb * shares.g + dome.above.rgb * shares.b;
    let places = array(place_on(dome.discs[0], to), place_on(dome.discs[1], to), place_on(dome.discs[2], to), place_on(dome.discs[3], to));
    var number = with_disc(air, dome.discs[0], places[0], textureSample(first, pictures, places[0]));
    number = with_disc(number, dome.discs[1], places[1], textureSample(second, pictures, places[1]));
    number = with_disc(number, dome.discs[2], places[2], textureSample(third, pictures, places[2]));
    number = with_disc(number, dome.discs[3], places[3], textureSample(fourth, pictures, places[3]));
    return vec4(sky_in_fog(to.y, to_light(air), to_light(number), values), 1.0);
}
