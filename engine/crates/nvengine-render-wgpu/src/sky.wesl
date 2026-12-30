// SPDX-License-Identifier: GPL-3.0-only
//
// The air, the sun and the moon, on one triangle over the whole picture. The names are those of
// `AirNumbers` in `sky.rs`. All light is linear, and what comes from behind the air is added to it.

import bevy_pbr::render::mesh_view_bindings::view;
import nvengine_wgpu_seam::{place::{ViewValues, added_to_sky, hidden_sky, sky_in_fog}, sun::seen::Seen};

struct Air {
    overhead: vec4<f32>,
    horizon: vec4<f32>,
    glow: vec4<f32>,
    above_glow: vec4<f32>,
    /// The last one is 0 while the light comes from the moon.
    halo: vec4<f32>,
    sun: vec4<f32>,
    /// The last one is how much of the sun and the moon comes through the clouds. A picture of clouds alone would leave a tenth of
    /// the disc, and that is still brighter than white.
    sun_colour: vec4<f32>,
    moon: vec4<f32>,
    to_sun: vec4<f32>,
    lit: vec4<f32>,
    dark: vec4<f32>,
    /// What the air at the edge of the moon adds.
    moon_glow: vec4<f32>,
    to_map: mat3x3<f32>,
    /// What a white place of the Milky Way adds.
    milky_way: vec4<f32>,
    to_milky_way: mat3x3<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> air: Air;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var moon_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var moon_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var milky_way_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var milky_way_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var<storage, read> values: ViewValues;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var<storage, read> sun_seen: Seen;

const PI: f32 = 3.14159265;
/// The moon is looked at in so many places of a pixel, along each side of it, because its edge and the edge
/// of its shadow are often thinner than one.
const LOOKS: i32 = 3;
/// Half of the width of the real sun, in radians.
const REAL_SUN: f32 = 0.00465;
/// How many magnitudes the air takes away from the Milky Way where it is straight up.
const AIR: f32 = 0.25;

/// How bright the disc of the sun is at least, how many times as bright as its number the moon is, and the most that is drawn, for a
/// camera that keeps what is brighter than white. Any other camera shows the numbers of the sky as they are, and white at the most.
@if(BRIGHTER_THAN_WHITE) const SUN_SHINES: f32 = 10.0;
@if(!BRIGHTER_THAN_WHITE) const SUN_SHINES: f32 = 0.0;
@if(BRIGHTER_THAN_WHITE) const MOON_SHINES: f32 = 1.1;
@if(!BRIGHTER_THAN_WHITE) const MOON_SHINES: f32 = 1.0;
@if(BRIGHTER_THAN_WHITE) const BRIGHTEST: f32 = 1000.0;
@if(!BRIGHTER_THAN_WHITE) const BRIGHTEST: f32 = 1.0;

struct Corner {
    @builtin(position) position: vec4<f32>,
}

@vertex
fn vertex(@location(0) corner: vec3<f32>) -> Corner {
    // With 0 as its depth it is behind everything.
    return Corner(vec4(corner.xy, 0.0, 1.0));
}

/// The direction in which this place of the picture looks.
fn looks_to(place: vec2<f32>) -> vec3<f32> {
    let part = (place - view.main_pass_viewport.xy) / view.main_pass_viewport.zw;
    let clip = vec2(part.x * 2.0 - 1.0, 1.0 - part.y * 2.0);
    let ahead = vec3(clip.x / view.clip_from_view[0][0], clip.y / view.clip_from_view[1][1], -1.0);
    let turned = view.world_from_view * vec4(ahead, 0.0);
    return normalize(turned.xyz);
}

/// The way from the middle of a disc to where one looks, across the line of sight. It is made from the
/// small difference of the two directions, because their product is too near to 1 to say how far apart
/// they are.
fn across(to: vec3<f32>, middle: vec3<f32>) -> vec3<f32> {
    let apart = to - middle;
    return apart - middle * dot(apart, middle);
}

fn colour_of_air(to: vec3<f32>) -> vec3<f32> {
    let up = max(to.y, 0.0);
    var colour = mix(air.overhead.rgb, air.horizon.rgb, pow(1.0 - up, 4.5));
    let air_alone = colour;
    // The glow is where the sun is, low, and as wide as a part of the horizon.
    let level = normalize(vec3(to.x, 1.0e-4, to.z));
    let sun = normalize(vec3(air.sun.x, 1.0e-4, air.sun.z));
    let near = 0.5 + 0.5 * dot(level, sun);
    colour = mix(colour, air.above_glow.rgb, air.glow.a * pow(near, 3.0) * exp(-up * 4.5));
    colour = mix(colour, air.glow.rgb, air.glow.a * pow(near, 5.0) * exp(-up * 13.0));
    // The air close to the sun is brighter, also when the sun is behind a hill.
    let far = length(to - air.sun.xyz);
    // What is brightest around it is the glare, which only an eye has that sees the sun. Around a larger sun it is wider.
    let wide = sqrt(air.sun.w / REAL_SUN);
    let glare = sun_seen.glare * air.halo.a;
    colour += air.halo.rgb * (0.4 * exp(-far * 5.0) + 0.7 * exp(-far * 28.0 / wide) * glare);
    // So is that around the moon, from its edge outwards.
    let beside = max(length(to - air.moon.xyz) - air.moon.w, 0.0);
    colour += air.moon_glow.rgb * (0.35 * exp(-beside * 7.0) + 0.65 * exp(-beside * 40.0));
    // The ground goes over into the fog, and so does the sky, so that no far hill has an edge at the horizon.
    colour = sky_in_fog(to.y, air_alone, colour, values);
    // Below it there is ground that nobody has made yet. It is in the fog too.
    let below = smoothstep(0.0, 0.25, -to.y) * (1.0 - hidden_sky(to.y, values));
    return colour * (1.0 - 0.55 * below);
}

fn sun(to: vec3<f32>, pixel: f32) -> vec3<f32> {
    let radius = air.sun.w;
    let far = length(across(to, air.sun.xyz));
    if dot(to, air.sun.xyz) < 0.0 || far > radius + pixel {
        return vec3(0.0);
    }
    let covered = clamp((radius - far) / pixel + 0.5, 0.0, 1.0);
    let inside = min(far / radius, 1.0);
    let darker = 0.4 + 0.6 * sqrt(1.0 - inside * inside);
    let colour = air.sun_colour.rgb;
    let shines = max(SUN_SHINES / max(max(colour.r, colour.g), max(colour.b, 0.01)), 1.0);
    return colour * shines * covered * darker;
}

/// What the moon adds in one direction.
fn moon_at(to: vec3<f32>, pixel: f32) -> vec3<f32> {
    let radius = air.moon.w;
    let off = across(to, air.moon.xyz) / radius;
    let far = dot(off, off);
    if far >= 1.0 {
        return vec3(0.0);
    }
    // The way from the middle of the ball to the place on it that is seen.
    let facing = max(sqrt(1.0 - far), 1.0e-3);
    let place = off - air.moon.xyz * facing;
    let on_map = air.to_map * place;
    let where_on_map = vec2(
        0.5 + atan2(on_map.y, on_map.x) / (2.0 * PI),
        0.5 - asin(clamp(on_map.z, -1.0, 1.0)) / PI,
    );
    // So many pixels of the map are in one look, more at the edge, where the ball turns away.
    let pixels = pixel / f32(LOOKS) / radius * f32(textureDimensions(moon_map).x) / (2.0 * PI);
    let level = max(log2(pixels) - 0.5 * log2(max(facing, 0.05)), 0.0);
    let colour = textureSampleLevel(moon_map, moon_sampler, where_on_map, level).rgb;
    // The dust of the moon throws much light back to where it comes from, so a full moon is as bright at
    // its edge as in its middle. That is the law of Lommel and Seeliger. It makes the edge of a thin moon
    // twice as bright, and as such a moon gives less light, that is divided away again.
    let height_of_sun = max(dot(place, air.to_sun.xyz), 0.0);
    let thin = 0.5 + 0.5 * dot(air.moon.xyz, air.to_sun.xyz);
    let light = 2.0 * height_of_sun / (height_of_sun + facing) / (1.0 + thin);
    return colour * (air.lit.rgb * light + air.dark.rgb);
}

fn moon(to: vec3<f32>, right: vec3<f32>, down: vec3<f32>, pixel: f32) -> vec3<f32> {
    if dot(to, air.moon.xyz) < 0.0 || length(across(to, air.moon.xyz)) > air.moon.w + pixel {
        return vec3(0.0);
    }
    var sum = vec3(0.0);
    for (var x = 0; x < LOOKS; x++) {
        for (var y = 0; y < LOOKS; y++) {
            let part = (vec2(f32(x), f32(y)) + 0.5) / f32(LOOKS) - 0.5;
            sum += moon_at(to + right * part.x + down * part.y, pixel);
        }
    }
    return sum / f32(LOOKS * LOOKS) * MOON_SHINES;
}

/// What the Milky Way adds in one direction.
fn milky_way(to: vec3<f32>, pixel: f32) -> vec3<f32> {
    if air.milky_way.g <= 0.0 || to.y <= 0.0 {
        return vec3(0.0);
    }
    let on_map = air.to_milky_way * to;
    let where_on_map = vec2(
        0.5 - atan2(on_map.y, on_map.x) / (2.0 * PI),
        0.5 - asin(clamp(on_map.z, -1.0, 1.0)) / PI,
    );
    let level = max(log2(pixel * f32(textureDimensions(milky_way_map).y) / PI), 0.0);
    let colour = textureSampleLevel(milky_way_map, milky_way_sampler, where_on_map, level).rgb;
    // Low light goes a longer way through the air.
    let way = 1.0 / (to.y + 0.025 * exp(-11.0 * to.y)) - 1.0;
    // The moon is in front of it.
    let beside = select(1.0, clamp((length(across(to, air.moon.xyz)) - air.moon.w) / pixel + 0.5, 0.0, 1.0), dot(to, air.moon.xyz) > 0.0);
    return air.milky_way.rgb * colour * pow(10.0, -0.4 * AIR * way) * beside;
}

/// A number from 0 to 1 that is another one in the pixels around.
fn grain(place: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(place, vec2(0.06711056, 0.00583715))));
}

@fragment
fn fragment(in: Corner) -> @location(0) vec4<f32> {
    let to = looks_to(in.position.xy);
    let right = looks_to(in.position.xy + vec2(1.0, 0.0)) - to;
    let down = looks_to(in.position.xy + vec2(0.0, 1.0)) - to;
    let pixel = length(down);
    // The earth is in front of what is below the horizon.
    let above = clamp(to.y / pixel + 0.5, 0.0, 1.0);
    let bodies = (sun(to, pixel) + moon(to, right, down, pixel)) * above * air.sun_colour.a;
    let behind = added_to_sky(milky_way(to, pixel), to.y, values);
    let colour = min(colour_of_air(to) + behind + bodies, vec3(BRIGHTEST));
    // A screen has 256 steps for each colour, which are seen as bands in a dark sky. Less than one step,
    // up or down, hides them. Red, green and blue do not go up in the same pixels.
    let step = max(vec3(1.0 / 12.92), 2.2 * pow(colour, vec3(0.545))) / 255.0;
    let place = in.position.xy;
    let grains = vec3(grain(place), grain(place + vec2(47.0, 17.0)), grain(place + vec2(13.0, 71.0)));
    return vec4(max(colour + step * (grains - 0.5), vec3(0.0)), 1.0);
}
