// SPDX-License-Identifier: GPL-3.0-only

//! A place with nothing but the far land that a test puts into it, in white light from all sides.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use bevy::app::App;
use bevy::camera::Exposure;
use bevy::ecs::world::Mut;
use bevy::image::Image;
use bevy::math::{Quat, Rect, Vec3};
use bevy::tasks::IoTaskPool;
use nvdata_nif::{ObjectBlock, SEGMENTS, TerrainBlock, object_block, terrain_block};
use nvdata_resolve::FormId;
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::modfolder::ModFolder;
use nvengine_assets::{AssetSource, GameFiles, Layers, Loads, Model};
use nvengine_render::place::{FarBlockState, FarId, Place};
use nvengine_render::{
    CameraState, CellId, GroundPoint, GroundState, InstanceId, LandTexture, LightState, MeshState,
    QuarterState, SceneStage,
};
use nvengine_wgpu_far::{Blocks, FarPlugins, NearGround, NearThings};
use nvengine_wgpu_seam::alone::{self, SIDE};

/// The side of a cell in metres.
pub const CELL: f32 = 4096.0 / UNITS;
/// How many units of a plugin one metre has.
pub const UNITS: f32 = 70.0;
/// The side of a cell in the unit of a plugin.
const SIDE_OF_CELL: f32 = 4096.0;

/// White land at the height of 0, and red land 10 metres above it.
pub const FLAT: &str = "meshes/made/flat.nif";
pub const HIGH: &str = "meshes/made/high.nif";
/// A green roof of 20 metres in the middle of the south-west cell of the block, and one in the cell east of it.
pub const ROOFS: &str = "meshes/made/roofs.nif";
/// A picture of a tree: its upper half is green, and its lower half has no alpha. The right half is another one, which is red.
pub const TREES: &str = "textures/made/trees.dds";

/// Whoever reads files stands before it, so every file is on its way for as long as a test wants.
pub struct Door(Arc<AtomicBool>);

impl Door {
    pub fn closed() -> Self {
        let is_open = Arc::new(AtomicBool::new(false));
        let readers = IoTaskPool::get();
        let held = Arc::new(AtomicUsize::new(0));
        for _ in 0..readers.thread_num() {
            let (is_open, held) = (Arc::clone(&is_open), Arc::clone(&held));
            let waits = async move {
                held.fetch_add(1, Ordering::SeqCst);
                while !is_open.load(Ordering::SeqCst) {
                    std::thread::yield_now();
                }
            };
            readers.spawn(waits).detach();
        }
        // Every one of them has to stand there, or the first free one reads the file.
        while held.load(Ordering::SeqCst) < readers.thread_num() {
            std::thread::yield_now();
        }
        Self(is_open)
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

pub struct Plain {
    pub app: App,
    _folder: TempDir,
}

/// The block of level 4 whose south-west cell has these numbers.
pub fn block(east: i32, north: i32) -> FarId {
    FarId {
        side: 4,
        grid: [east, north],
    }
}

/// So many cells, from here to there: east, and south.
pub fn cells(from: [f32; 2], to: [f32; 2]) -> Rect {
    Rect::new(from[0] * CELL, from[1] * CELL, to[0] * CELL, to[1] * CELL)
}

fn land(height: f32, picture: &str) -> Vec<u8> {
    let side = 4.0 * SIDE_OF_CELL;
    let up = height * UNITS;
    let picture = format!("Data\\Textures\\Made\\{picture}.dds");
    let block = TerrainBlock {
        origin: (0.0, 0.0),
        size: side,
        vertices: &[
            [0.0, 0.0, up],
            [side, 0.0, up],
            [0.0, side, up],
            [side, side, up],
        ],
        indices: &[0, 1, 2, 1, 3, 2],
        textures: [&picture, "Data\\Textures\\Made\\Up.dds"],
        water: None,
    };
    let file = terrain_block(&block).and_then(|file| file.write());
    file.expect("the block is sound")
}

fn roofs() -> Vec<u8> {
    let half = 10.0 * UNITS;
    let roof = |cell: f32| {
        let (x, y) = ((cell + 0.5) * SIDE_OF_CELL, 0.5 * SIDE_OF_CELL);
        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
            .map(|[east, north]| [x + east * half, y + north * half, 20.0 * UNITS])
    };
    let vertices = [roof(0.0), roof(1.0)].concat();
    let mut segment_triangles = [0; SEGMENTS];
    // The cells go from south to north first, so the one in the east has the number 4.
    segment_triangles[0] = 2;
    segment_triangles[4] = 2;
    let block = ObjectBlock {
        origin: (0.0, 0.0),
        vertices: &vertices,
        normals: &[[0.0, 0.0, 1.0]; 8],
        tangents: &[[0.0, 1.0, 0.0]; 8],
        bitangents: &[[1.0, 0.0, 0.0]; 8],
        uv: &[[0.5; 2]; 8],
        indices: &[0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7],
        segment_triangles,
        textures: [
            "Data\\Textures\\Made\\Green.dds",
            "Data\\Textures\\Made\\Up.dds",
        ],
        glow: None,
    };
    let file = object_block(&block).and_then(|file| file.write());
    file.expect("the block is sound")
}

fn files(folder: &TempDir) -> AssetSource {
    let picture = |colour: u32| masked_file(4, 4, 1, &Layout::XRGB8888, move |_, _, _| colour);
    let trees = masked_file(8, 8, 1, &Layout::ARGB8888, |_, right, down| {
        match (right < 4, down < 4) {
            (true, true) => 0xff00_ff00,
            (true, false) => 0x00ff_ffff,
            (false, _) => 0xffff_0000,
        }
    });
    let folder = ModFolder::new(folder.path().join("Data"))
        .file(TREES, &trees)
        .file(FLAT, &land(0.0, "White"))
        .file(HIGH, &land(10.0, "Red"))
        .file(ROOFS, &roofs())
        .file("textures/made/white.dds", &picture(0x00ff_ffff))
        .file("textures/made/red.dds", &picture(0x00ff_0000))
        .file("textures/made/green.dds", &picture(0x0000_ff00))
        .file("textures/made/up.dds", &picture(0x0080_80ff));
    AssetSource::mount(&Layers {
        folders: vec![("Made".to_owned(), folder.write())],
        ..Layers::default()
    })
}

impl Plain {
    pub fn new() -> Self {
        let folder = TempDir::new("far-land-drawn");
        let mut app = alone::app();
        app.add_plugins(FarPlugins);
        app.insert_resource(GameFiles(Arc::new(files(&folder))));
        app.finish();
        app.cleanup();
        app.insert_resource(Place {
            light: Some(LightState {
                from: Vec3::Y,
                direct: Vec3::ZERO,
                around: Vec3::splat(1.0 / Exposure::default().exposure()),
            }),
            ..Place::default()
        });
        Self {
            app,
            _folder: folder,
        }
    }

    pub fn place(&mut self) -> Mut<'_, Place> {
        self.app.world_mut().resource_mut::<Place>()
    }

    /// Puts a model into the block, or takes away what was there.
    pub fn land(&mut self, id: FarId, model: Option<&str>) {
        let blocks = &mut self.place().far_land;
        put(blocks, id, model);
    }

    pub fn things(&mut self, id: FarId, model: Option<&str>) {
        let blocks = &mut self.place().far_things;
        put(blocks, id, model);
    }

    /// Puts a near thing into the middle of a cell, or takes it away. Nothing here draws it.
    pub fn thing(&mut self, cell: [f32; 2], model: Option<&str>) {
        let id = InstanceId(FormId::from_parts(0, 1).expect("it is a small number"));
        let state = |model: &str| MeshState {
            model: model.into(),
            place: Vec3::new(cell[0] + 0.5, 0.0, -cell[1] - 0.5) * CELL,
            rotation: Quat::IDENTITY,
            size: 1.0,
        };
        let things = model.map(|model| (id, state(model)));
        self.app.insert_resource(SceneStage {
            things: things.into_iter().collect(),
            ..SceneStage::default()
        });
    }

    /// Lays near ground in so many cells, east and north of there, or takes all of it away. Nothing here draws it, so there is a
    /// black hole where the far land leaves room for it. Its colours are a file, when it has one.
    pub fn near(&mut self, from: [i8; 2], cells: u8, colours: Option<&str>) {
        let from = from.map(f32::from);
        let side = f32::from(cells);
        let square = Rect::new(from[0], -from[1] - side, from[0] + side, -from[1]);
        let square = Rect::from_corners(square.min * CELL, square.max * CELL);
        self.place().near = (cells > 0).then_some(square);
        let base = colours.map(|colours| LandTexture {
            colours: colours.into(),
            directions: None,
        });
        let quarter = QuarterState {
            base,
            layers: Vec::new(),
        };
        let last = GroundState::SIDE - 1;
        let cell = |east: u8, north: u8| {
            let west_south = [from[0] + f32::from(east), from[1] + f32::from(north)];
            let point = |number: usize| {
                #[allow(clippy::cast_precision_loss, reason = "a cell has 33 along a side")]
                let along = [number % GroundState::SIDE, number / GroundState::SIDE]
                    .map(|at| at as f32 / last as f32);
                GroundPoint {
                    place: Vec3::new(west_south[0] + along[0], 0.0, -west_south[1] - along[1])
                        * CELL,
                    normal: Vec3::Y,
                    colour: [255; 3],
                }
            };
            Arc::new(GroundState {
                points: (0..GroundState::SIDE * GroundState::SIDE)
                    .map(point)
                    .collect(),
                quarters: [0; 4].map(|_| quarter.clone()),
            })
        };
        let all = (0..cells).flat_map(|east| (0..cells).map(move |north| (east, north)));
        let ground = all.map(|(east, north)| {
            let number = 1 + u32::from(east) * 64 + u32::from(north);
            let id = FormId::from_parts(0, number).expect("it is a small number");
            (CellId(id), cell(east, north))
        });
        let ground = ground.collect();
        self.app.insert_resource(SceneStage {
            ground,
            ..SceneStage::default()
        });
    }

    /// What is seen from high above when the picture shows so many metres of the ground from side to side, with the north at
    /// the top. It is so high that no wall is seen which goes down at the edge of a hole.
    pub fn seen_from_above(&mut self, middle: [f32; 2], metres: f32) -> Vec<[u8; 4]> {
        const UP: f32 = 12_000.0;
        self.from(CameraState {
            place: Vec3::new(middle[0], UP, middle[1]),
            rotation: Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
            field_of_view: 2.0 * (metres / 2.0 / UP).atan(),
        })
    }

    pub fn from(&mut self, camera: CameraState) -> Vec<[u8; 4]> {
        *self.app.world_mut().resource_mut::<CameraState>() = camera;
        loop {
            self.app.update();
            let world = self.app.world();
            let waits =
                world.resource::<NearGround>().waiting() + world.resource::<NearThings>().waiting();
            let files = world.resource::<Loads<Model>>().pending()
                + world.resource::<Loads<Image>>().pending();
            if files + waits == 0 && world.resource::<Blocks>().is_settled() {
                break;
            }
            std::thread::yield_now();
        }
        self.app.update();
        alone::picture(&mut self.app)
    }
}

fn put(
    blocks: &mut std::collections::BTreeMap<FarId, FarBlockState>,
    id: FarId,
    model: Option<&str>,
) {
    blocks.remove(&id);
    #[allow(clippy::cast_precision_loss, reason = "a cell has a small number")]
    let [east, north] = id.grid.map(|cell| cell as f32 * CELL);
    if let Some(model) = model {
        let state = FarBlockState {
            model: model.into(),
            // Every file here begins at zero.
            place: Vec3::new(east, 0.0, -north),
            pictures: None,
        };
        blocks.insert(id, state);
    }
}

/// How many pixels are of each colour: white, red, green, black, and of any other.
pub fn count(picture: &[[u8; 4]]) -> [usize; 5] {
    let mut count = [0; 5];
    for [red, green, blue, _] in picture {
        let kind = match (red > &200, green > &200, blue > &200) {
            (true, true, true) => 0,
            (true, false, false) => 1,
            (false, true, false) => 2,
            (false, false, false) => 3,
            _ => 4,
        };
        count[kind] += 1;
    }
    count
}

/// The whole picture in pixels.
pub const ALL: usize = (SIDE * SIDE) as usize;
