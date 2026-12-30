// SPDX-License-Identifier: GPL-3.0-only

//! Lamps on a grid and in two rooms, and players who go about among them.

use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvdata_testkit::rng::Rng;
use nvsim_core::{
    Changes, CommandEnvelope, CommandSource, DomainSection as _, Gate, Precision, Refusal,
    Schedule, SimLoop, SimWorld, TickClock,
};
use nvsim_testkit::{CellSpec, Plugins, inner_cells, worldspace};
use nvsim_world::commands::enable;
use nvsim_world::stores::disabled::enable_reference;
use nvsim_world::stores::positions::{move_reference, place_reference, turn_reference};
use nvsim_world::stores::spaces::send_reference;
use nvsim_world::{WorldCommand, WorldEvent, WorldSection};

use super::*;
use crate::rows::lamp::LampRow;
use crate::rows::room::RoomRow;
use crate::stores::lamps::{set_lamp_mark, set_lamp_value, set_radius};
use crate::stores::rooms::{
    copy_room, set_room_mark, set_room_value, set_template, set_template_value,
};
use crate::testing::{
    Acts, Game, Hands, at, cell, id, lamp, light, like, placed, room, shines, systems, template,
};
use crate::{Lamp, LampValue, LightSection, Marks, Numbered as _, RoomLight, RoomValue};

const WORLD: u32 = 1;
const HALL: u32 = 0x10;
const CAVE: u32 = 0x11;
const TEMPLATE: u32 = 0x50;
const LAMP: u32 = 0x40;
const STARTS_OFF: u32 = 0x41;
const BROKEN: u32 = 0x42;
/// The first lamps of the hall and of the cave. The next one follows each.
const IN_HALL: u32 = 0x100;
const IN_CAVE: u32 = 0x200;
/// The lamp in the middle of the grid.
const OUTSIDE: u32 = 0x300;
/// How far the grid goes from its middle.
const EDGE: i32 = 4;

fn of(local: u32) -> FormId {
    id(0, local)
}

/// The number of the lamp that hangs in this square of the grid.
fn square(x: i32, y: i32) -> u32 {
    let along = 2 * EDGE + 1;
    let number = (x * along + y).rem_euclid(along * along);
    OUTSIDE + number.cast_unsigned()
}

/// The middle of a square.
fn middle(x: i32, y: i32) -> [f32; 3] {
    let along = |number: i32| f32::from(i16::try_from(number).unwrap()) * 4096.0 + 2048.0;
    [along(x), along(y), 100.0]
}

/// A grid with a lamp in the middle of every square, a hall with two lamps that takes its light around from a template,
/// and a cave with a lamp that starts off, a damaged one and a stone.
fn game() -> Game {
    let numbers = || -EDGE..=EDGE;
    let squares = numbers().flat_map(|x| numbers().map(move |y| (x, y)));
    let squares = squares.map(|(x, y)| {
        let lamp = square(x, y);
        let hangs = placed(lamp, LAMP, middle(x, y));
        CellSpec::new(cell(0x1000 + lamp, Some([x, y])), vec![hangs])
    });
    let stand_in = CellSpec::new(RecordSpec::new(b"CELL", 2), Vec::new());
    let goes_farther = placed(IN_HALL + 1, LAMP, [9.0; 3])
        .sub(b"XRDS", &64_f32.to_le_bytes())
        .sub(b"XEMI", &STARTS_OFF.to_le_bytes());
    let hall = CellSpec::new(
        like(room(HALL, &light(1)), TEMPLATE, 1),
        vec![placed(IN_HALL, LAMP, [1.0, 2.0, 3.0]), goes_farther],
    );
    let cave = CellSpec::new(
        cell(CAVE, None),
        vec![
            placed(IN_CAVE, STARTS_OFF, [5.0; 3]),
            placed(IN_CAVE + 1, BROKEN, [6.0; 3]),
            placed(IN_CAVE + 2, 0x7, [7.0; 3]),
        ],
    );
    let starts_off = Lamp {
        marks: Marks(0x20),
        ..shines(300.0)
    };
    let mut broken = lamp(BROKEN, &shines(1.0));
    broken.subs[0].data.pop();
    let lamps = [
        lamp(LAMP, &shines(512.0)),
        lamp(STARTS_OFF, &starts_off),
        broken,
    ];
    let lamps = lamps.into_iter();
    let file = PluginFile::new()
        .group(GroupSpec::top(b"LGTM").record(template(TEMPLATE, &light(100))))
        .group(lamps.fold(GroupSpec::top(b"LIGH"), GroupSpec::record))
        .group(inner_cells(vec![hall, cave]))
        .group(worldspace(
            RecordSpec::new(b"WRLD", WORLD),
            stand_in,
            squares.collect(),
        ));
    Game::new(&Plugins::from_files(&[("Base.esm", file)]))
}

/// One machine.
struct Machine {
    game: Game,
    stores: Stores,
    players: Hands,
    schedule: Schedule<WorldEvent>,
    tick: u64,
}

impl Machine {
    fn new() -> Self {
        let game = game();
        let (stores, players) = (game.stores(), Hands::default());
        Self {
            schedule: systems(&players, stores.forms()),
            game,
            stores,
            players,
            tick: 0,
        }
    }

    /// Makes one tick, in which this happens first, and gives what a reader of the lamps and one of the rooms learn.
    fn tick<T>(&mut self, rule: impl FnOnce(&mut Acts<'_>) -> T) -> (Changes, Changes) {
        let before = Tick(self.tick);
        self.tick += 1;
        at(&mut self.stores, self.tick, rule);
        let mut events = EventLog::new(1, EventSeq(0));
        self.schedule
            .run(&mut self.stores, &mut events, Tick(self.tick));
        let lamps = self.stores.get(HANGING).changed_since(before);
        let rooms = self.stores.get(ROOMS).changed_since(before);
        self.stores.forget_through(before);
        (lamps, rooms)
    }

    /// The player with this number stands in a room.
    fn enters(&self, player: u32, room: u32) {
        let stands = (Space::Inside(of(room)), [0.0; 3]);
        self.players.put(player, Some(stands));
    }

    /// The player with this number stands in the middle of a square.
    fn walks_to(&self, player: u32, x: i32, y: i32) {
        let stands = (Space::World(of(WORLD)), middle(x, y));
        self.players.put(player, Some(stands));
    }

    fn lamp(&self, local: u32) -> Option<HangingLamp> {
        self.stores.get(HANGING).get(of(local)).copied()
    }

    fn lamps(&self) -> Vec<FormId> {
        self.stores.get(HANGING).iter().map(|(id, _)| id).collect()
    }

    fn room(&self, local: u32) -> Option<LitRoom> {
        self.stores.get(ROOMS).get(of(local)).copied()
    }
}

/// The stores of a game that was saved and loaded. The section of `nvsim-items` has what was taken out of the world, and
/// comes before that of the light. Here it is done by hand.
fn loaded(game: &Game, stores: &Stores) -> Stores {
    let keys = game.keys();
    let world = WorldSection::of(stores, &keys, WorldSection::default()).unwrap();
    let light = LightSection::of(stores, &keys, LightSection::default()).unwrap();
    let mut next = game.stores();
    let asleep = world.restore(&mut next, &keys);
    assert_eq!(asleep, WorldSection::default());
    let there = |id: &FormId| stores.get(POSITIONS).get(*id).is_some();
    let taken: Vec<_> = all(next.forms()).map(|(id, _)| id).collect();
    for id in taken.into_iter().filter(|id| !there(id)) {
        let mut positions = next.get_mut(POSITIONS).at(Tick(0), &Start::ORIGIN);
        positions.remove(id);
    }
    assert_eq!(light.restore(&mut next, &keys), LightSection::default());
    next
}

/// The digests of what the system writes, and of what play has set of the light.
fn state(stores: &Stores) -> impl PartialEq + std::fmt::Debug + use<> {
    let shown = [ROOMS.id(), HANGING.id(), STRAYS.id()];
    let set = [
        CELLS.id(),
        TEMPLATES.id(),
        LINKS.id(),
        LAMPS.id(),
        RADII.id(),
    ];
    let of = |id| stores.digest_of(id, Precision::Exact);
    (shown.map(of), set.map(of))
}

const RED: RoomValue = RoomValue::ALL[0];

#[test]
fn a_room_and_its_lamps_are_there_while_somebody_is_in_it() {
    let mut machine = Machine::new();
    let told = machine.game.told();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].starts_with("Base.esm: LIGH Base.esm:000042 is left out in part: DATA"));
    machine.tick(|_| ());
    assert!(machine.lamps().is_empty() && machine.room(HALL).is_none());

    machine.enters(1, HALL);
    let (lamps, rooms) = machine.tick(|_| ());
    assert_eq!(lamps.added, [of(IN_HALL), of(IN_HALL + 1)]);
    assert_eq!(rooms.added, [of(HALL)]);
    let ambient = light(100).ambient;
    let lit = LitRoom {
        light: Some(RoomLight {
            ambient,
            ..light(1)
        }),
        is_like_outside: false,
    };
    assert_eq!(machine.room(HALL), Some(lit));
    let first = HangingLamp {
        lamp: of(LAMP),
        shines: shines(512.0),
        is_on: true,
        glow: None,
        space: Space::Inside(of(HALL)),
        position: Position::new([1.0, 2.0, 3.0]).unwrap(),
        turn: Turn::new([0.5, 0.25, 0.125]).unwrap(),
    };
    assert_eq!(machine.lamp(IN_HALL), Some(first));
    let second = HangingLamp {
        shines: shines(576.0),
        glow: Some(of(STARTS_OFF)),
        position: Position::new([9.0; 3]).unwrap(),
        ..first
    };
    assert_eq!(machine.lamp(IN_HALL + 1), Some(second));

    // A damaged lamp does not shine, and the cave and everything else in it is there.
    machine.enters(1, CAVE);
    let (lamps, rooms) = machine.tick(|_| ());
    assert_eq!(lamps.removed, [of(IN_HALL), of(IN_HALL + 1)]);
    assert_eq!(lamps.added, [of(IN_CAVE)]);
    assert_eq!(
        (rooms.added, rooms.removed),
        (vec![of(CAVE)], vec![of(HALL)])
    );
    assert!(!machine.lamp(IN_CAVE).unwrap().is_on);
    assert_eq!(machine.room(CAVE).unwrap().light, None);
    let damaged = find(machine.stores.forms(), of(IN_CAVE + 1));
    assert!(damaged.is_some());

    machine.players.put(1, None);
    let (lamps, rooms) = machine.tick(|_| ());
    assert_eq!((lamps.removed.len(), rooms.removed.len()), (1, 1));
    assert_eq!(machine.tick(|_| ()), <(Changes, Changes)>::default());
}

#[test]
fn a_change_is_seen_in_the_tick_in_which_it_is_made_and_only_where_it_counts() {
    let mut machine = Machine::new();
    machine.enters(1, HALL);
    machine.tick(|_| ());
    let changed = |(lamps, rooms): (Changes, Changes)| {
        assert!(lamps.added.is_empty() && lamps.removed.is_empty());
        assert!(rooms.added.is_empty() && rooms.removed.is_empty());
        (lamps.changed, rooms.changed)
    };
    let (one, both) = (vec![of(IN_HALL)], vec![of(IN_HALL), of(IN_HALL + 1)]);
    let off = machine.tick(|change| enable_reference(change, of(IN_HALL), false).unwrap());
    assert_eq!(changed(off), (one.clone(), vec![]));
    assert!(!machine.lamp(IN_HALL).unwrap().is_on);
    let on = machine.tick(|change| enable_reference(change, of(IN_HALL), true).unwrap());
    assert_eq!(changed(on), (one.clone(), vec![]));
    assert!(machine.lamp(IN_HALL).unwrap().is_on);

    let turned = machine.tick(|change| turn_reference(change, of(IN_HALL), [1.0; 3]).unwrap());
    assert_eq!(changed(turned), (one.clone(), vec![]));
    let moved = machine.tick(|change| move_reference(change, of(IN_HALL), [4.0; 3]).unwrap());
    assert_eq!(changed(moved), (one.clone(), vec![]));
    let wider = machine.tick(|change| set_radius(change, of(IN_HALL), 7.0).unwrap());
    assert_eq!(changed(wider), (one, vec![]));
    let hangs = machine.lamp(IN_HALL).unwrap();
    assert_eq!(hangs.shines.radius.to_bits(), 7_f32.to_bits());
    assert_eq!(hangs.position, Position::new([4.0; 3]).unwrap());
    assert_eq!(hangs.turn, Turn::new([1.0; 3]).unwrap());

    // What the lamp is counts in every place where it hangs.
    let fades = |to| {
        move |change: &mut Acts<'_>| {
            set_lamp_value(change, of(LAMP), LampValue::Fade, to).unwrap();
        }
    };
    assert_eq!(changed(machine.tick(fades(0.1))), (both.clone(), vec![]));
    assert_eq!(changed(machine.tick(fades(0.1))), (vec![], vec![]));
    let off = machine.tick(|change| set_lamp_mark(change, of(LAMP), 5, true).unwrap());
    assert_eq!(changed(off), (both, vec![]));
    assert!(!machine.lamp(IN_HALL).unwrap().is_on);
    let elsewhere = |change: &mut Acts<'_>| set_lamp_mark(change, of(STARTS_OFF), 5, false);
    assert_eq!(changed(machine.tick(elsewhere)), (vec![], vec![]));

    let hall = (vec![], vec![of(HALL)]);
    let red = |change: &mut Acts<'_>| set_template_value(change, of(TEMPLATE), RED, 3.0);
    assert_eq!(changed(machine.tick(red)), hall);
    assert_eq!(machine.room(HALL).unwrap().light.unwrap().ambient[0], 3);
    let hidden = |change: &mut Acts<'_>| set_room_value(change, of(HALL), RED, 4.0);
    assert_eq!(changed(machine.tick(hidden)), (vec![], vec![]));
    let outside = |change: &mut Acts<'_>| set_room_mark(change, of(HALL), LIKE_OUTSIDE, true);
    assert_eq!(changed(machine.tick(outside)), hall);
    assert!(machine.room(HALL).unwrap().is_like_outside);
    let without = |change: &mut Acts<'_>| set_template(change, of(HALL), None);
    assert_eq!(changed(machine.tick(without)), hall);
    assert_eq!(machine.room(HALL).unwrap().light.unwrap().ambient[0], 4);
}

#[test]
fn a_lamp_comes_and_goes_with_its_cell_and_a_player_with_theirs() {
    let mut machine = Machine::new();
    machine.walks_to(1, 0, 0);
    machine.tick(|_| ());
    // Five by five squares.
    let around = |x: i32, y: i32| {
        let squares = (x - 2..=x + 2).flat_map(|x| (y - 2..=y + 2).map(move |y| of(square(x, y))));
        let mut squares: Vec<_> = squares.collect();
        squares.sort_unstable();
        squares
    };
    assert_eq!(machine.lamps(), around(0, 0));
    assert_eq!(machine.stores.get(ROOMS).len(), 0);
    machine.walks_to(1, 1, 0);
    let (lamps, _) = machine.tick(|_| ());
    assert_eq!((lamps.added.len(), lamps.removed.len()), (5, 5));
    assert_eq!(machine.lamps(), around(1, 0));

    // One from far away is carried here, and then into the hall, and then it is taken.
    let far = square(-4, -4);
    let here = |change: &mut Acts<'_>| move_reference(change, of(far), middle(1, 1)).unwrap();
    assert_eq!(machine.tick(here).0.added, [of(far)]);
    let hall = Space::Inside(of(HALL));
    let inside = |change: &mut Acts<'_>| send_reference(change, of(far), hall, [2.0; 3]).unwrap();
    assert_eq!(machine.tick(inside).0.removed, [of(far)]);
    machine.enters(1, HALL);
    machine.tick(|_| ());
    let lamps = [far, IN_HALL, IN_HALL + 1].map(of);
    let mut lamps = lamps.to_vec();
    lamps.sort_unstable();
    assert_eq!(machine.lamps(), lamps);
    let taken = |change: &mut Acts<'_>| change.write(POSITIONS).remove(of(far));
    assert_eq!(machine.tick(taken).0.removed, [of(far)]);
    assert!(machine.stores.get(STRAYS).is_empty());

    // One that is hung in play is there like any other, and also for whoever comes later.
    let hangs = |change: &mut Acts<'_>| place_reference(change, of(LAMP), hall, [3.0; 3]).unwrap();
    let made = machine.tick(hangs).0.added;
    assert_eq!(made.len(), 1);
    let hangs = machine.stores.get(HANGING).get(made[0]).unwrap();
    assert!(hangs.is_on && hangs.shines == shines(512.0));
    machine.enters(1, CAVE);
    assert_eq!(machine.tick(|_| ()).0.removed.len(), 3);
    machine.enters(1, HALL);
    assert_eq!(machine.tick(|_| ()).0.added.len(), 3);
}

/// Something that can happen to a light, by chance.
fn anything(change: &mut Acts<'_>, rng: &mut Rng, made: &[FormId]) -> bool {
    let grid = 2 * EDGE.cast_unsigned() + 1;
    let any = [IN_HALL, IN_HALL + 1, IN_CAVE, IN_CAVE + 1, IN_CAVE + 2];
    let any = any.into_iter().map(of);
    let near = (0..9).map(|_| of(OUTSIDE + rng.below(grid * grid)));
    let near: Vec<_> = near.collect();
    let lamps: Vec<_> = any.chain(near).chain(made.iter().copied()).collect();
    let mut pick = |bound: usize| rng.below(u32::try_from(bound).unwrap()) as usize;
    let lamp = lamps[pick(lamps.len())];
    let (x, y) = (pick(5), pick(5));
    let signed = |number: usize| i32::try_from(number).unwrap() - 2;
    let to = middle(signed(x), signed(y));
    let space = [
        Space::World(of(WORLD)),
        Space::Inside(of(HALL)),
        Space::Inside(of(CAVE)),
    ][pick(3)];
    let kind = of([LAMP, STARTS_OFF, 0x7][pick(3)]);
    let room = of([HALL, CAVE][pick(2)]);
    let (yes, number) = (pick(2) == 0, [0.0, 0.5, 7.0, 300.0][pick(4)]);
    let value = RoomValue::ALL[pick(RoomValue::ALL.len())];
    let done = match pick(14) {
        0 => move_reference(change, lamp, to),
        1 => send_reference(change, lamp, space, to),
        2 => turn_reference(change, lamp, [number / 100.0; 3]),
        3 | 4 => enable_reference(change, lamp, yes),
        5 => set_radius(change, lamp, number),
        6 => set_lamp_value(change, kind, LampValue::ALL[pick(7)], number),
        7 => set_lamp_mark(change, kind, [0, 5][pick(2)], yes),
        8 => set_room_value(change, room, value, number),
        9 => set_room_mark(change, room, 7 + u8::try_from(pick(10)).unwrap(), yes),
        10 => set_template(change, room, yes.then(|| of(TEMPLATE))),
        11 if yes => set_template_value(change, of(TEMPLATE), value, number),
        11 => copy_room(change, of(TEMPLATE), (pick(2) == 0).then_some(room)),
        12 => place_reference(change, kind, space, to).map(|_| ()),
        _ => {
            change.write(POSITIONS).remove(lamp);
            Ok(())
        }
    };
    done.is_ok()
}

#[test]
fn what_follows_from_one_change_after_the_other_is_what_a_load_works_out_at_once() {
    let mut rng = Rng::new(577);
    let mut machine = Machine::new();
    let mut made = Vec::new();
    let mut seen = [0; 3];
    for round in 0..400_u32 {
        if round.is_multiple_of(5) {
            let player = 1 + rng.below(2);
            match rng.below(8) {
                0 => machine.players.put(player, None),
                1 | 2 => machine.enters(player, HALL),
                3 => machine.enters(player, CAVE),
                _ => {
                    let mut along = || i32::try_from(rng.below(5)).unwrap() - 2;
                    machine.walks_to(player, along(), along());
                }
            }
        }
        let mut done = false;
        let (lamps, rooms) = machine.tick(|change| {
            done = anything(change, &mut rng, &made);
        });
        made.extend(
            hung(machine.stores.forms())
                .map(|(id, _)| id)
                .filter(|id| id.is_run_time() && !made.contains(id))
                .collect::<Vec<_>>(),
        );
        seen[0] += usize::from(done);
        seen[1] += usize::from(lamps != Changes::default());
        seen[2] += usize::from(rooms != Changes::default());
        let loaded = loaded(&machine.game, &machine.stores);
        assert_eq!(state(&loaded), state(&machine.stores), "round {round}");
        if round.is_multiple_of(50) {
            // It goes on from there just as well.
            machine.stores = loaded;
            machine.tick = 0;
        }
    }
    let [done, lamps, rooms] = seen;
    assert!(
        done > 250 && lamps > 100 && rooms > 50,
        "something happened: {seen:?}"
    );
}

#[test]
fn a_store_that_forgot_what_changed_is_read_as_a_whole() {
    let mut machine = Machine::new();
    machine.enters(1, HALL);
    machine.tick(|_| ());
    let expected = state(&machine.stores);
    let mut hanging = machine.stores.get_mut(HANGING).at(Tick(1), &Start::ORIGIN);
    hanging.remove(of(IN_HALL));
    machine.stores.forget_through(Tick(3));
    machine.tick(|_| ());
    assert_eq!(state(&machine.stores), expected);
}

/// Lets everything in.
struct Open;

impl Gate<WorldCommand> for Open {
    fn check(&self, _: &CommandEnvelope<WorldCommand>) -> Result<(), Refusal> {
        Ok(())
    }
}

#[test]
fn a_reader_gets_the_row_of_a_lamp_again_when_a_command_switches_it() {
    let machine = Machine::new();
    machine.enters(1, HALL);
    let apply = |command: &WorldCommand, change: &mut Acts<'_>| command.apply(change);
    let world = SimWorld::new(machine.stores, machine.schedule, apply, Open, 4).unwrap();
    let mut sim = SimLoop::new(world, TickClock::default(), Vec::new());
    let (mut lamps, first) = sim.world().subscribe::<LampRow>();
    assert!(first.full && first.added.is_empty());
    let (mut rooms, _) = sim.world().subscribe::<RoomRow>();
    sim.run(1, |_| ());
    assert_eq!(sim.world().project(&mut lamps).added.len(), 2);
    let lit = sim.world().project(&mut rooms).added;
    assert!(lit[0].0 == of(HALL) && lit[0].1.light.is_some());

    let reference = of(IN_HALL);
    let command = enable::Command {
        reference,
        on: false,
    };
    sim.queue(CommandEnvelope {
        source: CommandSource::Lab,
        seq: 0,
        tick: sim.next_tick(),
        command: command.into(),
    })
    .unwrap();
    sim.run(1, |_| ());
    let next = sim.world().project(&mut lamps);
    assert!(next.added.is_empty() && next.removed.is_empty());
    let [(changed, row)] = &next.changed[..] else {
        panic!("{:?}", next.changed)
    };
    assert_eq!((*changed, row.is_on), (reference, false));
    let rooms = sim.world().project(&mut rooms);
    assert!(rooms.added.is_empty() && rooms.changed.is_empty() && rooms.removed.is_empty());
}
