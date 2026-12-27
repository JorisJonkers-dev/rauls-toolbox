// SPDX-License-Identifier: GPL-3.0-only
//
// The colours of a place. All of it is done in the numbers of the screen, because those are what a file has and what the game
// worked with: claim C13 of `specs/weather/image-spaces.md`, a hypothesis. What is brighter than white has a number above 1.

struct Colours {
    tint: vec4<f32>,
    fade: vec4<f32>,
    saturation: f32,
    contrast: f32,
    contrast_middle: f32,
    brightness: f32,
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var<uniform> colours: Colours;

/// How bright each colour is to an eye. Together they are 1.
const TO_AN_EYE: vec3<f32> = vec3(0.2126, 0.7152, 0.0722);

/// The largest number that the picture has. Above it there is only infinity, and nothing can be worked out with that.
const MOST: f32 = 65504.0;

/// From light to the numbers of a screen, and back.
fn to_number(light: vec3<f32>) -> vec3<f32> {
    let dark = light * 12.92;
    let bright = 1.055 * pow(light, vec3(1.0 / 2.4)) - 0.055;
    return select(bright, dark, light <= vec3(0.0031308));
}

fn to_light(number: vec3<f32>) -> vec3<f32> {
    let dark = number / 12.92;
    let bright = pow((number + 0.055) / 1.055, vec3(2.4));
    return select(bright, dark, number <= vec3(0.04045));
}

@fragment
fn fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let seen = textureLoad(picture, vec2<i32>(position.xy), 0);
    var colour = to_number(max(min(seen.rgb, vec3(MOST)), vec3(0.0)));
    // The saturation leaves this as it is.
    let brightness = dot(colour, TO_AN_EYE);
    colour = mix(vec3(brightness), colour, colours.saturation);
    colour = mix(colour, brightness * colours.tint.rgb, colours.tint.a);
    colour *= colours.brightness;
    colour = (colour - colours.contrast_middle) * colours.contrast + colours.contrast_middle;
    colour = mix(colour, colours.fade.rgb, colours.fade.a);
    return vec4(min(to_light(max(colour, vec3(0.0))), vec3(MOST)), seen.a);
}
