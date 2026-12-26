// SPDX-License-Identifier: GPL-3.0-only
//
// What all water has in common, seen from above and from in it.

import bevy_pbr::render::mesh_view_bindings::{lights, view};

/// One layer of waves.
struct Wave {
    /// Where it goes to, east and south.
    to: vec2<f32>,
    /// How many pictures of the noise there are on one metre.
    pictures: f32,
    /// How much it lifts the surface, in metres.
    height: f32,
    /// How far it has gone, as a part of the picture, and how far its small waves have.
    gone: vec2<f32>,
    /// Nothing. A wave is two vectors long in `waves.rs`.
    free: vec2<f32>,
}

/// The look of a kind of water. The order is that of `numbers.rs`.
struct Water {
    /// The colour where it is shallow, and how much it hides.
    shallow: vec4<f32>,
    /// The colour where it is deep, and how narrow the light of the sun on it is.
    deep: vec4<f32>,
    /// By what the mirror image is multiplied, and how strong it is.
    mirror: vec4<f32>,
    /// Seen from above: from where to where the water gets thicker, how thick it is there, and how much more it mirrors when it is
    /// seen from the side.
    above: vec4<f32>,
    /// The same three for somebody who is in it. The last one is free.
    below: vec4<f32>,
    waves: array<Wave, 3>,
}

/// How the surface lies in one pixel.
struct Ruffle {
    /// How much it rises to the east and to the south.
    slope: vec2<f32>,
    /// The mean square of how much the waves rise that are too small for a pixel.
    unseen: f32,
}

const PI: f32 = 3.14159265;
/// After so many metres of water it hides as much as its record says. It has to be nothing at the shore, or the water would have
/// an edge there.
const CLEAR: f32 = 0.35;
/// The deepest water that makes a difference, in metres. Where there is no ground at all, it is that deep.
const DEEPEST: f32 = 1.0e3;
/// The small waves on each layer: so many times shorter, so high beside it, and turned so far from its way, as sine and cosine.
/// The first is `SMALLER` in `waves.rs` too.
const SMALLER: f32 = 3.7;
const LOWER: f32 = 0.2;
const ASIDE: vec2<f32> = vec2(0.565, 0.825);

/// How far the water is on its way from shallow to deep, from 0 to 1, when one looks through so many metres of it. It gets there
/// slowly, because a line would be seen around the deep water otherwise.
fn depth_of(fog: vec4<f32>, way: f32) -> f32 {
    let part = clamp((way - fog.x) / max(fog.y - fog.x, 1.0e-3), 0.0, 1.0);
    return part * (2.0 - part);
}

/// How much of what is behind so many metres of water is hidden, from 0 to 1.
fn hides(opacity: f32, fog: vec4<f32>, way: f32) -> f32 {
    let murky = opacity * (1.0 - exp(-way / CLEAR));
    let foggy = fog.z * depth_of(fog, way);
    return 1.0 - (1.0 - murky) * (1.0 - foggy);
}

/// The light that a level sheet gives back that gives back all of it.
fn light_on_level(around: vec3<f32>) -> vec3<f32> {
    var light = around;
    for (var i = 0u; i < lights.n_directional_lights; i++) {
        let one = &lights.directional_lights[i];
        light += (*one).color.rgb * max((*one).direction_to_light.y, 0.0) / PI;
    }
    return light * view.exposure;
}

/// The colour of the water around somebody who is in it, in one direction. It is brighter where the light comes from.
fn around_in_water(water: Water, to: vec3<f32>, around: vec3<f32>) -> vec3<f32> {
    return water.deep.rgb * light_on_level(around) * (1.0 + 0.5 * to.y);
}

/// The surface at a place, east and south. The last two are how far it is to the next pixel, to the right and down.
fn ruffle(
    water: Water,
    noise: texture_2d<f32>,
    noise_sampler: sampler,
    place: vec2<f32>,
    right: vec2<f32>,
    down: vec2<f32>,
) -> Ruffle {
    var sum = Ruffle(vec2(0.0), 0.0);
    for (var i = 0; i < 3; i++) {
        let wave = water.waves[i];
        let one = layer(wave, noise, noise_sampler, place, right, down);
        sum = Ruffle(sum.slope + one.slope, sum.unseen + one.unseen);
        // A picture of the game has its own small waves.
        @if(HEIGHTS)
        continue;
        // On every other layer the small ones go to the other side.
        let aside = vec2(select(ASIDE.x, -ASIDE.x, i == 1), ASIDE.y);
        let to = vec2(
            wave.to.x * aside.y - wave.to.y * aside.x,
            wave.to.x * aside.x + wave.to.y * aside.y,
        );
        let small = Wave(to, wave.pictures * SMALLER, wave.height * LOWER, wave.gone.yy, vec2(0.0));
        let other = layer(small, noise, noise_sampler, place, right, down);
        sum = Ruffle(sum.slope + other.slope, sum.unseen + other.unseen);
    }
    return sum;
}

/// One layer alone.
fn layer(
    wave: Wave,
    noise: texture_2d<f32>,
    noise_sampler: sampler,
    place: vec2<f32>,
    right: vec2<f32>,
    down: vec2<f32>,
) -> Ruffle {
    // The picture lies along the way of the waves.
    let turn = mat2x2(wave.to.x, -wave.to.y, wave.to.y, wave.to.x) * wave.pictures;
    let at = turn * place - vec2(wave.gone.x, 0.0);
    let steep = wave.height * wave.pictures;
    @if(HEIGHTS) {
        // The picture has nothing but heights, from 0 to 1, so the slope is what is between two of its pixels.
        let pixel = 1.0 / vec2<f32>(textureDimensions(noise));
        let here = textureSampleGrad(noise, noise_sampler, at, turn * right, turn * down).r;
        let along = textureSampleGrad(noise, noise_sampler, at + vec2(pixel.x, 0.0), turn * right, turn * down).r;
        let across = textureSampleGrad(noise, noise_sampler, at + vec2(0.0, pixel.y), turn * right, turn * down).r;
        let rises = 2.0 * steep * (vec2(along, across) - here) / pixel;
        return Ruffle(to_world(rises, wave.to), 0.0);
    }
    @else {
        let point = textureSampleGrad(noise, noise_sampler, at, turn * right, turn * down);
        let unseen = max(point.a - dot(point.xy, point.xy), 0.0) * steep * steep;
        return Ruffle(to_world(point.xy * steep, wave.to), unseen);
    }
}

/// What rises along and across a way, to the east and to the south.
fn to_world(rises: vec2<f32>, to: vec2<f32>) -> vec2<f32> {
    return vec2(rises.x * to.x - rises.y * to.y, rises.x * to.y + rises.y * to.x);
}
