// SPDX-License-Identifier: GPL-3.0-only
//
// The stars and the planets, each on a small square. The names are those of `StarNumbers` in `sky.rs`.

import bevy_pbr::render::mesh_view_bindings::view;
import nvengine_wgpu_seam::{own_light::brightest, place::{ViewValues, added_to_sky}};

struct Stars {
    from_stars: mat3x3<f32>,
    moon: vec4<f32>,
    /// The faintest that is seen, the contrast, the strength and the growth.
    light: vec4<f32>,
    planets: array<vec4<f32>, 5>,
    planet_colours: array<vec4<f32>, 5>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> stars: Stars;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var<storage, read> values: ViewValues;

/// How far the light of a star spreads in a picture of a thousand lines, in pixels. A star is a point, and
/// without this it would come and go between two pixels.
const SPREAD: f32 = 0.8;
/// Half of the side of a square, in spreads.
const SIDE: f32 = 3.5;
/// The most light in the middle of one, where 1 is white. With far more all of its square would be white, and a
/// planet would look like a small moon with a hard edge.
const MOST: f32 = 1.6;
/// How many magnitudes the air takes away from a star that is straight up.
const AIR: f32 = 0.2;

struct Corner {
    @builtin(position) position: vec4<f32>,
    /// In spreads from the middle.
    @location(0) place: vec2<f32>,
    @location(1) @interpolate(flat) light: vec3<f32>,
}

/// The air lifts what is low, by half a degree at the horizon. The formula is the one of the almanac
/// (Saemundsson 1986), which the sun, the moon and the planets went through already.
fn lifted(direction: vec3<f32>) -> vec3<f32> {
    let height = degrees(asin(clamp(direction.y, -1.0, 1.0)));
    if height < -1.0 {
        return direction;
    }
    let lift = max(1.02 / 60.0 / tan(radians(height + 10.3 / (height + 5.11))), 0.0);
    let raised = radians(height + lift);
    let flat = max(length(direction.xz), 1.0e-6);
    return vec3(direction.xz * cos(raised) / flat, sin(raised)).xzy;
}

@vertex
fn vertex(
    @location(0) star: vec3<f32>,
    @location(1) corner: vec2<f32>,
    @location(2) colour_and_magnitude: vec4<f32>,
) -> Corner {
    var direction = lifted(stars.from_stars * star);
    var colour = colour_and_magnitude.rgb;
    var magnitude = colour_and_magnitude.a;
    if star.x > 1.5 {
        let planet = u32(star.x - 1.5);
        direction = stars.planets[planet].xyz;
        magnitude = stars.planets[planet].w;
        colour = stars.planet_colours[planet].rgb;
    }
    // Low light goes a longer way through the air.
    let up = max(direction.y, 0.0);
    magnitude += AIR * (1.0 / (up + 0.025 * exp(-11.0 * up)) - 1.0);
    let light = stars.light.z * (pow(10.0, 0.4 * stars.light.y * (stars.light.x - magnitude)) - 1.0);
    let apart = direction - stars.moon.xyz;
    let behind_moon = dot(apart, apart) < stars.moon.w * stars.moon.w;
    var out: Corner;
    if light <= 0.0 || direction.y <= 0.0 || behind_moon {
        // All four corners are in one place, so nothing is drawn.
        out.position = vec4(0.0, 0.0, 0.0, 1.0);
        return out;
    }
    let size = view.main_pass_viewport.zw;
    // A bright one is larger, because a screen has nothing that is brighter than white.
    let larger = 1.0 + stars.light.w * log2(1.0 + light);
    let spread = SPREAD * max(size.y / 1000.0, 1.0) * larger;
    // It is infinitely far away, so only its direction counts, and its depth is 0.
    let seen = view.view_from_world * vec4(direction, 0.0);
    var clip = view.clip_from_view * vec4(seen.xyz, 0.0);
    clip.x += corner.x * SIDE * spread * 2.0 / size.x * clip.w;
    clip.y += corner.y * SIDE * spread * 2.0 / size.y * clip.w;
    out.position = vec4(clip.xy, 0.0, clip.w);
    out.place = corner * SIDE;
    out.light = added_to_sky(colour * min(light, MOST), direction.y, values);
    return out;
}

@fragment
fn fragment(in: Corner) -> @location(0) vec4<f32> {
    // It ends before the edge of the square, which would be seen around a bright one.
    let light = exp(-0.5 * dot(in.place, in.place)) - exp(-0.5 * SIDE * SIDE);
    let own = in.light * max(light, 0.0);
    return vec4(own, brightest(own));
}
