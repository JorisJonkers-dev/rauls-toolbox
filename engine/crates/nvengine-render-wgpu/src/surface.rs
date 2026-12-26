// SPDX-License-Identifier: GPL-3.0-only

//! What things and people are drawn with: Bevy's own material, in the light and the fog of the place.
//!
//! Bevy's material has a place for most of what a [`Material`](nvengine_assets::Material) of the game asks for, and those are
//! used. What is made of it is in `surface.wesl`. [`DRAWN`] is the list of what is drawn, and the report on the files counts
//! the parts that ask for something else.

use bevy::app::App;
use bevy::asset::{Asset, Handle, embedded_asset};
use bevy::color::{Alpha, Color};
use bevy::image::Image;
use bevy::material::AlphaMode;
use bevy::mesh::{Mesh, MeshVertexBufferLayoutRef};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MaterialPlugin, StandardMaterial,
};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderDefVal;
use bevy::shader::ShaderRef;
use nvengine_assets::material::TextureRole;
use nvengine_assets::{AlphaUse, DrawnFeatures, Feature, Part};
use nvengine_wgpu_seam::ViewBuffer;

/// What of a material is drawn beyond a plain picture.
const DRAWN: [Feature; 1] = [Feature::Directions];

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
    /// The base has a texture of directions.
    has_bumps: bool,
}

/// What another shader is made for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct SurfaceKey {
    is_shaded: bool,
    has_bumps: bool,
}

impl SurfaceKey {
    /// What the part asks for by itself. The shade of somebody is not among it.
    pub fn of(part: &Part) -> Self {
        Self {
            is_shaded: false,
            has_bumps: image(part, TextureRole::Direction).is_some(),
        }
    }
}

impl From<&InPlace> for SurfaceKey {
    fn from(material: &InPlace) -> Self {
        Self {
            is_shaded: material.shade.is_some(),
            has_bumps: material.has_bumps,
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
        mesh: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let Some(fragment) = &mut descriptor.fragment else {
            return Ok(());
        };
        let word = |word: &'static str| ShaderDefVal::from(word);
        if fragment.shader_defs.contains(&word("PREPASS_PIPELINE")) {
            // Shadows and depths are drawn by the shader of Bevy, which knows nothing of these words.
            return Ok(());
        }
        let key = key.bind_group_data;
        let has_places = mesh.0.contains(Mesh::ATTRIBUTE_UV_0);
        // Bevy would read the directions without their alpha. `surface.wesl` reads both at once.
        fragment
            .shader_defs
            .retain(|one| *one != word("STANDARD_MATERIAL_NORMAL_MAP"));
        if !(key.has_bumps && has_places) {
            // A corner can have the directions of a texture without a texture that needs them. Then the shader is the one that a
            // mesh without them has.
            let tangents = word("VERTEX_TANGENTS");
            fragment.shader_defs.retain(|one| *one != tangents);
            descriptor.vertex.shader_defs.retain(|one| *one != tangents);
        }
        for (is_on, name) in [(key.is_shaded, "SHADED"), (key.has_bumps, "BUMPS")] {
            if is_on && has_places {
                fragment.shader_defs.push(word(name));
            }
        }
        Ok(())
    }
}

/// Adds the shader and the material.
pub fn add(app: &mut App) {
    embedded_asset!(app, "surface.wesl");
    app.add_plugins(MaterialPlugin::<SurfaceMaterial>::default())
        .insert_resource(DrawnFeatures(DRAWN.into_iter().collect()));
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
            has_bumps: false,
        },
    }
}

/// The picture of a part for this, when it has one.
fn image(part: &Part, role: TextureRole) -> Option<&Handle<Image>> {
    part.material.texture(role)?.image.as_ref()
}

/// Every picture that a part is drawn with. As long as one of them is on its way, Bevy leaves the part out.
pub fn images(part: &Part) -> impl Iterator<Item = &Handle<Image>> {
    let textures = part.material.textures.iter();
    textures.filter_map(|texture| texture.image.as_ref())
}

/// What one person has in the place of the looks of a part.
#[allow(dead_code, reason = "#715 dresses people with it")]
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
#[allow(dead_code, reason = "#715 dresses people with it")]
pub fn of_person(part: &Part, own: Own, values: &ViewBuffer) -> SurfaceMaterial {
    let mut surface = of_part(part, values);
    if own.colour.is_some() {
        surface.base.base_color_texture = own.colour;
    }
    if let Some([red, green, blue]) = own.tint {
        let alpha = surface.base.base_color.alpha();
        surface.base.base_color = Color::srgb_u8(red, green, blue).with_alpha(alpha);
    }
    surface.extension.shade = own.shade;
    surface
}

/// The surface of a part of a model.
pub fn of_part(part: &Part, values: &ViewBuffer) -> SurfaceMaterial {
    let look = part.look;
    let base = StandardMaterial {
        base_color_texture: part.colour.clone(),
        normal_map_texture: image(part, TextureRole::Direction).cloned(),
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
    let mut surface = in_place(base, values);
    surface.extension.has_bumps = SurfaceKey::of(part).has_bumps;
    surface
}
