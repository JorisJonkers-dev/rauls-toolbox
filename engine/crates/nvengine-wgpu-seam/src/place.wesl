// SPDX-License-Identifier: GPL-3.0-only
//
// What every material of a place does with the colour of a pixel, so that the light around and the fog are the same on all
// of them. A material imports it as `nvengine_wgpu_seam::place` and has the values among its bindings:
//
//     @group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> values: ViewValues;

import bevy_pbr::render::mesh_view_bindings::view;
import nvengine_wgpu_seam::{fog::fog_curve, numbers::shown};

/// The values of a view. The order is that of `ViewValues::numbers` in `view.rs`.
struct ViewValues {
    /// The light from all sides by colour, and the time in seconds.
    around: vec4<f32>,
    /// The colour of the fog, and its power.
    fog: vec4<f32>,
    /// Where the fog begins, where it is thickest, past where nothing is drawn, and whether there is fog: 1 or 0.
    fog_range: vec4<f32>,
    /// Where the wind blows to, east and south, as long as it is strong. The third says how the light of the sun is added to
    /// that around: `Sunlight` of `view.rs`. The last one is free.
    wind: vec4<f32>,
    /// The square of near cells: its west, north, east and south side. It has no size when there is none.
    near: vec4<f32>,
    /// What moved things in the last picture: its time, and where the wind blew to, east and south. The last one is free.
    /// `movement::corners` has what a material does with it.
    before: vec4<f32>,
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
}

/// The colour of a pixel with light on it, as it is seen from the camera: with the light around too, and behind the fog.
///
/// A lamp that takes light away takes it from the light around too, and never more than there is.
fn in_place(pixel: Pixel, camera: vec3<f32>, values: ViewValues) -> vec3<f32> {
    let around = values.around.rgb * view.exposure * pixel.gives_back;
    return behind_fog(shown(max(pixel.colour + around, vec3(0.0))), pixel.place, camera, values);
}

/// The light that comes from a place, as it is seen from the camera. What has its own light, or none on it, goes here at once.
fn behind_fog(colour: vec3<f32>, place: vec3<f32>, camera: vec3<f32>, values: ViewValues) -> vec3<f32> {
    let range = values.fog_range;
    if range.w == 0.0 {
        return colour;
    }
    let away = distance(place, camera);
    // Past the end nothing is seen, however thin the fog is there.
    let share = select(fog_curve(away, range.x, range.y, values.fog.w), 1.0, away >= range.z);
    return mix(colour, values.fog.rgb, share);
}
