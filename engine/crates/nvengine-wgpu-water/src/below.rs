// SPDX-License-Identifier: GPL-3.0-only

//! What is seen by a camera that is in the water.
//!
//! The water between the camera and what it looks at lies over the picture. It is drawn as soon as one corner of the picture is in
//! the water, and only over that part of it. The rest shows the surface from above. So on the way through the surface there is no
//! frame without water.

use bevy::asset::{Asset, Assets, Handle, RenderAssetUsages};
use bevy::camera::visibility::{NoFrustumCulling, Visibility};
use bevy::camera::{Camera, Projection};
use bevy::ecs::change_detection::DetectChangesMut;
use bevy::ecs::component::Component;
use bevy::ecs::query::With;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::material::AlphaMode;
use bevy::math::Vec3Swizzles;
use bevy::mesh::{Indices, Mesh, Mesh3d, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MeshMaterial3d};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, CompareFunction, DepthBiasState, RenderPipelineDescriptor,
    SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy::transform::components::Transform;
use nvengine_wgpu_seam::{ViewBuffer, mixture};

use crate::eye::Eye;
use crate::mirror::{IsFirst, NotMirrored};
use crate::surface::{Sheet, Waters};

/// The water between the camera and what it sees.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct BelowMaterial {
    #[storage(0, read_only)]
    view: Handle<ShaderBuffer>,
    #[storage(1, read_only)]
    water: Handle<ShaderBuffer>,
    /// How high its surface is.
    #[uniform(2)]
    height: f32,
}

impl Material for BelowMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://nvengine_wgpu_water/below.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_wgpu_water/below.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    /// It lies over everything, the surface of the water too, so it is drawn last. The order goes by the distance, and nothing is
    /// this much closer.
    fn depth_bias(&self) -> f32 {
        1.0e6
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
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let corner = Mesh::ATTRIBUTE_POSITION.at_shader_location(0);
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[corner])?];
        mixture::draw(descriptor, key.mesh_key);
        if let Some(depth) = &mut descriptor.depth_stencil {
            // The shader looks at the depths itself.
            depth.depth_compare = Some(CompareFunction::Always);
            depth.bias = DepthBiasState::default();
        }
        Ok(())
    }
}

/// The mark of the triangle that lies over the picture.
#[derive(Component)]
// state: presentation
pub struct Veil;

type OfVeil<'a> = (&'a MeshMaterial3d<BelowMaterial>, &'a mut Visibility);

/// Lays the water over the picture as long as a part of the picture is in it.
pub fn follow(
    mut commands: Commands<'_, '_>,
    firsts: Query<'_, '_, (&Camera, &Transform, &Projection), IsFirst>,
    (sheets, waters): (Query<'_, '_, &Sheet>, Res<'_, Waters>),
    mut veils: Query<'_, '_, OfVeil<'_>, With<Veil>>,
    view: Res<'_, ViewBuffer>,
    mut meshes: ResMut<'_, Assets<Mesh>>,
    mut materials: ResMut<'_, Assets<BelowMaterial>>,
) {
    let first = firsts.iter().find(|first| first.0.is_active);
    let eye = first.and_then(|(camera, at, lens)| Eye::of(camera, at, lens));
    let around = eye.and_then(|eye| {
        let lowest = eye.lowest();
        let over = |sheet: &&Sheet| sheet.height > lowest && sheet.area.contains(eye.place.xz());
        let highest = |a: &&Sheet, b: &&Sheet| a.height.total_cmp(&b.height);
        sheets.iter().filter(over).max_by(highest)
    });
    let around = around.and_then(|sheet| Some((sheet.height, waters.numbers(sheet.of)?)));
    let veil = veils.iter_mut().next();
    let Some((height, numbers)) = around else {
        if let Some((_, mut is_seen)) = veil {
            is_seen.set_if_neq(Visibility::Hidden);
        }
        return;
    };
    if let Some((material, mut is_seen)) = veil {
        is_seen.set_if_neq(Visibility::Inherited);
        let old = materials.get(&material.0);
        if old.is_some_and(|old| old.height.to_bits() != height.to_bits() || old.water != *numbers)
            && let Some(mut material) = materials.get_mut(&material.0)
        {
            material.height = height;
            material.water = numbers.clone();
        }
        return;
    }
    let material = materials.add(BelowMaterial {
        view: view.0.clone(),
        water: numbers.clone(),
        height,
    });
    // One triangle that is larger than the picture.
    let corners = vec![[-1.0, -1.0, 0.5], [3.0, -1.0, 0.5], [-1.0, 3.0, 0.5]];
    let triangle = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners)
    .with_inserted_indices(Indices::U32(vec![0, 1, 2]));
    commands.spawn((
        Veil,
        NotMirrored,
        NoFrustumCulling,
        Mesh3d(meshes.add(triangle)),
        MeshMaterial3d(material),
    ));
}
