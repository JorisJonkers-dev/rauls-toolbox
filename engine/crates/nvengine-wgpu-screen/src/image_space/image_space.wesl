// SPDX-License-Identifier: GPL-3.0-only
//
// The colours of a place. All of it is done in the numbers of the screen, because those are what a file has and what the game
// worked with: claim C13 of `specs/weather/image-spaces.md`, a hypothesis. What is brighter than white has a number above 1.

import nvengine_wgpu_seam::{numbers::{to_light, to_number}, own_light::{is_a_light, is_of_lamps}};

struct Colours {
    tint: vec4<f32>,
    fade: vec4<f32>,
    saturation: f32,
    contrast: f32,
    contrast_middle: f32,
    brightness: f32,
    /// 1 when fire and lamps keep their own colour, also in their light, otherwise 0.
    lights: f32,
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var<uniform> colours: Colours;

/// How bright each colour is to an eye. Together they are 1.
const TO_AN_EYE: vec3<f32> = vec3(0.2126, 0.7152, 0.0722);

/// The largest number that the picture has. Above it there is only infinity, and nothing can be worked out with that.
const MOST: f32 = 65504.0;

/// With so much more colour of its own all of a flame has that. Below it goes over, so that there is no edge.
const MORE: f32 = 0.05;

/// How much colour there is, from 0 for a grey to 1.
fn strength(colour: vec3<f32>) -> f32 {
    let most = max(max(colour.r, colour.g), colour.b);
    let least = min(min(colour.r, colour.g), colour.b);
    return (most - least) / max(most, 1e-6);
}

/// The colour with at least so much strength. Half of the way from a cold tint to a warm flame is a grey, and no flame gets that.
fn as_strong(colour: vec3<f32>, least: f32) -> vec3<f32> {
    let most = max(max(colour.r, colour.g), colour.b);
    return most - (most - colour) * max(least / max(strength(colour), 1e-3), 1.0);
}

@fragment
fn fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let seen = textureLoad(picture, vec2<i32>(position.xy), 0);
    var colour = to_number(max(min(seen.rgb, vec3(MOST)), vec3(0.0)));
    // The saturation leaves this as it is.
    let brightness = dot(colour, TO_AN_EYE);
    // Its own colour, only as dark as the tint makes everything. It counts where the place leaves less colour than that. A warm day
    // leaves more: it takes the blue sky behind a flame out of it, and without that the flame would be pink.
    let own = colour * mix(1.0, dot(colours.tint.rgb, TO_AN_EYE), colours.tint.a);
    colour = mix(vec3(brightness), colour, colours.saturation);
    colour = mix(colour, brightness * colours.tint.rgb, colours.tint.a);
    let left = strength(colour);
    let share = colours.lights * max(is_a_light(seen), is_of_lamps(seen)) * smoothstep(0.0, MORE, strength(own) - left);
    if share > 0.0 {
        colour = as_strong(mix(colour, own, share), left);
    }
    colour *= colours.brightness;
    colour = (colour - colours.contrast_middle) * colours.contrast + colours.contrast_middle;
    colour = mix(colour, colours.fade.rgb, colours.fade.a);
    // Nothing is see-through, and nobody after this pass asks for the lamps.
    return vec4(min(to_light(max(colour, vec3(0.0))), vec3(MOST)), max(seen.a, 1.0));
}
