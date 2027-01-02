// SPDX-License-Identifier: GPL-3.0-only
//
// What a lens does to the picture after the tone curve, on the colours that are seen: a fine grain, coloured fringes
// at the edges, and dark corners. The flares are drawn before the tone curve, in `flares.wesl`.
//
// The grain is another one in every frame and in every pixel, and its mean is nothing, so that the picture keeps its
// brightness. The fringes push red outwards and blue inwards from the middle, as a cheap lens does. The corners get
// darker by the square of the way from the middle.

struct Lens {
    grain: f32,
    fringes: f32,
    corners: f32,
    flares: f32,
    frame: u32,
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var<uniform> lens: Lens;

/// A number from 0 to 1 that is another one in the pixels around. The formula is from Jorge Jimenez, "Next
/// Generation Post Processing in Call of Duty: Advanced Warfare", SIGGRAPH 2014, where it is called interleaved
/// gradient noise. `turned` is the cosine and the sine of the angle of the frame: the frame turns the pattern by
/// the golden angle, so that no two frames within 64 are near each other, and the grain of a frame is not the grain
/// of the one after it, nor of the one after that.
fn noise(place: vec2<f32>, turned: vec2<f32>) -> f32 {
    let rotated = vec2(
        place.x * turned.x - place.y * turned.y,
        place.x * turned.y + place.y * turned.x,
    );
    return fract(52.9829189 * fract(dot(rotated, vec2(0.06711056, 0.00583715))));
}

@fragment
fn fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(picture));
    let middle = size * 0.5;
    let here = position.xy;
    // The way from the middle, from 0 there to 1 at the corners.
    let from_middle = (here - middle) / middle;
    let way = length(from_middle) * 0.70710678;
    var colour = textureLoad(picture, vec2<i32>(here), 0);

    // The fringes: red is read from further out, blue from further in.
    if lens.fringes > 0.0 {
        let shift = from_middle * lens.fringes * 0.02;
        let red_at = vec2<i32>(here + shift * size);
        let blue_at = vec2<i32>(here - shift * size);
        let red = textureLoad(picture, clamp(red_at, vec2<i32>(0), vec2<i32>(size) - 1), 0).r;
        let blue = textureLoad(picture, clamp(blue_at, vec2<i32>(0), vec2<i32>(size) - 1), 0).b;
        colour = vec4(red, colour.g, blue, colour.a);
    }

    // The corners: darker by the square of the way from the middle.
    if lens.corners > 0.0 {
        let dark = 1.0 - lens.corners * way * way * 0.6;
        colour = vec4(colour.rgb * dark, colour.a);
    }

    // The grain: another number in every pixel and every frame, with a mean of nothing. It is worked in the colours
    // that are seen: its strength is the colour and the room left to white, so black stays black and white stays
    // white, and the mean of a dark, a middle and a light grey stays the same, for the grain is as often above as
    // below and nothing is cut off.
    if lens.grain > 0.0 {
        let angle = f32(lens.frame) * 2.39996323;
        let turned = vec2(cos(angle), sin(angle));
        let grains = vec3(
            noise(here, turned),
            noise(here + vec2(23.0, 5.0), turned),
            noise(here + vec2(61.0, 37.0), turned),
        );
        let centered = grains * 2.0 - vec3(1.0);
        let seen = clamp(colour.rgb, vec3(0.0), vec3(1.0));
        let room = seen * (vec3(1.0) - seen);
        colour = vec4(colour.rgb + centered * room * (lens.grain * 0.16), colour.a);
    }

    return colour;
}
