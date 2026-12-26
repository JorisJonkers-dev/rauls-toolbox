// SPDX-License-Identifier: GPL-3.0-only
//
// What all water has in common, seen from above and from in it.

import bevy_pbr::render::mesh_view_bindings::{lights, view};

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
}

const PI: f32 = 3.14159265;
/// After so many metres of water it hides as much as its record says. It has to be nothing at the shore, or the water would have
/// an edge there.
const CLEAR: f32 = 0.35;
/// The deepest water that makes a difference, in metres. Where there is no ground at all, it is that deep.
const DEEPEST: f32 = 1.0e3;

/// How far the water is on its way from shallow to deep, from 0 to 1, when one looks through so many metres of it.
fn depth_of(fog: vec4<f32>, way: f32) -> f32 {
    return clamp((way - fog.x) / max(fog.y - fog.x, 1.0e-3), 0.0, 1.0);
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
