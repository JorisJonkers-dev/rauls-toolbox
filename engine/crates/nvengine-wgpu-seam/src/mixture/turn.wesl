// SPDX-License-Identifier: GPL-3.0-only
//
// Turns a picture of light into one of numbers, and back. In between everything is drawn that one sees through.
//
// What shines by itself can add light to the picture of numbers all the same. The alpha says how much of it there is, as
// `own_light.wesl` tells, so that much is taken out before the rest is turned, and it comes back after that. What came on top of the
// numbers from before says which colour it has. That is exact until smoke is drawn too, which has a colour of its own, and then the
// light is a little nearer to that.

import nvengine_wgpu_seam::{numbers::{to_light, to_number}, own_light::brightest};

@group(0) @binding(0) var picture: texture_2d<f32>;
/// The numbers from before without what shone by itself then, and in the alpha how bright that was.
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
    // Here it is not known which colour it has, so it is that of the pixel.
    let own = own_part(seen.rgb, seen.a);
    let number = to_number(seen.rgb - own);
    let glows = max(seen.a - 1.0, 0.0);
    // How much shines already, as a number from 0 to 1.
    return Numbers(vec4(number + own, seen.a), vec4(number, glows / (1.0 + glows)));
}

@fragment
fn to_light_again(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let seen = read(position);
    let was = textureLoad(before, vec2<i32>(position.xy), 0);
    let own = own_part(max(seen.rgb - was.rgb, vec3(0.0)), seen.a);
    // What shone before was a sign or a lamp, and that is no fire.
    let glowed = was.a / max(1.0 - was.a, 1.0e-3);
    let fire = own * saturate(1.0 - glowed / max(seen.a - 1.0, 1.0e-6));
    return vec4(to_light(seen.rgb - own) + (own - fire) + with_a_heart(fire), seen.a);
}
