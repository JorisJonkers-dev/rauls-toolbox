// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of the cells near the players: `cargo bench -p nvsim-world --bench attend`.
//!
//! A made-up worldspace has 22,500 cells. One tick of the system `world.attend` alone is measured, with nobody, with one
//! player and with four, who stand still, stand together, or go over a border in every tick. Each line gives the middle
//! and the slowest of 1 in 100 of the ticks. Not run in CI (docs/testing.md); the numbers in the README come from here.

use std::hint::black_box;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use nvdata_resolve::{FormId, LocalId};
use nvdata_testkit::plugin_file::{PluginFile, RecordSpec};
use nvsim_core::{
    Access, Change, EventLog, EventSeq, FormKinds, FormTable, Forms, Origin, Schedule, SimSystem,
    Start, SystemId, Tick,
};
use nvsim_testkit::{CellSpec, Plugins, cell, id, schema, worldspace};
use nvsim_world::commands::set_side;
use nvsim_world::stores::attended::ATTENDED;
use nvsim_world::{Around, Attend, Body, Position, Space, WorldEvent};

/// How many cells there are along each side of the world.
const ALONG: u32 = 150;
const WORLD: u32 = 1;
const TICKS: u64 = 20_000;

/// The players of the bench, by hand.
#[derive(Clone, Default)]
struct Hands(Arc<Mutex<Vec<Body>>>);

impl Around<WorldEvent> for Hands {
    fn access(&self, access: Access) -> Access {
        access
    }

    fn players(&self, _: &Change<'_, WorldEvent>) -> Vec<Body> {
        self.0.lock().expect("one thread").clone()
    }
}

fn world() -> Arc<FormTable> {
    let cells = (0..ALONG * ALONG).map(|number| {
        let place = [number / ALONG, number % ALONG].map(u32::cast_signed);
        CellSpec::new(cell(0x1000 + number, Some(place)), Vec::new())
    });
    let stand_in = CellSpec::new(RecordSpec::new(b"CELL", 2), Vec::new());
    let world = worldspace(RecordSpec::new(b"WRLD", WORLD), stand_in, cells.collect());
    let plugins = Plugins::from_files(&[("Base.esm", PluginFile::new().group(world))]);
    let mut kinds = FormKinds::new();
    nvsim_world::forms::register(&mut kinds);
    let open = |plugin: &_| plugins.open(plugin);
    let (order, records) = (plugins.order(), plugins.records());
    let (table, problems) =
        FormTable::build(&kinds, order, records, schema(), open).expect("a world");
    assert!(problems.is_empty(), "every record gives a form");
    Arc::new(table)
}

/// Measures ticks in which the players stand where `places` says, by the number of the tick.
fn measure(table: &Arc<FormTable>, what: &str, side: u8, places: impl Fn(u64) -> Vec<[f32; 2]>) {
    let mut start = Start::new(table);
    nvsim_world::stores::register(&mut start);
    let mut stores = start.finish().expect("the stores have names of their own");
    let mut events = EventLog::new(8, EventSeq(0));
    let mut change = Change::new(
        &mut stores,
        &mut events,
        Tick(1),
        Origin::System(SystemId("bench")),
    );
    let side = set_side::Command { cells: side };
    side.apply(&mut change).expect("a side");
    let hands = Hands::default();
    let system = Attend::new(hands.clone(), Forms::new(table));
    let system: Box<dyn SimSystem<WorldEvent>> = Box::new(system);
    let schedule = Schedule::new([system]).expect("one system has an order");
    let mut times = Vec::new();
    for tick in 1..=TICKS {
        let bodies = (0..).zip(places(tick)).map(|(number, [x, y])| Body {
            id: FormId::run_time(LocalId::new(number).expect("a small number")),
            space: Space::World(id(0, WORLD)),
            at: Position::new([x, y, 0.0]).expect("a place"),
        });
        *hands.0.lock().expect("one thread") = bodies.collect();
        let begin = Instant::now();
        schedule.run(&mut stores, &mut events, Tick(tick));
        times.push(begin.elapsed());
        stores.forget_through(Tick(tick.saturating_sub(8)));
        black_box(&stores);
    }
    times.sort();
    let micros = |share: usize| times[times.len() * share / 100].as_secs_f64() * 1e6;
    let cells = stores.get(ATTENDED).len();
    println!(
        "{what:<52} {cells:>5} cells {:>8.2} µs {:>8.2} µs",
        micros(50),
        micros(99)
    );
}

fn main() {
    let begin = Instant::now();
    let table = world();
    println!("a world of {} cells: {:?}", ALONG * ALONG, begin.elapsed());
    let begin = Instant::now();
    black_box(Attend::new(Hands::default(), Forms::new(&table)));
    println!("the list of its cells: {:?}", begin.elapsed());

    let cell = 4096.0;
    let far = [[20.0, 20.0], [20.0, 120.0], [120.0, 20.0], [120.0, 120.0]];
    let far = far.map(|at| at.map(|number| (number + 0.5) * cell));
    let turns =
        |tick: u64, [x, y]: [f32; 2]| [if tick.is_multiple_of(2) { x } else { x + cell }, y];
    measure(&table, "nobody", 5, |_| Vec::new());
    measure(&table, "one player stands", 5, |_| far[..1].to_vec());
    measure(&table, "four players stand together", 5, |_| {
        vec![far[0]; 4]
    });
    measure(&table, "four players stand far apart", 5, |_| far.to_vec());
    measure(
        &table,
        "one player goes to another cell in every tick",
        5,
        |tick| vec![turns(tick, far[0])],
    );
    measure(&table, "four players far apart do that", 5, |tick| {
        far.map(|at| turns(tick, at)).to_vec()
    });
    measure(
        &table,
        "four players stand far apart, 15 by 15 cells",
        15,
        |_| far.to_vec(),
    );
}
