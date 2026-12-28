// SPDX-License-Identifier: GPL-3.0-only
//
// How much of a pixel shines by itself: fire, sparks, and what glows.
//
// The picture of the scene has an alpha of 1 everywhere, which nobody sees. What shines by itself adds to it how bright that is. So
// a pass after it knows how much of a pixel is the flame, and how much is a wall in the light of the flame. Only a camera that keeps
// what is brighter than white has room for a number above 1.
//
// The wall takes a little from the alpha for that, by how much of its hue it has from the flame. The same pass gives the alpha back.

import nvengine_wgpu_seam::{mixture::mixture::mixed, numbers::to_number, place::{Pixel, ViewValues, fog_before}};

/// How bright the brightest of the three colours is.
fn brightest(colour: vec3<f32>) -> f32 {
    return max(colour.r, max(colour.g, colour.b));
}

/// What a surface adds to the alpha of the picture for the light that it gives by itself. Without `ViewValues::adds_light` nobody
/// asks for it.
fn mark(light: vec3<f32>, values: ViewValues) -> f32 {
    return select(0.0, brightest(light), values.wind.w != 0.0);
}

/// So much a surface takes from the alpha at most. A flame before it loses as much of its mark, so it is little. The alpha still has 32
/// steps for it.
const OF_LAMPS: f32 = 0.015625;

/// How much of the hue of `all` is that of `lamps`. Both are numbers of the light on white, and `all` has that of the lamps in it.
fn hue_in(lamps: vec3<f32>, all: vec3<f32>) -> f32 {
    let least = min(lamps.r, min(lamps.g, lamps.b));
    return saturate((brightest(lamps) - least) / max(brightest(all), 1e-6));
}

/// What a surface that does not shine takes from the alpha of the picture for the lamps on it, as it is seen from the camera. What is
/// drawn over it with an alpha of its own, such as smoke, gives that part back by itself.
fn mark_of_lamps(pixel: Pixel, camera: vec3<f32>, values: ViewValues) -> f32 {
    if pixel.hue <= 0.0 {
        return 0.0;
    }
    var seen = pixel.hue;
    if values.fog_range.w != 0.0 {
        seen *= 1.0 - fog_before(pixel.place, camera, values);
    }
    return seen * OF_LAMPS;
}

/// How much of the hue of a pixel of the finished scene is that of the lamps on it, from 0 to 1.
fn is_of_lamps(seen: vec4<f32>) -> f32 {
    return saturate((1.0 - seen.a) / OF_LAMPS);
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
