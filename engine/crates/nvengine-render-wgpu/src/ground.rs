// SPDX-License-Identifier: GPL-3.0-only

//! From the ground of a frame to what Bevy draws of it.
//!
//! Each quarter of a cell is one mesh with one material. The material is Bevy's own with the colours of `ground.wesl`, so
//! the ground takes the light and the shadows like everything else, and throws its own.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::HashMap;
use std::sync::Arc;

use bevy::app::{App, Update};
use bevy::asset::{Asset, Assets, Handle, RenderAssetUsages, embedded_asset};
use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, ParamSet, Res, ResMut};
use bevy::image::{Image, ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, Mesh, Mesh3d, PrimitiveTopology};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialPlugin, MeshMaterial3d, StandardMaterial,
};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use nvengine_assets::{AssetLoader, TextureKind};
use nvengine_loop::Stage;
use nvengine_render::{CellId, GroundState, LayerState, QuarterState};
use nvengine_wgpu_seam::ViewBuffer;

use crate::backend::{Inbox, WgpuBackend};
use crate::surface;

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

/// Bevy's own material, with the colours of the ground.
pub type GroundMaterial = ExtendedMaterial<StandardMaterial, Cover>;

/// What a quarter is covered with. The numbers are those in `ground.wesl`.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Cover {
    /// How every texture of the ground is read. Only its sampler is used: one for all of them, because some graphics
    /// cards take no more than 16 in one material.
    #[texture(113)]
    #[sampler(100)]
    plain: Handle<Image>,
    #[texture(101)]
    base: Handle<Image>,
    #[texture(102)]
    layer_0: Option<Handle<Image>>,
    #[texture(103)]
    layer_1: Option<Handle<Image>>,
    #[texture(104)]
    layer_2: Option<Handle<Image>>,
    #[texture(105)]
    layer_3: Option<Handle<Image>>,
    #[texture(106)]
    layer_4: Option<Handle<Image>>,
    #[texture(107)]
    layer_5: Option<Handle<Image>>,
    #[texture(108)]
    layer_6: Option<Handle<Image>>,
    #[texture(109)]
    layer_7: Option<Handle<Image>>,
    /// How much the first four layers cover at each point of the quarter, one in each colour.
    #[texture(110)]
    #[sampler(111)]
    opacity_0: Handle<Image>,
    /// The same of the last four.
    #[texture(112)]
    opacity_4: Handle<Image>,
    /// The values of the view.
    #[storage(114, read_only)]
    values: Handle<ShaderBuffer>,
}

impl MaterialExtension for Cover {
    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_render_wgpu/ground.wesl".into()
    }
}

/// The ground that is in the picture.
#[derive(Resource)]
// state: presentation
struct Laid {
    inbox: Inbox,
    cells: HashMap<CellId, [Entity; 4]>,
    /// One pixel, for a quarter without a texture.
    plain: Handle<Image>,
    /// For a quarter with fewer layers than there is room for.
    nothing: Handle<Image>,
}

/// Adds the shader and the system that keeps the ground up to date with this backend.
pub fn add(app: &mut App, backend: &WgpuBackend) {
    embedded_asset!(app, "ground.wesl");
    app.add_plugins(MaterialPlugin::<GroundMaterial>::default());
    add_systems(app, backend);
}

fn add_systems(app: &mut App, backend: &WgpuBackend) {
    let mut images = app.world_mut().resource_mut::<Assets<Image>>();
    let laid = Laid {
        inbox: backend.inbox(),
        cells: HashMap::new(),
        plain: images.add(plain()),
        nothing: images.add(opacity(&[])),
    };
    app.insert_resource(laid)
        .add_systems(Update, lay.after(Stage::Present));
}

/// Lays and takes away what a frame names, and touches nothing else.
fn lay(
    mut commands: Commands<'_, '_>,
    mut laid: ResMut<'_, Laid>,
    mut meshes: ResMut<'_, Assets<Mesh>>,
    mut materials: ResMut<'_, Assets<GroundMaterial>>,
    mut images: ParamSet<'_, '_, (ResMut<'_, Assets<Image>>, AssetLoader<'_, Image>)>,
    values: Res<'_, ViewBuffer>,
) {
    let (changes, off) = laid
        .inbox
        .with(|news| (std::mem::take(&mut news.ground), news.off));
    let gone = if off {
        laid.cells.drain().map(|(_, quarters)| quarters).collect()
    } else {
        let gone = changes.keys().filter_map(|id| laid.cells.remove(id));
        gone.collect::<Vec<_>>()
    };
    for quarter in gone.into_iter().flatten() {
        commands.entity(quarter).despawn();
    }
    if off {
        return;
    }
    for (id, state) in changes {
        let Some(state) = state else { continue };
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
        laid.cells.insert(id, quarters);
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
        let [red, green, blue] = point.colour;
        let colour = LinearRgba::from(Srgba::rgb_u8(red, green, blue));
        colours.push(colour.to_f32_array());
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

/// What a quarter is covered with. More layers than there is room for are left out, from the last one down.
fn cover(
    laid: &Laid,
    quarter: &QuarterState,
    [opacity_0, opacity_4]: [Option<Handle<Image>>; 2],
    values: &ViewBuffer,
    loader: &mut AssetLoader<'_, Image>,
) -> Cover {
    let mut texture = |file: &Option<Arc<str>>| match file {
        Some(file) => loader.load(file, TextureKind::Colour),
        None => laid.plain.clone(),
    };
    let base = texture(&quarter.base);
    let mut layers = quarter.layers.iter().map(|layer| texture(&layer.texture));
    // The fields are filled in the order in which they stand here.
    Cover {
        plain: laid.plain.clone(),
        base,
        layer_0: layers.next(),
        layer_1: layers.next(),
        layer_2: layers.next(),
        layer_3: layers.next(),
        layer_4: layers.next(),
        layer_5: layers.next(),
        layer_6: layers.next(),
        layer_7: layers.next(),
        opacity_0: opacity_0.unwrap_or_else(|| laid.nothing.clone()),
        opacity_4: opacity_4.unwrap_or_else(|| laid.nothing.clone()),
        values: values.0.clone(),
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
    use nvengine_render::{GroundPoint, RenderBackend, SceneFrame};

    use super::*;

    /// A flat cell whose quarters have so many layers. The layer with the number `n` has the opacity `n + 1` at the point
    /// `n`, and nothing elsewhere.
    fn state(layers: u8) -> GroundState {
        let layer = |number: u8| {
            let mut opacity = vec![0; GroundState::QUARTER_SIDE * GroundState::QUARTER_SIDE];
            opacity[usize::from(number)] = number + 1;
            LayerState {
                texture: Some(format!("textures/made/{number}.dds").into()),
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
}
