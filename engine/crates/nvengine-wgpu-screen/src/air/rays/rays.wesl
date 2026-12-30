// SPDX-License-Identifier: GPL-3.0-only
//
// God rays, in four passes. The names are those of `RayNumbers` in `draw.rs`. A place of the picture goes from 0 to 1 to the
// right and down, and a length is in heights of the picture.
//
// 1. `sky`: where the sky is seen, in a small picture. White is free, and black is a hill, a roof or a tree.
// 2. `coarse`: from each place to the sun in long steps: how much of the glow on that way is free.
// 3. `fine`: the same between two of those steps.
// 4. `shine`: the free part of the glow comes on top of the picture, and where nothing of it is free the air is darker.

import nvengine_wgpu_seam::sun::seen::Seen;

struct Rays {
    height: vec4<f32>,
    colour: vec3<f32>,
    strength: f32,
    sun: vec2<f32>,
    aspect: f32,
    corner: vec2<f32>,
    size: vec2<f32>,
    to_small: vec2<f32>,
    drawn: vec2<f32>,
}

@group(0) @binding(0) var<uniform> rays: Rays;
@group(0) @binding(1) var depths: texture_depth_2d;
@group(0) @binding(2) var depths_of_samples: texture_depth_multisampled_2d;
/// What the pass before has drawn.
@group(0) @binding(3) var before: texture_2d<f32>;
@group(0) @binding(4) var smooth_sampler: sampler;
@group(0) @binding(5) var free: texture_2d<f32>;
@group(0) @binding(6) var picture: texture_2d<f32>;
@group(0) @binding(7) var<storage, read> sun: Seen;

/// So many pixels of the picture along each side are one of a small picture.
const SMALLER: i32 = 4;
/// How wide the glow around the sun is that is hidden or free.
const GLOW: f32 = 0.05;
/// So far from its middle the sun, as large as the sky draws it, and the air close to it are what is seen.
const DISC: f32 = 0.09;
/// How far the rays go.
const REACH: f32 = 0.6;
/// The steps on the way to the sun. Each is so much of the one before, so they are close together at the sun, where the glow is.
const LONG_STEPS: i32 = 18;
const SHORT_STEPS: i32 = 8;
const NEARER: f32 = 0.78;
/// How much of the air's light is taken away where no glow is free.
const SHADE: f32 = 1.0;
/// How much a ray adds of what is behind it, and of its own colour.
const LIGHT: f32 = 7.0;
const VEIL: f32 = 0.32;

struct Corner {
    @builtin(position) position: vec4<f32>,
    @location(0) place: vec2<f32>,
    /// How much of the glow is free around the sun.
    @location(1) @interpolate(flat) share: f32,
}

/// One of the three corners of a triangle that covers the whole picture.
fn corner(number: u32, share: f32) -> Corner {
    let place = vec2(f32((number << 1u) & 2u), f32(number & 2u));
    return Corner(vec4(place.x * 2.0 - 1.0, 1.0 - place.y * 2.0, 0.0, 1.0), place, share);
}

@vertex
fn whole(@builtin(vertex_index) number: u32) -> Corner {
    return corner(number, 0.0);
}

/// A light must be above the horizon to be free, also where there is no land that hides it.
fn is_above(place: vec2<f32>) -> f32 {
    return step(0.0, dot(rays.height.xyz, vec3(place, 1.0)));
}

/// Where the depth is of one of the pixels that are one of the small picture. The depths have fewer pixels than the picture while
/// the world is drawn smaller than it, and they begin at the same corner.
fn deep(position: vec4<f32>, number: i32) -> vec2<i32> {
    let pixel = vec2<i32>(position.xy) * SMALLER + vec2(number % SMALLER, number / SMALLER);
    let inside = min(vec2<f32>(pixel) + 0.5, rays.size - 0.5);
    return vec2<i32>(rays.corner + inside * rays.drawn);
}

@fragment
fn sky(in: Corner) -> @location(0) f32 {
    var count = 0.0;
    for (var pixel = 0; pixel < SMALLER * SMALLER; pixel++) {
        // Nothing is farther away than 0.
        let depth = textureLoad(depths, deep(in.position, pixel), 0);
        count += select(0.0, 1.0, depth <= 0.0);
    }
    return count / f32(SMALLER * SMALLER) * is_above(in.place / rays.to_small);
}

/// The same with several depths for each pixel. Each pixel gives another one of them, so that all of 2, 4 or 8 count alike.
@fragment
fn sky_of_samples(in: Corner) -> @location(0) f32 {
    let samples = i32(textureNumSamples(depths_of_samples));
    var count = 0.0;
    for (var pixel = 0; pixel < SMALLER * SMALLER; pixel++) {
        let sample = (pixel + pixel / SMALLER * 2) % samples;
        let depth = textureLoad(depths_of_samples, deep(in.position, pixel), sample);
        count += select(0.0, 1.0, depth <= 0.0);
    }
    return count / f32(SMALLER * SMALLER) * is_above(in.place / rays.to_small);
}

/// How far a way over the picture is.
fn far(way: vec2<f32>) -> f32 {
    return length(way * vec2(rays.aspect, 1.0));
}

/// What a small picture has at a place. Outside of it is what its edge has.
fn at(small: texture_2d<f32>, place: vec2<f32>) -> f32 {
    return textureSampleLevel(small, smooth_sampler, clamp(place, vec2(0.0), vec2(1.0)) * rays.to_small, 0.0).r;
}

@fragment
fn coarse(in: Corner) -> @location(0) f32 {
    let way = in.place / rays.to_small - rays.sun;
    var part = 1.0;
    var seen = 0.0;
    var all = 0.0;
    for (var number = 0; number < LONG_STEPS; number++) {
        // A step is as long as the way that is left, so a far one counts more.
        let glow = part * exp(-far(way) * part / GLOW);
        seen += glow * at(before, rays.sun + way * part);
        all += glow;
        part *= NEARER;
    }
    return seen / max(all, 1.0e-6);
}

@fragment
fn fine(in: Corner) -> @location(0) f32 {
    let way = in.place / rays.to_small - rays.sun;
    var seen = 0.0;
    for (var number = 0; number < SHORT_STEPS; number++) {
        seen += at(before, rays.sun + way * pow(NEARER, f32(number) / f32(SHORT_STEPS)));
    }
    return seen / f32(SHORT_STEPS);
}

/// How much of the glow is free, of the part above the horizon. The horizon itself throws no rays, however low the sun is.
///
/// The share is the same for the whole picture, so it is worked out once for each corner and not for each pixel.
@vertex
fn whole_with_share(@builtin(vertex_index) number: u32) -> Corner {
    let size = vec2<i32>(textureDimensions(free));
    var seen = 0.0;
    var all = 0.0;
    for (var ring = 1; ring <= 6; ring++) {
        let radius = f32(ring) * 0.4 * GLOW;
        let bright = radius * exp(-radius / GLOW);
        for (var side = 0; side < 12; side++) {
            let angle = (f32(side) + 0.5 * f32(ring % 2)) * 0.5235988;
            let place = rays.sun + vec2(cos(angle) / rays.aspect, sin(angle)) * radius;
            let pixel = min(vec2<i32>(clamp(place, vec2(0.0), vec2(1.0)) * rays.to_small * vec2<f32>(size)), size - 1);
            let middle = (vec2<f32>(pixel) + 0.5) / vec2<f32>(size) / rays.to_small;
            let glow = bright * is_above(middle);
            seen += glow * textureLoad(free, pixel, 0).r;
            all += glow;
        }
    }
    return corner(number, seen / max(all, 1.0e-6));
}

@fragment
fn shine(in: Corner) -> @location(0) vec4<f32> {
    let was = textureLoad(picture, vec2<i32>(in.position.xy), 0);
    let place = (in.position.xy - rays.corner) / rays.size;
    let way = far(place - rays.sun);
    // The sun is no point. So close to it only what is in front of this very place counts.
    let seen = mix(at(free, place), at(before, place), smoothstep(0.0, DISC, way));
    // Where nothing is in front of the sun there are no rays.
    let hidden = smoothstep(0.02, 0.35, 1.0 - in.share);
    // An eye that sees nothing of the sun has no rays, as it has no glare.
    let near = exp(-way / REACH) * hidden * rays.strength * sun.glare;
    let shade = 1.0 - SHADE * (1.0 - seen) * in.share * near;
    let ray = smoothstep(0.25, 1.0, seen) * near;
    // Light in the air makes what is behind it brighter, and only a little paler.
    let light = rays.colour * (was.rgb * LIGHT + VEIL) * ray;
    let colour = was.rgb * shade;
    return vec4(colour + light * (1.0 - clamp(colour, vec3(0.0), vec3(1.0))), was.a);
}
