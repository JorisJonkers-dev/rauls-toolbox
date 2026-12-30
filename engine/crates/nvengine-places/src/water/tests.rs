// SPDX-License-Identifier: GPL-3.0-only

//! The water of a made-up game in an app without a window.

use bevy::ecs::change_detection::DetectChanges;
use bevy::math::{Vec2, Vec3};
use bevy::time::TimeUpdateStrategy;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_assets::AssetPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_mirror::MirrorPlugins;
use nvengine_render::{RenderPlugins, Scene};
use nvengine_settings::SettingValue;
use nvengine_world::WorldPlugins;
use nvsim_core::Grants;
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::{CellSpec, Plugins, cell, id, inner_cells, schema, worldspace};

use super::*;

const WORLD: u32 = 1;
const ROOM: u32 = 0x10;
const DRY_ROOM: u32 = 0x11;
const LAKE: u32 = 0x40;
const SEA: u32 = 0x41;

/// Which cell of the made-up world is where: a lake of two cells with land 5 metres high, three with the water of the world 2 metres
/// high, of which one lies under a hill, and one far to the east.
const LAKE_WEST: u32 = 0x20;
const LAKE_EAST: u32 = 0x21;
const POND: u32 = 0x22;
const HILL: u32 = 0x23;
const OPEN: u32 = 0x24;
const EAST: u32 = 0x25;

fn wet(local: u32, grid: Option<[i32; 2]>) -> RecordSpec {
    let mut record = cell(local, grid);
    record.subs.retain(|sub| &sub.sig != b"DATA");
    record.sub(b"DATA", &[if grid.is_some() { 0x02 } else { 0x03 }])
}

fn lake(record: RecordSpec, height: f32) -> RecordSpec {
    record
        .sub(b"XCLW", &height.to_le_bytes())
        .sub(b"XCWT", &LAKE.to_le_bytes())
}

/// Land that is level at this height, in units. A record counts in steps of eight.
fn land(local: u32, height: f32) -> RecordSpec {
    let heights = [&(height / 8.0).to_le_bytes()[..], &[0; 33 * 33 + 3]].concat();
    RecordSpec::new(b"LAND", local).sub(b"VHGT", &heights)
}

/// `far` is how high the worldspace says that the far water stands, or nothing when it says that there is none.
fn game(far: Option<f32>) -> Simulation {
    let kinds = GroupSpec::top(b"WATR")
        .record(RecordSpec::new(b"WATR", 0x18))
        .record(RecordSpec::new(b"WATR", LAKE).sub(b"NNAM", b"Data\\Textures\\Made\\Waves.dds\0"))
        .record(RecordSpec::new(b"WATR", SEA));
    let defaults = [-2048.0_f32, 140.0].map(f32::to_le_bytes).concat();
    let mut world = RecordSpec::new(b"WRLD", WORLD)
        .sub(b"DNAM", &defaults)
        .sub(b"NAM3", &SEA.to_le_bytes());
    world = match far {
        Some(height) => world.sub(b"NAM4", &height.to_le_bytes()),
        None => world.sub(b"DATA", &[0x10]),
    };
    let cells = vec![
        (lake(wet(LAKE_WEST, Some([-1, 0])), 700.0), Some(350.0)),
        (lake(wet(LAKE_EAST, Some([0, 0])), 700.0), Some(350.0)),
        (wet(POND, Some([1, 0])), Some(0.0)),
        (wet(HILL, Some([2, 0])), Some(1400.0)),
        // A cell without a land says nothing of what hides its water.
        (wet(OPEN, Some([0, 1])), None),
        (wet(EAST, Some([5, 0])), Some(0.0)),
        (cell(0x26, Some([0, -1])), Some(0.0)),
    ];
    let cells = (0x60..).zip(cells).map(|(local, (record, height))| {
        let held = height.map(|height| land(local, height));
        CellSpec::new(record, held.into_iter().collect())
    });
    let bare = |record| CellSpec::new(record, Vec::new());
    let rooms = vec![bare(lake(wet(ROOM, None), 70.0)), bare(wet(DRY_ROOM, None))];
    let file = PluginFile::new()
        .group(kinds)
        .group(inner_cells(rooms))
        .group(worldspace(world, bare(cell(2, None)), cells.collect()));
    let plugins = Plugins::from_files(&[("Base.esm", file)]);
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

struct Made(App);

impl Made {
    /// The camera is in the middle of the east half of the lake, and two cells around are shown.
    fn new(far: Option<f32>) -> Self {
        let mut app = App::new();
        app.add_plugins((
            LoopPlugins,
            MirrorPlugins,
            AssetPlugins,
            WorldPlugins,
            RenderPlugins,
        ));
        register(&mut app);
        app.insert_resource(RunningGame::new(game(far)))
            .insert_resource(CameraSpace(Some(Space::World(id(0, WORLD)))))
            .insert_resource(TimeUpdateStrategy::ManualDuration(
                std::time::Duration::ZERO,
            ));
        let mut settings = app.world_mut().resource_mut::<Settings>();
        let around = CELLS_AROUND.name();
        settings.set(around, SettingValue::Integer(2)).unwrap();
        let mut made = Self(app);
        made.stand([0, 0]);
        made
    }

    /// Puts the camera into the middle of this cell of the grid.
    fn stand(&mut self, grid: [i32; 2]) {
        #[expect(clippy::cast_precision_loss, reason = "a cell has a small number")]
        let [x, y] = grid.map(|cell| (cell as f32 + 0.5) * CELL);
        let mut camera = self.0.world_mut().resource_mut::<CameraState>();
        camera.place = to_bevy([x, y, 900.0]);
    }

    fn go_to(&mut self, space: Space) {
        self.0.insert_resource(CameraSpace(Some(space)));
    }

    /// The water of the next frame.
    fn see(&mut self) -> Vec<(WaterId, WaterState)> {
        self.0.update();
        let place = &self.0.world().resource::<Scene>().frame().place;
        let waters = &place.waters;
        let water = |id| Some((id, waters.current(id)?.clone()));
        waters.keys().filter_map(water).collect()
    }

    /// The near water of the next frame, each by its first cell.
    fn cells(&mut self) -> Vec<u32> {
        let waters = self.see().into_iter();
        let cells = waters.filter_map(|(water, _)| match water {
            WaterId::Cell(CellId(cell)) => Some(cell.local().get()),
            _ => None,
        });
        cells.collect()
    }
}

fn of(waters: &[(WaterId, WaterState)], cell: u32) -> &WaterState {
    let wanted = WaterId::Cell(CellId(id(0, cell)));
    let mut waters = waters.iter();
    &waters.find(|(water, _)| *water == wanted).unwrap().1
}

fn level(water: &WaterState) -> (f32, Rect) {
    match water.surface {
        WaterSurface::Level { height, area } => (height, area),
        WaterSurface::Model { .. } => panic!("it has the form of a model"),
    }
}

/// A cell in metres.
const SIDE: f32 = CELL / 70.0;

#[test]
fn the_water_of_the_near_cells_is_there_and_a_lake_is_one_sheet() {
    let mut made = Made::new(None);
    assert_eq!(made.cells(), [LAKE_WEST, POND, OPEN]);
    let waters = made.see();
    let is_near = |(height, area): (f32, Rect), expected: (f32, [f32; 2], [f32; 2])| {
        let (stands, from, to) = expected;
        assert!((height - stands).abs() < 1.0e-4, "{height}");
        let area = [area.min, area.max].map(|corner: Vec2| corner.to_array());
        for (one, other) in area.as_flattened().iter().zip([from, to].as_flattened()) {
            assert!((one - other).abs() < 1.0e-3, "{area:?}");
        }
    };
    // North is -z, so the first row of cells goes from -58.5 to 0.
    is_near(
        level(of(&waters, LAKE_WEST)),
        (10.0, [-SIDE, -SIDE], [SIDE, 0.0]),
    );
    is_near(
        level(of(&waters, OPEN)),
        (2.0, [0.0, -2.0 * SIDE], [SIDE, -SIDE]),
    );
    let look = |cell| &of(&waters, cell).look;
    let noise = look(LAKE_WEST).noise.as_deref();
    assert_eq!(noise, Some("textures\\made\\waves.dds"));
    assert_eq!(look(POND).noise, None);
}

#[test]
fn the_camera_takes_the_water_with_it_and_a_still_frame_costs_nothing() {
    let mut made = Made::new(None);
    made.see();
    let changed = |made: &Made| {
        let waters = made.0.world().get_resource_ref::<Waters>().unwrap();
        waters.last_changed()
    };
    let before = changed(&made);
    let first = made.cells();
    assert_eq!(changed(&made), before);
    // A step inside the cell is no other place either.
    let mut camera = made.0.world_mut().resource_mut::<CameraState>();
    camera.place += Vec3::splat(3.0);
    assert_eq!(made.cells(), first);
    assert_eq!(changed(&made), before);
    // What is shown goes only when it is two cells farther away, as the ground does.
    made.stand([3, 0]);
    assert_eq!(made.cells(), [LAKE_EAST, POND, OPEN, EAST]);
    made.stand([40, 0]);
    assert_eq!(made.cells(), [0; 0]);
    made.stand([0, 0]);
    assert_eq!(made.cells(), first);
}

#[test]
fn a_room_has_its_water_around_the_camera_and_the_world_has_none_then() {
    let mut made = Made::new(Some(70.0));
    let outside = made.see();
    assert_eq!(outside.len(), 4);
    made.go_to(Space::Inside(id(0, ROOM)));
    let waters = made.see();
    assert_eq!(waters.len(), 1);
    let (height, area) = level(of(&waters, ROOM));
    assert!((height - 1.0).abs() < 1.0e-5);
    assert!((area.width() - 17.0 * SIDE).abs() < 0.01, "{area:?}");
    let camera = made.0.world().resource::<CameraState>().place.xz();
    assert!(area.contains(camera));
    made.stand([30, -30]);
    let (_, area) = level(of(&made.see(), ROOM));
    let camera = made.0.world().resource::<CameraState>().place.xz();
    assert!(area.contains(camera));
    // Nobody says how high the water of this one stands.
    made.go_to(Space::Inside(id(0, DRY_ROOM)));
    assert_eq!(made.see(), []);
    made.go_to(Space::World(id(0, WORLD)));
    made.stand([0, 0]);
    assert_eq!(made.see(), outside);
}

/// The far water of the next frame, each by its first cell.
fn far(made: &mut Made) -> Vec<(u32, (f32, Rect))> {
    let waters = made.see().into_iter();
    let far = waters.filter_map(|(water, state)| match water {
        WaterId::Far(cell) => Some((cell.local().get(), level(&state))),
        _ => None,
    });
    far.collect()
}

#[test]
fn the_far_water_is_that_of_all_other_cells_in_few_sheets() {
    let mut made = Made::new(Some(70.0));
    let first = far(&mut made);
    // From afar the water of the world is one metre high here, and two from near by.
    let [(EAST, (height, area))] = first[..] else {
        panic!("{first:?}");
    };
    assert!((height - 1.0).abs() < 1.0e-5);
    assert!((area.min.x - 5.0 * SIDE).abs() < 0.01 && (area.width() - SIDE).abs() < 0.01);

    made.stand([9, 0]);
    let all = far(&mut made);
    let cells: Vec<_> = all.iter().map(|(cell, _)| *cell).collect();
    // The hill hides its own, and nobody knows how high the land without a record is.
    assert_eq!(cells, [LAKE_WEST, POND, EAST]);
    let (height, area) = all[0].1;
    assert!((height - 10.0).abs() < 1.0e-4);
    assert!((area.width() - 2.0 * SIDE).abs() < 0.01, "{area:?}");

    // Half of the lake is near then, and the other half is not.
    made.stand([-3, 0]);
    assert_eq!(made.cells(), [LAKE_WEST]);
    let all = far(&mut made);
    assert_eq!(all[0].0, LAKE_EAST);
    assert!((all[0].1.1.width() - SIDE).abs() < 0.01);
    // One lake has one look, and it is the very same value.
    let waters = made.see();
    let afar = WaterId::Far(id(0, LAKE_EAST));
    let afar = waters.iter().find(|(water, _)| *water == afar).unwrap();
    assert!(Arc::ptr_eq(&of(&waters, LAKE_WEST).look.0, &afar.1.look.0));

    made.stand([0, 0]);
    assert_eq!(far(&mut made), first);
    assert_eq!(far(&mut Made::new(None)), []);
}

/// The water of the world far away stands over the hill, and that of the hill itself lies under its land. The near square
/// cuts the hill out of every far sheet, so the far water is drawn over it as one of the near cells instead of nowhere.
#[test]
fn far_water_over_a_near_cell_whose_own_lies_under_its_land() {
    let mut made = Made::new(Some(2100.0));
    let waters = made.see();
    // The lake is one sheet as ever, and the hill is one of the near cells now, as high as the water far away.
    assert_eq!(made.cells(), [LAKE_WEST, POND, HILL, OPEN]);
    let (height, area) = level(of(&waters, HILL));
    assert!((height - 30.0).abs() < 1.0e-4, "{height}");
    assert!((area.min.x - 2.0 * SIDE).abs() < 0.01, "{area:?}");
    assert!((area.width() - SIDE).abs() < 0.01, "{area:?}");
    // It has the look of the water far away, the very same value as the sheet to the east.
    let hill = &of(&waters, HILL).look;
    let east = waters
        .iter()
        .find(|(water, _)| *water == WaterId::Far(id(0, EAST)))
        .unwrap();
    assert!(Arc::ptr_eq(&hill.0, &east.1.look.0));
    // From farther away the hill is under the far sheets again, as high as it is here.
    made.stand([9, 0]);
    let all = far(&mut made);
    let over = all.iter().find(|(cell, _)| *cell == POND).unwrap();
    assert!((over.1 .0 - 30.0).abs() < 1.0e-4, "{all:?}");
    assert!((over.1 .1.width() - 2.0 * SIDE).abs() < 0.01, "{all:?}");
}

#[test]
fn another_game_and_no_game_take_the_water_of_the_one_before_away() {
    let mut made = Made::new(Some(70.0));
    assert_eq!(made.see().len(), 4);
    made.0.insert_resource(RunningGame::new(game(None)));
    assert_eq!(made.see().len(), 3);
    made.0.world_mut().remove_resource::<RunningGame>();
    assert_eq!(made.see(), []);
}

