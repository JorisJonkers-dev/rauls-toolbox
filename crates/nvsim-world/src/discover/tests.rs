// SPDX-License-Identifier: GPL-3.0-only

//! The places of a made-up land: found by walking past, in the order of their sizes, kept in a save, and shared
//! by every player. Also what keeps a mark from being found: another space, a switched-off reference, a distance
//! that goes over Y or Z, and a radius above the largest size.

use nvdata_testkit::plugin_file::{PluginFile, RecordSpec};
use nvsim_core::{
    DomainSection as _, EventLog, EventSeq, Precision, Schedule, SimSystem, Stores, Tick,
};
use nvsim_testkit::{CellSpec, Plugins, inner_cells, worldspace};

use super::*;
use crate::stores::places::{is_found, is_visited};
use crate::testing::{
    Game, Hands, cell, enable, id, made, marked, named, object, placed, switched_off, with_flags,
    with_parent, with_radius,
};
use crate::{Space, WorldSection};

/// The worldspace of the made-up land, and its one room.
const WORLD: u32 = 1;
const ROOM: u32 = 3;

/// A mark with this name and radius, standing at `x` in the worldspace. Nothing for the name or the radius leaves
/// the subrecord out of its record.
fn mark(local: u32, x: f32, name: Option<&str>, radius: Option<f32>) -> RecordSpec {
    let mut record = placed(local, 7, [x, 0.0, 0.0]);
    if let Some(name) = name {
        record = named(record, name);
    }
    if let Some(radius) = radius {
        record = with_radius(record, radius);
    }
    marked(record)
}

/// A made-up land: a worldspace with one cell for each of these, and a room with these records.
fn land(cells: Vec<(u32, [i32; 2], Vec<RecordSpec>)>, in_room: Vec<RecordSpec>) -> Game {
    let stand_in = CellSpec::new(RecordSpec::new(b"CELL", 2), Vec::new());
    let cells = cells
        .into_iter()
        .map(|(id, grid, held)| CellSpec::new(cell(id, Some(grid)), held));
    let file = PluginFile::new()
        .group(inner_cells(vec![CellSpec::new(cell(ROOM, None), in_room)]))
        .group(worldspace(
            RecordSpec::new(b"WRLD", WORLD),
            stand_in,
            cells.collect(),
        ));
    let game = Game::of(Plugins::from_files(&[("Base.esm", file)]));
    assert_eq!(game.problems, []);
    game
}

/// One machine with the one system that finds places.
struct Machine {
    game: Game,
    stores: Stores,
    players: Hands,
    schedule: Schedule<WorldEvent>,
    events: EventLog<WorldEvent>,
    tick: Tick,
}

impl Machine {
    fn new(game: Game) -> Self {
        let stores = game.stores();
        let players = Hands::default();
        let system = Discover::new(players.clone(), stores.forms());
        let system: Box<dyn SimSystem<WorldEvent>> = Box::new(system);
        Self {
            schedule: Schedule::new([system]).unwrap(),
            events: EventLog::new(4, EventSeq(0)),
            tick: Tick(0),
            game,
            stores,
            players,
        }
    }

    /// The player with this number is here from now on. The body is a reference that was made in play.
    fn put(&self, number: u32, space: Space, xyz: [f32; 3]) {
        self.leaves(number);
        let (id, at) = (made(number), Position::new(xyz).unwrap());
        let mut players = self.players.0.lock().unwrap();
        players.push(Body { id, space, at });
    }

    fn leaves(&self, number: u32) {
        let mut players = self.players.0.lock().unwrap();
        players.retain(|body| body.id != made(number));
    }

    /// Makes one tick, and gives the places that were found in it, in the order of the events.
    fn tick(&mut self) -> Vec<FormId> {
        let from = self.events.end();
        self.tick = self.tick.next();
        self.schedule
            .run(&mut self.stores, &mut self.events, self.tick);
        let mut found = Vec::new();
        for record in self.events.since(from).unwrap() {
            match &record.event {
                WorldEvent::Found(event) => found.push(event.place),
                other => panic!("{other:?}"),
            }
        }
        found
    }

    /// The game is saved, and the same program goes on from the save.
    fn saves_and_loads(&mut self) {
        let keys = self.game.keys();
        let section = WorldSection::of(&self.stores, &keys, WorldSection::default()).unwrap();
        self.stores = self.game.stores();
        let asleep = section.restore(&mut self.stores, &keys);
        assert_eq!(asleep, WorldSection::default());
    }

    fn found(&self, local: u32) -> bool {
        is_found(self.stores.get(FOUND), id(0, local))
    }

    fn visited(&self, local: u32) -> bool {
        is_visited(self.stores.get(VISITED), id(0, local))
    }
}

fn outside() -> Space {
    Space::World(id(0, WORLD))
}

fn room() -> Space {
    Space::Inside(id(0, ROOM))
}

#[test]
fn walking_past_finds_three_places_of_different_size_in_order_and_a_save_keeps_them() {
    let cells = vec![
        (
            0x20,
            [0, 0],
            vec![mark(0x30, 3000.0, Some("Small"), Some(512.0))],
        ),
        (
            0x21,
            [4, 0],
            vec![mark(0x31, 20000.0, Some("Medium"), Some(2048.0))],
        ),
        (
            0x22,
            [14, 0],
            vec![mark(0x32, 60000.0, Some("Large"), Some(8192.0))],
        ),
        (
            0x23,
            [-1, 0],
            vec![mark(0x33, -3000.0, Some("West"), Some(512.0))],
        ),
    ];
    let mut machine = Machine::new(land(cells, Vec::new()));
    let (small, medium, large, west) = (id(0, 0x30), id(0, 0x31), id(0, 0x32), id(0, 0x33));
    let walk = |machine: &Machine, x: f32| machine.put(0, outside(), [x, 0.0, 0.0]);

    // The small mark is found at 1024 units, a quarter of a cell, and visited within its own radius of 512.
    walk(&machine, 0.0);
    assert_eq!(machine.tick(), []);
    walk(&machine, 1975.0);
    assert_eq!(machine.tick(), []);
    walk(&machine, 1976.0);
    assert_eq!(machine.tick(), [small]);
    assert!(machine.found(0x30) && !machine.visited(0x30));
    walk(&machine, 2487.0);
    assert_eq!(machine.tick(), []);
    // Just outside the radius of 512: not visited.
    assert!(!machine.visited(0x30));
    walk(&machine, 2488.0);
    assert_eq!(machine.tick(), []);
    assert!(machine.visited(0x30));

    // The middle mark is found at 4096 units, one cell, and visited within its own radius of 2048.
    walk(&machine, 15903.0);
    assert_eq!(machine.tick(), []);
    walk(&machine, 15904.0);
    assert_eq!(machine.tick(), [medium]);
    walk(&machine, 17951.0);
    assert_eq!(machine.tick(), []);
    // Just outside the radius of 2048: not visited.
    assert!(!machine.visited(0x31));
    walk(&machine, 17952.0);
    assert_eq!(machine.tick(), []);
    assert!(machine.visited(0x31));

    // The large mark is found at 16384 units, four cells, and visited within its own radius of 8192.
    walk(&machine, 43615.0);
    assert_eq!(machine.tick(), []);
    walk(&machine, 43616.0);
    assert_eq!(machine.tick(), [large]);
    walk(&machine, 51807.0);
    assert_eq!(machine.tick(), []);
    // Just outside the radius of 8192: not visited.
    assert!(!machine.visited(0x32));
    walk(&machine, 51808.0);
    assert_eq!(machine.tick(), []);
    assert!(machine.visited(0x32));
    assert!(!machine.found(0x33));

    // A save keeps all of it, and walking back finds nothing once more.
    machine.saves_and_loads();
    for local in [0x30, 0x31, 0x32] {
        assert!(machine.found(local) && machine.visited(local), "{local:#x}");
    }
    walk(&machine, 0.0);
    assert_eq!(machine.tick(), []);
    walk(&machine, 1976.0);
    assert_eq!(machine.tick(), []);

    // A second player has them too: nothing is found once more. What this one finds, the first has as well.
    let walk_second = |machine: &Machine, x: f32| machine.put(1, outside(), [x, 0.0, 0.0]);
    walk_second(&machine, 0.0);
    assert_eq!(machine.tick(), []);
    walk_second(&machine, 1976.0);
    assert_eq!(machine.tick(), []);
    walk_second(&machine, -1976.0);
    assert_eq!(machine.tick(), [west]);
    walk(&machine, -1976.0);
    assert_eq!(machine.tick(), []);
    assert!(machine.found(0x33));
}

#[test]
fn a_mark_without_a_name_is_found_all_the_same_and_a_reference_without_a_mark_is_not() {
    let cells = vec![(
        0x20,
        [0, 0],
        vec![
            marked(placed(0x30, 7, [3000.0, 0.0, 0.0])),
            placed(0x31, 7, [3000.0, 0.0, 0.0]),
        ],
    )];
    let mut machine = Machine::new(land(cells, Vec::new()));
    machine.put(0, outside(), [1975.0, 0.0, 0.0]);
    assert_eq!(machine.tick(), []);
    machine.put(0, outside(), [1976.0, 0.0, 0.0]);
    assert_eq!(machine.tick(), [id(0, 0x30)]);
    // Without a radius the place is small, so it is found and visited at once.
    assert!(machine.found(0x30) && machine.visited(0x30));
    assert!(!machine.found(0x31));
}

#[test]
fn two_marks_at_one_place_are_both_found() {
    let cells = vec![(
        0x20,
        [0, 0],
        vec![
            mark(0x30, 3000.0, Some("One"), Some(512.0)),
            mark(0x31, 3000.0, Some("Other"), Some(512.0)),
        ],
    )];
    let mut machine = Machine::new(land(cells, Vec::new()));
    machine.put(0, outside(), [1976.0, 0.0, 0.0]);
    assert_eq!(machine.tick(), [id(0, 0x30), id(0, 0x31)]);
    assert!(machine.found(0x30) && machine.found(0x31));
}

#[test]
fn a_mark_in_a_room_is_found_only_in_that_room() {
    let cells = vec![(0x20, [0, 0], vec![placed(0x31, 7, [100.0, 0.0, 0.0])])];
    let mut machine = Machine::new(land(
        cells,
        vec![mark(0x30, 100.0, Some("Room"), Some(512.0))],
    ));
    // Outside, at the very numbers of the mark: another space is not near.
    machine.put(0, outside(), [100.0, 0.0, 0.0]);
    assert_eq!(machine.tick(), []);
    // In the room, but further off than the small size of 1024 units.
    machine.put(0, room(), [2000.0, 0.0, 0.0]);
    assert_eq!(machine.tick(), []);
    machine.put(0, room(), [1100.0, 0.0, 0.0]);
    assert_eq!(machine.tick(), [id(0, 0x30)]);
    assert!(machine.found(0x30) && !machine.visited(0x30));
    // Visited within its own radius of 512.
    machine.put(0, room(), [600.0, 0.0, 0.0]);
    assert_eq!(machine.tick(), []);
    assert!(machine.visited(0x30));
}

#[test]
fn a_tick_with_nobody_in_it_finds_nothing_and_touches_no_store() {
    let cells = vec![(
        0x20,
        [0, 0],
        vec![mark(0x30, 3000.0, Some("Small"), Some(512.0))],
    )];
    let mut machine = Machine::new(land(cells, Vec::new()));
    let before = machine.stores.digest(Precision::Exact);
    for _ in 0..3 {
        assert_eq!(machine.tick(), []);
        assert_eq!(machine.stores.digest(Precision::Exact), before);
    }
    // Neither does one in which somebody stands still beyond every mark.
    machine.put(0, outside(), [0.0, 0.0, 0.0]);
    assert_eq!(machine.tick(), []);
    let before = machine.stores.digest(Precision::Exact);
    assert_eq!(machine.tick(), []);
    assert_eq!(machine.stores.digest(Precision::Exact), before);
}

#[test]
fn the_distance_goes_over_y_and_z_as_well_as_x() {
    // Two small marks: found within 1024 units, visited within their own radius of 512.
    let cells = vec![
        (
            0x20,
            [0, 0],
            vec![mark(0x30, 3000.0, Some("One"), Some(512.0))],
        ),
        (
            0x21,
            [7, 0],
            vec![mark(0x31, 30000.0, Some("Other"), Some(512.0))],
        ),
    ];
    let mut machine = Machine::new(land(cells, Vec::new()));
    // X alone would say near (1000 units), but Y pushes the distance over the size: leaving Y out would find it.
    machine.put(0, outside(), [2000.0, 800.0, 0.0]);
    assert_eq!(machine.tick(), []);
    assert!(!machine.found(0x30));
    // The same with Z: leaving Z out would find it.
    machine.put(0, outside(), [2000.0, 0.0, 800.0]);
    assert_eq!(machine.tick(), []);
    assert!(!machine.found(0x30));
    // Found over Y alone, and not visited: 700 units is beyond the radius of 512.
    machine.put(0, outside(), [3000.0, 700.0, 0.0]);
    assert_eq!(machine.tick(), [id(0, 0x30)]);
    assert!(machine.found(0x30) && !machine.visited(0x30));
    // Just outside the radius over Y: not visited. Leaving Y out would visit it.
    machine.put(0, outside(), [3000.0, 513.0, 0.0]);
    assert_eq!(machine.tick(), []);
    assert!(!machine.visited(0x30));
    machine.put(0, outside(), [3000.0, 512.0, 0.0]);
    assert_eq!(machine.tick(), []);
    assert!(machine.visited(0x30));
    // The same over Z for the other mark.
    machine.put(0, outside(), [29000.0, 0.0, 800.0]);
    assert_eq!(machine.tick(), []);
    assert!(!machine.found(0x31));
    machine.put(0, outside(), [30000.0, 0.0, 700.0]);
    assert_eq!(machine.tick(), [id(0, 0x31)]);
    assert!(machine.found(0x31) && !machine.visited(0x31));
    machine.put(0, outside(), [30000.0, 0.0, 513.0]);
    assert_eq!(machine.tick(), []);
    assert!(!machine.visited(0x31));
    machine.put(0, outside(), [30000.0, 0.0, 512.0]);
    assert_eq!(machine.tick(), []);
    assert!(machine.visited(0x31));
}

#[test]
fn a_mark_that_is_switched_off_is_not_found_until_it_is_switched_on() {
    let cells = vec![(
        0x20,
        [0, 0],
        vec![switched_off(mark(0x30, 3000.0, Some("Small"), Some(512.0)))],
    )];
    let mut machine = Machine::new(land(cells, Vec::new()));
    // Somebody stands within the small size of 1024 units, and the mark is switched off: nothing is found.
    machine.put(0, outside(), [1976.0, 0.0, 0.0]);
    assert_eq!(machine.tick(), []);
    assert!(!machine.found(0x30) && !machine.visited(0x30));
    // Switched on while somebody stands there: the next tick finds it.
    enable(&mut machine.stores, id(0, 0x30), true);
    assert_eq!(machine.tick(), [id(0, 0x30)]);
    assert!(machine.found(0x30));
}

#[test]
fn a_radius_above_the_largest_size_is_capped_so_that_a_visited_place_is_found() {
    // A radius of 20000 units, above the largest size of 16384: it counts as the largest size.
    let cells = vec![(
        0x22,
        [14, 0],
        vec![mark(0x30, 60000.0, Some("Huge"), Some(20000.0))],
    )];
    let mut machine = Machine::new(land(cells, Vec::new()));
    // Within the radius of the record but beyond the largest size: neither visited nor found.
    machine.put(0, outside(), [42000.0, 0.0, 0.0]);
    assert_eq!(machine.tick(), []);
    assert!(!machine.found(0x30) && !machine.visited(0x30));
    // At the largest size of 16384 units: found and visited in the same tick, found first with its event.
    machine.put(0, outside(), [43616.0, 0.0, 0.0]);
    assert_eq!(machine.tick(), [id(0, 0x30)]);
    assert!(machine.found(0x30) && machine.visited(0x30));
}

#[test]
fn a_mark_visible_from_the_start_is_found_without_an_event() {
    let cells = vec![(
        0x20,
        [0, 0],
        vec![
            with_flags(mark(0x30, 3000.0, Some("Seen"), Some(512.0)), 0b001),
            switched_off(with_flags(
                mark(0x31, 3000.0, Some("Hidden"), Some(512.0)),
                0b001,
            )),
        ],
    )];
    let mut machine = Machine::new(land(cells, Vec::new()));
    // Found when the game starts, without an event and without anybody coming near. One whose own record says it
    // is switched off is not.
    assert!(machine.found(0x30) && !machine.visited(0x30));
    assert!(!machine.found(0x31));
    // Coming near says nothing once more, and visiting it says nothing of finding.
    machine.put(0, outside(), [1976.0, 0.0, 0.0]);
    assert_eq!(machine.tick(), []);
    machine.put(0, outside(), [2488.0, 0.0, 0.0]);
    assert_eq!(machine.tick(), []);
    assert!(machine.visited(0x30));
    assert!(!machine.found(0x31) && !machine.visited(0x31));
    // Switched on while somebody stands there: it is found with its event, as any other mark.
    enable(&mut machine.stores, id(0, 0x31), true);
    assert_eq!(machine.tick(), [id(0, 0x31)]);
    assert!(machine.found(0x31) && machine.visited(0x31));
}

#[test]
fn a_mark_visible_from_the_start_follows_its_enable_parent() {
    let parent_off = switched_off(placed(0x40, 7, [1.0; 3]));
    let parent_on = placed(0x41, 7, [1.0; 3]);
    let cells = vec![(
        0x20,
        [0, 0],
        vec![
            parent_off,
            parent_on,
            // Visible, and its own record does not say it is off, but its parent is: not known.
            with_parent(
                with_flags(mark(0x30, 3000.0, Some("ChildOff"), Some(512.0)), 0b001),
                0x40,
                false,
            ),
            // Visible, and its own record says it is off, but its parent is on and decides for it: known.
            with_parent(
                switched_off(with_flags(
                    mark(0x31, 3000.0, Some("ChildOn"), Some(512.0)),
                    0b001,
                )),
                0x41,
                false,
            ),
        ],
    )];
    let machine = Machine::new(land(cells, Vec::new()));
    // The parent decides, not the own flag: the first is not known, the second is, without an event.
    assert!(!machine.found(0x30));
    assert!(machine.found(0x31) && !machine.visited(0x31));
}

#[test]
fn a_mark_switched_on_with_nobody_near_is_found_only_when_somebody_comes_near() {
    let cells = vec![(
        0x20,
        [0, 0],
        vec![switched_off(with_flags(
            mark(0x30, 3000.0, Some("Late"), Some(512.0)),
            0b001,
        ))],
    )];
    let mut machine = Machine::new(land(cells, Vec::new()));
    assert!(!machine.found(0x30));
    // Switched on with nobody near: nothing is found and nothing is said.
    enable(&mut machine.stores, id(0, 0x30), true);
    assert_eq!(machine.tick(), []);
    assert!(!machine.found(0x30));
    // Somebody comes near: it is found with its event, as any other mark.
    machine.put(0, outside(), [2488.0, 0.0, 0.0]);
    assert_eq!(machine.tick(), [id(0, 0x30)]);
    assert!(machine.found(0x30));
}

#[test]
fn the_families_are_built_once_for_a_start_with_many_marks_and_references() {
    // Many references with an enable parent and many marks that are visible from the start. Were the families built
    // for every mark, as `is_start_disabled` did before they are given to it, each of those builds would walk every
    // reference and the start would take minutes; built once, it takes a moment. The marks stand in no cell, which
    // the start does not ask. Found at the start are exactly the visible marks, and no reference that is no mark.
    const HEAD: u32 = 0x0e00;
    const CHILDREN: u32 = 20_000;
    const MARKS: u32 = 20_000;
    let mut records = vec![object(7), placed(HEAD, 7, [0.0; 3])];
    records
        .extend((0..CHILDREN).map(|i| with_parent(placed(0x1000 + i, 7, [0.0; 3]), HEAD, false)));
    records.extend((0..MARKS).map(|i| with_flags(marked(placed(0x10000 + i, 7, [0.0; 3])), 0b001)));
    let game = Game::new(&[("Base.esm", &[], &records)]);
    assert_eq!(game.problems, []);
    let stores = game.stores();
    let found = stores.get(FOUND);
    assert_eq!(found.iter().count(), MARKS as usize);
    for i in 0..MARKS {
        assert!(is_found(found, id(0, 0x10000 + i)), "mark {i:#x}");
    }
    assert!(!is_found(found, id(0, HEAD)));
    assert!(!is_found(found, id(0, 0x1000)));
}
