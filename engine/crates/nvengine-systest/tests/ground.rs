// SPDX-License-Identifier: GPL-3.0-only

//! Worldspaces with cells, land and references go the whole way: from the records of a generated
//! plugin to the scene that a backend draws.
//!
//! Joins `nvdata-records`, `nvdata-land`, `nvsim-world` and `nvsim-game` with `nvengine-loop`,
//! `nvengine-world` and `nvengine-render`. Only here a camera moves over cells that come from a
//! plugin. That the ground is seen, and where, is what `tests/picture.rs` of `nvengine-render-wgpu`
//! shows.

use std::collections::BTreeSet;
use std::time::Duration;

use bevy::app::App;
use bevy::time::TimeUpdateStrategy;
use nvdata_land::heights::SIDE;
use nvdata_land::write::{Heights, encode_atxt, encode_btxt, encode_vhgt, encode_vtxt};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_app::EnginePlugins;
use nvengine_loop::RunningGame;
use nvengine_render::{
    CameraState, CellId, DefaultGround, GroundState, InstanceId, LandDirections, LandTexture,
    Scene, SceneFrame,
};
use nvengine_settings::{SettingValue, Settings};
use nvengine_world::axes::to_bevy;
use nvengine_world::{CELLS_AROUND, CameraSpace};
use nvsim_core::{CommandSource, FormFault, FormProblem, Grants, Precision};
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::{
    CellSpec, Plugins, cell, id, inner_cells, land_texture, object, placed, schema, worldspace,
};
use nvsim_world::commands::move_;
use nvsim_world::{Space, WorldCommand};

/// The width of a cell.
const CELL: f32 = 4096.0;
const WORLD: u32 = 1;
const ROOM: u32 = 3;
const SAND: u32 = 0x50;
const ROCK: u32 = 0x51;

/// How high the ground is at a point, counted from the zero of the world in steps between the points.
fn height(x: usize, y: usize) -> f32 {
    [0.0, 80.0, 240.0, 120.0][x % 4] + [0.0, 8.0, 48.0][y % 3]
}

/// The land of the cell at this place on the grid. Its quarter in the north-west has two textures.
fn land(id: u32, [x, y]: [usize; 2]) -> RecordSpec {
    let corner = [x, y].map(|at| at * (SIDE - 1));
    let heights = Heights::from_fn(|x, y| height(corner[0] + x, corner[1] + y));
    RecordSpec::new(b"LAND", id)
        .sub(b"VHGT", &encode_vhgt(&heights))
        .sub(b"BTXT", &encode_btxt(SAND, 2, 0))
        .sub(b"ATXT", &encode_atxt(ROCK, 2, 0))
        .sub(b"VTXT", &encode_vtxt(&[(18, 0.5)]))
}

/// A game with a worldspace of these cells, each with what is in it, and with a room.
fn game(cells: Vec<([i32; 2], Vec<RecordSpec>)>) -> (RunningGame, Vec<FormProblem>) {
    let stand_in = CellSpec::new(RecordSpec::new(b"CELL", 2), Vec::new());
    let cells = (0x100..).zip(cells);
    let cells = cells.map(|(id, (grid, held))| CellSpec::new(cell(id, Some(grid)), held));
    let world = RecordSpec::new(b"WRLD", WORLD);
    let model = object(7).sub(b"MODL", b"made\\up.nif\0");
    let inside = vec![placed(0x11, 7, [0.0, 0.0, 70.0])];
    let [sand, sands] = land_texture(SAND, "made\\sand.dds");
    let [rock, rocks] = land_texture(ROCK, "made\\rock.dds");
    let file = PluginFile::new()
        .group(GroupSpec::top(b"TXST").record(sands).record(rocks))
        .group(GroupSpec::top(b"LTEX").record(sand).record(rock))
        .group(GroupSpec::top(b"STAT").record(model))
        .group(inner_cells(vec![CellSpec::new(cell(ROOM, None), inside)]))
        .group(worldspace(world, stand_in, cells.collect()));
    let plugins = Plugins::from_files(&[("Base.esm", file)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Lab),
        systems: Vec::new(),
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    let (simulation, problems) = started.unwrap();
    (RunningGame::new(simulation), problems)
}

/// The whole engine without a window, that sees one cell far.
fn app(game: RunningGame) -> App {
    let mut app = App::new();
    app.add_plugins(EnginePlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO))
        .insert_resource(game);
    let mut settings = app.world_mut().resource_mut::<Settings>();
    let one = SettingValue::Integer(1);
    settings.set(CELLS_AROUND.name(), one).unwrap();
    app
}

/// The scene of a camera at this place of a worldspace or of the room.
fn from(app: &mut App, space: Space, place: [f32; 3]) -> &SceneFrame {
    let camera = CameraState {
        place: to_bevy(place),
        ..CameraState::default()
    };
    app.insert_resource(camera)
        .insert_resource(CameraSpace(Some(space)));
    app.update();
    app.world().resource::<Scene>().frame()
}

fn world() -> Space {
    Space::World(id(0, WORLD))
}

fn things(scene: &SceneFrame) -> Vec<InstanceId> {
    scene.meshes.keys().collect()
}

fn ground(scene: &SceneFrame, cell: u32) -> Option<&GroundState> {
    scene
        .ground
        .current(CellId(id(0, cell)))
        .map(|state| &**state)
}

#[test]
fn the_ground_and_the_things_of_near_cells_are_in_the_scene() {
    let [east, far] = [[CELL + 70.0, 70.0, 0.0], [3.0 * CELL, 0.0, 0.0]];
    let damaged = land(0x23, [0, 1]).sub(b"BTXT", &[1, 2, 3]);
    let (game, problems) = game(vec![
        ([0, 0], vec![land(0x20, [0, 0])]),
        ([1, 0], vec![land(0x21, [1, 0]), placed(0x10, 7, east)]),
        ([3, 0], vec![land(0x22, [3, 0]), placed(0x12, 7, far)]),
        ([0, 1], vec![damaged]),
        ([1, 1], Vec::new()),
    ]);
    let [problem] = &problems[..] else {
        panic!("{problems:?}")
    };
    let FormFault::Record { record, .. } = &problem.fault else {
        panic!("{problem:?}")
    };
    assert_eq!(record.local.get(), 0x23);
    let mut app = app(game);

    // Nobody said yet where the camera is.
    app.update();
    let scene = app.world().resource::<Scene>().frame();
    assert_eq!(
        (scene.meshes.keys().len(), scene.ground.keys().len()),
        (0, 0)
    );

    let scene = from(&mut app, world(), [100.0, 100.0, 100.0]);
    assert_eq!(things(scene), [InstanceId(id(0, 0x10))]);
    let cells: Vec<_> = scene.ground.keys().map(|cell| cell.0).collect();
    assert_eq!(cells, [id(0, 0x100), id(0, 0x101)]);
    let first = ground(scene, 0x100).unwrap();
    // The third point of the second row of the cell in the south-west.
    let point = [2.0 * 128.0, 128.0, height(2, 1)];
    assert_eq!(first.points[SIDE + 2].place, to_bevy(point));
    let quarter = &first.quarters[2];
    let colours = |texture: &Option<LandTexture>| {
        let files = texture.as_ref();
        files.map(|files| files.colours.to_string())
    };
    let base = colours(&quarter.base);
    assert_eq!(base.as_deref(), Some("textures\\made\\sand.dds"));
    let [layer] = &quarter.layers[..] else {
        panic!("{quarter:?}")
    };
    let on_it = colours(&layer.texture);
    assert_eq!(on_it.as_deref(), Some("textures\\made\\rock.dds"));
    assert_eq!(layer.opacity.iter().filter(|part| **part > 0).count(), 1);
    assert_eq!(first.quarters[0].base, None);

    // The points on the border are the very same numbers in both cells, so there is no gap.
    let second = ground(scene, 0x101).unwrap();
    for row in 0..SIDE {
        let [one, other] = [
            &first.points[row * SIDE + SIDE - 1],
            &second.points[row * SIDE],
        ];
        assert_eq!(one.place.to_array(), other.place.to_array());
    }

    // Far away there is another cell and another thing, and the first ones are gone.
    let scene = from(&mut app, world(), [4.0 * CELL + 9.0, 9.0, 0.0]);
    assert_eq!(things(scene), [InstanceId(id(0, 0x12))]);
    assert_eq!(scene.ground.keys().len(), 1);
    assert!(ground(scene, 0x102).is_some());
    // In the room there is only what is in it, though its places are those of the first cell.
    let scene = from(&mut app, Space::Inside(id(0, ROOM)), [100.0, 100.0, 100.0]);
    assert_eq!(things(scene), [InstanceId(id(0, 0x11))]);
    assert_eq!(scene.ground.keys().len(), 0);
    let scene = from(&mut app, world(), [100.0, 100.0, 100.0]);
    assert_eq!((things(scene).len(), scene.ground.keys().len()), (1, 2));
}

/// One quarter has a texture, one has none, one says that it has none, and one names a texture that no plugin has. On the last
/// one lies a second one like it.
#[test]
fn ground_that_names_no_texture_has_the_one_of_the_settings_file() {
    let heights = encode_vhgt(&Heights::flat(80.0));
    let land = RecordSpec::new(b"LAND", 0x20)
        .sub(b"VHGT", &heights)
        .sub(b"BTXT", &encode_btxt(SAND, 0, 0))
        .sub(b"BTXT", &encode_btxt(0, 2, 0))
        .sub(b"BTXT", &encode_btxt(0x59, 3, 0))
        .sub(b"ATXT", &encode_atxt(0x59, 3, 0))
        .sub(b"VTXT", &encode_vtxt(&[(18, 0.5)]));
    let default = LandTexture {
        colours: "textures\\landscape\\made.dds".into(),
        directions: Some(LandDirections {
            file: "textures\\landscape\\made_n.dds".into(),
            gloss: None,
        }),
    };
    for named in [None, Some(default)] {
        let (game, _) = game(vec![([0, 0], vec![land.clone()])]);
        let mut app = app(game);
        app.insert_resource(DefaultGround(named.clone()));
        let scene = from(&mut app, world(), [100.0, 100.0, 100.0]);
        let quarters = &ground(scene, 0x100).unwrap().quarters;
        let [first, others @ ..] = quarters.each_ref().map(|quarter| &quarter.base);
        let own = first.as_ref().map(|files| files.colours.to_string());
        assert_eq!(own.as_deref(), Some("textures\\made\\sand.dds"));
        assert_eq!(others, [&named; 3]);
        let [on_it] = &quarters[3].layers[..] else {
            panic!("{quarters:?}")
        };
        assert_eq!(on_it.texture, named);
    }
}

#[test]
fn a_thing_that_moves_comes_near_and_goes_away() {
    let (game, _) = game(vec![(
        [5, 0],
        vec![placed(0x10, 7, [5.5 * CELL, 0.0, 0.0])],
    )]);
    let mut app = app(game);
    let eye = [10.0, 10.0, 0.0];
    assert_eq!(from(&mut app, world(), eye).meshes.keys().len(), 0);
    // The last place is beyond any grid.
    for (to, there) in [(1.5, 1), (4.5, 0), (-0.5, 1), (1.0e30, 0)] {
        let (reference, to) = (id(0, 0x10), [to * CELL, 0.0, 0.0]);
        let command = WorldCommand::from(move_::Command { reference, to });
        let mut game = app.world_mut().resource_mut::<RunningGame>();
        game.send(CommandSource::Lab, command).unwrap();
        let tick = Duration::from_millis(50);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(tick));
        assert_eq!(
            from(&mut app, world(), eye).meshes.keys().len(),
            there,
            "{to:?}"
        );
    }
}

#[test]
fn a_camera_that_flies_over_a_hundred_cells_keeps_few_of_them() {
    let cells = (0..110).map(|x| {
        let number = u32::try_from(x).unwrap();
        #[allow(clippy::cast_precision_loss, reason = "there are 110 cells")]
        let place = [(x as f32 + 0.5) * CELL, 0.0, 0.0];
        let held = vec![
            land(0x1000 + number, [x, 0]),
            placed(0x2000 + number, 7, place),
        ];
        ([i32::try_from(x).unwrap(), 0], held)
    });
    let (game, problems) = game(cells.collect());
    assert_eq!(problems, []);
    let mut app = app(game);
    let hash = |app: &App| {
        app.world()
            .resource::<RunningGame>()
            .world()
            .hash(Precision::Exact)
    };
    let before = hash(&app);
    let mut seen = BTreeSet::new();
    // Half a cell for each frame.
    for half in 0..220_u8 {
        let x = f32::from(half) * CELL / 2.0;
        let scene = from(&mut app, world(), [x, 0.0, 0.0]);
        let (things, grounds) = (scene.meshes.keys().len(), scene.ground.keys().len());
        // One on each side of the camera, and one more behind it that did not go yet.
        assert!(
            (2..=4).contains(&grounds) && things == grounds,
            "{half}: {grounds}"
        );
        // What did not change is not listed again.
        assert!(scene.ground.changed().count() <= 2);
        seen.extend(scene.ground.keys());
    }
    assert_eq!(seen.len(), 110);
    // The simulation was not told of any of it.
    assert_eq!(hash(&app), before);
}
