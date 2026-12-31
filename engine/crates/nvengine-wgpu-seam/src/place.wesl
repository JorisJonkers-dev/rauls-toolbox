// SPDX-License-Identifier: GPL-3.0-only
//
// What every material of a place does with the colour of a pixel, so that the light around and the fog are the same on all
// of them. A material imports it as `nvengine_wgpu_seam::place` and has the values among its bindings:
//
//     @group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> values: ViewValues;

import bevy_pbr::render::mesh_view_bindings::view;
import nvengine_wgpu_seam::{fog::{added_behind, behind, fog_curve, fog_of_bright_sky, fog_of_sky}, numbers::shown};

/// How much of the light of each colour an eye sees.
const TO_AN_EYE: vec3<f32> = vec3(0.2126, 0.7152, 0.0722);

/// The values of a view. The order is that of `ViewValues::numbers` in `view.rs`.
struct ViewValues {
    /// The light from all sides by colour, and the time in seconds.
    around: vec4<f32>,
    /// The colour of the fog, and its power.
    fog: vec4<f32>,
    /// Where the fog begins, where it is thickest, past where nothing is drawn, and whether there is fog: 1 or 0.
    fog_range: vec4<f32>,
    /// Where the wind blows to, east and south, as long as it is strong. The third says how the lights are added to that around:
    /// `Sunlight` of `view.rs`. The last one is 0 when what shines adds its number, 1 when it adds light, and 2 when surfaces also say
    /// how much of their hue is that of lamps: `own_light.wesl`.
    wind: vec4<f32>,
    /// The square of near cells: its west, north, east and south side. It has no size when there is none.
    near: vec4<f32>,
    /// What moved things in the last picture: its time, and where the wind blew to, east and south. `movement::corners` has
    /// what a material does with them. The last one is 1 when smoke gets thinner where it touches something: `mixture/soft.wesl`.
    before: vec4<f32>,
    /// What the clouds spread over the sky of the light of the sun: what a level white surface gives back of it under the open sky.
    /// `clouds.wesl` says how much of it comes to a place. The last one is free.
    above: vec4<f32>,
    /// How wet the ground is under the open sky, from 0 to 1, and how much of the light of the fog what is wet mirrors, so that it is
    /// never brighter than the sky: `wet.wesl`. The other two are free.
    weather: vec4<f32>,
    /// Between which depths light in the air appears before the eye, or 0 when it is there everywhere: `beams.wesl`.
    beams: vec4<f32>,
}

/// What a material knows of a pixel.
struct Pixel {
    /// Its colour with the light that the material worked out itself, such as that of the sun and of lamps. This and the next one
    /// are powers of numbers: `numbers.wesl`.
    colour: vec3<f32>,
    /// How much of the light around it gives back, by colour. It is 0 where that light is in the colour already.
    gives_back: vec3<f32>,
    /// Where it is in the world.
    place: vec3<f32>,
    /// How much of the hue of its light is that of lamps, from 0 to 1. It is 0 for a white lamp, which has none.
    hue: f32,
}

/// The colour of a pixel with light on it, as it is seen from the camera: with the light around too, and behind the fog.
fn in_place(pixel: Pixel, camera: vec3<f32>, values: ViewValues) -> vec3<f32> {
    return behind_fog(before_fog(pixel, values), pixel.place, camera, values);
}

/// The same without the fog, for a part that is added to what is behind it or multiplied with it.
///
/// A lamp that takes light away takes it from the light around too, and never more than there is.
fn before_fog(pixel: Pixel, values: ViewValues) -> vec3<f32> {
    let around = values.around.rgb * view.exposure * pixel.gives_back;
    return shown(max(pixel.colour + around, vec3(0.0)));
}

/// The light that comes from a place, as it is seen from the camera. What has its own light, or none on it, goes here at once.
fn behind_fog(colour: vec3<f32>, place: vec3<f32>, camera: vec3<f32>, values: ViewValues) -> vec3<f32> {
    if values.fog_range.w == 0.0 {
        return colour;
    }
    return behind(colour, values.fog.rgb, fog_before(place, camera, values));
}

/// The same for light that is added to what is behind it. That has its fog already, so this brings none.
fn added_behind_fog(light: vec3<f32>, place: vec3<f32>, camera: vec3<f32>, values: ViewValues) -> vec3<f32> {
    if values.fog_range.w == 0.0 {
        return light;
    }
    let share = fog_before(place, camera, values);
    @if(BY_NUMBERS) {
        // The number is added to that of the picture, so it gets less by the share.
        if values.wind.w == 0.0 {
            return behind(light, vec3(0.0), share);
        }
    }
    return added_behind(light, values.fog.rgb, share);
}

/// The same for what is multiplied with what is behind it. It goes to white, so in the thickest fog it changes nothing.
fn multiplied_behind_fog(part: vec3<f32>, place: vec3<f32>, camera: vec3<f32>, values: ViewValues) -> vec3<f32> {
    if values.fog_range.w == 0.0 {
        return part;
    }
    return behind(part, vec3(1.0), fog_before(place, camera, values));
}

/// How much of the fog is before a place, from 0 to 1.
fn fog_before(place: vec3<f32>, camera: vec3<f32>, values: ViewValues) -> f32 {
    let range = values.fog_range;
    let away = distance(place, camera);
    // Past the end nothing is seen, however thin the fog is there.
    return select(fog_curve(away, range.x, range.y, values.fog.w), 1.0, away >= range.z);
}

/// How much of the sky in one direction the fog hides, from 0 to 1. `up` is the sine of its angle with the horizon.
fn hidden_sky(up: f32, values: ViewValues) -> f32 {
    let range = values.fog_range;
    if range.w == 0.0 {
        return 0.0;
    }
    return fog_of_sky(up, range.x, range.y, values.fog.w);
}

/// What is seen of light that is added to the sky in one direction, such as that of a star.
fn added_to_sky(light: vec3<f32>, up: f32, values: ViewValues) -> vec3<f32> {
    return added_behind(light, values.fog.rgb, hidden_sky(up, values));
}

/// The sky in one direction with the fog before it. `air` is the sky without what the sun and the moon add to it, and `all` is with
/// it. `up` is the sine of the angle with the horizon, where nothing is left but the fog.
fn sky_in_fog(up: f32, air: vec3<f32>, all: vec3<f32>, values: ViewValues) -> vec3<f32> {
    let range = values.fog_range;
    if range.w == 0.0 {
        return all;
    }
    let fog = values.fog.rgb;
    let bright = max(dot(all, TO_AN_EYE), 1.0e-6);
    // Below the horizon there is ground, and none of it is brighter than the fog that it is in.
    let darker = select(0.0, saturate(1.0 - dot(fog, TO_AN_EYE) / bright), up >= 0.0);
    let even = fog_of_bright_sky(up, range.x, range.y, values.fog.w);
    let share = mix(fog_of_sky(up, range.x, range.y, values.fog.w), even, darker);
    // What shines is brighter than the air around it, so it is seen through more fog.
    let twice = even * even;
    return behind(all, fog, mix(twice * twice, share, saturate(dot(air, TO_AN_EYE) / bright)));
}
