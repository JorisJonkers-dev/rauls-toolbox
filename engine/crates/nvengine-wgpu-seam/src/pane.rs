// SPDX-License-Identifier: GPL-3.0-only

//! A pane before the camera that shows the [normals](crate::normals) or the [movement](crate::movement) as colours.
//!
//! It is for tests, and for whoever builds a part with one of the two and wants to look at it. No program for players has it.
//!
//! The camera has to draw its colours as they are, without a tone of its own. That of [`alone`](crate::alone) and that of the
//! backend do so.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use bevy::app::{App, Plugin, Update};
use bevy::asset::{Asset, Assets, Handle, RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::{NoFrustumCulling, Visibility};
use bevy::ecs::component::Component;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_changed;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::material::AlphaMode;
use bevy::math::{Vec2, Vec3, Vec4};
use bevy::mesh::{Mesh, Mesh3d, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin, MeshMaterial3d};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, CompareFunction, DepthBiasState, RenderPipelineDescriptor,
    SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;

use crate::{CameraNeeds, PartSystems};

/// What the pane shows. As soon as it is one of the two, the camera is asked for it, and that stays so.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
// state: presentation
pub enum Shows {
    /// The pane is not there.
    #[default]
    Nothing,
    /// The normals. East is red, up is green and south is blue. The sky, which has none, is grey.
    Normals,
    /// The movement. To the right is red and down is green, and what stands still has half of both. The number is the movement
    /// that is as bright as it gets.
    Movement(f32),
}

impl Shows {
    /// The normal that a pixel of the pane shows, to about a hundredth.
    #[must_use]
    pub fn normal(pixel: [u8; 4]) -> Vec3 {
        let [red, green, blue, _] = pixel.map(from_colour);
        Vec3::new(red, green, blue)
    }

    /// The movement that a pixel of the pane shows, to about a two hundredth of the largest one.
    #[must_use]
    pub fn movement(most: f32, pixel: [u8; 4]) -> Vec2 {
        let [red, green, ..] = pixel.map(from_colour);
        Vec2::new(red, green) * most
    }
}

/// From a number of a pixel to one from -1 to 1.
fn from_colour(number: u8) -> f32 {
    f32::from(number) / 127.5 - 1.0
}

/// Adds the pane. It shows nothing until somebody says what.
#[derive(Debug, Clone, Copy, Default)]
pub struct PanePlugin;

impl Plugin for PanePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "pane.wesl");
        app.init_resource::<Shows>()
            .add_plugins(MaterialPlugin::<Pane>::default())
            .add_systems(
                Update,
                show.in_set(PartSystems).run_if(resource_changed::<Shows>),
            );
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct Pane {
    #[uniform(0)]
    reach: Vec4,
}

impl Material for Pane {
    fn vertex_shader() -> ShaderRef {
        "embedded://nvengine_wgpu_seam/pane.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_wgpu_seam/pane.wesl".into()
    }

    /// It is drawn after all that is in the two pictures, and is in none of them.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Over everything else that one can see through. The order goes by the distance, and nothing is this much closer.
    fn depth_bias(&self) -> f32 {
        1.0e7
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let corner = Mesh::ATTRIBUTE_POSITION.at_shader_location(0);
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[corner])?];
        let form = FORM.load(std::sync::atomic::Ordering::Relaxed);
        let defs: &[&str] = match form {
            1 => &["TRIAL_PLAIN"],
            2 => &["TRIAL_NO_INDEX"],
            3 => &["TRIAL_PLAIN", "TRIAL_NO_INDEX"],
            4 => &["TRIAL_MIDDLE"],
            _ => &[],
        };
        for name in defs {
            descriptor.vertex.shader_defs.push((*name).into());
            if let Some(fragment) = &mut descriptor.fragment {
                fragment.shader_defs.push((*name).into());
            }
        }
        if let Some(depth) = &mut descriptor.depth_stencil {
            depth.depth_compare = Some(CompareFunction::Always);
            depth.bias = DepthBiasState::default();
        }
        Ok(())
    }
}

/// Only for a trial: marks the material as changed each time.
pub static ALWAYS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// Only for a trial: which form of the pane is drawn.
pub static FORM: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The mark of the pane.
#[derive(Component)]
// state: presentation
struct IsPane;

fn show(
    mut commands: Commands<'_, '_>,
    shows: Res<'_, Shows>,
    mut needs: ResMut<'_, CameraNeeds>,
    mut panes: Query<'_, '_, (&MeshMaterial3d<Pane>, &mut Visibility), With<IsPane>>,
    mut meshes: ResMut<'_, Assets<Mesh>>,
    mut materials: ResMut<'_, Assets<Pane>>,
) {
    let reach = match *shows {
        Shows::Nothing => {
            for (_, mut visibility) in &mut panes {
                *visibility = Visibility::Hidden;
            }
            return;
        }
        Shows::Normals => {
            needs.normals = true;
            0.0
        }
        Shows::Movement(most) => {
            needs.movement = true;
            most
        }
    };
    let reach = Vec4::splat(reach);
    if let Some((material, mut visibility)) = panes.iter_mut().next() {
        *visibility = Visibility::Visible;
        let same = materials
            .get(&material.0)
            .is_some_and(|pane| pane.reach == reach);
        if (!same || ALWAYS.load(std::sync::atomic::Ordering::Relaxed))
            && let Some(mut pane) = materials.get_mut(&material.0)
        {
            pane.reach = reach;
        }
        return;
    }
    let mesh: Handle<Mesh> = meshes.add(whole());
    commands.spawn((
        IsPane,
        Mesh3d(mesh),
        MeshMaterial3d(materials.add(Pane { reach })),
        NoFrustumCulling,
    ));
}

/// A triangle that covers the whole picture, in places of the picture.
fn whole() -> Mesh {
    let corners = vec![[-1.0, -1.0, 0.0], [3.0, -1.0, 0.0], [-1.0, 3.0, 0.0]];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
}
