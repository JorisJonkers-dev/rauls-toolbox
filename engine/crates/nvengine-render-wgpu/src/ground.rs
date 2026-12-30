// SPDX-License-Identifier: GPL-3.0-only

//! From the ground of a frame to what Bevy draws of it.
//!
//! Each quarter of a cell is one mesh with one material. The material is Bevy's own with the colours and the shape of
//! `ground.wesl`, so the ground takes the light and the shadows like everything else, and throws its own.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use bevy::app::{App, Update};
use bevy::asset::{Asset, Assets, Handle, RenderAssetUsages, uuid_handle};
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Local, ParamSet, Res, ResMut};
use bevy::image::{Image, ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::math::{UVec4, Vec3, Vec4};
use bevy::mesh::{Indices, Mesh, Mesh3d, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
    MeshMaterial3d, StandardMaterial,
};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    TextureDimension, TextureFormat,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::{Shader, ShaderRef};
use nvengine_assets::{AssetLoader, TextureKind};
use nvengine_looks::{Line, add_line};
use nvengine_loop::Stage;
use nvengine_render::{
    CellId, GroundState, LandTexture, LayerState, QuarterState, StillToCome, light_of_number,
};
use nvengine_settings::{SettingDef, SettingKey, Settings, declare};
use nvengine_wgpu_seam::{ROOFS, ReadyMaterialPlugin, ViewBuffer, WALLS, normals};
use nvengine_world::Portion;

use crate::backend::{Inbox, WgpuBackend};
use crate::pages::{Here, OnPages, Picture, bind_on_pages};
use crate::surface;

/// Whether the ground shines where its textures say so. It is off in the original style, because the ground of the game does
/// not shine: `[documented]` by the guide Viva New Vegas, which has a mod for it.
pub const SPECULAR: SettingKey<bool> = SettingKey::new("graphics.terrain-specular");

/// The most textures on top of the first that a quarter is drawn with. The editor of the game makes no more: claim C19
/// of `specs/records/cell-world-land.md`.
const LAYERS: usize = 8;
/// How often a texture is there along one side of a quarter, so once in 3.7 metres. That is a choice of this engine:
/// what the game does is not known.
const TIMES: f32 = 8.0;
/// A texture is seen from the side here more than anywhere else. With one sample for each pixel it would be a smear a few
/// steps from the camera.
const SAMPLES_ALONG: u16 = 8;
/// The colour of a quarter without a texture.
const PLAIN: [u8; 4] = [126, 118, 102, 255];
/// What a new cell costs in the rest of its first frame. The meshes and the opacities of its four quarters go to the card.
const LATER: Duration = Duration::from_micros(250);

/// Bevy's own material, with the colours and the shape of the ground.
pub type GroundMaterial = ExtendedMaterial<StandardMaterial, Cover>;

/// What a quarter is covered with. The numbers are those in `ground.wesl`, which counts on it that those of the layers follow each
/// other.
///
/// Where the card can, one list has the textures of every quarter, as with [things](crate::surface::InPlace) and for the same
/// reason not on the systems of Apple. Without that each quarter is drawn by itself, and hundreds of them are in the picture of a
/// wide land: once for the depth, once for the shadows of each distance and once for the colours.
///
/// Each texture is a layer of a [page](crate::pages).
#[derive(Asset, TypePath, Debug, Clone)]
pub struct Cover {
    /// How every texture of the ground is read. Only its sampler is used: one for all of them, because some graphics
    /// cards take no more than 16 in one material.
    plain: Handle<Image>,
    /// The colours of the texture that covers all of it, and of those on it.
    colours: [Option<Handle<Image>>; LAYERS + 1],
    /// The directions of each texture, with the gloss in the alpha. One without them has no picture here, and its shine says
    /// so.
    ways: [Option<Handle<Image>>; LAYERS + 1],
    /// How much the first four layers cover at each point of the quarter, one in each colour, and the same of the last four.
    opacities: [Handle<Image>; 2],
    /// The values of the view.
    values: Handle<ShaderBuffer>,
    /// What is under a roof, and stays dry.
    roofs: Handle<ShaderBuffer>,
    /// Where the light of lamps ends.
    walls: Handle<ShaderBuffer>,
    /// What the records say. A file without a gloss is found when the graphics card has it.
    shines: Shines,
}

/// The number of the first one of [`Cover::colours`], which are followed by the rest.
const COLOURS_AT: u32 = 101;
/// The same of [`Cover::ways`].
const WAYS_AT: u32 = 116;
/// Those of [`Cover::opacities`].
const OPACITIES_AT: [u32; 2] = [110, 112];

/// What the graphics card gets of a [`Cover`].
#[derive(AsBindGroup)]
#[cfg_attr(
    not(target_vendor = "apple"),
    bindless(index_table(range(58..126), binding(127)))
)]
#[data(115, Shines, binding_array(128))]
pub struct Bound {
    #[texture(113)]
    #[sampler(100)]
    plain: Handle<Image>,
    #[texture(101, dimension = "2d_array")]
    base: Option<Handle<Image>>,
    #[texture(102, dimension = "2d_array")]
    layer_0: Option<Handle<Image>>,
    #[texture(103, dimension = "2d_array")]
    layer_1: Option<Handle<Image>>,
    #[texture(104, dimension = "2d_array")]
    layer_2: Option<Handle<Image>>,
    #[texture(105, dimension = "2d_array")]
    layer_3: Option<Handle<Image>>,
    #[texture(106, dimension = "2d_array")]
    layer_4: Option<Handle<Image>>,
    #[texture(107, dimension = "2d_array")]
    layer_5: Option<Handle<Image>>,
    #[texture(108, dimension = "2d_array")]
    layer_6: Option<Handle<Image>>,
    #[texture(109, dimension = "2d_array")]
    layer_7: Option<Handle<Image>>,
    #[texture(110, dimension = "2d_array")]
    #[sampler(111)]
    opacity_0: Handle<Image>,
    #[texture(112, dimension = "2d_array")]
    opacity_4: Handle<Image>,
    #[texture(116, dimension = "2d_array")]
    base_way: Option<Handle<Image>>,
    #[texture(117, dimension = "2d_array")]
    way_0: Option<Handle<Image>>,
    #[texture(118, dimension = "2d_array")]
    way_1: Option<Handle<Image>>,
    #[texture(119, dimension = "2d_array")]
    way_2: Option<Handle<Image>>,
    #[texture(120, dimension = "2d_array")]
    way_3: Option<Handle<Image>>,
    #[texture(121, dimension = "2d_array")]
    way_4: Option<Handle<Image>>,
    #[texture(122, dimension = "2d_array")]
    way_5: Option<Handle<Image>>,
    #[texture(123, dimension = "2d_array")]
    way_6: Option<Handle<Image>>,
    #[texture(124, dimension = "2d_array")]
    way_7: Option<Handle<Image>>,
    #[cfg_attr(
        not(target_vendor = "apple"),
        storage(114, read_only, binding_array(129))
    )]
    #[cfg_attr(target_vendor = "apple", storage(114, read_only))]
    values: Handle<ShaderBuffer>,
    /// What is under a roof, and stays dry.
    #[cfg_attr(
        not(target_vendor = "apple"),
        storage(125, read_only, binding_array(130))
    )]
    #[cfg_attr(target_vendor = "apple", storage(125, read_only))]
    roofs: Handle<ShaderBuffer>,
    /// Where the light of lamps ends. `walls.wesl` of the seam says at which numbers it is, in a list and by itself. A card that
    /// has no lists of buffers, as with Direct3D 12, takes the second one.
    #[cfg_attr(
        not(target_vendor = "apple"),
        storage(58, read_only, binding_array(104))
    )]
    #[cfg_attr(target_vendor = "apple", storage(58, read_only))]
    walls: Handle<ShaderBuffer>,
    /// What the records say. A file without a gloss is found when the graphics card has it.
    shines: Shines,
}

/// The numbers from 100 up, in fours.
const FOURS: usize = 7;

/// How each texture shines, the first one and those on it: 1 if it has directions, 1 if they have a gloss, and the exponent.
#[derive(ShaderType, Debug, Clone, Copy, PartialEq, Default)]
struct Shines {
    each: [Vec4; LAYERS + 1],
    /// The layer that each texture has on its page, by its number counted from 100. That is known when the graphics card has it.
    layers: [UVec4; FOURS],
    /// 1 with [`SPECULAR`], and 0 without it.
    strength: f32,
}

impl Shines {
    fn new(quarter: &QuarterState, strength: f32) -> Self {
        let mut shines = Self {
            strength,
            ..Self::default()
        };
        for (shine, texture) in shines.each.iter_mut().zip(textures(quarter)) {
            if let Some(directions) = texture.and_then(|files| files.directions.as_ref()) {
                let gloss = directions.gloss.map(f32::from);
                let has_gloss = f32::from(u8::from(gloss.is_some()));
                *shine = Vec4::new(1.0, has_gloss, gloss.unwrap_or_default(), 0.0);
            }
        }
        shines
    }
}

/// The shader of the ground. It has a name, because the same one draws the picture of the normals.
const SHADER: Handle<Shader> = uuid_handle!("7a0d9c3e-54c1-4c0f-9d0b-3f6f2f1d6070");

impl From<&Bound> for Shines {
    fn from(bound: &Bound) -> Self {
        bound.shines
    }
}

impl OnPages for Cover {
    type Bound = Bound;

    fn bound(&self, here: &Here<'_>) -> Bound {
        let mut shines = self.shines;
        for (shine, ways) in shines.each.iter_mut().zip(&self.ways) {
            if !surface::has_gloss(ways.as_ref(), here.images) {
                shine.y = 0.0;
            }
        }
        for picture in self.pictures() {
            let number = picture.texture as usize - 100;
            shines.layers[number / 4][number % 4] = here.layer(picture.image);
        }
        let [
            base,
            layer_0,
            layer_1,
            layer_2,
            layer_3,
            layer_4,
            layer_5,
            layer_6,
            layer_7,
        ] = self.colours.clone();
        let [
            base_way,
            way_0,
            way_1,
            way_2,
            way_3,
            way_4,
            way_5,
            way_6,
            way_7,
        ] = self.ways.clone();
        let [opacity_0, opacity_4] = self.opacities.clone();
        Bound {
            plain: self.plain.clone(),
            base,
            layer_0,
            layer_1,
            layer_2,
            layer_3,
            layer_4,
            layer_5,
            layer_6,
            layer_7,
            opacity_0,
            opacity_4,
            base_way,
            way_0,
            way_1,
            way_2,
            way_3,
            way_4,
            way_5,
            way_6,
            way_7,
            values: self.values.clone(),
            roofs: self.roofs.clone(),
            walls: self.walls.clone(),
            shines,
        }
    }

    fn pictures(&self) -> impl Iterator<Item = Picture<'_>> {
        let colours = (COLOURS_AT..).zip(&self.colours);
        let ways = (WAYS_AT..).zip(&self.ways);
        let layers = colours
            .chain(ways)
            .map(|(texture, image)| (texture, image.as_ref()));
        let opacities = OPACITIES_AT
            .into_iter()
            .zip(self.opacities.iter().map(Some));
        // One sampler reads all of the ground, and it stands in the bindings by itself.
        layers.chain(opacities).map(|(texture, image)| Picture {
            texture,
            sampler: None,
            image,
        })
    }
}

bind_on_pages!(Cover, CoverKey);

/// By what the shader of a quarter differs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CoverKey {
    /// One of its textures has directions. Without one the shader does not know of them, so the picture is to the last bit
    /// the one that it was before directions were read.
    directions: bool,
}

impl From<&Cover> for CoverKey {
    fn from(cover: &Cover) -> Self {
        Self {
            directions: cover.shines.each != Shines::default().each,
        }
    }
}

impl MaterialExtension for Cover {
    fn fragment_shader() -> ShaderRef {
        SHADER.into()
    }

    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(fragment) = &mut descriptor.fragment
            && key.bind_group_data.directions
        {
            fragment.shader_defs.push("DIRECTIONS".into());
            normals::draw_with(descriptor, &SHADER);
        }
        normals::work_out(descriptor);
        Ok(())
    }
}

/// The ground that is in the picture.
#[derive(Resource)]
// state: presentation
struct Laid {
    inbox: Inbox,
    cells: HashMap<CellId, [Entity; 4]>,
    /// Those that are still to be laid, the next one first. One that changes is laid as it was until then.
    coming: VecDeque<(CellId, Arc<GroundState>)>,
    /// One pixel, for a quarter without a texture.
    plain: Handle<Image>,
    /// For a quarter with fewer layers than there is room for.
    nothing: Handle<Image>,
    /// How strongly the ground shines: [`Shines::strength`] of every material.
    strength: f32,
}

/// Adds the shader and the system that keeps the ground up to date with this backend.
pub fn add(app: &mut App, backend: &WgpuBackend) {
    surface::name_shader(app, &SHADER, "ground.wesl", include_str!("ground.wesl"));
    app.add_plugins(ReadyMaterialPlugin::<GroundMaterial>::default());
    add_line(app, Line::of(SPECULAR).beautiful([true; 4]));
    add_systems(app, backend);
}

fn def() -> SettingDef {
    let about = "The ground shines where its textures have gloss, as with a mod for the original game. Without it the ground is \
                 dull.";
    SettingDef::switch(SPECULAR, "Terrain specular", about, false).graphics_addition()
}

fn add_systems(app: &mut App, backend: &WgpuBackend) {
    let mut images = app.world_mut().resource_mut::<Assets<Image>>();
    let laid = Laid {
        inbox: backend.inbox(),
        cells: HashMap::new(),
        coming: VecDeque::new(),
        plain: images.add(plain()),
        nothing: images.add(opacity(&[])),
        strength: 0.0,
    };
    declare(app, [def()]);
    app.insert_resource(laid)
        .init_resource::<Portion>()
        .init_resource::<StillToCome>()
        .add_systems(
            Update,
            (read_again, polish, lay).chain().after(Stage::Present),
        );
}

/// Makes the materials again when the textures of the ground are read in another way, which a setting changes while the engine
/// runs. A material is drawn as they were read when it was made.
fn read_again(
    laid: Res<'_, Laid>,
    images: Res<'_, Assets<Image>>,
    mut materials: ResMut<'_, Assets<GroundMaterial>>,
    mut last: Local<'_, Option<u16>>,
) {
    let plain = images.get(&laid.plain).map(|image| &image.sampler);
    let Some(ImageSampler::Descriptor(sampler)) = plain else {
        return;
    };
    let now = sampler.anisotropy_clamp;
    if last.replace(now).is_some_and(|last| last != now) {
        materials.iter_mut().for_each(drop);
    }
}

/// Follows [`SPECULAR`]. The ground that is there already gets the other strength too.
fn polish(
    settings: Res<'_, Settings>,
    mut laid: ResMut<'_, Laid>,
    mut materials: ResMut<'_, Assets<GroundMaterial>>,
) {
    let strength = f32::from(u8::from(settings.get(SPECULAR)));
    if (strength - laid.strength).abs() < f32::EPSILON {
        return;
    }
    laid.strength = strength;
    for (_, material) in materials.iter_mut() {
        material.extension.shines.strength = strength;
    }
}

/// Takes away what a frame names, and lays as much of the rest as the portion of this frame allows. Touches nothing else.
#[expect(
    clippy::too_many_arguments,
    reason = "a system takes one parameter for each thing it reads or writes"
)]
fn lay(
    mut commands: Commands<'_, '_>,
    mut laid: ResMut<'_, Laid>,
    mut meshes: ResMut<'_, Assets<Mesh>>,
    mut materials: ResMut<'_, Assets<GroundMaterial>>,
    mut images: ParamSet<'_, '_, (ResMut<'_, Assets<Image>>, AssetLoader<'_, Image>)>,
    values: Res<'_, ViewBuffer>,
    portion: Res<'_, Portion>,
    mut still_to_come: ResMut<'_, StillToCome>,
) {
    let (changes, off) = laid
        .inbox
        .with(|news| (std::mem::take(&mut news.ground), news.off));
    let mut gone = Vec::new();
    if off {
        gone.extend(laid.cells.drain().map(|(_, quarters)| quarters));
        laid.coming.clear();
    } else {
        laid.coming.retain(|(id, _)| !changes.contains_key(id));
        for (id, state) in changes {
            match state {
                Some(state) => laid.coming.push_back((id, state)),
                None => gone.extend(laid.cells.remove(&id)),
            }
        }
    }
    let portion = portion.begins();
    while let Some((id, state)) = laid.coming.pop_front() {
        let quarters = [0, 1, 2, 3].map(|quarter| {
            let opacities = opacities(&state.quarters[quarter]);
            let opacities = opacities.map(|image| image.map(|image| images.p0().add(image)));
            let cover = cover(
                &laid,
                &state.quarters[quarter],
                opacities,
                &values,
                &mut images.p1(),
            );
            let material = GroundMaterial {
                base: surface::plain(),
                extension: cover,
            };
            let parts = (
                Mesh3d(meshes.add(mesh(&state, quarter))),
                MeshMaterial3d(materials.add(material)),
            );
            commands.spawn(parts).id()
        });
        gone.extend(laid.cells.insert(id, quarters));
        portion.costs(LATER);
        if portion.is_over() {
            break;
        }
    }
    for quarter in gone.into_iter().flatten() {
        commands.entity(quarter).despawn();
    }
    let left = laid.coming.len();
    if still_to_come.cells != left {
        still_to_come.cells = left;
    }
}

/// The mesh of a quarter. Its texture places go from 0 to [`TIMES`], to the east and to the south.
fn mesh(ground: &GroundState, quarter: usize) -> Mesh {
    let (mut places, mut normals, mut uv, mut colours) = (vec![], vec![], vec![], vec![]);
    #[allow(
        clippy::cast_precision_loss,
        reason = "a quarter has 17 points along a side"
    )]
    let along = |point: usize| point as f32 / (GroundState::QUARTER_SIDE - 1) as f32;
    for ([x, y], point) in ground.quarter(quarter) {
        places.push(point.place.to_array());
        normals.push(point.normal.to_array());
        uv.push([along(x) * TIMES, (1.0 - along(y)) * TIMES]);
        // The colours of the textures are multiplied by it: `numbers.wesl` of the seam.
        let number = Vec3::from_array(point.colour.map(f32::from)) / 255.0;
        colours.push(light_of_number(number).extend(1.0).to_array());
    }
    let triangles = GroundState::triangles().into_flattened();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        // Nobody else needs it, so it goes to the graphics card and is not kept here.
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U16(triangles))
}

/// The textures of a quarter: the one that covers all of it and those on it. More than there is room for are left out, from
/// the last one down.
fn textures(quarter: &QuarterState) -> impl Iterator<Item = Option<&LandTexture>> {
    let layers = quarter.layers.iter().map(|layer| layer.texture.as_ref());
    std::iter::once(quarter.base.as_ref()).chain(layers.take(LAYERS))
}

/// What a quarter is covered with.
fn cover(
    laid: &Laid,
    quarter: &QuarterState,
    [opacity_0, opacity_4]: [Option<Handle<Image>>; 2],
    values: &ViewBuffer,
    loader: &mut AssetLoader<'_, Image>,
) -> Cover {
    let mut colours = [const { None }; LAYERS + 1];
    let mut ways = [const { None }; LAYERS + 1];
    for (at, texture) in textures(quarter).enumerate() {
        let Some(files) = texture else {
            colours[at] = Some(laid.plain.clone());
            continue;
        };
        colours[at] = Some(loader.load(&files.colours, TextureKind::Colour));
        let directions = files.directions.as_ref();
        ways[at] = directions.map(|files| loader.load(&files.file, TextureKind::Values));
    }
    Cover {
        plain: laid.plain.clone(),
        colours,
        ways,
        opacities: [opacity_0, opacity_4].map(|one| one.unwrap_or_else(|| laid.nothing.clone())),
        values: values.0.clone(),
        roofs: ROOFS,
        walls: WALLS,
        shines: Shines::new(quarter, laid.strength),
    }
}

/// How much the first four layers cover, and the last four. Nothing where there is none.
fn opacities(quarter: &QuarterState) -> [Option<Image>; 2] {
    let layers = &quarter.layers[..quarter.layers.len().min(LAYERS)];
    let mut fours = layers.chunks(4).map(opacity);
    [fours.next(), fours.next()]
}

/// A picture with a pixel for each point of a quarter. The graphics card mixes the pixels between the points, so each
/// point has the opacity of the plugin, and what is between them goes from one to the next.
fn opacity(layers: &[LayerState]) -> Image {
    let points = 0..GroundState::QUARTER_SIDE * GroundState::QUARTER_SIDE;
    let pixels = points.flat_map(|point| {
        [0, 1, 2, 3].map(|layer| layers.get(layer).map_or(0, |layer| layer.opacity[point]))
    });
    let side = u32::try_from(GroundState::QUARTER_SIDE).expect("it is 17");
    image(side, TextureFormat::Rgba8Unorm, pixels.collect())
}

/// One pixel, with the sampler for all textures of the ground.
fn plain() -> Image {
    let mut image = image(1, TextureFormat::Rgba8UnormSrgb, PLAIN.to_vec());
    let mut sampler = ImageSamplerDescriptor {
        anisotropy_clamp: SAMPLES_ALONG,
        ..ImageSamplerDescriptor::linear()
    };
    sampler.set_address_mode(ImageAddressMode::Repeat);
    image.sampler = ImageSampler::Descriptor(sampler);
    image
}

fn image(side: u32, format: TextureFormat, pixels: Vec<u8>) -> Image {
    let extent = Extent3d {
        width: side,
        height: side,
        depth_or_array_layers: 1,
    };
    let usage = RenderAssetUsages::RENDER_WORLD;
    let mut image = Image::new(extent, TextureDimension::D2, pixels, format, usage);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::linear());
    image
}

#[cfg(test)]
mod tests {
    use bevy::asset::AssetApp;
    use bevy::math::Vec3;
    use nvdata_resolve::FormId;
    use nvengine_assets::AssetPlugins;
    use nvengine_render::{GroundPoint, LandDirections, RenderBackend, SceneFrame};
    use nvengine_settings::SettingValue;

    use super::*;

    /// A texture without directions.
    fn smooth(number: u8) -> LandTexture {
        LandTexture {
            colours: format!("textures/made/{number}.dds").into(),
            directions: None,
        }
    }

    /// One with directions, and with this exponent for their gloss.
    fn rough(gloss: Option<u8>) -> LandTexture {
        let file = "textures/made/rough_n.dds".into();
        LandTexture {
            directions: Some(LandDirections { file, gloss }),
            ..smooth(20)
        }
    }

    /// A flat cell whose quarters have so many layers. The layer with the number `n` has the opacity `n + 1` at the point
    /// `n`, and nothing elsewhere.
    fn state(layers: u8) -> GroundState {
        let layer = |number: u8| {
            let mut opacity = vec![0; GroundState::QUARTER_SIDE * GroundState::QUARTER_SIDE];
            opacity[usize::from(number)] = number + 1;
            LayerState {
                texture: Some(smooth(number)),
                opacity: opacity.into(),
            }
        };
        let quarter = QuarterState {
            base: None,
            layers: (0..layers).map(layer).collect(),
        };
        let point = |number: usize| GroundPoint {
            #[allow(clippy::cast_precision_loss, reason = "there are 1089")]
            place: Vec3::X * number as f32,
            normal: Vec3::Y,
            colour: [255, 188, 0],
        };
        GroundState {
            points: (0..GroundState::SIDE * GroundState::SIDE)
                .map(point)
                .collect(),
            quarters: [0; 4].map(|_| quarter.clone()),
        }
    }

    /// The systems without a graphics card.
    struct Laying {
        app: App,
        backend: WgpuBackend,
        frame: SceneFrame,
    }

    impl Laying {
        fn new() -> Self {
            let mut app = App::new();
            let backend = WgpuBackend::default();
            app.add_plugins(AssetPlugins)
                .init_asset::<GroundMaterial>()
                .insert_resource(ViewBuffer(Handle::default()));
            add_systems(&mut app, &backend);
            app.update();
            let frame = SceneFrame::default();
            Self {
                app,
                backend,
                frame,
            }
        }

        fn frame(&mut self, change: impl FnOnce(&mut SceneFrame)) {
            self.frame.ground.begin();
            change(&mut self.frame);
            self.backend.submit(&self.frame);
            self.app.update();
        }

        /// How many entities, meshes, materials and pictures there are.
        fn count(&self) -> [usize; 4] {
            let world = self.app.world();
            let entities = usize::try_from(world.entities().count_spawned()).unwrap();
            [
                entities,
                world.resource::<Assets<Mesh>>().len(),
                world.resource::<Assets<GroundMaterial>>().len(),
                world.resource::<Assets<Image>>().len(),
            ]
        }
    }

    fn cell(number: u32) -> CellId {
        CellId(FormId::from_parts(0, number).unwrap())
    }

    #[test]
    fn a_camera_that_flies_over_a_hundred_cells_leaves_nothing_behind() {
        let mut laying = Laying::new();
        let before = laying.count();
        let ground = Arc::new(state(5));
        let mut most = [0; 4];
        for number in 1..=110 {
            laying.frame(|frame| {
                let ground = Arc::clone(&ground);
                frame.ground.set(cell(number), Arc::clone(&ground), ground);
                if number > 9 {
                    frame.ground.remove(cell(number - 9));
                }
            });
            let now = laying.count();
            most = [0, 1, 2, 3].map(|at| most[at].max(now[at] - before[at]));
        }
        // Nine cells of four quarters, and those that go in the frame in which the next one comes.
        let [entities, meshes, materials, images] = most;
        assert_eq!(entities, 9 * 4);
        assert!((36..=40).contains(&meshes), "{most:?}");
        assert!((36..=40).contains(&materials), "{most:?}");
        // Two pictures with opacities for each quarter, which go a frame after its material, and the five textures that all
        // of them share.
        assert!((72..=2 * 44 + 5).contains(&images), "{most:?}");

        laying.frame(|frame| (100..=110).for_each(|number| frame.ground.remove(cell(number))));
        laying.frame(|_| {});
        laying.frame(|_| {});
        assert_eq!(laying.count(), before);
    }

    #[test]
    fn many_cells_are_laid_over_many_frames_and_one_that_changes_leaves_no_hole() {
        let mut laying = Laying::new();
        laying
            .app
            .insert_resource(Portion::of(Some(Duration::ZERO)));
        let before = laying.count()[0];
        let set = |frame: &mut SceneFrame, number, layers| {
            let ground = Arc::new(state(layers));
            frame.ground.set(cell(number), Arc::clone(&ground), ground);
        };
        let shows = |laying: &Laying| {
            let left = laying.app.world().resource::<StillToCome>().cells;
            ((laying.count()[0] - before) / 4, left)
        };
        laying.frame(|frame| {
            for number in [4, 3, 2] {
                set(frame, number, 1);
            }
        });
        assert_eq!(shows(&laying), (1, 2));
        laying.frame(|frame| frame.ground.remove(cell(3)));
        assert_eq!(shows(&laying), (2, 0));
        // One changes and one comes, and the first stays as it was until it is its turn.
        laying.frame(|frame| [1, 2].into_iter().for_each(|number| set(frame, number, 2)));
        assert_eq!(shows(&laying), (3, 1));
        laying.frame(|_| {});
        assert_eq!(shows(&laying), (3, 0));
        laying.frame(|frame| {
            for number in [1, 2, 4] {
                frame.ground.remove(cell(number));
            }
        });
        assert_eq!(shows(&laying), (0, 0));
    }

    #[test]
    fn another_backend_takes_the_ground_away() {
        let mut laying = Laying::new();
        let ground = Arc::new(state(1));
        laying.frame(|frame| frame.ground.set(cell(1), Arc::clone(&ground), ground));
        let entities = laying.count()[0];
        laying.backend = WgpuBackend::default();
        laying.app.update();
        assert_eq!(laying.count()[0], entities - 4);
    }

    #[test]
    fn each_layer_has_its_own_colour_of_a_picture_and_the_ninth_has_none() {
        let quarter = &state(9).quarters[0];
        let [first, last] = opacities(quarter);
        let points = |image: Option<Image>| image.unwrap().data.unwrap();
        let (first, last) = (points(first), points(last));
        assert_eq!(first.len(), 17 * 17 * 4);
        assert_eq!(
            first[..20],
            [1, 0, 0, 0, 0, 2, 0, 0, 0, 0, 3, 0, 0, 0, 0, 4, 0, 0, 0, 0]
        );
        assert_eq!(last[..16], [0; 16]);
        assert_eq!(
            last[16..32],
            [5, 0, 0, 0, 0, 6, 0, 0, 0, 0, 7, 0, 0, 0, 0, 8]
        );
        assert!(last[32..].iter().all(|opacity| *opacity == 0));
        assert_eq!(
            opacities(&state(0).quarters[0]).map(|image| image.is_some()),
            [false; 2]
        );
        assert_eq!(
            opacities(&state(4).quarters[0]).map(|image| image.is_some()),
            [true, false]
        );
    }

    #[test]
    fn each_texture_has_its_own_shine_and_a_quarter_without_directions_has_none() {
        let mut quarter = state(9).quarters[0].clone();
        assert_eq!(Shines::new(&quarter, 0.0), Shines::default());
        quarter.base = Some(rough(Some(30)));
        quarter.layers[1].texture = Some(rough(None));
        quarter.layers[2].texture = None;
        quarter.layers[7].texture = Some(rough(Some(0)));
        // There is no room for this one.
        quarter.layers[8].texture = Some(rough(Some(9)));
        let mut expected = [Vec4::ZERO; 9];
        expected[0] = Vec4::new(1.0, 1.0, 30.0, 0.0);
        expected[2] = Vec4::new(1.0, 0.0, 0.0, 0.0);
        expected[8] = Vec4::new(1.0, 1.0, 0.0, 0.0);
        assert_eq!(Shines::new(&quarter, 0.0).each, expected);
    }

    #[test]
    fn the_ground_shines_with_its_setting_and_also_what_was_there_before() {
        let mut laying = Laying::new();
        let ground = Arc::new(state(1));
        let strengths = |laying: &Laying| {
            let materials = laying.app.world().resource::<Assets<GroundMaterial>>();
            let strengths = materials
                .iter()
                .map(|(_, one)| one.extension.shines.strength);
            strengths.collect::<Vec<_>>()
        };
        laying.frame(|frame| {
            let ground = Arc::clone(&ground);
            frame.ground.set(cell(1), Arc::clone(&ground), ground);
        });
        assert_eq!(strengths(&laying), [0.0; 4]);
        let mut settings = laying.app.world_mut().resource_mut::<Settings>();
        let on = SettingValue::Bool(true);
        settings.set(SPECULAR.name(), on).unwrap();
        laying.frame(|frame| frame.ground.set(cell(2), Arc::clone(&ground), ground));
        assert_eq!(strengths(&laying), [1.0; 8]);
    }

    #[test]
    fn only_a_quarter_with_directions_is_drawn_by_the_shader_that_knows_of_them() {
        let mut laying = Laying::new();
        let mut state = state(1);
        state.quarters[2].layers[0].texture = Some(rough(None));
        let state = Arc::new(state);
        laying.frame(|frame| frame.ground.set(cell(1), Arc::clone(&state), state));
        let materials = laying.app.world().resource::<Assets<GroundMaterial>>();
        let knows = |quarter: Entity| {
            let material = laying.app.world().entity(quarter);
            let material = material.get::<MeshMaterial3d<GroundMaterial>>().unwrap();
            let cover = &materials.get(&material.0).unwrap().extension;
            CoverKey::from(cover).directions
        };
        let quarters = laying.app.world().resource::<Laid>().cells[&cell(1)];
        assert_eq!(quarters.map(knows), [false, false, true, false]);
    }
}
