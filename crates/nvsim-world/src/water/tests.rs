// SPDX-License-Identifier: GPL-3.0-only

use nvdata_land::write::{encode_dnam, encode_wnam, encode_xclw};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_core::Stores;
use nvsim_testkit::{CellSpec, Plugins, inner_cells, worldspace};

use super::*;
use crate::testing::{Game, cell, id};

const WORLD: u32 = 1;
const LAKE: u32 = 0x40;
const RIVER: u32 = 0x41;
const SEA: u32 = 0x42;

/// A cell with these marks. The second one says that it has water.
fn marked(mut record: RecordSpec, marks: u8) -> RecordSpec {
    record.subs.retain(|sub| &sub.sig != b"DATA");
    record.sub(b"DATA", &[marks])
}

/// A cell outside with water, at this place to the east.
fn wet(local: u32) -> RecordSpec {
    marked(cell(local, Some([local.cast_signed(), 0])), 0x02)
}

fn wet_room(local: u32) -> RecordSpec {
    marked(cell(local, None), 0x03)
}

fn of_kind(record: RecordSpec, kind: u32) -> RecordSpec {
    record.sub(b"XCWT", &kind.to_le_bytes())
}

fn high(record: RecordSpec, height: f32) -> RecordSpec {
    record.sub(b"XCLW", &encode_xclw(height))
}

/// A worldspace whose water stands at 500.
fn world(form_id: u32) -> RecordSpec {
    RecordSpec::new(b"WRLD", form_id).sub(b"DNAM", &encode_dnam(-2048.0, 500.0))
}

/// A game with the three kinds of water and the plain one, with these cells in a worldspace, these rooms and these further
/// worldspaces.
struct Made {
    game: Game,
    stores: Stores,
}

impl Made {
    fn new(
        world: RecordSpec,
        cells: Vec<RecordSpec>,
        rooms: Vec<RecordSpec>,
        others: Vec<RecordSpec>,
    ) -> Self {
        let kinds = [PLAIN, LAKE, RIVER, SEA];
        Self::with_kinds(&kinds, world, cells, rooms, others)
    }

    fn with_kinds(
        kinds: &[u32],
        world: RecordSpec,
        cells: Vec<RecordSpec>,
        rooms: Vec<RecordSpec>,
        others: Vec<RecordSpec>,
    ) -> Self {
        let bare = |record| CellSpec::new(record, Vec::new());
        let kinds = kinds.iter().map(|kind| RecordSpec::new(b"WATR", *kind));
        let kinds = kinds.fold(GroupSpec::top(b"WATR"), GroupSpec::record);
        let mut worlds = worldspace(
            world,
            bare(cell(2, None)),
            cells.into_iter().map(bare).collect(),
        );
        for other in others {
            worlds = worlds.record(other);
        }
        let file = PluginFile::new()
            .group(kinds)
            .group(inner_cells(rooms.into_iter().map(bare).collect()))
            .group(worlds);
        let game = Game::of(Plugins::from_files(&[("Base.esm", file)]));
        let stores = game.stores();
        Self { game, stores }
    }

    /// How high the water of a cell stands and of which kind it is.
    fn of(&self, cell: u32) -> Option<(f32, u32)> {
        let water = water_of_cell(self.stores.forms(), id(0, cell))?;
        Some((water.height, water.kind?.local().get()))
    }

    fn far(&self, world: u32) -> Option<(f32, u32)> {
        let water = far_water(self.stores.forms(), id(0, world))?;
        Some((water.height, water.kind?.local().get()))
    }
}

#[test]
fn a_cell_has_its_own_water_or_that_of_its_world() {
    let world = world(WORLD).sub(b"NAM2", &RIVER.to_le_bytes());
    let cells = vec![
        of_kind(high(wet(0x20), 2600.0), LAKE),
        wet(0x21),
        // The largest number stands for none.
        high(wet(0x22), f32::MAX),
        high(wet(0x23), 0.0),
        // It says how high its water would be, and has none.
        of_kind(high(cell(0x24, Some([4, 0])), 2600.0), LAKE),
        marked(cell(0x25, Some([5, 0])), 0xFD),
    ];
    let made = Made::new(world, cells, Vec::new(), Vec::new());
    assert_eq!(made.game.problems, []);
    assert_eq!(made.of(0x20), Some((2600.0, LAKE)));
    assert_eq!(made.of(0x21), Some((500.0, RIVER)));
    assert_eq!(made.of(0x22), Some((500.0, RIVER)));
    assert_eq!(made.of(0x23), Some((0.0, RIVER)));
    assert_eq!([0x24, 0x25, 0x26].map(|cell| made.of(cell)), [None; 3]);
}

#[test]
fn a_room_has_water_only_where_it_says_how_high() {
    let rooms = vec![
        of_kind(high(wet_room(0x30), -8.0), LAKE),
        wet_room(0x31),
        high(wet_room(0x32), f32::MAX),
        // What the rooms of the two games say when they have none.
        high(wet_room(0x33), -2_147_483_648.0),
        high(wet_room(0x34), 64.0),
        high(marked(cell(0x35, None), 0x01), 64.0),
    ];
    let made = Made::new(world(WORLD), Vec::new(), rooms, Vec::new());
    assert_eq!(made.game.problems, []);
    assert_eq!(made.of(0x30), Some((-8.0, LAKE)));
    assert_eq!(
        [0x31, 0x32, 0x33, 0x35].map(|room| made.of(room)),
        [None; 4]
    );
    // Nobody names a kind for it.
    assert_eq!(made.of(0x34), Some((64.0, PLAIN)));
}

#[test]
fn all_cells_with_the_mark_are_found_with_their_places() {
    let cells = vec![wet(0x20), cell(0x21, Some([1, 0])), wet(0x22)];
    let made = Made::new(world(WORLD), cells, vec![wet_room(0x30)], Vec::new());
    let mut found: Vec<_> = cells_with_water(made.stores.forms()).collect();
    found.sort_by_key(|(_, cell)| *cell);
    let outside = |east| CellPlace::Grid(id(0, WORLD), [east, 0]);
    let expected = [
        (outside(0x20), id(0, 0x20)),
        (outside(0x22), id(0, 0x22)),
        // It has the mark and says no height, so it has no water after all.
        (CellPlace::Room(id(0, 0x30)), id(0, 0x30)),
    ];
    assert_eq!(found, expected);
}

#[test]
fn a_height_that_is_no_number_or_enormous_is_not_said_and_a_very_low_one_is_none() {
    let heights = [
        (f32::NAN, Some(500.0)),
        (f32::INFINITY, Some(500.0)),
        (1.0e7, Some(500.0)),
        (1_048_576.0, Some(1_048_576.0)),
        (f32::NEG_INFINITY, None),
        (-1.0e7, None),
        (-4200.0, Some(-4200.0)),
    ];
    let cells = (0x20..).zip(heights);
    let cells = cells.map(|(local, (height, _))| high(wet(local), height));
    let made = Made::new(world(WORLD), cells.collect(), Vec::new(), Vec::new());
    for (local, (stated, expected)) in (0x20..).zip(heights) {
        let height = made.of(local).map(|(height, _)| height);
        assert_eq!(height, expected, "for {stated}");
    }
}

#[test]
fn a_kind_that_is_not_there_gives_way_to_the_next_one() {
    let cells = || vec![of_kind(wet(0x20), 0x4F), of_kind(wet(0x21), 0)];
    let kind = |made: &Made| [0x20, 0x21].map(|cell| made.of(cell).map(|(_, kind)| kind));
    let river = world(WORLD).sub(b"NAM2", &RIVER.to_le_bytes());
    let made = Made::new(river, cells(), Vec::new(), Vec::new());
    assert_eq!(kind(&made), [Some(RIVER); 2]);
    let nowhere = || world(WORLD).sub(b"NAM2", &0x4E_u32.to_le_bytes());
    let made = Made::new(nowhere(), cells(), Vec::new(), Vec::new());
    assert_eq!(kind(&made), [Some(PLAIN); 2]);
    // Not even the plain one is there. The water is, all the same.
    let made = Made::with_kinds(&[LAKE], nowhere(), cells(), Vec::new(), Vec::new());
    let water = water_of_cell(made.stores.forms(), id(0, 0x20)).unwrap();
    assert_eq!((water.height, water.kind), (500.0, None));
}

/// A worldspace that takes from another one what these bits say.
fn below(form_id: u32, parent: u32, taken: u16) -> RecordSpec {
    RecordSpec::new(b"WRLD", form_id)
        .sub(b"WNAM", &encode_wnam(parent))
        .sub(b"PNAM", &taken.to_le_bytes())
}

#[test]
fn a_worldspace_takes_the_height_and_the_kinds_of_its_parent_when_it_says_so() {
    let far = |world: RecordSpec, kind: u32, height: f32| {
        world
            .sub(b"NAM3", &kind.to_le_bytes())
            .sub(b"NAM4", &height.to_le_bytes())
    };
    let own = |world: RecordSpec, kind: u32| world.sub(b"NAM2", &kind.to_le_bytes());
    // The cell is in the one that takes both, from one that takes both itself. The upper bits say nothing.
    let taking = own(below(WORLD, 0x10, 0xFF09), LAKE);
    let others = vec![
        below(0x10, 0x11, 0x09),
        far(own(world(0x11), RIVER), SEA, -300.0),
        // These two take the one and not the other.
        far(own(below(0x12, 0x11, 0x01), LAKE), LAKE, 7.0),
        below(0x13, 0x11, 0x08),
        own(world(0x14), RIVER),
        far(world(0x15), SEA, 9.0).sub(b"DATA", &[0x10]),
        below(0x16, 0x11, 0x09).sub(b"DATA", &[0x10]),
        far(world(0x17), SEA, f32::MAX),
        far(world(0x18), SEA, -1.0e9),
        // They are above each other.
        below(0x19, 0x1A, 0x09),
        below(0x1A, 0x19, 0x09),
        below(0x1B, 0x4F, 0x09),
        RecordSpec::new(b"WRLD", 0x1C),
    ];
    let made = Made::new(taking, vec![wet(0x20)], Vec::new(), others);
    assert_eq!(made.game.problems, []);
    assert_eq!(made.of(0x20), Some((500.0, RIVER)));
    assert_eq!(made.far(WORLD), Some((-300.0, SEA)));
    assert_eq!(made.far(0x12), Some((7.0, LAKE)));
    assert_eq!(made.far(0x13), Some((-300.0, SEA)));
    // Where nothing is said of the far water, it is as high as that of the cells and of their kind.
    assert_eq!(made.far(0x14), Some((500.0, RIVER)));
    assert_eq!([0x15, 0x16].map(|world| made.far(world)), [None; 2]);
    assert_eq!(made.far(0x17), Some((500.0, SEA)));
    let nowhere = [0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D];
    assert_eq!(nowhere.map(|world| made.far(world)), [None; 6]);
}

#[test]
fn a_cell_seen_from_afar_has_its_own_water_or_the_far_one_of_its_world() {
    let world = world(WORLD)
        .sub(b"NAM2", &RIVER.to_le_bytes())
        .sub(b"NAM3", &SEA.to_le_bytes())
        .sub(b"NAM4", &(-300.0_f32).to_le_bytes());
    let cells = vec![
        wet(0x20),
        of_kind(high(wet(0x21), 2600.0), LAKE),
        high(wet(0x22), 80.0),
        high(wet(0x23), -2_147_483_648.0),
        // The second mark says that its water is seen from near by alone.
        marked(cell(0x24, Some([4, 0])), 0x0A),
        cell(0x25, Some([5, 0])),
    ];
    let made = Made::new(world, cells, vec![high(wet_room(0x30), 64.0)], Vec::new());
    let far = |cell| {
        let water = far_water_of_cell(made.stores.forms(), id(0, cell))?;
        Some((water.height, water.kind?.local().get()))
    };
    assert_eq!(made.of(0x20), Some((500.0, RIVER)));
    assert_eq!(far(0x20), Some((-300.0, SEA)));
    assert_eq!(far(0x21), Some((2600.0, LAKE)));
    assert_eq!(far(0x22), Some((80.0, SEA)));
    assert_eq!(made.of(0x24), Some((500.0, RIVER)));
    assert_eq!([0x23, 0x24, 0x25, 0x30].map(far), [None; 4]);
}

#[test]
fn without_far_water_in_the_world_no_cell_has_any() {
    let world = world(WORLD).sub(b"DATA", &[0x10]);
    let cells = vec![high(wet(0x20), 2600.0)];
    let made = Made::new(world, cells, Vec::new(), Vec::new());
    assert_eq!(made.of(0x20), Some((2600.0, PLAIN)));
    assert_eq!(far_water_of_cell(made.stores.forms(), id(0, 0x20)), None);
}

#[test]
fn the_picture_of_the_waves_is_that_of_the_cell_then_of_the_kind_then_of_the_world() {
    let world = world(WORLD).sub(b"XNAM", b"Data\\Textures\\Made\\World.dds\0");
    let named = |local, path: &[u8]| wet(local).sub(b"XNAM", path);
    let cells = vec![
        named(0x20, b"Data\\Textures\\Made\\Cell.dds\0"),
        wet(0x21),
        named(0x22, b"\0"),
        named(0x23, b"/made/cell.dds\0"),
    ];
    let made = Made::new(world, cells, Vec::new(), Vec::new());
    let kind: Arc<str> = "textures\\made\\kind.dds".into();
    let picture = |cell, kind: Option<&Arc<str>>| {
        let water = water_of_cell(made.stores.forms(), id(0, cell)).unwrap();
        water.noise(kind).unwrap()
    };
    let of_cell = "textures\\made\\cell.dds";
    assert_eq!(&*picture(0x20, Some(&kind)), of_cell);
    assert_eq!(&*picture(0x20, None), of_cell);
    assert_eq!(&*picture(0x21, Some(&kind)), &*kind);
    assert_eq!(&*picture(0x21, None), "textures\\made\\world.dds");
    assert_eq!(&*picture(0x22, Some(&kind)), &*kind);
    assert_eq!(&*picture(0x23, None), of_cell);
}

#[test]
fn a_damaged_record_costs_the_water_of_that_cell_alone() {
    let cells = vec![
        wet(0x20).sub(b"XCLW", &[1, 2]),
        wet(0x21).sub(b"XCWT", &[1]),
        // Too long: what is behind the number says nothing.
        wet(0x22).sub(b"XCLW", &[0, 0, 0x80, 0x3F, 9, 9]),
        wet(0x23),
        // A kind of a plugin that is not there.
        of_kind(wet(0x24), 0x7700_0040),
    ];
    // A room whose place on the grid is damaged is not in the world.
    let nowhere = high(wet_room(0x30), 5.0).sub(b"XCLC", &[0]);
    let made = Made::new(world(WORLD), cells, vec![nowhere], Vec::new());
    assert_eq!([0x20, 0x21].map(|cell| made.of(cell)), [None; 2]);
    assert_eq!(made.of(0x22), Some((1.0, PLAIN)));
    assert_eq!(made.of(0x23), Some((500.0, PLAIN)));
    assert_eq!(made.of(0x24), Some((500.0, PLAIN)));
    let problems = made.game.problems.iter();
    let named: Vec<String> = problems.map(ToString::to_string).collect();
    assert!(named.iter().any(|problem| problem.contains("XCLW")));
    assert!(named.iter().any(|problem| problem.contains("XCWT")));
    assert_eq!(made.of(0x30), None);
    let all_of_it = |problem: &String| problem.contains("000030 is left out: ");
    assert!(named.iter().any(all_of_it), "{named:?}");
}

#[test]
fn a_body_is_in_the_water_by_the_part_that_is_below_the_surface() {
    // The body is 128 tall, and the water stands at 100.
    let feet = [150.0, 100.0, 36.0, -28.0, -500.0];
    let shares = feet.map(|feet| share_in_water(100.0, feet, 128.0));
    assert_eq!(shares, [0.0, 0.0, 0.5, 1.0, 1.0]);
    assert_eq!(share_in_water(100.0, 99.0, 0.0), 1.0);
    assert_eq!(share_in_water(100.0, 101.0, 0.0), 0.0);
    assert_eq!(share_in_water(f32::NAN, 0.0, 128.0), 0.0);
    assert_eq!(share_in_water(100.0, 0.0, f32::NAN), 1.0);
}
