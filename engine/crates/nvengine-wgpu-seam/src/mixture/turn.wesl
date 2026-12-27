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
/// The numbers from before, without what shone by itself then.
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
    return Numbers(vec4(number + own, seen.a), vec4(number, 1.0));
}

@fragment
fn to_light_again(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let seen = read(position);
    let number = textureLoad(before, vec2<i32>(position.xy), 0).rgb;
    let own = own_part(max(seen.rgb - number, vec3(0.0)), seen.a);
    return vec4(to_light(seen.rgb - own) + own, seen.a);
}
