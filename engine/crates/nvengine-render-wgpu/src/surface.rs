// SPDX-License-Identifier: GPL-3.0-only

//! What things and people are drawn with: Bevy's own material, in the light and the fog of the place.

use bevy::app::App;
use bevy::asset::{Asset, Handle, embedded_asset};
use bevy::material::AlphaMode;
use bevy::pbr::{ExtendedMaterial, MaterialExtension, MaterialPlugin, StandardMaterial};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{AsBindGroup, Face};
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
    bindless(index_table(range(50..51), binding(100)))
)]
pub struct InPlace {
    #[cfg_attr(
        not(target_vendor = "apple"),
        storage(50, read_only, binding_array(101))
    )]
    #[cfg_attr(target_vendor = "apple", storage(50, read_only))]
    values: Handle<ShaderBuffer>,
}

impl MaterialExtension for InPlace {
    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/surface.wesl".into()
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
        extension: InPlace { values },
    }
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
