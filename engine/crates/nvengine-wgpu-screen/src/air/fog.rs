// SPDX-License-Identifier: GPL-3.0-only

//! Light that is seen in dust and fog.
//!
//! Bevy does the work: from the camera it goes through a box of fog, and at each step asks the shadows of the sun whether that
//! place is lit. This has the boxes, and puts what Bevy needs on the camera and on the light while the setting is on.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, Update};
use bevy::color::{Color, LinearRgba};
use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::{Has, With};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res};
use bevy::ecs::world::Ref;
use bevy::light::{DirectionalLight, FogVolume, VolumetricFog, VolumetricLight};
use bevy::math::Vec3;
use bevy::pbr::VolumetricFogPlugin;
use bevy::render::RenderApp;
use bevy::transform::components::Transform;
use nvengine_render::Scene;
use nvengine_settings::Settings;
use nvengine_wgpu_seam::{PartSystems, SceneCamera};

/// The name under which Bevy times its pass.
pub const PASS: &str = "volumetric_lighting";

/// How much of the light goes on in about its old direction. So a beam is brightest when one looks toward the sun, and it is
/// still seen from the side.
const AHEAD: f32 = 0.55;

/// How many times as bright as in the real world a beam is. A real one is seen well only because the eye gets used to a dark room.
const BRIGHTER: f32 = 8.0;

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

/// Adds Bevy's fog and the system.
pub fn add(app: &mut App) {
    // Without a renderer nothing is drawn, and Bevy's part cannot be there.
    if app.get_sub_app(RenderApp).is_some() && !app.is_plugin_added::<VolumetricFogPlugin>() {
        app.add_plugins(VolumetricFogPlugin);
    }
    app.add_systems(Update, light.in_set(PartSystems));
}

type Lights<'w, 's> = Query<'w, 's, (Entity, &'static DirectionalLight, Has<VolumetricLight>)>;

/// Lights the boxes, or takes everything of this off again.
fn light(
    mut commands: Commands<'_, '_>,
    settings: Res<'_, Settings>,
    scene: Res<'_, Scene>,
    cameras: Query<'_, '_, (Entity, Has<VolumetricFog>), With<SceneCamera>>,
    lights: Lights<'_, '_>,
    boxes: Query<'_, '_, (Entity, Ref<'_, FogBox>, Has<FogVolume>)>,
) {
    let has_sky = scene.frame().sky.is_some();
    // Fog that nothing lights is only dark, and without its shadows a light does not say where a beam ends.
    let is_lit = lights.iter().any(|(_, light, _)| light.shadow_maps_enabled);
    let steps = super::steps(&settings).filter(|_| has_sky && is_lit && !boxes.is_empty());
    let longest = boxes.iter().map(|(_, fog, _)| fog.size.length());
    let fog = steps.map(|step_count| through(step_count, longest.fold(0.0, f32::max)));
    for (camera, has_fog) in &cameras {
        if let Some(fog) = fog {
            commands.entity(camera).insert(fog);
        } else if has_fog {
            commands.entity(camera).remove::<VolumetricFog>();
        }
    }
    for (entity, light, is_marked) in &lights {
        let is_meant = fog.is_some() && light.shadow_maps_enabled;
        if is_meant && !is_marked {
            commands.entity(entity).insert(VolumetricLight);
        } else if !is_meant && is_marked {
            commands.entity(entity).remove::<VolumetricLight>();
        }
    }
    for (entity, there, is_volume) in &boxes {
        if fog.is_none() {
            if is_volume {
                commands.entity(entity).remove::<FogVolume>();
            }
        } else if !is_volume || there.is_changed() {
            commands.entity(entity).insert(volume(&there));
        }
    }
}

/// How the camera goes through the boxes, of which the longest way through one is known.
#[allow(clippy::cast_precision_loss, reason = "there are few steps")]
fn through(step_count: u32, longest: f32) -> VolumetricFog {
    VolumetricFog {
        step_count,
        // Each pixel begins somewhere else within about one step. Else all of them have their steps in the same places, and the
        // edge of a beam looks like a stair. A usual way is half of the longest one, and more than its step is grain.
        jitter: longest / 2.0 / step_count as f32,
        // Only the sun or the moon lights the fog.
        ambient_intensity: 0.0,
        ..VolumetricFog::default()
    }
}

/// The box as Bevy has it.
fn volume(fog: &FogBox) -> (FogVolume, Transform) {
    let [red, green, blue] = fog.colour.to_array();
    let volume = FogVolume {
        fog_color: Color::from(LinearRgba::rgb(red, green, blue)),
        density_factor: fog.density,
        absorption: 0.0,
        scattering: 1.0,
        scattering_asymmetry: AHEAD,
        light_intensity: BRIGHTER,
        ..FogVolume::default()
    };
    (
        volume,
        Transform::from_translation(fog.place).with_scale(fog.size),
    )
}
