// SPDX-License-Identifier: GPL-3.0-only
//
// Turns a picture of light into one of numbers, and back. In between everything is drawn that one sees through.
//
// Fire can add light to the picture of numbers all the same. The alpha says how much of it there is, as `own_light.wesl` tells, so
// that much is taken out before the rest is turned, and it comes back after that. What came on top of the numbers from before says
// which colour it has. That is exact until smoke is drawn too, which has a colour of its own, and then the light is a little nearer
// to that.
//
// A lamp or a sign that hides what is behind it has a mark in the alpha too. It has a number like a wall all the same, and what is
// seen through before it mixes that number: only what the mark has grown by is fire.

import nvengine_wgpu_seam::{numbers::{to_light, to_number}, own_light::brightest};

@group(0) @binding(0) var picture: texture_2d<f32>;
/// The numbers from before, and in the alpha the mark of what shone by itself then.
@group(0) @binding(1) var before: texture_2d<f32>;

/// The largest number that the picture has. Above it there is only infinity, and nothing can be worked out with that.
const MOST: f32 = 65504.0;

struct Numbers {
    @location(0) picture: vec4<f32>,
    @location(1) before: vec4<f32>,
}

/// The part of a colour that shines by itself, when the brightest of its three has so much of that.
fn own_part(colour: vec3<f32>, alpha: f32) -> vec3<f32> {
    let own = max(alpha - 1.0, 0.0);
    return colour * min(own / max(brightest(colour), 1.0e-6), 1.0);
}

/// So bright is one flame. Where it is brighter there are several behind each other.
const ONE_FLAME: f32 = 0.7;
/// The hue that a fire gets at most in its heart, on the way from red, which is 0, to yellow, which is 1. Some places tint
/// everything a little green, and a yellow beyond this looks green there.
const HEART: f32 = 0.65;

/// Fire as it looks in the games where many flames are behind each other: their numbers together are more than a screen has, red
/// first and green after it, so orange gets yellow and then white. Every other hue stays, such as that of a green flame, and only
/// gets whiter. It is as bright as before.
fn with_a_heart(own: vec3<f32>) -> vec3<f32> {
    let bright = brightest(own);
    if bright <= ONE_FLAME {
        return own;
    }
    let together = to_number(own) * pow(bright / ONE_FLAME, 1.0 - 1.0 / 2.2);
    let cut = min(together, vec3(1.0));
    let least = min(together.r, min(together.g, together.b));
    let most = brightest(together);
    let low = min(least, 1.0);
    let high = min(most, 1.0);
    var seen = low + (together - least) * ((high - low) / max(most - least, 1.0e-6));
    if own.r >= own.g && own.g >= own.b {
        seen.g = max(seen.g, min(cut.g, low + HEART * (high - low)));
    }
    return to_light(seen) * (bright / to_light(vec3(high)).r);
}

fn read(position: vec4<f32>) -> vec4<f32> {
    let seen = textureLoad(picture, vec2<i32>(position.xy), 0);
    return vec4(clamp(seen.rgb, vec3(0.0), vec3(MOST)), seen.a);
}

@fragment
fn to_numbers(@builtin(position) position: vec4<f32>) -> Numbers {
    let seen = read(position);
    let number = to_number(seen.rgb);
    let glows = max(seen.a - 1.0, 0.0);
    // The mark as a number from 0 to 1. Not even a very small one becomes 0.
    let mark = select(0.0, max(glows / (1.0 + glows), STEP), glows > 0.0);
    return Numbers(vec4(number, seen.a), vec4(number, mark));
}

/// From one number of the picture from before to the next one.
const STEP: f32 = 1.0 / 255.0;

@fragment
fn to_light_again(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let seen = read(position);
    let was = textureLoad(before, vec2<i32>(position.xy), 0);
    // The largest mark that is stored as this one. With a smaller one a part of the lamp would be fire.
    let most = select(0.0, was.a + 0.5 * STEP, was.a > 0.0);
    let glowed = most / max(1.0 - most, 1.0e-3);
    let fire = own_part(max(seen.rgb - was.rgb, vec3(0.0)), seen.a - glowed);
    return vec4(to_light(seen.rgb - fire) + with_a_heart(fire), seen.a);
}
