// SPDX-License-Identifier: GPL-3.0-only
//
// The light that comes down from clouds. Thick clouds take a part of the light of the sun and spread it over the whole sky: `above` of
// `ViewValues` is what level ground gets of it. It comes from above, so an underside gets nothing.
//
// Nobody knows here where a roof is. But where the sun does not reach a place, something large may stand over it. So this light comes
// only as far as the sun does, with a wide and soft edge: a room under a roof stays as dark as it is without clouds, and the shadow of a
// post or of somebody gets weak.

import bevy_pbr::render::{
    mesh_view_bindings::lights, mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    shadow_sampling::sample_shadow_map_hardware, shadows::{get_cascade_index, world_to_directional_light_local},
};
import bevy_render::maths::orthonormalize;

/// How far around a place it is looked whether the sun comes there, in metres. A person is much smaller than that, and a room larger.
const WIDE: f32 = 1.5;
/// So far off the surface, in metres, because ground is not as level as it is taken for here.
const OFF: f32 = 0.15;
/// From one look to the next one it turns by this angle and goes outward, as the seeds of a sunflower stand. So any number of looks
/// covers the circle evenly.
const TURN: f32 = 2.399963;

/// A place on a surface, and what it needs to know of the sky.
struct Under {
    place: vec3<f32>,
    /// The side of the surface itself, without its bumps.
    side: vec3<f32>,
    /// How far ahead of the camera it is, as Bevy has it: below 0.
    view_z: f32,
    has_shadows: bool,
    /// In so many spots around it it is looked for the sun.
    looks: u32,
}

/// How much of the light from above comes to a surface that faces this way, from 0 to 1.
fn from_above(under: Under, facing: vec3<f32>) -> f32 {
    return (0.5 + 0.5 * facing.y) * open_to_the_sun(under);
}

/// In how much of the ground around the sun shines, from 0 to 1. The light of a scene that throws shadows is one.
fn open_to_the_sun(under: Under) -> f32 {
    if !under.has_shadows || lights.n_directional_lights == 0u {
        return 1.0;
    }
    let sun = &lights.directional_lights[0];
    let which = get_cascade_index(0u, under.view_z);
    if ((*sun).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) == 0u || which >= (*sun).num_cascades {
        return 1.0;
    }
    let off = under.side * (OFF + (*sun).shadow_normal_bias * (*sun).cascades[which].texel_size);
    let middle = world_to_directional_light_local(0u, which, vec4(under.place + off, 1.0));
    if middle.w == 0.0 {
        return 1.0;
    }
    // The map of the sun has no perspective. So a way along the surface is the same way on the map everywhere.
    let along = orthonormalize(under.side);
    let turned = (*sun).cascades[which].clip_from_world;
    let on_map = vec3(0.5, -0.5, 1.0) * WIDE;
    let one = (turned * vec4(along[0], 0.0)).xyz * on_map;
    let other = (turned * vec4(along[1], 0.0)).xyz * on_map;
    let map = i32((*sun).depth_texture_base_index + which);
    var open = 0.0;
    for (var look = 0u; look < under.looks; look++) {
        let out = sqrt((f32(look) + 0.5) / f32(under.looks));
        let angle = f32(look) * TURN;
        let at = middle.xyz + (one * cos(angle) + other * sin(angle)) * out;
        open += sample_shadow_map_hardware(saturate(at.xy), at.z, map);
    }
    return open / f32(under.looks);
}
