// SPDX-License-Identifier: GPL-3.0-only

//! What a part of the far land is drawn with.

use bevy::asset::{Asset, Handle};
use bevy::image::Image;
use bevy::material::AlphaMode;
use bevy::mesh::{Mesh, MeshVertexBufferLayoutRef};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey, MeshPipelineKey};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::{ShaderDefVal, ShaderRef};
use nvengine_assets::SEGMENT;

const FAR: &str = "embedded://nvengine_wgpu_far/far.wesl";
const BEFORE: &str = "embedded://nvengine_wgpu_far/before.wesl";

/// The material of a part. The numbers are those in `look.wesl`.
///
/// Where the card can, one list has the pictures of many of them, so all blocks go to the card at once although each has
/// pictures of its own. Not on the systems of Apple, for the reason that `surface.rs` of the backend has.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[cfg_attr(
    not(target_vendor = "apple"),
    bindless(index_table(range(0..5), binding(100)))
)]
#[bind_group_data(Key)]
pub struct FarMaterial {
    /// What every surface of a place shares.
    #[cfg_attr(
        not(target_vendor = "apple"),
        storage(0, read_only, binding_array(101))
    )]
    #[cfg_attr(target_vendor = "apple", storage(0, read_only))]
    pub view: Handle<ShaderBuffer>,
    #[texture(1)]
    #[sampler(2)]
    pub colours: Handle<Image>,
    /// Where each spot faces.
    #[texture(3)]
    pub directions: Option<Handle<Image>>,
    /// Where the near ground is drawn, which all of them share too.
    #[cfg_attr(
        not(target_vendor = "apple"),
        storage(4, read_only, binding_array(102))
    )]
    #[cfg_attr(target_vendor = "apple", storage(4, read_only))]
    pub near: Handle<ShaderBuffer>,
    /// How it is drawn.
    pub look: Look,
}

/// How a part is drawn. Each has a shader of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is a word that the shader knows"
)]
pub struct Look {
    /// It is land, whose picture says where it faces in the world.
    pub is_land: bool,
    /// It lies under the near cells in part, and is not drawn there.
    pub is_cut: bool,
    /// It is not drawn where its picture has little alpha.
    pub has_holes: bool,
}

/// What another shader is made for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    look: Look,
    has_directions: bool,
}

impl From<&FarMaterial> for Key {
    fn from(material: &FarMaterial) -> Self {
        Self {
            look: material.look,
            has_directions: material.directions.is_some(),
        }
    }
}

impl Material for FarMaterial {
    fn vertex_shader() -> ShaderRef {
        FAR.into()
    }

    fn fragment_shader() -> ShaderRef {
        FAR.into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        BEFORE.into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        BEFORE.into()
    }

    /// A pass that draws the depths alone asks no shader for the pixels unless something has holes.
    fn alpha_mode(&self) -> AlphaMode {
        if (self.look.is_cut || self.look.has_holes) && !crate::trees::off("full") {
            AlphaMode::Mask(0.5)
        } else {
            AlphaMode::Opaque
        }
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        mesh: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let Key {
            look,
            has_directions,
        } = key.bind_group_data;
        let mut corners = vec![
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
        ];
        let has_cells = mesh.0.contains(SEGMENT);
        if has_cells {
            corners.push(SEGMENT.at_shader_location(3));
        }
        let has_tangents =
            has_directions && !look.is_land && mesh.0.contains(Mesh::ATTRIBUTE_TANGENT);
        if has_tangents {
            corners.push(Mesh::ATTRIBUTE_TANGENT.at_shader_location(4));
        }
        descriptor.vertex.buffers = vec![mesh.0.get_layout(&corners)?];
        // What is drawn before the picture has both sides of a face unless it is said here. The back of a ceiling would then hide
        // what is behind it, and the picture has nothing there. In a mirror the corners go round the other way.
        let is_mirror = key.mesh_key.contains(MeshPipelineKey::INVERT_CULLING);
        let hidden = if is_mirror { Face::Front } else { Face::Back };
        descriptor.primitive.cull_mode = Some(hidden);
        let words = [
            (look.is_land, "LAND"),
            (look.is_cut, "CUT"),
            (look.has_holes, "HOLES"),
            (has_directions, "DIRECTIONS"),
            (has_cells, "CELLS"),
            (has_tangents, "TANGENTS"),
        ];
        let words = words.into_iter().filter(|(is_on, _)| *is_on);
        let words = words.map(|(_, word)| ShaderDefVal::from(word));
        descriptor.vertex.shader_defs.extend(words.clone());
        if let Some(fragment) = &mut descriptor.fragment {
            fragment.shader_defs.extend(words);
        }
        Ok(())
    }
}
