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

use std::collections::HashMap;

use bevy::app::{App, PostUpdate};
use bevy::asset::{
    Asset, AssetEvent, AssetEventSystems, AssetId, Assets, Handle, RenderAssetUsages, uuid_handle,
};
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{NoCpuCulling, NoFrustumCulling, VisibilitySystems};
use bevy::color::{Alpha, Color, LinearRgba};
use bevy::ecs::change_detection::DetectChanges;
use bevy::ecs::component::Component;
use bevy::ecs::message::MessageReader;
use bevy::ecs::query::Has;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, Query, Res, ResMut};
use bevy::image::Image;
use bevy::light::SimulationLightSystems;
use bevy::material::AlphaMode;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::mesh::{Mesh, MeshVertexBufferLayoutRef};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MeshMaterial3d, StandardMaterial,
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
use bevy::transform::TransformSystems;
use bevy::transform::components::GlobalTransform;
use nvengine_assets::material::{Gloss, SurfaceMotion, TextureRole, moved_by, moves_a_texture};
use nvengine_assets::{AlphaUse, DrawnFeatures, Feature, Part};
use nvengine_looks::{Line, add_line};
use nvengine_render::place::LampState;
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_wgpu_seam::{
    Beams, ROOFS, ReadyMaterialPlugin, ViewBuffer, ViewValues, WALLS, mixture, normals,
};

use crate::draw::Views;
use crate::pages::{Here, OnPages, Picture, bind_on_pages};
use mixing::Mixing;
pub use mixing::{is_mixed, is_seen, throws_a_shadow};
pub use outside::FromOutside;

/// Whether things and people shine where their textures say so. It is off in the original style, as the shine of the ground is.
pub const SPECULAR: SettingKey<bool> = SettingKey::new("graphics.specular");

/// What of a material is drawn beyond a plain picture.
// `every_asset` of `nvengine-systest` counts with the same list.
const DRAWN: [Feature; 13] = [
    Feature::Directions,
    Feature::Gloss,
    Feature::Glow,
    Feature::OutsideGlow,
    Feature::Alpha,
    Feature::Mixture,
    Feature::CutAndMixture,
    Feature::ViewFade,
    Feature::Decal,
    Feature::MovingTexture,
    Feature::Mirror,
    Feature::Facing,
    // The mesh has them so.
    Feature::VertexNoAlpha,
];

/// The numbers of a material that nothing moves and that mirrors nothing: the place in the texture
/// as it is, and no light of the surroundings. Every material with neither shares this one buffer,
/// so nothing of it is ever written anew.
const STILL: Handle<ShaderBuffer> = uuid_handle!("7a0d9c3e-54c1-4c0f-9d0b-3f6f2f1d6091");

/// The rows of [`STILL`] and of the buffer of a material that moves or mirrors: two rows of the
/// place in the texture, and the strength of the surroundings with whether they fade in the dark.
fn rows(moved: [[f32; 3]; 2], mirror: [f32; 4]) -> Vec<[f32; 4]> {
    let [across, down] = moved;
    vec![
        [across[0], across[1], across[2], 0.0],
        [down[0], down[1], down[2], 0.0],
        mirror,
    ]
}

fn buffer(moved: [[f32; 3]; 2], mirror: [f32; 4]) -> ShaderBuffer {
    ShaderBuffer::new(rows(moved, mirror), RenderAssetUsages::RENDER_WORLD)
}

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
    /// What moves its texture and what it mirrors, on the card: [`STILL`] for a material with
    /// neither, and a buffer of its own for one that has either, which [`move_textures`] keeps up
    /// to date.
    own: Handle<ShaderBuffer>,
    /// The picture of the surroundings, with six sides, when the part mirrors them.
    surroundings: Option<Handle<Image>>,
    /// How strongly each spot mirrors, when its file has a mask for it.
    mirror_mask: Option<Handle<Image>>,
    /// What moves the texture, as the file says it. Empty for a material whose texture does not move.
    motions: Vec<SurfaceMotion>,
    /// The strength of the surroundings, whether they fade in the dark, the light that is seen as
    /// white in the unit of the light around ([`LampState::WHITE`]), and one number free.
    mirror: [f32; 4],
}

/// What the graphics card gets of an [`InPlace`]. How the textures of the file are read stands in the bindings of the base.
#[derive(AsBindGroup)]
#[cfg_attr(
    not(target_vendor = "apple"),
    bindless(index_table(range(50..64), binding(100)))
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
    /// What moves the texture and what the material mirrors: [`STILL`] or a buffer of its own.
    #[cfg_attr(
        not(target_vendor = "apple"),
        storage(59, read_only, binding_array(105))
    )]
    #[cfg_attr(target_vendor = "apple", storage(59, read_only))]
    own: Handle<ShaderBuffer>,
    /// The picture of the surroundings, as six layers of one texture.
    #[texture(60, dimension = "2d_array")]
    #[sampler(61)]
    surroundings: Option<Handle<Image>>,
    /// How strongly each spot mirrors.
    #[texture(62, dimension = "2d_array")]
    #[sampler(63)]
    mirror_mask: Option<Handle<Image>>,
    found: Found,
}

/// What is known of the textures only when the graphics card has them: the layer of each on its page, and whether the
/// directions have a gloss, which is 1 then. For the surroundings the layer is only a sign that the card has them.
#[derive(ShaderType, Debug, Clone, Copy, PartialEq, Eq)]
struct Found {
    has_gloss: u32,
    colours: u32,
    directions: u32,
    glow: u32,
    shade: u32,
    surroundings: u32,
    mirror_mask: u32,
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
            own: self.own.clone(),
            surroundings: self.surroundings.clone(),
            mirror_mask: self.mirror_mask.clone(),
            found: Found {
                has_gloss: has_gloss(self.directions.as_ref(), here.images).into(),
                colours: here.layer(self.colours.as_ref()),
                directions: here.layer(self.directions.as_ref()),
                glow: here.layer(self.glow.as_ref()),
                shade: here.layer(self.shade.as_ref()),
                surroundings: here.layer(self.surroundings.as_ref()),
                mirror_mask: here.layer(self.mirror_mask.as_ref()),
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
            (60, 61, &self.surroundings),
            (62, 63, &self.mirror_mask),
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
    moves: bool,
    mirrors: bool,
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
            moves: part.material.motions.iter().any(moves_a_texture),
            mirrors: part.material.mirror.is_some()
                && image(part, TextureRole::Surroundings).is_some(),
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
            moves: !material.motions.is_empty(),
            mirrors: material.surroundings.is_some(),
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
            if key.moves && has_places {
                // The holes and the directions move with the texture.
                fragment.shader_defs.push(word("MOVING"));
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
        for (is_on, name) in [
            (key.is_shaded, "SHADED"),
            (key.has_bumps, "BUMPS"),
            (key.moves, "MOVING"),
            (key.mirrors, "MIRRORED"),
        ] {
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
                own_buffers.before(AssetEventSystems),
                move_textures
                    .after(own_buffers)
                    .after(TransformSystems::Propagate)
                    .after(VisibilitySystems::UpdateFrusta)
                    .after(SimulationLightSystems::UpdateDirectionalLightCascades)
                    .before(AssetEventSystems),
                outside::show.before(VisibilitySystems::VisibilityPropagate),
            ),
        );
    // The buffer that every material without a motion and without a mirror shares.
    app.world_mut()
        .resource_mut::<Assets<ShaderBuffer>>()
        .insert(&STILL, buffer([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], [0.0; 4]))
        .expect("a buffer with a name can always be put in");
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

/// A part whose texture moves with the time of the game. [`move_textures`] keeps the buffer of its
/// material up to date while a view sees the part. On a card that culls by itself the processor
/// cannot know what is out of the picture, so those parts are written all the same.
#[derive(Component, Debug, Clone)]
// state: presentation
pub(crate) struct MovesTexture {
    /// What moves, as the file says it.
    pub motions: Vec<SurfaceMotion>,
}

impl MovesTexture {
    /// The component for a part, when its texture moves by the time of the game.
    pub(crate) fn of(part: &Part) -> Option<Self> {
        let motions: Vec<_> = part
            .material
            .motions
            .iter()
            .filter(|motion| moves_a_texture(motion))
            .cloned()
            .collect();
        (!motions.is_empty()).then_some(Self { motions })
    }
}

/// Gives a material that moves or mirrors a buffer of its own, with the numbers of this frame in
/// it. Until then it shares [`STILL`], which says that nothing moves and nothing mirrors. It runs
/// before the events of the assets are sent, so that a new buffer reaches the card in the same frame
/// in which its material does, and it looks for what needs a buffer only in a frame in which a
/// material has come or changed. The materials are looked at before one is marked, so that a
/// material that needs no buffer of its own is not marked as changed: what is marked is prepared
/// anew for the card.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
#[allow(
    clippy::float_cmp,
    reason = "an all-zero row is the sentinel for a file that asks for no mirror, so the comparison is exact on purpose"
)]
fn own_buffers(
    mut materials: ResMut<'_, Assets<SurfaceMaterial>>,
    mut buffers: ResMut<'_, Assets<ShaderBuffer>>,
    time: Res<'_, ViewValues>,
) {
    if !materials.is_changed() {
        return;
    }
    let fresh: Vec<AssetId<SurfaceMaterial>> = materials
        .iter()
        .filter(|(_, material)| {
            material.extension.own == STILL
                && (!material.extension.motions.is_empty() || material.extension.mirror != [0.0; 4])
        })
        .map(|(id, _)| id)
        .collect();
    let seconds = time.time.as_secs_f64();
    for id in fresh {
        let Some(mut material) = materials.get_mut(id) else {
            continue;
        };
        let extension = &mut material.extension;
        let moved = moved_by(&extension.motions, seconds);
        extension.own = buffers.add(buffer(moved, extension.mirror));
    }
}

/// Keeps the textures that move with the time of the game up to date, for the parts that are seen.
/// It runs before the events of the assets are sent, as `view::send` of `nvengine-wgpu-seam` does for
/// the values that every material shares: what is written after them is drawn a frame late. It asks
/// [`Views`] by the box of the part, because Bevy checks `ViewVisibility` only after those events are
/// sent; a part that no camera and no light that throws a shadow sees costs nothing (one with a skin
/// counts as seen everywhere, as its box does not follow its pose), and one that
/// comes into sight is sent its numbers in the very frame in which it is first drawn, so the card
/// gets them in that frame. What did not change is not written to the card anew. The time is that of
/// the game, so a texture stands still while the game rests. On a card that culls by itself the
/// processor cannot know what is out of the picture, so those parts are written all the same, and
/// the card leaves them out of the picture.
#[allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
#[allow(
    clippy::type_complexity,
    reason = "a system asks one query for its parts, and what each part is asked with is named where it is used"
)]
fn move_textures(
    time: Res<'_, ViewValues>,
    materials: Res<'_, Assets<SurfaceMaterial>>,
    mut buffers: ResMut<'_, Assets<ShaderBuffer>>,
    views: Views,
    parts: Query<
        '_,
        '_,
        (
            &MeshMaterial3d<SurfaceMaterial>,
            &GlobalTransform,
            Option<&Aabb>,
            Has<NoCpuCulling>,
            Has<NoFrustumCulling>,
            Has<SkinnedMesh>,
            &MovesTexture,
        ),
    >,
    mut sent: Local<'_, HashMap<AssetId<SurfaceMaterial>, [[f32; 4]; 2]>>,
) {
    let seconds = time.time.as_secs_f64();
    let shadow = views.shadow_frusta();
    for (material, place, bounds, no_cpu_culling, no_frustum_culling, skinned, moves) in &parts {
        if !views.sees(
            &shadow,
            place,
            bounds,
            no_cpu_culling,
            no_frustum_culling,
            skinned,
        ) {
            continue;
        }
        let id = material.0.id();
        let Some(material) = materials.get(&material.0) else {
            continue;
        };
        let extension = &material.extension;
        // A new material shares STILL until own_buffers has given it a buffer of its own, which
        // already holds the numbers of its first frame.
        if extension.own == STILL {
            continue;
        }
        let moved = moved_by(&moves.motions, seconds);
        let [across, down] = moved;
        let rows = [
            [across[0], across[1], across[2], 0.0],
            [down[0], down[1], down[2], 0.0],
        ];
        if sent.get(&id) == Some(&rows) {
            continue;
        }
        buffers
            .insert(&extension.own, buffer(moved, extension.mirror))
            .expect("a buffer with a name can always be put in");
        sent.insert(id, rows);
    }
    // A material that is gone no longer holds the last numbers that were sent for it.
    sent.retain(|id, _| materials.get(*id).is_some());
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
            own: STILL,
            surroundings: None,
            mirror_mask: None,
            motions: Vec::new(),
            mirror: [0.0; 4],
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
    surface.extension.motions = part
        .material
        .motions
        .iter()
        .filter(|motion| moves_a_texture(motion))
        .cloned()
        .collect();
    // The surroundings are looked up only where the file asks for a mirror, and the mask with them.
    let mirror = part
        .material
        .mirror
        .filter(|_| image(part, TextureRole::Surroundings).is_some());
    if let Some(mirror) = mirror {
        surface.extension.surroundings = image(part, TextureRole::Surroundings).cloned();
        surface.extension.mirror_mask = image(part, TextureRole::MirrorMask).cloned();
        surface.extension.mirror = [
            mirror.strength,
            f32::from(mirror.fades_in_the_dark),
            LampState::WHITE,
            0.0,
        ];
    }
    surface
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::asset::AssetApp;
    use bevy::camera::primitives::{Aabb, Frustum};
    use bevy::camera::visibility::{Visibility, VisibilityPlugin};
    use bevy::camera::{Camera, CameraProjectionPlugin, PerspectiveProjection, Projection};
    use bevy::ecs::message::{MessageCursor, Messages};
    use bevy::math::Vec3;
    use bevy::render::storage::ShaderBufferData;
    use bevy::transform::TransformPlugin;
    use bevy::transform::components::{GlobalTransform, Transform};
    use nvdata_nif::motion::{Channel, Curve, Key, Movement};
    use nvengine_assets::AssetPlugins;
    use nvengine_assets::material::{Changes, TextureChange, Timing};

    use super::*;

    /// A motion that moves the texture across, once in four seconds, and then begins again.
    fn across() -> SurfaceMotion {
        SurfaceMotion {
            changes: Changes::Texture {
                of_shader: true,
                slot: 0,
                change: TextureChange::MoveAcross,
            },
            timing: Timing {
                start: Some(0.0),
                stop: Some(4.0),
                ..Timing::default()
            },
            movement: Some(Movement::Number(Channel {
                rest: Some([0.0]),
                curve: Some(Curve::Linear(vec![
                    Key {
                        time: 0.0,
                        value: [0.0],
                    },
                    Key {
                        time: 4.0,
                        value: [1.0],
                    },
                ])),
            })),
            pictures: Vec::new(),
        }
    }

    /// The systems without a graphics card: what they write is read from the assets.
    fn writing() -> App {
        let mut app = App::new();
        app.add_plugins(AssetPlugins)
            .init_asset::<SurfaceMaterial>()
            .init_asset::<ShaderBuffer>()
            .insert_resource(ViewValues::default())
            .insert_resource(ViewBuffer(Handle::default()));
        app.add_systems(PostUpdate, own_buffers.before(AssetEventSystems));
        app
    }

    /// How many materials were marked as changed since the cursor was last read.
    fn marked(
        app: &App,
        cursor: &mut MessageCursor<AssetEvent<SurfaceMaterial>>,
    ) -> Vec<AssetId<SurfaceMaterial>> {
        let messages = app
            .world()
            .resource::<Messages<AssetEvent<SurfaceMaterial>>>();
        cursor
            .read(messages)
            .filter_map(|event| match event {
                AssetEvent::Modified { id } => Some(*id),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_material_that_needs_no_buffer_of_its_own_is_not_marked_as_changed() {
        let mut app = writing();
        let values = ViewBuffer(Handle::default());
        let (plain_ones, moving) = {
            let mut materials = app.world_mut().resource_mut::<Assets<SurfaceMaterial>>();
            let plain_ones: Vec<_> = (0..100)
                .map(|_| materials.add(in_place(plain(), &values)))
                .collect();
            let mut material = in_place(plain(), &values);
            material.extension.motions = vec![across()];
            let moving = materials.add(material);
            (plain_ones, moving)
        };
        let mut cursor = MessageCursor::default();
        // One frame: the buffer is given, and what was marked is sent out in that same frame.
        app.update();
        assert_eq!(
            marked(&app, &mut cursor),
            [moving.id()],
            "a material that needs no buffer of its own was marked as changed"
        );
        let materials = app.world().resource::<Assets<SurfaceMaterial>>();
        for handle in &plain_ones {
            assert_eq!(materials.get(handle).unwrap().extension.own, STILL);
        }
        assert_ne!(materials.get(&moving).unwrap().extension.own, STILL);
    }

    /// How many buffers were written anew since the cursor was last read.
    fn written(app: &App, cursor: &mut MessageCursor<AssetEvent<ShaderBuffer>>) -> usize {
        let messages = app.world().resource::<Messages<AssetEvent<ShaderBuffer>>>();
        cursor
            .read(messages)
            .filter(|event| matches!(event, AssetEvent::Modified { .. }))
            .count()
    }

    /// The numbers a buffer holds, as rows of four.
    fn rows_of(buffers: &Assets<ShaderBuffer>, own: &Handle<ShaderBuffer>) -> Vec<f32> {
        let ShaderBufferData::Initialized { data, .. } = &buffers.get(own).unwrap().data else {
            panic!("the buffer of a moving material has no numbers");
        };
        data.as_chunks::<4>()
            .0
            .iter()
            .map(|bytes| f32::from_le_bytes(*bytes))
            .collect()
    }

    #[test]
    fn what_no_view_sees_costs_no_write_and_what_comes_into_sight_is_sent_at_once() {
        let mut app = writing();
        app.add_plugins(TransformPlugin)
            .add_plugins(VisibilityPlugin)
            .add_plugins(CameraProjectionPlugin);
        app.add_systems(
            PostUpdate,
            move_textures
                .after(own_buffers)
                .after(TransformSystems::Propagate)
                .after(VisibilitySystems::UpdateFrusta)
                .after(SimulationLightSystems::UpdateDirectionalLightCascades)
                .before(AssetEventSystems),
        );
        // The eye of the player, looking along -Z from (0, 0, 10).
        let eye = |at: Vec3| {
            (
                Camera::default(),
                Projection::Perspective(PerspectiveProjection::default()),
                Frustum::default(),
                Transform::from_translation(at),
            )
        };
        app.world_mut().spawn(eye(Vec3::new(0.0, 0.0, 10.0)));
        // Two hundred parts behind the camera, each with a material whose texture moves.
        let values = ViewBuffer(Handle::default());
        let mut handles = Vec::new();
        for one in 0..200 {
            let mut material = in_place(plain(), &values);
            material.extension.motions = vec![across()];
            let handle = app
                .world_mut()
                .resource_mut::<Assets<SurfaceMaterial>>()
                .add(material);
            handles.push(handle.clone());
            #[allow(
                clippy::cast_precision_loss,
                reason = "two hundred parts stand a hundredth apart"
            )]
            app.world_mut().spawn((
                MeshMaterial3d(handle),
                MovesTexture {
                    motions: vec![across()],
                },
                GlobalTransform::from(Transform::from_translation(Vec3::new(
                    one as f32 * 0.01,
                    0.0,
                    30.0,
                ))),
                Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5)),
                Visibility::default(),
            ));
        }
        let mut cursor = MessageCursor::default();
        // The first frame gives every material its buffer. The time goes on while no view sees
        // the parts, and their numbers change underneath: nothing is written.
        app.update();
        app.world_mut().resource_mut::<ViewValues>().time = Duration::from_secs(1);
        app.update();
        app.update();
        assert_eq!(
            written(&app, &mut cursor),
            0,
            "a part out of sight was written"
        );
        // A second camera comes, from which the parts are in the picture. In the very frame in
        // which they are first seen, every one is sent its numbers, and the events of the writes
        // are sent out in that same frame.
        app.world_mut().spawn(eye(Vec3::new(0.0, 0.0, 60.0)));
        app.update();
        assert_eq!(
            written(&app, &mut cursor),
            200,
            "not all were written in the frame in which they came into sight"
        );
        let materials = app.world().resource::<Assets<SurfaceMaterial>>();
        let buffers = app.world().resource::<Assets<ShaderBuffer>>();
        let [across, down] = moved_by(&[across()], 1.0);
        for handle in &handles {
            let own = &materials.get(handle).unwrap().extension.own;
            let rows = rows_of(buffers, own);
            assert_eq!(
                &rows[0..3],
                &across,
                "not sent in the frame it is first seen"
            );
            assert_eq!(&rows[4..7], &down);
        }
        // The time stands still: what did not change is not written anew.
        app.update();
        assert_eq!(
            written(&app, &mut cursor),
            0,
            "what did not change was written anew"
        );
    }
}
