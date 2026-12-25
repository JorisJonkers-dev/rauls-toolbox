// SPDX-License-Identifier: GPL-3.0-only

//! One, two and four players, near each other and far apart, on a grid and in a room.

use std::collections::{BTreeMap, BTreeSet};

use nvdata_testkit::plugin_file::{PluginFile, RecordSpec};
use nvdata_testkit::rng::Rng;
use nvsim_core::{
    CommandSource, DomainSection as _, EventLog, EventSeq, Origin, Precision, Schedule, Stores,
    Tick,
};
use nvsim_testkit::{CellSpec, Plugins, cell, inner_cells, worldspace};

use super::*;
use crate::WorldSection;
use crate::commands::set_side;
use crate::stores::attended::Near;
use crate::testing::{Game, Hands, id, made};

/// A worldspace with 25 by 25 cells around the one in the middle, and another one with a single cell there.
const WORLD: u32 = 1;
const OTHER: u32 = 5;
const EDGE: i32 = 12;
const ROOM: u32 = 3;

/// The cell with this place in the first worldspace.
fn square(x: i32, y: i32) -> FormId {
    let number = |along: i32| u32::try_from(along + EDGE).unwrap();
    id(0, 0x1000 + number(x) * 0x100 + number(y))
}

fn game() -> Game {
    let stand_in = |id| CellSpec::new(RecordSpec::new(b"CELL", id), Vec::new());
    let one = |id, grid| CellSpec::new(cell(id, grid), Vec::new());
    let numbers = || -EDGE..=EDGE;
    let cells = numbers().flat_map(|x| {
        let column = numbers().map(move |y| (square(x, y).local().get(), [x, y]));
        column.map(|(id, grid)| one(id, Some(grid)))
    });
    let world = |id| RecordSpec::new(b"WRLD", id);
    let file = PluginFile::new()
        .group(inner_cells(vec![one(ROOM, None)]))
        .group(worldspace(world(WORLD), stand_in(2), cells.collect()))
        .group(worldspace(
            world(OTHER),
            stand_in(6),
            vec![one(7, Some([0, 0]))],
        ));
    let game = Game::of(Plugins::from_files(&[("Base.esm", file)]));
    assert_eq!(game.problems, []);
    game
}

/// One machine.
struct Machine {
    game: Game,
    stores: Stores,
    players: Hands,
    schedule: Schedule<WorldEvent>,
    events: EventLog<WorldEvent>,
    tick: Tick,
}

impl Machine {
    fn new() -> Self {
        let game = game();
        let stores = game.stores();
        let players = Hands::default();
        let system = Attend::new(players.clone(), stores.forms());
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

    /// The player is in the first worldspace, in the middle of this square.
    fn walks_to(&self, number: u32, x: i32, y: i32) {
        let middle = |along: i32| f32::from(i16::try_from(along).unwrap()) * 4096.0 + 2048.0;
        self.put(number, outside(), [middle(x), middle(y), 9.0]);
    }

    fn leaves(&self, number: u32) {
        let mut players = self.players.0.lock().unwrap();
        players.retain(|body| body.id != made(number));
    }

    /// Makes one tick, and gives the cells that were left and those that were reached in it, in the order of the events.
    fn tick(&mut self) -> (Vec<FormId>, Vec<FormId>) {
        let from = self.events.end();
        self.tick = self.tick.next();
        self.schedule
            .run(&mut self.stores, &mut self.events, self.tick);
        let (mut left, mut reached) = (Vec::new(), Vec::new());
        for record in self.events.since(from).unwrap() {
            match &record.event {
                WorldEvent::CellLeft(event) => left.push(event.cell),
                WorldEvent::CellReached(event) => reached.push(event.cell),
                other => panic!("{other:?}"),
            }
        }
        (left, reached)
    }

    fn attended(&self) -> Vec<FormId> {
        let attended = self.stores.get(ATTENDED).iter();
        attended.map(|(cell, _)| cell).collect()
    }

    fn near(&self) -> Near {
        Near::of(self.stores.get(CENTRES), self.stores.get(SIDE))
    }

    fn state(&self) -> impl PartialEq + std::fmt::Debug + use<> {
        self.stores.digest(Precision::Exact)
    }

    /// The square of every player has this side from now on.
    fn sides(&mut self, cells: u8) -> Result<(), String> {
        let origin = Origin::Command {
            source: CommandSource::Lab,
            seq: 1,
        };
        let tick = self.tick.next();
        let mut change = Change::new(&mut self.stores, &mut self.events, tick, origin);
        let done = set_side::Command { cells }.apply(&mut change);
        done.map(|made| assert_eq!(made, None))
            .map_err(|refusal| refusal.to_string())
    }

    /// The game is saved, and the same program goes on from the save.
    fn saves_and_loads(&mut self) {
        let keys = self.game.keys();
        let section = WorldSection::of(&self.stores, &keys, WorldSection::default()).unwrap();
        self.stores = self.game.stores();
        let asleep = section.restore(&mut self.stores, &keys);
        assert_eq!(asleep, WorldSection::default());
    }
}

fn outside() -> Space {
    Space::World(id(0, WORLD))
}

fn room() -> Space {
    Space::Inside(id(0, ROOM))
}

/// The cells of the square around a middle, up to so many cells away, in the order of their ids.
fn around(x: i32, y: i32, reach: i32) -> Vec<FormId> {
    let columns =
        (x - reach..=x + reach).flat_map(|x| (y - reach..=y + reach).map(move |y| (x, y)));
    let there = columns.filter(|(x, y)| x.abs() <= EDGE && y.abs() <= EDGE);
    there.map(|(x, y)| square(x, y)).collect()
}

const NOBODY: (Vec<FormId>, Vec<FormId>) = (Vec::new(), Vec::new());

#[test]
fn a_player_attends_five_by_five_cells_and_each_is_told_once() {
    let mut machine = Machine::new();
    machine.walks_to(0, 2, -3);
    // Whoever is there in a tick counts in it.
    assert_eq!(machine.tick(), (vec![], around(2, -3, 2)));
    assert_eq!(machine.attended(), around(2, -3, 2));
    let place = machine.stores.get(ATTENDED).get(square(4, -5));
    assert_eq!(place, Some(&CellPlace::Grid(id(0, WORLD), [4, -5])));
    assert_eq!(machine.tick(), NOBODY);
    // One cell to the east: a column is left, and one is reached.
    machine.walks_to(0, 3, -3);
    let column = |x| (-5..=-1).map(|y| square(x, y)).collect::<Vec<_>>();
    assert_eq!(machine.tick(), (column(0), column(5)));
    machine.leaves(0);
    assert_eq!(machine.tick(), (around(3, -3, 2), vec![]));
    assert_eq!(machine.attended(), []);
}

#[test]
fn a_tick_with_nobody_in_it_touches_no_store() {
    let mut machine = Machine::new();
    let was = |machine: &Machine| {
        let stores = &machine.stores;
        let marks = [
            stores.get(ATTENDED).changed_since(Tick(0)),
            stores.get(CENTRES).changed_since(Tick(0)),
            stores.get(SIDE).changed_since(Tick(0)),
        ];
        (machine.state(), marks, machine.events.end())
    };
    let before = was(&machine);
    for _ in 0..3 {
        assert_eq!(machine.tick(), NOBODY);
        assert_eq!(was(&machine), before);
    }
    // Neither does one in which somebody stands still.
    machine.walks_to(0, 0, 0);
    machine.tick();
    let before = was(&machine);
    machine.tick();
    assert_eq!(was(&machine), before);
}

#[test]
fn a_body_that_walks_along_a_border_makes_no_cell_come_or_go() {
    let mut machine = Machine::new();
    machine.put(0, outside(), [4090.0, 4090.0, 0.0]);
    assert_eq!(machine.tick().1, around(0, 0, 2));
    for step in 0..50_u8 {
        let to = |phase: u8| {
            if (step + phase) % 4 < 2 {
                4600.0
            } else {
                3590.0
            }
        };
        machine.put(0, outside(), [to(0), to(1), 0.0]);
        assert_eq!(machine.tick(), NOBODY, "{step}");
    }
    // An eighth of a cell beyond the corner it is in another cell, and it has to go as far to be back.
    machine.put(0, outside(), [4608.0, 4608.0, 0.0]);
    let (left, reached) = machine.tick();
    assert_eq!((left.len(), reached.len()), (9, 9));
    assert_eq!(machine.attended(), around(1, 1, 2));
    machine.put(0, outside(), [3584.0, 3584.0, 0.0]);
    assert_eq!(machine.tick(), NOBODY);
}

#[test]
fn at_a_place_without_a_cell_nothing_is_told_and_things_act() {
    let mut machine = Machine::new();
    // In the corner of the world, and then far outside of it.
    machine.walks_to(0, EDGE, EDGE);
    assert_eq!(machine.tick().1, around(EDGE, EDGE, 2));
    assert_eq!(machine.attended().len(), 9);
    machine.walks_to(0, 100, 0);
    assert_eq!(machine.tick().0.len(), 9);
    assert_eq!(machine.attended(), []);
    let near = machine.near();
    let holds = |x, space| near.holds(space, Position::new([x, 0.0, 0.0]).unwrap());
    assert!(holds(100.0 * 4096.0, outside()));
    assert!(holds(102.0 * 4096.0, outside()));
    assert!(!holds(103.0 * 4096.0, outside()));
    assert!(!holds(100.0 * 4096.0, Space::World(id(0, OTHER))));
    // No grid has this one, so the player is nowhere.
    machine.put(0, outside(), [f32::MAX, 0.0, 0.0]);
    assert_eq!(machine.tick(), NOBODY);
    assert!(machine.stores.get(CENTRES).is_empty());
    assert!(
        !machine
            .near()
            .holds(outside(), Position::new([f32::MAX, 0.0, 0.0]).unwrap())
    );
    // Neither is a player in a space that no plugin has.
    machine.put(0, Space::Inside(id(0, 0x99)), [0.0; 3]);
    machine.put(1, Space::World(id(0, 0x99)), [0.0; 3]);
    assert_eq!(machine.tick(), NOBODY);
    assert!(machine.stores.get(CENTRES).is_empty());
}

#[test]
fn a_door_leaves_one_space_and_reaches_the_other_in_one_tick() {
    let mut machine = Machine::new();
    machine.walks_to(0, 0, 0);
    machine.tick();
    let (square, inside) = (around(0, 0, 2), vec![id(0, ROOM)]);
    // The numbers of the place are the same in both, and it counts anew each time.
    for _ in 0..2 {
        machine.put(0, room(), [2048.0, 2048.0, 9.0]);
        assert_eq!(machine.tick(), (square.clone(), inside.clone()));
        assert_eq!(machine.attended(), inside);
        assert!(
            machine
                .near()
                .holds(room(), Position::new([9e9; 3]).unwrap())
        );
        machine.walks_to(0, 0, 0);
        assert_eq!(machine.tick(), (inside.clone(), square.clone()));
    }
    // Another worldspace has a cell with the same numbers.
    machine.put(0, Space::World(id(0, OTHER)), [2048.0, 2048.0, 9.0]);
    assert_eq!(machine.tick(), (square, vec![id(0, 7)]));
}

#[test]
fn several_players_attend_the_union_and_nobody_is_told_twice() {
    let mut machine = Machine::new();
    machine.walks_to(0, 0, 0);
    machine.tick();
    // The second one comes near the first: only what is new is told.
    machine.walks_to(1, 1, 0);
    let column = |x| (-2..=2).map(|y| square(x, y)).collect::<Vec<_>>();
    assert_eq!(machine.tick(), (vec![], column(3)));
    // The first one goes away, and what the second attends stays.
    machine.put(0, room(), [0.0; 3]);
    assert_eq!(machine.tick(), (column(-2), vec![id(0, ROOM)]));
    machine.walks_to(0, -10, -10);
    machine.walks_to(1, -10, 10);
    machine.walks_to(2, 10, -10);
    machine.walks_to(3, 10, 10);
    machine.tick();
    let corners = [(-10, -10), (-10, 10), (10, -10), (10, 10)];
    let far: BTreeSet<_> = corners
        .iter()
        .flat_map(|(x, y)| around(*x, *y, 2))
        .collect();
    assert_eq!(far.len(), 100);
    assert_eq!(machine.attended(), Vec::from_iter(far));
    // One who leaves the game does not count in that tick.
    machine.leaves(2);
    assert_eq!(machine.tick(), (around(10, -10, 2), vec![]));
}

#[test]
fn the_side_of_the_square_belongs_to_the_game() {
    let mut machine = Machine::new();
    machine.walks_to(0, 0, 0);
    machine.tick();
    machine.sides(3).unwrap();
    let (left, reached) = machine.tick();
    assert_eq!((left.len(), reached), (16, vec![]));
    assert_eq!(machine.attended(), around(0, 0, 1));
    machine.sides(9).unwrap();
    machine.tick();
    assert_eq!(machine.attended(), around(0, 0, 4));
    let before = machine.state();
    for (cells, told) in [(4, "a square of 4 by 4"), (0, "a square of 0"), (255, "")] {
        let refused = machine.sides(cells).unwrap_err();
        assert!(refused.starts_with(told), "{refused}");
    }
    machine.sides(9).unwrap();
    let side = machine.stores.get(SIDE);
    assert_eq!(side.changed_since(machine.tick).changed, []);
    assert_eq!(machine.state(), before);
}

/// Two machines take a place that differs in the last bit for the same, so they must not take it for two cells.
#[test]
fn two_machines_with_a_difference_in_the_last_bit_attend_the_same_cells() {
    for border in [4096.0_f32, 4608.0, -512.0, -4096.0, 40_960.0] {
        let (mut one, mut other) = (Machine::new(), Machine::new());
        for (machine, x) in [(&mut one, border.next_down()), (&mut other, border)] {
            for from in [1000.0, border] {
                machine.put(0, outside(), [from, 0.0, 0.0]);
                machine.tick();
                machine.put(0, outside(), [x, 0.0, 0.0]);
                machine.tick();
            }
            machine.put(1, outside(), [x, 0.0, 0.0]);
            machine.tick();
        }
        assert_eq!(one.state(), other.state(), "{border}");
    }
}

/// What the rule says, written a second time and with nothing of the first: every cell of the world is looked at.
fn by_the_rule(centres: &BTreeMap<FormId, (Space, [f32; 2])>, side: u8) -> Vec<FormId> {
    let reach = i32::from(side / 2);
    let near = |x: i32, y: i32| {
        let mut centres = centres.values();
        centres.any(|(space, [cx, cy])| {
            let far = |number: i32, centre: &f32| {
                f64::from(number) - f64::from(*centre) > f64::from(reach)
                    || f64::from(*centre) - f64::from(number) > f64::from(reach)
            };
            *space == outside() && !far(x, cx) && !far(y, cy)
        })
    };
    let in_room = centres.values().any(|(space, _)| *space == room());
    let all = (-EDGE..=EDGE).flat_map(|x| (-EDGE..=EDGE).map(move |y| (x, y)));
    let squares = all.filter(|(x, y)| near(*x, *y)).map(|(x, y)| square(x, y));
    in_room
        .then_some(id(0, ROOM))
        .into_iter()
        .chain(squares)
        .collect()
}

#[test]
fn random_ways_of_four_players_attend_what_the_rule_says_also_after_a_load() {
    let mut rng = Rng::new(487);
    let (mut machine, mut peer) = (Machine::new(), Machine::new());
    let mut places: BTreeMap<u32, (Space, [f32; 2])> = BTreeMap::new();
    let mut centres: BTreeMap<FormId, (Space, [f32; 2])> = BTreeMap::new();
    let mut side = 5;
    let mut told: BTreeSet<FormId> = BTreeSet::new();
    for tick in 0..600 {
        for player in 0..4 {
            match rng.below(60) {
                0 => {
                    places.remove(&player);
                }
                1 => {
                    let far =
                        [(); 2].map(|()| f32::from(u16::try_from(rng.below(40_000)).unwrap()));
                    places.insert(player, (outside(), far));
                }
                2 => {
                    places.insert(player, (room(), [0.0; 2]));
                }
                _ => {
                    if let Some((_, at)) = places.get_mut(&player) {
                        for number in at {
                            *number += f32::from(u16::try_from(rng.below(600)).unwrap()) - 300.0;
                        }
                    }
                }
            }
        }
        if rng.below(50) == 0 {
            side = [3, 5, 7][rng.below(3) as usize];
        }
        let list = || places.iter();
        for (machine, turned) in [(&mut machine, false), (&mut peer, true)] {
            machine.players.0.lock().unwrap().clear();
            let order: Vec<_> = if turned {
                list().rev().collect()
            } else {
                list().collect()
            };
            for (player, (space, [x, y])) in order {
                machine.put(*player, *space, [*x, *y, 0.0]);
            }
            machine.sides(side).unwrap();
        }
        // Only one of the two machines is saved and loaded.
        if rng.below(10) == 0 {
            peer.saves_and_loads();
        }

        let before = std::mem::take(&mut centres);
        for (player, (space, at)) in &places {
            let own = at.map(|number| (number / 4096.0).floor());
            let centre = match before.get(&made(*player)) {
                Some((was, middle)) if was == space && *space == outside() => {
                    let is_near = |axis: usize| {
                        let from = middle[axis] * 4096.0;
                        at[axis] >= from - 512.0 && at[axis] < from + 4608.0
                    };
                    if is_near(0) && is_near(1) {
                        *middle
                    } else {
                        own
                    }
                }
                _ => own,
            };
            centres.insert(made(*player), (*space, centre));
        }
        let expected = by_the_rule(&centres, side);
        let (left, reached) = machine.tick();
        assert_eq!(peer.tick(), (left.clone(), reached.clone()), "{tick}");
        assert_eq!(machine.attended(), expected, "{tick}");
        assert_eq!(machine.state(), peer.state(), "{tick}");
        // Every event says something new, and together they are the whole change.
        assert!(left.iter().all(|cell| told.remove(cell)));
        assert!(reached.iter().all(|cell| told.insert(*cell)));
        assert!(told.iter().eq(&expected));
        assert!(left.is_sorted() && reached.is_sorted());
        let near = machine.near();
        for (cell, place) in [(square(0, 0), [0, 0]), (square(5, 7), [5, 7])] {
            let place = CellPlace::Grid(id(0, WORLD), place);
            assert_eq!(near.has(place), told.contains(&cell));
        }
    }
}
