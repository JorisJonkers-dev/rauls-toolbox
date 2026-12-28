// SPDX-License-Identifier: GPL-3.0-only
//
// How much of a pixel shines by itself: fire, sparks, and what glows.
//
// The picture of the scene has an alpha of 1 everywhere, which nobody sees. What shines by itself adds to it how bright that is. So
// a pass after it knows how much of a pixel is the flame, and how much is a wall in the light of the flame. Only a camera that keeps
// what is brighter than white has room for a number above 1.

import nvengine_wgpu_seam::{mixture::mixture::mixed, numbers::to_number, place::ViewValues};

/// How bright the brightest of the three colours is.
fn brightest(colour: vec3<f32>) -> f32 {
    return max(colour.r, max(colour.g, colour.b));
}

/// What a surface adds to the alpha of the picture for the light that it gives by itself. Without `ViewValues::adds_light` nobody
/// asks for it.
fn mark(light: vec3<f32>, values: ViewValues) -> f32 {
    return select(0.0, brightest(light), values.wind.w != 0.0);
}

/// What a material gives back that only adds light of its own to what is behind it, with the mixture `own_light::ADDED`.
///
/// In the games the number of a flame is added to the number behind it `[hypothesis]`, and no mark is needed for that. With
/// `ViewValues::adds_light` it is light that is added, as in the real world, and `turn.wesl` knows it by its mark.
fn added(light: vec3<f32>, alpha: f32, values: ViewValues) -> vec4<f32> {
    @if(BY_NUMBERS) {
        if values.wind.w == 0.0 {
            return vec4(mixed(light) * alpha, 0.0);
        }
    }
    return vec4(light * alpha, brightest(light) * alpha);
}

/// What a material gives back that is mixed by the factors of its file, with `own_light::mixture`: its colour, and in the alpha how
/// much it hides of what is behind it. As much goes from the mark. What only adds to the picture hides nothing, whatever it gives back.
fn hiding(light: vec3<f32>, alpha: f32) -> vec4<f32> {
    let colour = mixed(light);
    @if(HIDES_BY_COLOUR)
    return vec4(colour, 1.0 - min(brightest(colour), 1.0));
    @elif(HIDES_ALL)
    return vec4(colour, 1.0);
    @else
    return vec4(colour, alpha);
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
