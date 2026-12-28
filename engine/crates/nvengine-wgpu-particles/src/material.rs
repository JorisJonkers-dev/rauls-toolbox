// SPDX-License-Identifier: GPL-3.0-only

//! What particles are drawn with, and the squares that become them.

use bevy::asset::{Asset, Handle, RenderAssetUsages};
use bevy::image::Image;
use bevy::material::AlphaMode;
use bevy::mesh::{Indices, Mesh, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, RenderPipelineDescriptor,
    SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use nvengine_assets::material::Factor;
use nvengine_wgpu_seam::{mixture, own_light};

use crate::file::Kind;

const SHADER: &str = "embedded://nvengine_wgpu_particles/particles.wesl";

/// The particles of one kind with one texture. The numbers are those in `particles.wesl`.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(Kind)]
pub struct ParticleMaterial {
    /// The values of the view.
    #[storage(0, read_only, visibility(vertex, fragment))]
    pub view: Handle<ShaderBuffer>,
    /// All particles of the picture.
    #[storage(1, read_only, visibility(vertex, fragment))]
    pub particles: Handle<ShaderBuffer>,
    /// Which of them belong together.
    #[storage(2, read_only, visibility(vertex, fragment))]
    pub groups: Handle<ShaderBuffer>,
    /// Without one it is white.
    #[texture(3)]
    #[sampler(4)]
    pub texture: Option<Handle<Image>>,
    /// Where its alpha is smaller, nothing is drawn.
    #[uniform(5)]
    pub cut: f32,
    /// Where the light of lamps ends.
    #[storage(55, read_only)]
    pub walls: Handle<ShaderBuffer>,
    pub kind: Kind,
    /// Its place among the systems of its file.
    pub order: u8,
}

impl From<&ParticleMaterial> for Kind {
    fn from(material: &ParticleMaterial) -> Self {
        material.kind
    }
}

impl Material for ParticleMaterial {
    fn vertex_shader() -> ShaderRef {
        SHADER.into()
    }

    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        // Which puts them among the things that one can see through. How they are mixed is said below.
        AlphaMode::Blend
    }

    /// `[hypothesis]`: of two systems of one model the later one in the file is drawn later. A millimetre decides between them, and
    /// between nobody else.
    fn depth_bias(&self) -> f32 {
        f32::from(self.order) * 0.001
    }

    /// They hide nothing, so the picture of the depths has none of them.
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
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(1),
        ])?];
        descriptor.primitive.cull_mode = None;
        let kind = key.bind_group_data;
        let names = [
            ("ADDS", kind.adds()),
            ("MULTIPLIES", kind.multiplies()),
            ("LIT", kind.is_lit),
            ("SHINES", kind.shines()),
            ("BY_ALPHA", kind.shines() && kind.own == Factor::Alpha),
            ("SOFT", kind.is_smoke()),
        ];
        if let Some(fragment) = &mut descriptor.fragment {
            let names = names.into_iter().filter(|(_, is_on)| *is_on);
            let names = names.map(|(name, _)| name.into());
            fragment.shader_defs.extend(names);
            for target in fragment.targets.iter_mut().flatten() {
                target.blend = Some(if kind.shines() {
                    own_light::ADDED
                } else {
                    BlendState {
                        color: BlendComponent {
                            src_factor: factor(kind.own),
                            dst_factor: factor(kind.behind),
                            operation: BlendOperation::Add,
                        },
                        alpha: BlendComponent::OVER,
                    }
                });
            }
        }
        mixture::draw(descriptor, key.mesh_key);
        Ok(())
    }
}

/// The picture itself has an alpha of 1. More than that is a mark of [`own_light`] and counts for no mixture.
const fn factor(factor: Factor) -> BlendFactor {
    match factor {
        Factor::One | Factor::BehindAlpha => BlendFactor::One,
        Factor::Zero | Factor::NotBehindAlpha | Factor::AlphaSaturated => BlendFactor::Zero,
        Factor::Colour => BlendFactor::Src,
        Factor::NotColour => BlendFactor::OneMinusSrc,
        Factor::BehindColour => BlendFactor::Dst,
        Factor::NotBehindColour => BlendFactor::OneMinusDst,
        Factor::Alpha => BlendFactor::SrcAlpha,
        Factor::NotAlpha => BlendFactor::OneMinusSrcAlpha,
    }
}

/// So many squares. They have no place: each corner has its number, from the upper left to the lower right, and that of its
/// particle.
pub fn squares(count: u16) -> Mesh {
    let numbers = (0..count).flat_map(|number| {
        let corner = move |corner: u8| [f32::from(corner), f32::from(number)];
        (0..4).map(corner)
    });
    let numbers: Vec<[f32; 2]> = numbers.collect();
    let corners = (0..u32::from(count)).flat_map(|number| {
        // Both triangles go round counter-clockwise.
        [0, 2, 1, 1, 2, 3].map(|corner| number * 4 + corner)
    });
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0; 3]; numbers.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, numbers)
    .with_inserted_indices(Indices::U32(corners.collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_mixture_of_a_file_asks_for_the_alpha_of_the_picture() {
        for one in Factor::ALL {
            let mut mixture = own_light::ADDED;
            mixture.color.src_factor = factor(one);
            assert!(!own_light::reads_the_mark(&mixture), "{one:?}");
        }
    }
}
