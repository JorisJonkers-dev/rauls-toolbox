// SPDX-License-Identifier: GPL-3.0-only

//! Grass and trees of a made-up worldspace, from its records and its files to the scene.

use std::path::Path;
use std::sync::Arc;

use bevy::math::{Rect, Vec3};
use nvdata_lod::names::{BlockId, FarFile, tree_atlas_path};
use nvdata_lod::trees::{Tree, TreeBlock, TreeType, write_block, write_types};
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::modfolder::ModFolder;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_assets::{AssetSource, Layers};
use nvengine_loop::LoopPlugins;
use nvengine_mirror::MirrorPlugins;
use nvengine_render::place::{GrassId, TreesId, TreesState};
use nvengine_render::{CellId, RenderPlugins};
use nvengine_settings::{SettingDef, SettingKey, declare};
use nvengine_world::axes::to_bevy;
use nvengine_world::{CELLS_AROUND, WorldPlugins};
use nvsim_core::Grants;
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::{CellSpec, Plugins, cell, id, inner_cells, placed, schema, worldspace};

use super::*;
use crate::PlacesPlugins;

const NAME: &str = "Mojave";
const WORLD: u32 = 0x90;
/// The grass, and the texture of the land on which it grows.
const GRASS: u32 = 0x10;
const TEXTURE: u32 = 0x11;
/// The cells are 7 by 7, and the first one is the one in the south-west.
const FIRST_CELL: u32 = 0x100;
const AROUND: i32 = 3;
/// The side of a cell in metres.
const SIDE: f32 = 4096.0 / 70.0;

/// A tree among the far trees, one without any picture, one that is a plain model, and one with a picture of its own.
const PINE: u32 = 0x20;
const FERN: u32 = 0x21;
const MODEL: u32 = 0x22;
const PALM: u32 = 0x23;
/// A room with a palm.
const ROOM: u32 = 0x998;

const PALM_PICTURE: &str = "textures\\trees\\billboards\\Palm.dds";

fn cell_id(grid: [i32; 2]) -> u32 {
    let [x, y] = grid.map(|at| u32::try_from(at + AROUND).unwrap());
    FIRST_CELL + y * 7 + x
}

/// With these things in the cell in the middle, too.
fn records(more: &[RecordSpec]) -> Vec<GroupSpec> {
    let mut grass = vec![100, 0, 90, 0, 0, 0, 0, 0];
    grass.extend(7_u32.to_le_bytes());
    // The ranges of the place, of the height and of the colour, and the period.
    for number in [32.0_f32, 0.0, 0.0, 30.0] {
        grass.extend(number.to_le_bytes());
    }
    grass.extend([0; 4]);
    let grass = RecordSpec::new(b"GRAS", GRASS)
        .sub(b"MODL", b"made\\tuft.nif\0")
        .sub(b"DATA", &grass);
    let texture = RecordSpec::new(b"LTEX", TEXTURE).sub(b"GNAM", &GRASS.to_le_bytes());
    let tree = |form_id, file: &[u8]| {
        let size = [350.0_f32, 700.0].map(f32::to_le_bytes).concat();
        RecordSpec::new(b"TREE", form_id)
            .sub(b"MODL", file)
            .sub(b"BNAM", &size)
    };
    let trees = [
        tree(PINE, b"trees\\pine.spt\0"),
        tree(FERN, b"trees\\fern.spt\0"),
        tree(MODEL, b"trees\\made.nif\0"),
        tree(PALM, b"Palm.spt\0").sub(b"ICON", b"Frond.dds\0"),
    ];

    let grids = (-AROUND..=AROUND).flat_map(|y| (-AROUND..=AROUND).map(move |x| [x, y]));
    let cells = grids.map(|grid| {
        let number = cell_id(grid);
        // The land is flat and 700 units high.
        let mut heights = (700.0_f32 / 8.0).to_le_bytes().to_vec();
        heights.extend([0; 33 * 33 + 3]);
        let mut land = RecordSpec::new(b"LAND", number + 0x100).sub(b"VHGT", &heights);
        for quarter in 0..4 {
            let mut base = TEXTURE.to_le_bytes().to_vec();
            base.extend([quarter, 0, 0, 0]);
            land = land.sub(b"BTXT", &base);
        }
        let mut held = vec![land];
        if grid == [0, 0] {
            held.extend([
                placed(0x31, PINE, [1000.0, 2000.0, 700.0]),
                placed(0x32, PINE, [3000.0, 2000.0, 700.0]).sub(b"XSCL", &2.0_f32.to_le_bytes()),
                placed(0x33, FERN, [500.0, 500.0, 700.0]),
                placed(0x34, MODEL, [600.0, 500.0, 700.0]),
                placed(0x35, PALM, [700.0, 600.0, 700.0]),
            ]);
            held.extend(more.iter().cloned());
        }
        CellSpec::new(cell(number, Some(grid)), held)
    });
    let world = RecordSpec::new(b"WRLD", WORLD).sub(b"EDID", format!("{NAME}\0").as_bytes());
    let stand_in = CellSpec::new(RecordSpec::new(b"CELL", WORLD + 1), Vec::new());
    let trees = trees.into_iter();
    let palm = placed(0x36, PALM, [0.0, 0.0, 0.0]);
    let room = CellSpec::new(cell(ROOM, None), vec![palm]);
    vec![
        GroupSpec::top(b"GRAS").record(grass),
        GroupSpec::top(b"LTEX").record(texture),
        trees.fold(GroupSpec::top(b"TREE"), GroupSpec::record),
        inner_cells(vec![room]),
        worldspace(world, stand_in, cells.collect()),
    ]
}

/// A fern that is not placed, unless a test does.
const FAR_FERN: u32 = 0x9000;

/// The far trees of the worldspace: the first tree is there, and another one with its id at another place, and the fern.
fn files(at: &Path) -> AssetSource {
    let path = |file: FarFile| file.path(NAME).unwrap();
    let kind = |index, left| TreeType {
        index,
        width: 1.0,
        height: 1.0,
        uv: [left, 0.0, left + 0.5, 1.0],
    };
    let tree = |x, reference| Tree {
        pos: [x, 2000.0, 700.0],
        rotation: 0.0,
        scale: 1.0,
        reference,
    };
    // The ids were made in a load order in which the plugin was the fourth.
    let block = TreeBlock {
        groups: vec![
            (
                3,
                vec![
                    tree(9000.0, 0x0300_0031),
                    tree(1500.0, 0x0300_0000 | FAR_FERN),
                ],
            ),
            (5, vec![tree(1000.0, 0x0300_0031)]),
        ],
    };
    let block_id = BlockId {
        level: 8,
        x: -4,
        y: -4,
    };
    let grey = |grey: u32| {
        let grey = 0xff00_0000 | grey << 16 | grey << 8 | grey;
        masked_file(4, 4, 1, &Layout::ARGB8888, move |_, _, _| grey)
    };
    let folder = ModFolder::new(at.join("Data"))
        .file(
            &path(FarFile::TreeKinds),
            &write_types(&[kind(3, 0.0), kind(5, 0.5)]),
        )
        .file(&path(FarFile::Trees(block_id)), &write_block(&block))
        .file(tree_atlas_path(NAME), b"nobody reads it here")
        .file(&PALM_PICTURE.replace('\\', "/"), &grey(60))
        .file("textures/trees/leaves/frond.dds", &grey(90));
    AssetSource::mount(&Layers {
        folders: vec![("Game".to_owned(), folder.write())],
        ..Layers::default()
    })
}

struct Made {
    app: App,
    _folder: TempDir,
}

impl Made {
    /// The game, with grass that is seen so many metres away.
    fn new(distance: i64) -> Self {
        Self::with(distance, &[])
    }

    /// The same with more things in the cell in the middle.
    fn with(distance: i64, more: &[RecordSpec]) -> Self {
        let folder = TempDir::new("plants");
        let mut app = App::new();
        app.add_plugins((
            LoopPlugins,
            MirrorPlugins,
            WorldPlugins,
            RenderPlugins,
            PlacesPlugins,
        ))
        .insert_resource(GameFiles(Arc::new(files(folder.path()))))
        .insert_resource(RunningGame::new(simulation(more)));
        let number = |name, default| {
            SettingDef::number(
                SettingKey::<i64>::new(name),
                "Grass",
                "Grass.",
                0..=300,
                default,
            )
        };
        declare(&mut app, [number(DISTANCE, distance), number(DENSITY, 100)]);
        let mut made = Self {
            app,
            _folder: folder,
        };
        made.set(CELLS_AROUND.name(), 1);
        made.go(Vec3::new(0.5 * SIDE, 12.0, -0.5 * SIDE));
        made
    }

    fn set(&mut self, name: &str, number: i64) {
        let mut settings = self.app.world_mut().resource_mut::<Settings>();
        settings.set(name, SettingValue::Integer(number)).unwrap();
    }

    fn go(&mut self, place: Vec3) {
        self.app.world_mut().resource_mut::<CameraState>().place = place;
        self.be_in(Some(Space::World(id(0, WORLD))));
    }

    fn be_in(&mut self, space: Option<Space>) {
        self.app.world_mut().resource_mut::<CameraSpace>().0 = space;
    }

    /// Runs frames until everything has grown.
    fn settle(&mut self) -> &Place {
        // The next frame can bring the cells whose trees ask a thread for more, so twice in a row it has to be settled.
        let mut was_settled = false;
        for _ in 0..100_000 {
            self.app.update();
            let is_settled = self.app.world().resource::<Plants>().is_settled();
            if is_settled && was_settled {
                return self.app.world().resource();
            }
            was_settled = is_settled;
            std::thread::yield_now();
        }
        panic!("the grass does not stop growing");
    }

    /// The cells with grass, by their place on the grid.
    fn meadow(&mut self) -> Vec<[i32; 2]> {
        let place = self.settle();
        let cells = place.grasses.keys().map(|GrassId { cell, kind }| {
            assert_eq!(*kind, id(0, GRASS));
            let number = i32::try_from(cell.0.local().get() - FIRST_CELL).unwrap();
            [number % 7 - AROUND, number / 7 - AROUND]
        });
        cells.collect()
    }
}

fn simulation(more: &[RecordSpec]) -> Simulation {
    let file = records(more)
        .into_iter()
        .fold(PluginFile::new(), PluginFile::group);
    let plugins = Plugins::from_files(&[("Base.esm", file)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        mods: Vec::new(),
        grants: Grants::new(),
        systems: Vec::new(),
    };
    let (simulation, problems) =
        Simulation::start(setup, |plugin| plugins.open(plugin)).expect("the plugin is sound");
    assert_eq!(problems, []);
    simulation
}

#[test]
fn grass_grows_in_the_cells_that_are_near_enough_and_stays_in_its_cell() {
    // The camera is in the middle of a cell, 29 metres from each side, and the grass grows a little before it is seen.
    let mut made = Made::new(10);
    assert_eq!(made.meadow(), [[0, 0]]);
    let place = made.app.world().resource::<Place>();
    let (_, state) = place.grasses.first_key_value().unwrap();
    assert_eq!(
        (&*state.model, state.period),
        ("meshes\\made\\tuft.nif", 3.0)
    );
    // The density is 100 percent, so there is one on every spot, and a cell has 64 of them along each side.
    assert_eq!(state.tufts.len(), 64 * 64);
    for tuft in &*state.tufts {
        assert!((tuft.place.y - 10.0).abs() < 1e-4);
        assert!((0.0..SIDE).contains(&tuft.place.x) && (-SIDE..=0.0).contains(&tuft.place.z));
        assert_eq!(tuft.colour, Vec3::ONE);
        assert_eq!((tuft.width, tuft.height), (1.0, 1.0));
        assert!((tuft.rotation * Vec3::Y).distance(Vec3::Y) < 1e-5);
    }
    // At the border of the cell the neighbour has grass too, and the corner is further away.
    made.go(Vec3::new(SIDE - 5.0, 12.0, -0.5 * SIDE));
    assert_eq!(made.meadow(), [[0, 0], [1, 0]]);
    // Far away the first one is gone, and beyond the land there is none.
    made.go(Vec3::new(3.0 * SIDE + 5.0, 12.0, -0.5 * SIDE));
    assert_eq!(made.meadow(), [[2, 0], [3, 0]]);
    made.go(Vec3::new(30.0 * SIDE, 12.0, 0.0));
    assert_eq!(made.meadow(), <[[i32; 2]; 0]>::default());
}

#[test]
fn a_way_back_over_a_border_grows_nothing_again() {
    let mut made = Made::new(10);
    made.go(Vec3::new(SIDE - 5.0, 12.0, -0.5 * SIDE));
    made.meadow();
    let tufts = |made: &mut Made| {
        let place = made.settle();
        let all = place
            .grasses
            .values()
            .map(|state| Arc::as_ptr(&state.tufts.0));
        all.collect::<Vec<_>>()
    };
    let before = tufts(&mut made);
    // The other cell is 30 metres away now, so none of it is seen.
    made.go(Vec3::new(SIDE - 30.0, 12.0, -0.5 * SIDE));
    assert_eq!(tufts(&mut made), before);
}

#[test]
fn the_player_says_how_dense_it_grows_and_whether_at_all() {
    let mut made = Made::new(10);
    let count = |made: &mut Made| {
        let place = made.settle();
        place
            .grasses
            .values()
            .map(|state| state.tufts.len())
            .sum::<usize>()
    };
    let full = count(&mut made);
    made.set(DENSITY, 50);
    let half = count(&mut made);
    assert!(
        (full * 45 / 100..full * 55 / 100).contains(&half),
        "{half} of {full}"
    );
    made.set(DENSITY, 0);
    assert_eq!(count(&mut made), 0);
    made.set(DENSITY, 100);
    assert_eq!(count(&mut made), full);
    made.set(DISTANCE, 0);
    assert_eq!(count(&mut made), 0);
    // In a room there is none either, and nobody has to ask for it.
    made.set(DISTANCE, 10);
    assert_eq!(count(&mut made), full);
    made.be_in(Some(Space::Inside(id(0, 0x999))));
    assert_eq!(count(&mut made), 0);
}

/// An engine that draws no grass declares no setting for it, and then nobody grows any for nothing.
#[test]
fn without_somebody_who_draws_grass_none_grows() {
    let mut app = App::new();
    app.add_plugins((
        LoopPlugins,
        MirrorPlugins,
        WorldPlugins,
        RenderPlugins,
        PlacesPlugins,
    ))
    .insert_resource(RunningGame::new(simulation(&[])));
    app.insert_resource(CameraSpace(Some(Space::World(id(0, WORLD)))));
    for _ in 0..3 {
        app.update();
    }
    let world = app.world();
    assert!(world.resource::<Plants>().is_settled());
    assert!(world.resource::<Place>().grasses.is_empty());
}

#[test]
fn a_tree_has_the_picture_of_its_kind_and_the_size_of_its_record() {
    let mut made = Made::new(0);
    let place = made.settle();
    let of = |kind| TreesId {
        cell: CellId(id(0, cell_id([0, 0]))),
        kind: id(0, kind),
    };
    assert!(place.trees.keys().eq(&[of(PINE), of(PALM)]));
    let TreesState {
        picture,
        bright,
        trees,
    } = &place.trees[&of(PALM)];
    assert_eq!(&**picture, PALM_PICTURE);
    // Its leaves are brighter than its picture.
    assert!((bright - 0.8 * 1.5_f32.powf(2.2)).abs() < 0.01, "{bright}");
    assert_eq!(trees.len(), 1);
    assert_eq!(trees[0].part, Rect::new(0.0, 0.0, 1.0, 1.0));
    assert!((trees[0].size.y - 10.0).abs() < 1e-4);
    let TreesState {
        picture,
        bright,
        trees,
    } = &place.trees[&of(PINE)];
    assert_eq!(&**picture, tree_atlas_path(NAME));
    assert_eq!(bright.to_bits(), 1.0_f32.to_bits());
    let [one, other] = &**trees else {
        panic!("two trees have a picture: {trees:?}");
    };
    // The number 3 has the same id, but it is somebody else at another place.
    let part = Rect::new(0.5, 0.0, 1.0, 1.0);
    assert_eq!(
        (one.place, one.part),
        (to_bevy([1000.0, 2000.0, 700.0]), part)
    );
    assert_eq!(
        (other.place, other.part),
        (to_bevy([3000.0, 2000.0, 700.0]), part)
    );
    assert!((one.size.x - 5.0).abs() < 1e-4 && (one.size.y - 10.0).abs() < 1e-4);
    assert!((other.size.x - 10.0).abs() < 1e-4 && (other.size.y - 20.0).abs() < 1e-4);
    // Nobody has a picture of the fern. The third one is a plain model, and so no tree of this kind.
    let left_out = made
        .app
        .world()
        .resource::<Plants>()
        .trees_without_picture();
    assert_eq!(left_out.iter().collect::<Vec<_>>(), [&id(0, FERN)]);
}

#[test]
fn a_kind_is_known_by_a_tree_that_comes_in_a_later_frame() {
    // There is so much in this game that its first two frames have not all of it, and the fern among the far trees is the last.
    let many = (0..22_100).map(|at| placed(0x1000 + at, MODEL, [600.0, 500.0, 700.0]));
    let fern = placed(FAR_FERN, FERN, [1500.0, 2000.0, 700.0]);
    let mut made = Made::with(0, &many.chain([fern]).collect::<Vec<_>>());
    let left = |made: &Made| made.app.world().resource::<Deltas<ReferenceRow>>().left();
    made.app.update();
    // The pictures are there before all trees are.
    while !made.app.world().resource::<Plants>().trees.has_read() {
        std::thread::yield_now();
    }
    made.app.update();
    assert!(left(&made) > 0);
    made.app.update();
    assert_eq!(left(&made), 0);
    let ferns = TreesId {
        cell: CellId(id(0, cell_id([0, 0]))),
        kind: id(0, FERN),
    };
    assert_eq!(made.settle().trees[&ferns].trees.len(), 2);
    let plants = made.app.world().resource::<Plants>();
    assert!(plants.trees_without_picture().is_empty());
}

#[test]
fn trees_come_and_go_with_the_near_cells() {
    let mut made = Made::new(0);
    assert_eq!(made.settle().trees.len(), 2);
    made.go(Vec3::new(3.5 * SIDE, 12.0, 0.0));
    assert_eq!(made.settle().trees.len(), 0);
    made.go(Vec3::new(0.0, 12.0, 0.0));
    assert_eq!(made.settle().trees.len(), 2);
    // A room has its own ones.
    made.be_in(Some(Space::Inside(id(0, ROOM))));
    let inside = TreesId {
        cell: CellId(id(0, ROOM)),
        kind: id(0, PALM),
    };
    assert!(made.settle().trees.keys().eq(&[inside]));
    made.be_in(Some(Space::Inside(id(0, 0x999))));
    assert_eq!(made.settle().trees.len(), 0);
}
