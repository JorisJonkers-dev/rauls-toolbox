// SPDX-License-Identifier: GPL-3.0-only

//! What things and people are drawn with: Bevy's own material, in the light and the fog of the place.
//!
//! Bevy's material has a place for most of what a [`Material`](nvengine_assets::Material) of the game asks for, and those are
//! used. What is made of it is in `surface.wesl`. [`DRAWN`] is the list of what is drawn, and the report on the files counts
//! the parts that ask for something else.
//!
//! The shine is a [setting](SPECULAR), so a material is made dull, and one system gives it its shine.

mod mixing;
mod outside;

use bevy::app::{App, PostUpdate};
use bevy::asset::{Asset, AssetEvent, AssetEventSystems, Assets, Handle, uuid_handle};
use bevy::camera::visibility::VisibilitySystems;
use bevy::color::{Alpha, Color, LinearRgba};
use bevy::ecs::message::MessageReader;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, Res, ResMut};
use bevy::image::Image;
use bevy::material::AlphaMode;
use bevy::mesh::{Mesh, MeshVertexBufferLayoutRef};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    StandardMaterial,
};
use bevy::reflect::TypePath;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    AsBindGroup, DepthBiasState, Face, RenderPipelineDescriptor, ShaderType,
    SpecializedMeshPipelineError, TextureFormat,
};
use bevy::render::storage::ShaderBuffer;
use bevy::render::texture::GpuImage;
use bevy::shader::{Shader, ShaderDefVal, ShaderRef};
use nvengine_assets::material::{Gloss, TextureRole};
use nvengine_assets::{AlphaUse, DrawnFeatures, Feature, Part};
use nvengine_looks::{Line, add_line};
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_wgpu_seam::{Beams, ROOFS, ReadyMaterialPlugin, ViewBuffer, WALLS, mixture, normals};

use crate::pages::{Here, OnPages, Picture, bind_on_pages};
use mixing::Mixing;
pub use mixing::{is_mixed, is_seen, throws_a_shadow};
pub use outside::FromOutside;

/// Whether things and people shine where their textures say so. It is off in the original style, as the shine of the ground is.
pub const SPECULAR: SettingKey<bool> = SettingKey::new("graphics.specular");

/// What of a material is drawn beyond a plain picture.
// `every_asset` of `nvengine-systest` counts with the same list.
const DRAWN: [Feature; 10] = [
    Feature::Directions,
    Feature::Gloss,
    Feature::Glow,
    Feature::OutsideGlow,
    Feature::Alpha,
    Feature::Mixture,
    Feature::CutAndMixture,
    Feature::ViewFade,
    Feature::Decal,
    // The mesh has them so.
    Feature::VertexNoAlpha,
];

/// Bevy's own material, lit by `surface.wesl`.
pub type SurfaceMaterial = ExtendedMaterial<StandardMaterial, InPlace>;

/// The values of the view, which are the same for every material. The numbers are those in `surface.wesl`.
///
/// Where the card can, one list has the values and the textures of many materials, as Bevy does it for its own. So things
/// that differ in their material alone are still drawn at once.
///
/// Not on the systems of Apple: there nothing was drawn at all with a list of buffers (seen on the macOS runner, 26 December
/// 2026), so each material has its own values.
///
/// The textures are here and not in the base, because each is a layer of a [page](crate::pages) and Bevy's own shaders know
/// nothing of those.
#[derive(Asset, TypePath, Debug, Clone)]
pub struct InPlace {
    values: Handle<ShaderBuffer>,
    /// The texture with the colours.
    colours: Option<Handle<Image>>,
    /// The texture of directions, when it has one.
    directions: Option<Handle<Image>>,
    /// Where it gives light by itself.
    glow: Option<Handle<Image>>,
    /// How much stronger or weaker the colour of somebody's skin makes its texture.
    shade: Option<Handle<Image>>,
    /// The spot that a light makes on it, when it has one and a texture that says where.
    gloss: Option<Gloss>,
    mixing: Mixing,
    /// What is under a roof, and stays dry.
    roofs: Handle<ShaderBuffer>,
    /// Where the light of lamps ends.
    walls: Handle<ShaderBuffer>,
    /// Its light comes from the place: see [`outside`].
    from_outside: bool,
    /// It lies on something else at the same place and is pulled towards the eye, so that it does not flicker.
    decal: bool,
}

/// What the graphics card gets of an [`InPlace`]. How the textures of the file are read stands in the bindings of the base.
#[derive(AsBindGroup)]
#[cfg_attr(
    not(target_vendor = "apple"),
    bindless(index_table(range(50..59), binding(100)))
)]
#[data(53, Found, binding_array(102))]
pub struct Bound {
    #[cfg_attr(
        not(target_vendor = "apple"),
        storage(50, read_only, binding_array(101))
    )]
    #[cfg_attr(target_vendor = "apple", storage(50, read_only))]
    values: Handle<ShaderBuffer>,
    #[texture(51, dimension = "2d_array")]
    #[sampler(52)]
    shade: Option<Handle<Image>>,
    #[texture(54, dimension = "2d_array")]
    colours: Option<Handle<Image>>,
    #[texture(55, dimension = "2d_array")]
    directions: Option<Handle<Image>>,
    #[texture(56, dimension = "2d_array")]
    glow: Option<Handle<Image>>,
    /// What is under a roof, and stays dry.
    #[cfg_attr(
        not(target_vendor = "apple"),
        storage(57, read_only, binding_array(103))
    )]
    #[cfg_attr(target_vendor = "apple", storage(57, read_only))]
    roofs: Handle<ShaderBuffer>,
    /// Where the light of lamps ends.
    #[cfg_attr(
        not(target_vendor = "apple"),
        storage(58, read_only, binding_array(104))
    )]
    #[cfg_attr(target_vendor = "apple", storage(58, read_only))]
    walls: Handle<ShaderBuffer>,
    found: Found,
}

/// What is known of the textures only when the graphics card has them: the layer of each on its page, and whether the
/// directions have a gloss, which is 1 then.
#[derive(ShaderType, Debug, Clone, Copy, PartialEq, Eq)]
struct Found {
    has_gloss: u32,
    colours: u32,
    directions: u32,
    glow: u32,
    shade: u32,
}

impl From<&Bound> for Found {
    fn from(bound: &Bound) -> Self {
        bound.found
    }
}

impl OnPages for InPlace {
    type Bound = Bound;

    fn bound(&self, here: &Here<'_>) -> Bound {
        Bound {
            values: self.values.clone(),
            shade: self.shade.clone(),
            colours: self.colours.clone(),
            directions: self.directions.clone(),
            glow: self.glow.clone(),
            roofs: self.roofs.clone(),
            walls: self.walls.clone(),
            found: Found {
                has_gloss: has_gloss(self.directions.as_ref(), here.images).into(),
                colours: here.layer(self.colours.as_ref()),
                directions: here.layer(self.directions.as_ref()),
                glow: here.layer(self.glow.as_ref()),
                shade: here.layer(self.shade.as_ref()),
            },
        }
    }

    fn pictures(&self) -> impl Iterator<Item = Picture<'_>> {
        // The samplers are those that Bevy's own material has for its colours, its directions and its light. Some graphics cards
        // take no more than 16 in one material, and these are there anyway.
        [
            (51, 52, &self.shade),
            (54, 2, &self.colours),
            (55, 10, &self.directions),
            (56, 4, &self.glow),
        ]
        .into_iter()
        .map(|(texture, sampler, image)| Picture {
            texture,
            sampler: Some(sampler),
            image: image.as_ref(),
        })
    }
}

bind_on_pages!(InPlace, SurfaceKey);

/// Whether a texture of directions says how strongly each spot shines. The gloss is its alpha, and a card reads a full alpha from
/// a kind of texture that has none. So all of the stone of the games would be as wet as glass that has its directions in such a
/// file: claim C51 of `specs/nif/surfaces.md`, a `[hypothesis]`.
pub fn has_gloss(directions: Option<&Handle<Image>>, images: &RenderAssets<GpuImage>) -> bool {
    let format = directions
        .and_then(|directions| images.get(directions))
        .map(|image| image.texture_descriptor.format);
    format.is_some_and(|format| {
        !matches!(
            format,
            TextureFormat::Bc1RgbaUnorm
                | TextureFormat::Bc4RUnorm
                | TextureFormat::Bc5RgUnorm
                | TextureFormat::R8Unorm
        )
    })
}

/// The shader of things and people. It has a name, because the same one draws the picture of the normals.
const SHADER: Handle<Shader> = uuid_handle!("7a0d9c3e-54c1-4c0f-9d0b-3f6f2f1d6072");

/// What another shader is made for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct SurfaceKey {
    is_shaded: bool,
    has_bumps: bool,
    from_outside: bool,
    is_decal: bool,
    mixing: Mixing,
}

impl SurfaceKey {
    /// What the part asks for by itself. The shade of somebody is not among it.
    pub fn of(part: &Part) -> Self {
        Self {
            is_shaded: false,
            has_bumps: image(part, TextureRole::Direction).is_some(),
            from_outside: part.material.glow.from_outside,
            is_decal: part.material.decal.is_some(),
            mixing: Mixing::of(part),
        }
    }
}

impl From<&InPlace> for SurfaceKey {
    fn from(material: &InPlace) -> Self {
        Self {
            is_shaded: material.shade.is_some(),
            has_bumps: material.directions.is_some(),
            from_outside: material.from_outside,
            is_decal: material.decal,
            mixing: material.mixing,
        }
    }
}

/// How far a decal is pulled towards the eye, in the steps of the depth of the card and in its slope, so that it wins
/// against what it lies on at the same place and does not flicker: claim C48 of `specs/nif/surfaces.md`, a `[hypothesis]`.
const DECAL_BIAS: DepthBiasState = DepthBiasState {
    constant: 8,
    slope_scale: 2.0,
    clamp: 0.0,
};

/// Gives a decal the bias of [`DECAL_BIAS`]. A part without one keeps the bias that Bevy gave it.
fn decal_bias(key: &SurfaceKey, descriptor: &mut RenderPipelineDescriptor) {
    if key.is_decal
        && let Some(depth) = &mut descriptor.depth_stencil
    {
        depth.bias = DECAL_BIAS;
    }
}

impl MaterialExtension for InPlace {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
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
        let mesh_key = key.mesh_key;
        let key = key.bind_group_data;
        let has_places = mesh.0.contains(Mesh::ATTRIBUTE_UV_0);
        if fragment.shader_defs.contains(&word("PREPASS_PIPELINE")) {
            // Shadows and depths are drawn by the shader of Bevy, which knows nothing of these words. But what has holes is drawn
            // by ours everywhere, because the holes are in a texture on a page.
            if fragment.shader_defs.contains(&word("MAY_DISCARD")) {
                fragment.shader = SHADER;
            }
            if key.mixing.is_mixed {
                fragment.shader_defs.push(word("MIXED"));
            }
            if key.has_bumps && has_places {
                fragment.shader_defs.push(word("BUMPS"));
                normals::draw_with(descriptor, &SHADER);
            }
            decal_bias(&key, descriptor);
            return Ok(());
        }
        fragment
            .shader_defs
            .extend(key.mixing.words().map(ShaderDefVal::from));
        if key.from_outside {
            fragment.shader_defs.push(word("FROM_OUTSIDE"));
        }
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
        key.mixing.set(descriptor);
        // Bevy takes the place in the order for an offset of the depth too, and it is none: `outside::order`.
        if key.from_outside
            && let Some(depth) = &mut descriptor.depth_stencil
        {
            depth.bias = DepthBiasState::default();
        }
        decal_bias(&key, descriptor);
        mixture::draw(descriptor, mesh_key);
        normals::work_out(descriptor);
        Ok(())
    }
}

/// Adds the shader and the material.
pub fn add(app: &mut App) {
    name_shader(app, &SHADER, "surface.wesl", include_str!("surface.wesl"));
    app.add_plugins(ReadyMaterialPlugin::<SurfaceMaterial>::default())
        .insert_resource(DrawnFeatures(DRAWN.into_iter().collect()))
        .init_resource::<Beams>()
        .add_systems(
            PostUpdate,
            (
                polish.after(AssetEventSystems),
                outside::show.before(VisibilitySystems::VisibilityPropagate),
            ),
        );
    declare(app, [def()]);
    add_line(app, Line::of(SPECULAR).beautiful([true; 4]));
}

/// Puts a shader of this crate where [`normals::draw_with`] finds it, which knows it by its name.
pub fn name_shader(app: &mut App, name: &Handle<Shader>, file: &str, text: &'static str) {
    let path = format!("embedded://nvengine_render_wgpu/{file}");
    let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
    shaders
        .insert(name, Shader::from_wesl(text, path))
        .expect("it has a name of its own");
}

fn def() -> SettingDef {
    let about = "Things and people shine where their textures have gloss, and light makes spots on them. Without it they are \
                 dull.";
    SettingDef::switch(SPECULAR, "Specular highlights", about, false).graphics_addition()
}

/// Follows [`SPECULAR`]. What is new gets its shine here, before anybody draws it.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
fn polish(
    settings: Res<'_, Settings>,
    mut last: Local<'_, bool>,
    mut events: MessageReader<'_, '_, AssetEvent<SurfaceMaterial>>,
    mut materials: ResMut<'_, Assets<SurfaceMaterial>>,
) {
    let shines = settings.get(SPECULAR);
    if std::mem::replace(&mut *last, shines) != shines {
        events.clear();
        let glossy = materials.iter();
        let glossy = glossy.filter(|(_, material)| material.extension.gloss.is_some());
        let glossy: Vec<_> = glossy.map(|(id, _)| id).collect();
        for id in glossy {
            if let Some(mut material) = materials.get_mut(id) {
                shine(&mut material, shines);
            }
        }
    }
    for event in events.read() {
        if let AssetEvent::Added { id } = event
            && shines
            && let Some(material) = materials.get_mut_untracked(*id)
        {
            shine(material, true);
        }
    }
}

/// Makes a material shine or dull. `surface.wesl` finds the colour and the exponent of the spot in two places that Bevy has for
/// something else.
fn shine(material: &mut SurfaceMaterial, shines: bool) {
    let gloss = material.extension.gloss.filter(|_| shines);
    let dull = plain();
    material.base.reflectance = gloss.map_or(dull.reflectance, |_| 1.0);
    material.base.perceptual_roughness =
        gloss.map_or(dull.perceptual_roughness, |gloss| gloss.sharpness);
    material.base.specular_tint = gloss.map_or(dull.specular_tint, |gloss| {
        let [red, green, blue] = gloss.colour;
        Color::linear_rgb(red, green, blue)
    });
}

/// A surface without gloss.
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
            colours: None,
            directions: None,
            glow: None,
            shade: None,
            gloss: None,
            mixing: Mixing::default(),
            roofs: ROOFS,
            walls: WALLS,
            from_outside: false,
            decal: false,
        },
    }
}

/// The picture of a part for this, when it has one.
fn image(part: &Part, role: TextureRole) -> Option<&Handle<Image>> {
    part.material.texture(role)?.image.as_ref()
}

/// The light that a part gives by itself, before it is multiplied with [its texture](own_light). Something without light is
/// seen in its colours already. Where the colour comes from the place this is white, and the graphics card multiplies it with the
/// number of the mesh.
///
/// That the colour and its strength are multiplied is claim C28 of `specs/nif/surfaces.md`, a `[hypothesis]`.
fn glow(part: &Part) -> Option<LinearRgba> {
    let glow = part.material.glow;
    let colour = if glow.from_outside {
        [1.0; 3]
    } else {
        glow.colour
    };
    let [red, green, blue] = colour.map(|colour| colour * glow.strength);
    let is_seen = !part.look.unlit && red.max(green).max(blue) > 0.0;
    is_seen.then_some(LinearRgba::rgb(red, green, blue))
}

/// Where a part gives light: the texture for that, or that with its colours when its file names none.
fn own_light(part: &Part) -> Option<&Handle<Image>> {
    image(part, TextureRole::Glow).or(part.colour.as_ref())
}

/// Every picture that a part is drawn with. As long as one of them is on its way, Bevy leaves the part out.
pub fn images(part: &Part) -> impl Iterator<Item = &Handle<Image>> {
    let textures = part.material.textures.iter();
    textures.filter_map(|texture| texture.image.as_ref())
}

/// What one person has in the place of the looks of a part.
#[derive(Debug, Clone, Default)]
pub struct Own {
    /// The texture with the colours.
    pub colour: Option<Handle<Image>>,
    /// Red, green and blue as a texture stores them, with which the colours are multiplied.
    pub tint: Option<[u8; 3]>,
    /// How much stronger or weaker the colours are: the picture that the shades of a face make for one person, from -1 to 1.
    pub shade: Option<Handle<Image>>,
}

/// The surface of a part of a model on one person.
pub fn of_person(part: &Part, own: Own, values: &ViewBuffer) -> SurfaceMaterial {
    let mut surface = of_part(part, values);
    if own.colour.is_some() {
        surface.extension.colours = own.colour;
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
    let glow = glow(part);
    let mut base = StandardMaterial {
        emissive: glow.unwrap_or(LinearRgba::BLACK),
        // A glow is as bright on the screen as its file says, however much light there is.
        emissive_exposure_weight: 0.0,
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
    mixing::mix(&mut base, part);
    base.depth_bias = outside::order(part);
    let mut surface = in_place(base, values);
    let directions = image(part, TextureRole::Direction).cloned();
    // Without the texture nobody knows where it shines.
    let gloss = part.material.gloss.filter(|_| directions.is_some());
    let gloss = gloss.map(|gloss| Gloss {
        // Nine of ten glossy parts of the games have black here, so it cannot mean that nothing is seen: claim C27 of
        // `specs/nif/surfaces.md`, a `[hypothesis]`.
        colour: match gloss.colour {
            [0.0, 0.0, 0.0] => [1.0; 3],
            colour => colour,
        },
        sharpness: gloss.sharpness.max(0.0),
    });
    surface.extension.colours.clone_from(&part.colour);
    surface.extension.directions = directions;
    surface.extension.glow = glow.and(own_light(part)).cloned();
    surface.extension.gloss = gloss;
    surface.extension.mixing = Mixing::of(part);
    surface.extension.from_outside = part.material.glow.from_outside;
    surface.extension.decal = part.material.decal.is_some();
    surface
}
