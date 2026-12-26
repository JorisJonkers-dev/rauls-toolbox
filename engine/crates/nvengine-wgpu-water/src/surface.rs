// SPDX-License-Identifier: GPL-3.0-only

//! The surface of each water.
//!
//! It is a flat sheet. All that moves on it is in the shader, so that a sheet as large as a cell costs the same as a small one.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::BTreeMap;

use bevy::asset::{Asset, Assets, Handle};
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Commands, Res, ResMut};
use bevy::ecs::world::{FromWorld, World};
use bevy::material::AlphaMode;
use bevy::math::{Vec2, Vec3};
use bevy::mesh::{Mesh, Mesh3d, MeshVertexBufferLayoutRef};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MeshMaterial3d};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy::shape::Plane3d;
use bevy::transform::components::Transform;
use nvengine_render::Scene;
use nvengine_render::place::{Shared, WaterId, WaterLook, WaterState, WaterSurface};
use nvengine_wgpu_seam::ViewBuffer;

use crate::numbers;

/// The surface of one kind of water.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct SurfaceMaterial {
    #[storage(0, read_only)]
    view: Handle<ShaderBuffer>,
    #[storage(1, read_only)]
    water: Handle<ShaderBuffer>,
}

impl Material for SurfaceMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_wgpu_water/surface.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    /// The picture of the depths has to show what is below.
    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // It is seen from below too.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// The water that is drawn.
#[derive(Resource)]
// state: presentation
pub struct Waters {
    drawn: BTreeMap<WaterId, (Entity, Shared<WaterLook>)>,
    kinds: Vec<Kind>,
    /// A sheet of one metre by one.
    sheet: Handle<Mesh>,
}

/// What all water with the same look has in common.
struct Kind {
    look: Shared<WaterLook>,
    material: Handle<SurfaceMaterial>,
}

impl FromWorld for Waters {
    fn from_world(world: &mut World) -> Self {
        let sheet = Plane3d::new(Vec3::Y, Vec2::splat(0.5));
        Self {
            drawn: BTreeMap::new(),
            kinds: Vec::new(),
            sheet: world.resource_mut::<Assets<Mesh>>().add(sheet),
        }
    }
}

/// Lays the surfaces that are new or changed, and takes away those that are gone.
pub fn lay(
    mut commands: Commands<'_, '_>,
    scene: Res<'_, Scene>,
    view: Res<'_, ViewBuffer>,
    mut waters: ResMut<'_, Waters>,
    mut buffers: ResMut<'_, Assets<ShaderBuffer>>,
    mut materials: ResMut<'_, Assets<SurfaceMaterial>>,
) {
    let all = &scene.frame().place.waters;
    let waters = &mut *waters;
    let mut changed = false;
    for id in all.changed() {
        changed = true;
        if let Some((entity, _)) = waters.drawn.remove(&id) {
            commands.entity(entity).despawn();
        }
        // Water in the form of a model waits for its own ticket.
        let Some(WaterState {
            surface: WaterSurface::Level { height, area },
            look,
        }) = all.current(id)
        else {
            continue;
        };
        let known = waters.kinds.iter().find(|kind| kind.look == *look);
        let material = known.map(|kind| kind.material.clone());
        let material = material.unwrap_or_else(|| {
            let material = materials.add(SurfaceMaterial {
                view: view.0.clone(),
                water: buffers.add(numbers::buffer(look)),
            });
            waters.kinds.push(Kind {
                look: look.clone(),
                material: material.clone(),
            });
            material
        });
        let middle = area.center();
        let size = area.size();
        let sheet = commands.spawn((
            Mesh3d(waters.sheet.clone()),
            MeshMaterial3d(material),
            Transform::from_xyz(middle.x, *height, middle.y)
                .with_scale(Vec3::new(size.x, 1.0, size.y)),
        ));
        waters.drawn.insert(id, (sheet.id(), look.clone()));
    }
    if changed {
        let Waters { drawn, kinds, .. } = waters;
        kinds.retain(|kind| drawn.values().any(|(_, look)| *look == kind.look));
    }
}
