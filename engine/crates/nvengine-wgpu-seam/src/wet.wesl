// SPDX-License-Identifier: GPL-3.0-only
//
// What rain makes of a surface: `nvengine_wgpu_seam::wet`. Water fills what is rough, so stone gets darker and shines, and it stands
// in the hollows, where it is a mirror. The games have nothing like it, and how much of each is a choice of this engine.

import bevy_pbr::render::{
    mesh_view_bindings::view,
    pbr_functions::calculate_F0,
    pbr_lighting::{EnvBRDFApprox, F_AB},
    pbr_types::PbrInput,
};
import nvengine_wgpu_seam::{numbers::{POWER, by_power}, place::{Pixel, ViewValues}};

/// So much of its number a wet surface keeps: asphalt, earth and concrete, which soak it up, and metal and paint, which do not.
const ROUGH_KEEPS: f32 = 0.55;
const SMOOTH_KEEPS: f32 = 0.8;
/// How rough the water is for the light of a lamp, where it is only a film and where it stands, and how strongly it mirrors one.
const ROUGH: f32 = 0.3;
const FLAT: f32 = 0.08;
const MIRRORS: f32 = 0.354;
/// What water mirrors of what comes from straight above. The rest follows from the angle.
const FROM_ABOVE: f32 = 0.02;
/// So much of a film is on the ridges, when the hollows have all of it.
const ON_RIDGES: f32 = 0.3;
/// However flat one looks, a film mirrors no more than this part of what is behind it, because no two grains of stone lie the same way,
/// and standing water no more than that, because it is never quite still.
const FILM_AT_MOST: f32 = 0.3;
const WATER_AT_MOST: f32 = 0.6;
/// Houses and hills are as bright as a grey of this number in the light around.
const THINGS: f32 = 0.45;
/// Water runs off where the ground leans by more than 26 degrees, and stands where it leans by less than 11.
const RUNS: f32 = 0.9;
const STANDS: f32 = 0.98;
/// How far above a point its own surface can be. The solid shape of a thing is not quite what is drawn.
const ABOVE: f32 = 0.4;

/// Puts so much water on a surface, from 0 to 1, and says how much of it one does not see, because the water mirrors something there: by
/// the angle, as the formula of Schlick has it for water. Nothing is wet from below, and no water stays on a wall. The colour of the
/// surface has to be a power already.
fn wetted(surface: ptr<function, PbrInput>, wet: f32) -> f32 {
    let level = (*surface).world_normal;
    let share = wet * smoothstep(-0.3, 0.0, level.y);
    if share <= 0.0 {
        return 0.0;
    }
    let rough = (*surface).material.perceptual_roughness;
    let keeps = mix(1.0, mix(SMOOTH_KEEPS, ROUGH_KEEPS, smoothstep(0.35, 0.7, rough)), share);
    let colour = (*surface).material.base_color;
    (*surface).material.base_color = vec4(colour.rgb * pow(keeps, POWER), colour.a);

    let lies = wet * smoothstep(0.6, 0.9, level.y);
    if lies <= 0.0 {
        return 0.0;
    }
    // It runs off the sides of a crack or a bump, and stands in the hollows.
    let is_flat = smoothstep(RUNS, STANDS, level.y) * smoothstep(0.75, 0.97, dot((*surface).N, level));
    let stands = is_flat * hollow((*surface).world_position.xz);
    (*surface).material.perceptual_roughness = mix(rough, mix(ROUGH, FLAT, stands), lies);
    (*surface).material.reflectance = max((*surface).material.reflectance, vec3(MIRRORS * lies));
    // Water lies flatter than what is below it.
    (*surface).N = normalize(mix((*surface).N, level, lies * mix(0.5, 1.0, stands)));
    let facing = saturate(dot((*surface).N, (*surface).V));
    let mirrors = mix(FROM_ABOVE, 1.0, pow(1.0 - facing, 5.0));
    return lies * mix(ON_RIDGES * min(mirrors, FILM_AT_MOST), min(mirrors, WATER_AT_MOST), stands);
}

/// The same pixel, of which water hides so much with what it mirrors. `wetted` says how much that is.
///
/// The water has no colour of its own. Straight up there is only sky to mirror, and at the horizon only houses and hills, so the share of
/// the sky is the sine of the height at which one looks into it. The sky has the colour of the fog, as at the horizon. A bright fog before
/// a dark sky would make milk of the water, so that is never brighter than the mean of the sky, and the things are never brighter than
/// that. The light around can be, so what `lit` lets a glossy surface mirror of it goes.
fn mirrors_the_sky(pixel: Pixel, surface: PbrInput, part: f32, values: ViewValues) -> Pixel {
    if part <= 0.0 || values.fog_range.w == 0.0 {
        return pixel;
    }
    let material = surface.material;
    let gloss = calculate_F0(material.base_color.rgb, material.metallic, material.reflectance);
    let facing = max(dot(surface.N, surface.V), 0.0001);
    let around = EnvBRDFApprox(gloss, F_AB(material.perceptual_roughness, facing)) * saturate(dot(gloss, vec3(16.5)));
    let gives_back = max(pixel.gives_back - around * surface.diffuse_occlusion, vec3(0.0));
    let sky = by_power(values.fog.rgb * values.weather.y);
    let things = min(values.around.rgb * view.exposure * pow(THINGS, POWER), sky);
    // Level water mirrors what is as far over the horizon as one looks down.
    return Pixel(mix(pixel.colour, mix(things, sky, facing), part), gives_back * (1.0 - part), pixel.place, pixel.hue * (1.0 - part));
}

/// Where water stands on level ground, from 0 to 1: in the hollows of a land that nobody has made, with patches some metres wide.
fn hollow(place: vec2<f32>) -> f32 {
    let height = 0.65 * waves(place * 0.42) + 0.35 * waves(place * 1.3 + 17.0);
    return smoothstep(0.58, 0.64, height);
}

/// Hills and hollows from 0 to 1 that never repeat, one for each step.
fn waves(place: vec2<f32>) -> f32 {
    let first = floor(place);
    let along = smoothstep(vec2(0.0), vec2(1.0), place - first);
    let corner = vec2<i32>(first);
    let north = mix(chance(corner), chance(corner + vec2(1, 0)), along.x);
    let south = mix(chance(corner + vec2(0, 1)), chance(corner + vec2(1, 1)), along.x);
    return mix(north, south, along.y);
}

/// A number from 0 to 1 for a corner, the same on every card, because only whole numbers are in it.
fn chance(corner: vec2<i32>) -> f32 {
    var bits = bitcast<vec2<u32>>(corner) * vec2(0x9e3779b9u, 0x85ebca6bu);
    var one = (bits.x ^ (bits.y >> 15u)) + bits.y;
    one = (one ^ (one >> 16u)) * 0x7feb352du;
    one = (one ^ (one >> 15u)) * 0x846ca68bu;
    return f32((one ^ (one >> 16u)) >> 8u) / 16777215.0;
}
