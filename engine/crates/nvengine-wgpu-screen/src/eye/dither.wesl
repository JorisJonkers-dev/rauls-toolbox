// SPDX-License-Identifier: GPL-3.0-only
//
// The last step before the screen. A screen has 256 steps for each colour, and the picture is finer. What lies between two
// steps becomes one of them here, the upper one in so many pixels as it is close to it. So the eye sees the middle, and a
// slow change of colour has no edge. The pattern stands still.
//
// What is on a step already stays there in every pixel.

@group(0) @binding(0) var picture: texture_2d<f32>;

const STEPS: f32 = 255.0;
/// So close to a step a colour is on it. The picture has its numbers with eleven bits, which is a little less exact.
const ON_IT: f32 = 0.1;

/// A number from 0 to 1 that is another one in the pixels around. The formula is from Jorge Jimenez, "Next Generation Post
/// Processing in Call of Duty: Advanced Warfare", SIGGRAPH 2014, where it is called interleaved gradient noise.
fn grain(place: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(place, vec2(0.06711056, 0.00583715))));
}

fn to_screen(light: vec3<f32>) -> vec3<f32> {
    return select(1.055 * pow(light, vec3(1.0 / 2.4)) - 0.055, light * 12.92, light <= vec3(0.0031308));
}

fn to_light(screen: vec3<f32>) -> vec3<f32> {
    return select(pow((screen + 0.055) / 1.055, vec3(2.4)), screen / 12.92, screen <= vec3(0.04045));
}

@fragment
fn fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let colour = textureLoad(picture, vec2<i32>(position.xy), 0);
    let place = position.xy;
    // Red, green and blue do not go up in the same pixels, and neither do they where the sky has its own grain.
    let grains = vec3(
        grain(place + vec2(23.0, 5.0)),
        grain(place + vec2(61.0, 37.0)),
        grain(place + vec2(7.0, 89.0)),
    );
    let step = to_screen(clamp(colour.rgb, vec3(0.0), vec3(1.0))) * STEPS;
    let on_step = floor(step + mix(vec3(ON_IT), vec3(1.0 - ON_IT), grains));
    return vec4(to_light(min(on_step, vec3(STEPS)) / STEPS), colour.a);
}
