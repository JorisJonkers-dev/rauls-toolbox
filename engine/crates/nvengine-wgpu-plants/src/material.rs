// SPDX-License-Identifier: GPL-3.0-only

//! How the plants of a kind are drawn, whatever their shape is.

use bevy::asset::{Asset, Handle, RenderAssetUsages};
use bevy::image::Image;
use bevy::material::AlphaMode;
use bevy::math::Rect;
use bevy::mesh::{Mesh, MeshVertexBufferLayoutRef};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;

use crate::shape::NUMBER;

const BEFORE: &str = "embedded://nvengine_wgpu_plants/before.wesl";
const PLANTS: &str = "embedded://nvengine_wgpu_plants/plants.wesl";

/// The material of a part of a kind. It stays the same when the wind blows and when cells come and go.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct PlantMaterial {
    /// What every surface of a place shares.
    #[storage(0, read_only)]
    pub view: Handle<ShaderBuffer>,
    /// The wind now and in the frame before, and from where the plants are seen.
    #[storage(1, read_only)]
    pub wind: Handle<ShaderBuffer>,
    /// The [`Numbers`] of the part.
    #[storage(2, read_only)]
    pub kind: Handle<ShaderBuffer>,
    /// Where all plants of the kind stand.
    #[storage(3, read_only)]
    pub stands: Handle<ShaderBuffer>,
    #[texture(4)]
    #[sampler(5)]
    pub picture: Handle<Image>,
    /// Where the light of lamps ends.
    #[storage(58, read_only)]
    pub walls: Handle<ShaderBuffer>,
}

impl Material for PlantMaterial {
    fn vertex_shader() -> ShaderRef {
        PLANTS.into()
    }

    fn fragment_shader() -> ShaderRef {
        PLANTS.into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        BEFORE.into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        BEFORE.into()
    }

    /// Every plant has holes. Where they are is for the numbers of its kind to say.
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Mask(0.5)
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        if key.mesh_key.msaa_samples() > 1
            && let Some(fragment) = &mut descriptor.fragment
        {
            fragment.shader_defs.push("SEVERAL_SAMPLES".into());
        }
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(3),
            NUMBER.at_shader_location(4),
        ])?];
        Ok(())
    }
}

/// What the graphics card knows of a kind and of a part of its shape.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Numbers {
    /// How high its shape is, in metres.
    pub height: f32,
    /// Where its plants are in their swing, from 0 to 1, now and in the frame before.
    pub turns: [f32; 2],
    /// How far the tip leans in a wind of full strength, in radians.
    pub lean: f32,
    /// How far it is seen, in metres.
    pub distance: f32,
    /// How far its leaves move in a wind of full strength, in metres.
    pub flutter: f32,
    /// From 0 for grass, which is lit like the ground, to 1 for a round crown.
    pub round: f32,
    /// How much of the light on a leaf is that on the whole crown.
    pub soft: f32,
    /// Nothing is drawn where the alpha of the picture is below this.
    pub cut: f32,
    /// How much light comes through a leaf.
    pub through: f32,
    /// How dark it is at the foot, from 0 to 1.
    pub dark: f32,
    /// By what the colours of the picture are multiplied, as linear light.
    pub bright: f32,
    /// The part of the picture that is shown.
    pub edges: Rect,
}

impl Numbers {
    /// The numbers of `Kind` in `stand.wesl`, in the same order.
    pub fn buffer(&self) -> ShaderBuffer {
        let Rect { min, max } = self.edges;
        let numbers = [
            [self.height, self.turns[0], self.turns[1], self.lean],
            [self.distance, self.flutter, self.round, self.soft],
            [self.cut, self.through, self.dark, self.bright],
            [min.x, min.y, max.x, max.y],
        ];
        ShaderBuffer::new(numbers.to_vec(), RenderAssetUsages::default())
    }
}
