// SPDX-License-Identifier: GPL-3.0-only

//! Light that is seen in dust and fog.
//!
//! In front of the camera is a grid of cells, which are the longer the farther away they are. For each cell the graphics card works
//! out once in a frame how much light comes to the camera from all the fog up to the far end of the cell, with a few looks at the
//! shadows of the sun. Then a pixel of the picture needs a single look at the grid, in the cell where its wall is. So nearly all of
//! the work is the same for a small and for a large picture, and because no look depends on chance there is no grain.
//!
//! This way is published:
//!
//! - Wronski, "Volumetric Fog: Unified Compute Shader Based Solution to Atmospheric Scattering" (SIGGRAPH 2014), has the grid
//!   along the view, and the sum from cell to cell.
//! - Hillaire, "Physically Based and Unified Volumetric Rendering in Frostbite" (SIGGRAPH 2015), has the exact light of an even
//!   piece of fog, however long it is.
//!
//! Two things are different here. Both also mix a frame with those before it. This does not, so nothing is left behind when a door
//! opens or the sun moves on. And a cell knows only which part of the fog before its end is lit. How much fog there is a pixel
//! works out by itself, up to its own wall, so the grid may be rough and a bank of fog still ends where it ends.
//!
//! Three other ways were measured and are not here: steps for each pixel that all give the same share of the light; whole lit and
//! dark stretches of a ray, found by a pyramid of the shadows (Chen, Baran, Durand and Jarosz, "Real-Time Volumetric Shadows using
//! 1D Min-Max Mipmaps", 2011); and few steps that begin elsewhere in the pixels beside each other and are smoothed afterwards, as
//! with the masks of Wolfe, Morrical, Akenine-Moller and Ramamoorthi, "Spatiotemporal Blue Noise Masks" (2022), but with four fixed
//! places. The example `light_in_fog` has the scenes with which they were compared.
//!
//! In this file is what the camera gets. [`draw`] has the passes, and [`numbers`] what the shader has to know.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

mod draw;
mod numbers;

use bevy::app::{App, Update};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res};
use bevy::light::DirectionalLight;
use bevy::math::Vec3;
use nvengine_render::{Scene, SkyState};
use nvengine_settings::Settings;
use nvengine_wgpu_seam::{PartSystems, SceneCamera};

pub use draw::PASS;

/// How many times as bright as in the real world a beam of a low sun is. A real one is seen well only because the eye gets used to a
/// dark room.
///
/// It was chosen by eye. In a room with a little dust the wall in the beam is then about as bright as without the dust, and what
/// is painted on it can still be seen. With 8 the beam was the brightest thing in the room.
const BRIGHTER: f32 = 1.5;

/// A box full of dust or fog. Light is seen in it while the setting is on, and otherwise it is not there.
///
/// Whoever knows of dust or fog puts it on an entity of its own, changes it as it likes, and despawns that entity in the end.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
// state: presentation
pub struct FogBox {
    /// Its middle, in the world.
    pub place: Vec3,
    /// How long its sides are, in metres, to the east, up and to the south.
    pub size: Vec3,
    /// How thick it is.
    pub density: f32,
    /// The colour that it gives to white light. All light is linear.
    pub colour: Vec3,
}

/// How finely the light in the fog is worked out. The setting says it, unless this is a resource, which is for a measurement.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
// state: presentation
pub enum Fineness {
    /// A grid with so many cells to the right, down and ahead.
    Grid([u32; 3]),
    /// So many steps for each pixel instead. 1,024 of them are exact, and take many times as long as a frame may.
    Pixels(u32),
}

/// The boxes that the camera sees lit in this frame, and by which light. It has it only while there is something to see.
#[derive(Component, Debug, Clone, PartialEq)]
// state: presentation
pub struct LitFog {
    pub boxes: Vec<FogBox>,
    pub light: Entity,
    pub fineness: Fineness,
    /// How many times as bright as in the real world a beam is now.
    pub brighter: f32,
}

/// How many times as bright as in the real world a beam is in the light of this hour.
#[must_use]
pub fn brighter(sky: &SkyState) -> f32 {
    BRIGHTER * super::plainness(sky)
}

/// Adds the system and the passes.
pub fn add(app: &mut App) {
    app.add_systems(Update, light.in_set(PartSystems));
    draw::add(app);
}

/// Tells the camera which boxes are lit in this frame.
fn light(
    mut commands: Commands<'_, '_>,
    settings: Res<'_, Settings>,
    measured: Option<Res<'_, Fineness>>,
    scene: Res<'_, Scene>,
    cameras: Query<'_, '_, (Entity, Option<&LitFog>), With<SceneCamera>>,
    lights: Query<'_, '_, (Entity, &DirectionalLight)>,
    boxes: Query<'_, '_, &FogBox>,
) {
    let brighter = scene.frame().sky.as_deref().map(brighter);
    // Fog that nothing lights is only dark, and without its shadows a light does not say where a beam ends.
    let with_shadows = lights.iter().filter(|(_, light)| light.shadow_maps_enabled);
    let light = with_shadows.max_by(|(_, one), (_, other)| {
        let [one, other] = [one, other].map(|light| light.illuminance);
        one.total_cmp(&other)
    });
    let fineness = super::fineness(&settings).filter(|_| !boxes.is_empty());
    let lit = fineness.zip(brighter).zip(light);
    let lit = lit.map(|((fineness, brighter), (light, _))| LitFog {
        boxes: boxes.iter().copied().collect(),
        light,
        fineness: measured.map_or(fineness, |measured| *measured),
        brighter,
    });
    for (camera, before) in &cameras {
        if lit.as_ref() == before {
            continue;
        }
        match &lit {
            Some(lit) => commands.entity(camera).insert(lit.clone()),
            None => commands.entity(camera).remove::<LitFog>(),
        };
    }
}
