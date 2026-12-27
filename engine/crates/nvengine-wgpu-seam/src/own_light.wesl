// SPDX-License-Identifier: GPL-3.0-only
//
// How much of a pixel shines by itself: fire, sparks, and what glows.
//
// The picture of the scene has an alpha of 1 everywhere, which nobody sees. What shines by itself adds to it how bright that is. So
// a pass after it knows how much of a pixel is the flame, and how much is a wall in the light of the flame. Only a camera that keeps
// what is brighter than white has room for a number above 1.

import nvengine_wgpu_seam::numbers::to_number;

/// How bright the brightest of the three colours is.
fn brightest(colour: vec3<f32>) -> f32 {
    return max(colour.r, max(colour.g, colour.b));
}

/// What a material gives back that only adds light of its own to what is behind it, with the mixture `own_light::ADDED`.
fn added(light: vec3<f32>) -> vec4<f32> {
    return vec4(light, brightest(light));
}

/// How much of a pixel of the finished scene is fire or a lamp, from 0 to 1.
///
/// It is the share of what shines by itself in the light of the pixel. A faint beam of light in the dust belongs to the air of the
/// place and is none of the two, but nothing in a file tells it from a flame: both have the same block, mixture and fade. So how
/// bright it is decides, and a strong beam keeps some of its colour. The bounds are numbers of the screen and a choice of this
/// engine.
fn is_a_light(seen: vec4<f32>) -> f32 {
    let own = max(seen.a - 1.0, 0.0);
    let share = saturate(own / max(brightest(seen.rgb), 1e-6));
    return share * smoothstep(0.25, 0.5, to_number(vec3(own)).r);
}
