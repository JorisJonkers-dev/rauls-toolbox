// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of the light near the players: `cargo bench -p nvsim-light --bench near`.
//!
//! A made-up room has 1,000 lamps, and a worldspace has two in each of its 22,500 cells. A player stands in the room or
//! goes over a border in every tick. One tick of the system `light.near` alone is measured, after one change. Each line
//! gives the middle and the slowest of 1 in 100 of the ticks. Not run in CI (docs/testing.md); the numbers in the README
//! come from here.

use std::hint::black_box;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use nvdata_resolve::{FormId, LocalId};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_core::{
    Access, Change, EventLog, EventSeq, FormKinds, FormTable, Forms, Origin, Schedule, SimSystem,
    Start, Stores, SystemId, Tick,
};
use nvsim_light::stores::lamps::{set_lamp_value, set_radius};
use nvsim_light::stores::near::HANGING;
use nvsim_light::stores::rooms::set_room_value;
use nvsim_light::{LampValue, NearLight, RoomValue};
use nvsim_testkit::{CellSpec, Plugins, cell, id, inner_cells, placed, schema, worldspace};
use nvsim_world::stores::disabled::enable_reference;
use nvsim_world::stores::positions::move_reference;
use nvsim_world::{Around, Attend, Body, Position, Space, WorldEvent};

const ALONG: u32 = 150;
const WORLD: u32 = 1;
const ROOM: u32 = 3;
const LAMP: u32 = 0x40;
const IN_ROOM: u32 = 0x1000;
const OUTSIDE: u32 = 0x10_0000;
const TICKS: u64 = 2_000;

/// The one player, by hand.
#[derive(Clone)]
struct Hands(Arc<Mutex<(Space, [f32; 3])>>);

impl Around<WorldEvent> for Hands {
    fn access(&self, access: Access) -> Access {
        access
    }

    fn players(&self, _: &Change<'_, WorldEvent>) -> Vec<Body> {
        let (space, at) = *self.0.lock().expect("one thread");
        let id = FormId::run_time(LocalId::new(0).expect("a small number"));
        let at = Position::new(at).expect("a place");
        vec![Body { id, space, at }]
    }
}

fn middle(square: u32) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let square = square as f32;
    square * 4096.0 + 2048.0
}

fn world() -> Arc<FormTable> {
    let cells = (0..ALONG * ALONG).map(|number| {
        let [x, y] = [number / ALONG, number % ALONG];
        let at = [middle(x), middle(y), 0.0];
        let lamps = [0, 1].map(|one| placed(OUTSIDE + 2 * number + one, LAMP, at));
        let place = [x, y].map(u32::cast_signed);
        CellSpec::new(cell(0x5_0000 + number, Some(place)), lamps.to_vec())
    });
    let stand_in = CellSpec::new(RecordSpec::new(b"CELL", 2), Vec::new());
    let world = worldspace(RecordSpec::new(b"WRLD", WORLD), stand_in, cells.collect());
    let lamps = (0..1_000).map(|number| placed(IN_ROOM + number, LAMP, [0.0; 3]));
    let room = cell(ROOM, None).sub(b"XCLL", &[0; 40]);
    let room = CellSpec::new(room, lamps.collect());
    let lamp = RecordSpec::new(b"LIGH", LAMP).sub(b"DATA", &[0; 32]);
    let file = PluginFile::new()
        .group(GroupSpec::top(b"LIGH").record(lamp))
        .group(inner_cells(vec![room]))
        .group(world);
    let plugins = Plugins::from_files(&[("Base.esm", file)]);
    let mut kinds = FormKinds::new();
    nvsim_world::forms::register(&mut kinds);
    nvsim_light::forms::register(&mut kinds);
    let open = |plugin: &_| plugins.open(plugin);
    let (order, records) = (plugins.order(), plugins.records());
    let (table, problems) =
        FormTable::build(&kinds, order, records, schema(), open).expect("a world");
    assert!(problems.is_empty(), "every record gives a form");
    Arc::new(table)
}

/// What happens before the system runs in a tick with this number.
type Rule<'a> = &'a dyn Fn(&mut Change<'_, WorldEvent>, u64);

/// Measures ticks in each of which this happens to a player who is here.
fn measure(
    table: &Arc<FormTable>,
    what: &str,
    player: impl Fn(u64) -> (Space, [f32; 3]),
    rule: Rule<'_>,
) {
    let mut start = Start::new(table);
    nvsim_world::stores::register(&mut start);
    nvsim_light::stores::register(&mut start);
    let mut stores: Stores = start.finish().expect("the stores have names of their own");
    let mut events = EventLog::new(8, EventSeq(0));
    let hands = Hands(Arc::new(Mutex::new(player(0))));
    let forms = Forms::new(table);
    let attend: Box<dyn SimSystem<WorldEvent>> = Box::new(Attend::new(hands.clone(), forms));
    let attend = Schedule::new([attend]).expect("one system has an order");
    let near: Box<dyn SimSystem<WorldEvent>> = Box::new(NearLight::new(forms));
    let near = Schedule::new([near]).expect("one system has an order");
    let mut times: Vec<Duration> = Vec::new();
    for tick in 1..=TICKS {
        *hands.0.lock().expect("one thread") = player(tick);
        let origin = Origin::System(SystemId("bench"));
        rule(
            &mut Change::new(&mut stores, &mut events, Tick(tick), origin),
            tick,
        );
        attend.run(&mut stores, &mut events, Tick(tick));
        let begin = Instant::now();
        near.run(&mut stores, &mut events, Tick(tick));
        times.push(begin.elapsed());
        stores.forget_through(Tick(tick.saturating_sub(8)));
        black_box(&stores);
    }
    // In the first tick everything is new.
    times.remove(0);
    times.sort();
    let micros = |share: usize| times[times.len() * share / 100].as_secs_f64() * 1e6;
    let lamps = stores.get(HANGING).len();
    println!(
        "{what:<52} {lamps:>5} lamps {:>8.2} µs {:>8.2} µs",
        micros(50),
        micros(99)
    );
}

fn main() {
    let table = world();
    let begin = Instant::now();
    black_box(NearLight::new(Forms::new(&table)));
    println!(
        "the list of 46,000 lamps by their cells: {:?}",
        begin.elapsed()
    );

    let room = |_| (Space::Inside(id(0, ROOM)), [0.0; 3]);
    let lamp = id(0, IN_ROOM + 500);
    #[allow(clippy::cast_precision_loss)]
    let number = |tick: u64| (tick % 200) as f32;
    measure(&table, "nothing changes", room, &|_, _| ());
    measure(&table, "one lamp is switched", room, &|change, tick| {
        enable_reference(change, lamp, tick.is_multiple_of(2)).expect("a lamp");
    });
    measure(&table, "one lamp gets a radius", room, &|change, tick| {
        set_radius(change, lamp, number(tick)).expect("a lamp");
    });
    measure(&table, "one lamp moves", room, &|change, tick| {
        move_reference(change, lamp, [number(tick), 0.0, 0.0]).expect("a lamp");
    });
    measure(
        &table,
        "a value of the lamp that hangs 1,000 times",
        room,
        &|change, tick| {
            set_lamp_value(change, id(0, LAMP), LampValue::Fade, number(tick)).expect("a lamp");
        },
    );
    measure(&table, "a value of the room", room, &|change, tick| {
        let which = RoomValue::FogFar;
        set_room_value(change, id(0, ROOM), which, number(tick)).expect("a room");
    });
    let walks = |tick: u64| {
        let square = if tick.is_multiple_of(2) { 20 } else { 21 };
        (
            Space::World(id(0, WORLD)),
            [middle(square), middle(20), 0.0],
        )
    };
    measure(
        &table,
        "a player goes over a border outside",
        walks,
        &|_, _| (),
    );
}
