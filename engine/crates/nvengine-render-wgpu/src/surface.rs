// SPDX-License-Identifier: GPL-3.0-only

//! What things and people are drawn with: Bevy's own material, in the light and the fog of the place.

use bevy::app::App;
use bevy::asset::{Asset, Handle, embedded_asset};
use bevy::color::Color;
use bevy::image::Image;
use bevy::material::AlphaMode;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPlugin, StandardMaterial,
};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use nvengine_assets::{AlphaUse, Part};
use nvengine_wgpu_seam::ViewBuffer;

/// Bevy's own material, lit by `surface.wesl`.
pub type SurfaceMaterial = ExtendedMaterial<StandardMaterial, InPlace>;

/// The values of the view, which are the same for every material. The numbers are those in `surface.wesl`.
///
/// Where the card can, one list has the values and the textures of many materials, as Bevy does it for its own. So things
/// that differ in their material alone are still drawn at once.
///
/// Not on the systems of Apple: there nothing was drawn at all with a list of buffers (seen on the macOS runner, 26 December
/// 2026), so each material has its own values.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[cfg_attr(
    not(target_vendor = "apple"),
    bindless(index_table(range(50..53), binding(100)))
)]
#[bind_group_data(SurfaceKey)]
pub struct InPlace {
    #[cfg_attr(
        not(target_vendor = "apple"),
        storage(50, read_only, binding_array(101))
    )]
    #[cfg_attr(target_vendor = "apple", storage(50, read_only))]
    values: Handle<ShaderBuffer>,
    /// What the colour of somebody's skin adds to its texture.
    #[texture(51)]
    #[sampler(52)]
    shade: Option<Handle<Image>>,
}

/// What another shader is made for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct SurfaceKey {
    is_shaded: bool,
}

impl From<&InPlace> for SurfaceKey {
    fn from(material: &InPlace) -> Self {
        Self {
            is_shaded: material.shade.is_some(),
        }
    }
}

impl MaterialExtension for InPlace {
    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/surface.wesl".into()
    }

    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.is_shaded
            && let Some(fragment) = &mut descriptor.fragment
        {
            fragment.shader_defs.push("SHADED".into());
        }
        Ok(())
    }
}

/// Adds the shader and the material.
pub fn add(app: &mut App) {
    embedded_asset!(app, "surface.wesl");
    app.add_plugins(MaterialPlugin::<SurfaceMaterial>::default());
}

/// A surface without gloss, because what a file says about gloss is not read.
pub fn plain() -> StandardMaterial {
    StandardMaterial {
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        ..StandardMaterial::default()
    }
}

/// The surface in the light of the place.
pub fn in_place(base: StandardMaterial, values: &ViewBuffer) -> SurfaceMaterial {
    let values = values.0.clone();
    SurfaceMaterial {
        base,
        extension: InPlace {
            values,
            shade: None,
        },
    }
}

/// What one person has in the place of the looks of a part.
#[derive(Debug, Clone, Default)]
pub struct Own {
    /// The texture with the colours.
    pub colour: Option<Handle<Image>>,
    /// Red, green and blue as a texture stores them, with which the colours are multiplied.
    pub tint: Option<[u8; 3]>,
    /// What is added to the colours: the picture that the shades of a face make for one person, from -1 to 1.
    pub shade: Option<Handle<Image>>,
}

/// The surface of a part of a model on one person.
pub fn of_person(part: &Part, own: Own, values: &ViewBuffer) -> SurfaceMaterial {
    let mut surface = of_part(part, values);
    if own.colour.is_some() {
        surface.base.base_color_texture = own.colour;
    }
    if let Some([red, green, blue]) = own.tint {
        surface.base.base_color = Color::srgb_u8(red, green, blue);
    }
    surface.extension.shade = own.shade;
    surface
}

/// The surface of a part of a model.
pub fn of_part(part: &Part, values: &ViewBuffer) -> SurfaceMaterial {
    let look = part.look;
    let base = StandardMaterial {
        base_color_texture: part.colour.clone(),
        unlit: look.unlit,
        double_sided: look.double_sided,
        cull_mode: (!look.double_sided).then_some(Face::Back),
        alpha_mode: match look.alpha {
            AlphaUse::Opaque => AlphaMode::Opaque,
            AlphaUse::Cut(below) => AlphaMode::Mask(below),
            AlphaUse::Blend => AlphaMode::Blend,
        },
        ..plain()
    };
    in_place(base, values)
}
