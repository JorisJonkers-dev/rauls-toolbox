// SPDX-License-Identifier: GPL-3.0-only
//
// The colour of the sky without what stands in it: no disc, no star and no cloud. The formula for the air is that of `sky.wesl` in
// nvengine-render-wgpu, so that the sky in the water is the sky over it.

import nvengine_wgpu_seam::place::{ViewValues, sky_in_fog};

/// The order is that of `SkyNumbers` in `sky.rs`.
struct Sky {
    overhead: vec4<f32>,
    horizon: vec4<f32>,
    /// With its strength.
    glow: vec4<f32>,
    above_glow: vec4<f32>,
    halo: vec4<f32>,
    /// The direction, and half of the width.
    sun: vec4<f32>,
    moon: vec4<f32>,
    /// With how bright its disc is.
    moon_glow: vec4<f32>,
}

/// Half of the width of the real sun, in radians.
const REAL_SUN: f32 = 0.00465;

/// The colour in one direction, which goes up or is level.
fn colour_of_sky(sky: Sky, to: vec3<f32>, values: ViewValues) -> vec3<f32> {
    let up = clamp(to.y, 0.0, 1.0);
    var colour = mix(sky.overhead.rgb, sky.horizon.rgb, pow(1.0 - up, 4.5));
    let air_alone = colour;
    if sky.sun.w == 0.0 {
        // A plain sky, or a dome, has nothing around a sun.
        return sky_in_fog(to.y, air_alone, air_alone, values);
    }
    let level = normalize(vec3(to.x, 1.0e-4, to.z));
    let sun = normalize(vec3(sky.sun.x, 1.0e-4, sky.sun.z));
    let near = 0.5 + 0.5 * dot(level, sun);
    colour = mix(colour, sky.above_glow.rgb, sky.glow.a * pow(near, 3.0) * exp(-up * 4.5));
    colour = mix(colour, sky.glow.rgb, sky.glow.a * pow(near, 5.0) * exp(-up * 13.0));
    let far = length(to - sky.sun.xyz);
    let wide = sqrt(sky.sun.w / REAL_SUN);
    colour += sky.halo.rgb * (0.4 * exp(-far * 5.0) + 0.7 * exp(-far * 28.0 / wide));
    let beside = max(length(to - sky.moon.xyz) - sky.moon.w, 0.0);
    colour += sky.moon_glow.rgb * (0.35 * exp(-beside * 7.0) + 0.65 * exp(-beside * 40.0));
    return sky_in_fog(to.y, air_alone, colour, values);
}
