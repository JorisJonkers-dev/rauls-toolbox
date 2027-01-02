// SPDX-License-Identifier: GPL-3.0-only
//
// The flares of the lens, drawn before the tone curve, in light. A spot that is brighter than white brightens the
// pixels on the line through it and the middle of the picture, as a flare of a lens does.

struct Lens {
    grain: f32,
    fringes: f32,
    corners: f32,
    flares: f32,
    frame: u32,
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var<uniform> lens: Lens;

/// The largest number that the picture has. Above it there is only infinity, and nothing can be worked out with that.
const MOST: f32 = 65504.0;

/// From which brightness on a spot throws a flare, where 1 is the white of a screen.
const BRIGHT: f32 = 1.0;

@fragment
fn fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(picture));
    let middle = size * 0.5;
    let here = position.xy;
    var colour = min(textureLoad(picture, vec2<i32>(here), 0), vec4(MOST));

    if lens.flares > 0.0 {
        var flare = vec3(0.0);
        // A few steps along the line from here through the middle to the other side.
        for (var i = 1; i <= 4; i++) {
            let at = middle + (middle - here) * (f32(i) * 0.25);
            let spot = textureLoad(picture, vec2<i32>(at), 0).rgb;
            let bright = max(max(spot.r, spot.g), spot.b) - BRIGHT;
            flare += max(spot, vec3(0.0)) * max(bright, 0.0) * 0.1;
        }
        colour = vec4(colour.rgb + flare * lens.flares, colour.a);
    }

    return colour;
}
