// SPDX-License-Identifier: GPL-3.0-only

//! The far land of made-up worlds: which files are found and read, and what the scene gets.

use std::collections::BTreeSet;
use std::f32::consts::TAU;
use std::time::Duration;

use bevy::math::{Quat, Vec3};
use nvdata_lod::names::{
    BlockId, FarFile, LEVELS, diffuse_path, nif_texture_paths, normal_path, tree_atlas_path,
};
use nvdata_lod::settings::LodSettings;
use nvdata_lod::trees::{Tree, TreeBlock, TreeType, write_block, write_types};
use nvdata_nif::{ObjectBlock, TerrainBlock, object_block, terrain_block};
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::lod_bsa::BsaBuilder;
use nvdata_testkit::modfolder::ModFolder;
use nvdata_testkit::plugin_file::RecordSpec;
use nvengine_assets::{AssetError, AssetPlugins, Layers};
use nvengine_loop::LoopPlugins;
use nvengine_mirror::MirrorPlugins;
use nvengine_render::RenderPlugins;
use nvengine_render::place::FarId;
use nvengine_settings::SettingKey;
use nvengine_world::{Portion, WorldPlugins};
use nvplay_contract::describe::SettingValue;
use nvsim_core::Grants;
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::{Plugins, id, schema};

use super::*;
use crate::PlacesPlugins;

const WORLD: &str = "Mojave";
/// The south-west cell of the world, which is no multiple of 4.
const CORNER: [i32; 2] = [-5, 3];
/// How many cells it has along a side.
const SIDE: i32 = 64;

const fn at(level: u32, x: i32, y: i32) -> BlockId {
    BlockId { level, x, y }
}

/// The blocks of one level of the world.
fn squares(level: u32) -> Vec<BlockId> {
    let side = i32::try_from(level).unwrap();
    let along = |axis: usize| (0..SIDE / side).map(move |n| CORNER[axis] + n * side);
    along(0)
        .flat_map(|x| along(1).map(move |y| at(level, x, y)))
        .collect()
}

/// The place of the south-west corner of a cell.
#[allow(clippy::cast_precision_loss, reason = "a cell has a small number")]
fn units(cell: i32) -> f32 {
    cell as f32 * CELL
}

/// A flat block of land. It names its pictures as the game does.
fn land(id: BlockId) -> Vec<u8> {
    let side = units(i32::try_from(id.level).unwrap());
    let pictures = nif_texture_paths(WORLD, id).unwrap();
    let block = TerrainBlock {
        origin: (units(id.x), units(id.y)),
        size: side,
        vertices: &[
            [0.0; 3],
            [side, 0.0, 0.0],
            [0.0, side, 0.0],
            [side, side, 0.0],
        ],
        indices: &[0, 1, 2, 1, 3, 2],
        textures: [&pictures[0], &pictures[1]],
        water: None,
    };
    terrain_block(&block).unwrap().write().unwrap()
}

/// A block of far things with one triangle.
fn things(id: BlockId) -> Vec<u8> {
    let mut segment_triangles = [0; nvdata_nif::SEGMENTS];
    segment_triangles[0] = 1;
    let block = ObjectBlock {
        origin: (units(id.x), units(id.y)),
        vertices: &[[0.0; 3], [100.0, 0.0, 0.0], [0.0, 100.0, 0.0]],
        normals: &[[0.0, 0.0, 1.0]; 3],
        tangents: &[[1.0, 0.0, 0.0]; 3],
        bitangents: &[[0.0, 1.0, 0.0]; 3],
        uv: &[[0.0; 2]; 3],
        indices: &[0, 1, 2],
        segment_triangles,
        textures: [PICTURE, PICTURE],
        glow: None,
    };
    object_block(&block).unwrap().write().unwrap()
}

/// The one picture of all far things.
const PICTURE: &str = "Data\\Textures\\Made\\Up.dds";

/// A tree in the middle of every cell of a block.
fn trees(id: BlockId) -> Vec<u8> {
    let cells = (id.x..id.x + 8).flat_map(|x| (id.y..id.y + 8).map(move |y| [x, y]));
    let trees = cells.map(|cell| Tree {
        pos: [
            units(cell[0]) + 0.5 * CELL,
            units(cell[1]) + 0.5 * CELL,
            70.0,
        ],
        rotation: 0.0,
        scale: 2.0,
        reference: 1,
    });
    write_block(&TreeBlock {
        groups: vec![(7, trees.collect())],
    })
}

fn picture() -> Vec<u8> {
    masked_file(4, 4, 1, &Layout::XRGB8888, |_, _, _| 0x0040_8040)
}

type Files = Vec<(String, Vec<u8>)>;

/// Every file of the far land of the world.
fn world() -> Files {
    let path = |file: FarFile| file.path(WORLD).unwrap();
    let kind = TreeType {
        index: 7,
        width: 70.0,
        height: 140.0,
        uv: [0.0, 0.25, 0.5, 1.0],
    };
    let settings = LodSettings::for_bounds((-5, 3), (58, 66), 32);
    let mut files = vec![
        (path(FarFile::Settings), settings.to_bytes().to_vec()),
        (path(FarFile::TreeKinds), write_types(&[kind])),
        (tree_atlas_path(WORLD).to_owned(), picture()),
        ("textures/made/up.dds".to_owned(), picture()),
    ];
    for id in LEVELS.into_iter().flat_map(squares) {
        files.push((path(FarFile::Land(id)), land(id)));
        files.push((diffuse_path(WORLD, id).unwrap(), picture()));
        files.push((normal_path(WORLD, id).unwrap(), picture()));
    }
    for id in squares(4) {
        files.push((path(FarFile::Things(id)), things(id)));
    }
    files.push((
        path(FarFile::HighThings(at(4, -5, 3))),
        things(at(4, -5, 3)),
    ));
    files.extend(
        squares(8)
            .into_iter()
            .map(|id| (path(FarFile::Trees(id)), trees(id))),
    );
    files
}

/// An app with these files in an archive and these loose ones over it, and with some worldspaces: the first one is the world,
/// the second one takes its far land, and the third one has a name of its own.
struct Made {
    app: App,
    _dir: TempDir,
}

impl Made {
    fn new(archive: &Files, loose: &Files) -> Self {
        let dir = TempDir::new("far-land");
        let builder = archive
            .iter()
            .fold(BsaBuilder::new(), |all, (path, bytes)| {
                all.file(path, bytes)
            });
        let game = ModFolder::new(dir.path().join("Game")).file("Made.bsa", &builder.build());
        let game = game.write();
        let folder = ModFolder::new(dir.path().join("Mod"));
        let folder = loose
            .iter()
            .fold(folder, |all, (path, bytes)| all.file(path, bytes));
        let source = AssetSource::mount(&Layers {
            archives: vec![game.join("Made.bsa")],
            folders: vec![
                ("Game".to_owned(), game),
                ("Mod".to_owned(), folder.write()),
            ],
            ..Layers::default()
        });
        assert_eq!(source.refused(), []);
        let mut app = App::new();
        app.add_plugins((
            LoopPlugins,
            MirrorPlugins,
            WorldPlugins,
            RenderPlugins,
            AssetPlugins,
            PlacesPlugins,
        ))
        .insert_resource(GameFiles(Arc::new(source)))
        .insert_resource(RunningGame::new(simulation()));
        let mut made = Self { app, _dir: dir };
        made.set(settings::LAND, 6);
        made.set(settings::THINGS, 8);
        made.set(settings::TREES, 8);
        made.set(CELLS_AROUND, 2);
        made
    }

    fn set(&mut self, key: SettingKey<i64>, number: i64) {
        let mut settings = self.app.world_mut().resource_mut::<Settings>();
        settings
            .set(key.name(), SettingValue::Integer(number))
            .unwrap();
    }

    /// Puts the camera into the middle of a cell of a worldspace.
    fn go(&mut self, world: u32, cell: [i32; 2]) {
        let middle = cell.map(|cell| units(cell) + 0.5 * CELL);
        let place = to_bevy([middle[0], middle[1], 200.0]);
        self.app.world_mut().resource_mut::<CameraState>().place = place;
        self.be_in(Space::World(id(0, world)));
    }

    fn be_in(&mut self, space: Space) {
        self.app.world_mut().resource_mut::<CameraSpace>().0 = Some(space);
    }

    /// Runs frames until everything is in its place, each of them with this check.
    fn settle(&mut self, check: impl Fn(&App)) {
        for _ in 0..100_000 {
            self.app.update();
            check(&self.app);
            if self.far().is_settled() {
                return;
            }
            std::thread::yield_now();
        }
        panic!("{:?} does not come to rest", self.far());
    }

    fn far(&self) -> &FarLand {
        self.app.world().resource()
    }

    fn place(&self) -> &Place {
        self.app.world().resource()
    }
}

/// A simulation of a plugin with the three worldspaces.
fn simulation() -> Simulation {
    let world = |form_id, name: &str| {
        let name = format!("{name}\0");
        RecordSpec::new(b"WRLD", form_id).sub(b"EDID", name.as_bytes())
    };
    let records = [
        world(1, WORLD),
        world(2, "Town")
            .sub(b"WNAM", &1_u32.to_le_bytes())
            .sub(b"PNAM", &[2, 0]),
        world(3, "Desert"),
    ];
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new(),
        systems: Vec::new(),
    };
    let (simulation, problems) = Simulation::start(setup, |plugin| plugins.open(plugin)).unwrap();
    assert_eq!(problems, []);
    simulation
}

/// Every cell of the world is a near one or in one block of land, no tree stands in a near cell or twice, and the square is
/// that of the near cells of this frame.
fn is_whole(app: &App) {
    let place = app.world().resource::<Place>();
    let corners = app.world().resource::<Near>().corners().unwrap();
    let [first, last] = corners.map(|spot| spot.grid);
    let near = Cells { first, last };
    assert_eq!(place.near, Some(square(near)));
    let cells = |id: &FarId| {
        let [x, y] = id.grid;
        Cells::of(at(id.side.into(), x, y))
    };
    for x in CORNER[0]..CORNER[0] + SIDE {
        for y in CORNER[1]..CORNER[1] + SIDE {
            let blocks = place
                .far_land
                .keys()
                .filter(|id| cells(id).contains([x, y]))
                .count();
            assert!(
                blocks == 1 || near.contains([x, y]) && blocks == 0,
                "{blocks} at {x} {y}"
            );
        }
    }
    let trees = place.far_trees.values().flat_map(|block| &*block.trees);
    let mut feet = BTreeSet::new();
    for tree in trees {
        assert!(!place.near.unwrap().contains(tree.place.xz()));
        assert!(feet.insert(tree.place.to_array().map(f32::to_bits)));
    }
}

fn far_id(id: BlockId) -> FarId {
    FarId {
        side: u8::try_from(id.level).unwrap(),
        grid: [id.x, id.y],
    }
}

#[test]
fn what_is_far_is_in_the_scene_and_a_turn_changes_nothing() {
    let mut made = Made::new(&world(), &Vec::new());
    made.go(1, [-2, 10]);
    made.settle(|_| ());
    is_whole(&made.app);
    assert_eq!(made.far().problems(), []);
    let place = made.place();
    let fine = at(4, 3, 11);
    let block = &place.far_land[&far_id(fine)];
    assert_eq!(*block.model, FarFile::Land(fine).path(WORLD).unwrap());
    // It has the pictures that it names itself.
    assert_eq!((block.place, &block.pictures), (Vec3::ZERO, &None));
    assert!(place.far_things.contains_key(&far_id(fine)));
    let sizes: BTreeSet<u8> = place.far_land.keys().map(|id| id.side).collect();
    assert_eq!(sizes, [4, 8, 16, 32].into());
    // A tree is as large as its kind and its own scale say. Those of a block that is cut are fewer.
    let trees: Vec<_> = place.far_trees.values().collect();
    assert_eq!(*trees[0].picture, *tree_atlas_path(WORLD));
    let tree = trees[0].trees[0];
    assert_eq!(
        (tree.size, tree.part),
        ((2.0, 4.0).into(), Rect::new(0.0, 0.25, 0.5, 1.0))
    );
    assert!(
        trees
            .iter()
            .any(|block| (1..64).contains(&block.trees.len()))
    );
    assert!(made.far().bytes() > 0);

    let (seen, there) = (place.clone(), made.far().there().cloned());
    for step in 0_u8..16 {
        let turned = Quat::from_rotation_y(TAU * f32::from(step) / 16.0);
        made.app.world_mut().resource_mut::<CameraState>().rotation = turned;
        made.app.update();
        let place = made.place();
        assert_eq!(place.far_land, seen.far_land);
        assert_eq!(
            (&place.far_things, &place.far_trees),
            (&seen.far_things, &seen.far_trees)
        );
        assert_eq!(made.far().there(), there.as_ref());
    }
}

#[test]
fn a_walk_over_32_cells_leaves_no_gap_in_any_frame() {
    let mut made = Made::new(&world(), &Vec::new());
    made.go(1, [10, 20]);
    made.settle(|_| ());
    for step in 1..=32 {
        // Round a corner after half of the way.
        made.go(1, [10 + step.min(16), 20 + (step - 16).max(0)]);
        for _ in 0..3 {
            made.app.update();
            is_whole(&made.app);
        }
    }
    made.settle(is_whole);
    assert_eq!(made.far().problems(), []);
}

#[test]
fn the_far_land_stays_until_the_last_near_cell_is_there() {
    let mut made = Made::new(&world(), &Vec::new());
    made.app.insert_resource(Portion::of(Some(Duration::ZERO)));
    made.go(1, [10, 20]);
    made.app.update();
    // Nobody took all of the cells in yet, so the far land is not cut.
    assert_eq!(made.place().near, None);
    // One cell in every frame: 25 of them, and a frame more for the far land.
    for _ in 0..26 {
        made.app.update();
    }
    made.settle(|_| ());
    is_whole(&made.app);
    let before = made.place().near;
    made.go(1, [11, 20]);
    for _ in 0..5 {
        made.app.update();
        assert_eq!(made.place().near, before);
    }
    made.settle(|_| ());
    is_whole(&made.app);
    assert_ne!(made.place().near, before);
}

/// The body of the player moves the camera between the stages `Mirror` and `Present` too. This one is added last, so without
/// an order it would come after the far land.
#[test]
fn a_camera_that_goes_on_in_the_frame_has_the_far_land_of_that_frame() {
    let mut made = Made::new(&world(), &Vec::new());
    made.go(1, [10, 20]);
    made.settle(|_| ());
    let third = to_bevy([CELL / 3.0, 0.0, 0.0]);
    let go_on = move |mut camera: ResMut<'_, CameraState>| camera.place += third;
    made.app.add_systems(Update, go_on.in_set(CameraSystems));
    let before = made.place().near;
    for _ in 0..6 {
        made.app.update();
        is_whole(&made.app);
    }
    assert_ne!(made.place().near, before);
}

#[test]
fn a_worldspace_shows_the_far_land_of_its_parent_or_says_that_it_has_none() {
    let mut made = Made::new(&world(), &Vec::new());
    made.go(2, [0, 10]);
    made.settle(|_| ());
    is_whole(&made.app);
    let (land, there) = (made.place().far_land.clone(), made.far().there().cloned());
    // The same files are seen from the parent, so nothing goes and comes again.
    made.go(1, [0, 10]);
    made.app.update();
    assert_eq!(
        (&made.place().far_land, made.far().there()),
        (&land, there.as_ref())
    );

    // In a room nothing of it is seen, and on the way back it is there at once.
    made.be_in(Space::Inside(id(0, 9)));
    made.app.update();
    let place = made.place();
    assert!(place.far_land.is_empty() && place.far_things.is_empty() && place.far_trees.is_empty());
    assert_eq!(place.near, None);
    made.go(1, [0, 10]);
    made.app.update();
    assert_eq!(made.place().far_land, land);

    made.go(3, [0, 10]);
    made.settle(|_| ());
    assert_eq!(made.far().world_without_files(), Some("Desert"));
    assert!(made.place().far_land.is_empty() && made.place().near.is_some());
    assert_eq!((made.far().bytes(), made.far().problems()), (0, &[][..]));
}

#[test]
fn a_file_that_cannot_be_read_costs_that_block_and_the_winner_is_taken() {
    let path = |file: FarFile| file.path(WORLD).unwrap();
    let (mended, broken) = (at(4, 27, 19), at(4, 11, 19));
    let (elsewhere, renamed) = (at(4, 23, 7), at(4, 27, 11));
    let garbage = b"no block".to_vec();
    let mut archive = world();
    let sound = path(FarFile::Land(mended));
    for (name, bytes) in &mut archive {
        if *name == sound {
            bytes.clone_from(&garbage);
        }
    }
    let gone = land(at(4, 0, 0));
    let mut nameless = nvdata_nif::NifFile::read(&land(renamed))
        .unwrap()
        .write()
        .unwrap();
    let named = nif_texture_paths(WORLD, renamed).unwrap()[0]
        .clone()
        .into_bytes();
    let start = nameless
        .windows(named.len())
        .position(|part| part == named)
        .unwrap();
    // A letter in the name of the picture: nobody has a file for that.
    nameless[start + named.len() - 5] = b'z';
    let loose = vec![
        (sound.clone(), land(mended)),
        (path(FarFile::Land(broken)), garbage.clone()),
        (path(FarFile::Land(elsewhere)), gone),
        (path(FarFile::Land(renamed)), nameless),
        (path(FarFile::Land(at(8, 1, 1))), land(at(8, 1, 1))),
        (path(FarFile::Settings), garbage.clone()),
        (path(FarFile::Things(broken)), garbage.clone()),
        (path(FarFile::Trees(at(8, 11, 19))), garbage),
    ];
    let mut made = Made::new(&archive, &loose);
    made.set(settings::LAND, 10);
    made.go(1, [20, 13]);
    made.settle(|_| ());
    is_whole(&made.app);
    let problems = made.far().problems();
    let named: BTreeSet<&str> = problems.iter().map(|one| one.path.as_str()).collect();
    let mut expected: BTreeSet<&str> = loose.iter().map(|(path, _)| path.as_str()).collect();
    expected.remove(sound.as_str());
    expected.remove(path(FarFile::Land(renamed)).as_str());
    assert_eq!((named, problems.len()), (expected, 6));
    for problem in problems {
        assert_eq!(problem.from.as_ref().unwrap().mod_name, "Mod");
        assert!(
            matches!(problem.reason, AssetError::Format(_)),
            "{problem:?}"
        );
    }
    let place = made.place();
    let shown = |id| place.far_land.get(&far_id(id));
    assert_eq!(shown(mended).unwrap().model.as_ref(), sound);
    // The next coarser land is there for the two that are refused.
    for refused in [broken, elsewhere] {
        assert_eq!(shown(refused), None);
        assert!(shown(BlockId::around([refused.x, refused.y], 8, CORNER)).is_some());
    }
    // A block that names a picture which nobody has gets the one that belongs to it by its name.
    let pictures = shown(renamed).unwrap().pictures.as_ref().unwrap();
    assert_eq!(*pictures.colours, diffuse_path(WORLD, renamed).unwrap());
    assert_eq!(*pictures.normals, normal_path(WORLD, renamed).unwrap());
}

#[test]
fn a_setting_counts_at_once_and_what_nobody_sees_any_more_leaves_the_memory() {
    let mut made = Made::new(&world(), &Vec::new());
    made.go(1, [20, 20]);
    made.settle(|_| ());
    let before = (made.far().bytes(), made.place().far_land.len());
    made.set(settings::THINGS, 0);
    made.set(settings::TREES, 0);
    made.set(settings::LAND, 1);
    made.app.update();
    made.settle(is_whole);
    let place = made.place();
    assert!(place.far_things.is_empty() && place.far_trees.is_empty());
    assert!(made.far().bytes() < before.0 && place.far_land.len() < before.1);
    // The files of another game have nothing for this world.
    made.app.insert_resource(GameFiles::default());
    made.settle(|_| ());
    assert_eq!(made.far().world_without_files(), Some(WORLD));
    assert!(made.place().far_land.is_empty());
}
