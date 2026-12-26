// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of a tick with many containers: `cargo bench -p nvsim-items --bench tick`.
//!
//! 10,000 containers stand in the world, each with ten entries and a levelled list, and somebody has looked into 100 of
//! them. A game without a container is measured next to it. Each line gives the middle and the best of the runs. Not run
//! in CI (docs/testing.md); the numbers in the README come from here.

use std::io;
use std::sync::Arc;
use std::time::{Duration, Instant};

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{
    Access, Answer, Change, CommandEnvelope, CommandSource, FormKinds, FormTable, Grants, Guarded,
    Permission, Schedule, SimLoop, SimWorld, Start, TickClock,
};
use nvsim_items::commands::{look, move_};
use nvsim_items::stores::held::HELD;
use nvsim_items::{ItemCommand, ItemEvent};
use nvsim_testkit::{Plugins, id, placed, schema};
use nvsim_time::commands::{enter, expire, leave};
use nvsim_time::{TimeCommand, TimeEvent};
use nvsim_world::WorldEvent;

const RUNS: usize = 300;
const CONTAINERS: u32 = 10_000;
const OPENED: u32 = 100;

const CELL: u32 = 0x10;
const CHEST: u32 = 0x11;
const LIST: u32 = 0x12;
const FIRST_THING: u32 = 0x20;
const FIRST_CONTAINER: u32 = 0x1000;

enum Command {
    Items(ItemCommand),
    Time(TimeCommand),
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        match self {
            Self::Items(command) => command.permission(),
            Self::Time(command) => command.permission(),
        }
    }
}

/// Nobody reads the events here.
struct Event;

impl From<ItemEvent> for Event {
    fn from(_: ItemEvent) -> Self {
        Self
    }
}

impl From<TimeEvent> for Event {
    fn from(_: TimeEvent) -> Self {
        Self
    }
}

impl From<WorldEvent> for Event {
    fn from(_: WorldEvent) -> Self {
        Self
    }
}

struct Game {
    sim: SimLoop<Command, Event>,
    sent: u64,
}

impl Game {
    fn new(containers: u32) -> Self {
        let thing = |place: u32| FIRST_THING + place;
        let mut chest = RecordSpec::new(b"CONT", CHEST).sub(b"DATA", &[2, 0, 0, 0, 0]);
        let mut list = RecordSpec::new(b"LVLI", LIST).sub(b"LVLF", &[1 | 2]);
        for place in 0..10 {
            let form = thing(place).to_le_bytes();
            chest = chest.sub(b"CNTO", &[form, 5_i32.to_le_bytes()].concat());
            let one = 1_u32.to_le_bytes();
            list = list.sub(b"LVLO", &[one, form, one].concat());
        }
        chest = chest.sub(b"CNTO", &[LIST.to_le_bytes(), 5_i32.to_le_bytes()].concat());
        let mut records = vec![RecordSpec::new(b"CELL", CELL), chest, list];
        records.extend((0..10).map(|place| RecordSpec::new(b"MISC", thing(place))));
        let ids = FIRST_CONTAINER..FIRST_CONTAINER + containers;
        records.extend(ids.map(|local| placed(local, CHEST, [0.0; 3])));
        let plugins = Plugins::new(&[("Base.esm", &[], &records)]);

        let mut kinds = FormKinds::new();
        nvsim_world::forms::register(&mut kinds);
        nvsim_time::forms::register(&mut kinds);
        nvsim_items::forms::register(&mut kinds);
        let open = |plugin: &_| -> io::Result<_> { plugins.open(plugin) };
        let (table, problems) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open)
                .expect("the plugins are generated");
        assert_eq!(problems.len(), 0);
        let table = Arc::new(table);
        let mut start = Start::new(&table);
        nvsim_world::stores::register(&mut start);
        nvsim_time::stores::register(&mut start);
        nvsim_items::stores::register(&mut start);
        let stores = start.finish().expect("no store is there twice");

        let mut systems = nvsim_time::systems();
        systems.extend(nvsim_items::systems(Access::new(), |_, _| {
            Some(id(0, CELL))
        }));
        let schedule = Schedule::new(systems).expect("the systems have an order");
        let apply = |command: &Command, change: &mut Change<'_, Event>| match command {
            Command::Items(command) => command.apply(change),
            Command::Time(command) => command.apply(change),
        };
        let gate = Grants::new().with_everything(CommandSource::Lab);
        let world = SimWorld::new(stores, schedule, apply, gate, 4).expect("the parts fit");
        let sim = SimLoop::new(world, TickClock::default(), Vec::new());
        Self { sim, sent: 0 }
    }

    fn send(&mut self, command: Command) {
        self.sent += 1;
        let envelope = CommandEnvelope {
            source: CommandSource::Lab,
            seq: self.sent,
            tick: self.sim.next_tick(),
            command,
        };
        self.sim.queue(envelope).expect("the number is a new one");
    }

    /// Makes one tick and returns how long it took.
    fn tick(&mut self) -> Duration {
        let start = Instant::now();
        self.sim.run(1, |step| {
            for said in &step.report.answers {
                assert!(matches!(said.answer, Answer::Applied { .. }));
            }
        });
        start.elapsed()
    }

    fn look_into(&mut self, count: u32) {
        for local in 0..count {
            let holder = id(0, FIRST_CONTAINER + local);
            self.send(Command::Items(look::Command { holder }.into()));
        }
    }

    fn opened(&self) -> usize {
        self.sim.world().stores().get(HELD).len()
    }
}

fn report(what: &str, mut times: Vec<Duration>) {
    times.sort();
    let micros = |time: Duration| time.as_secs_f64() * 1e6;
    println!(
        "{what:<58} {:>8.1} µs middle {:>8.1} µs best ({} runs)",
        micros(times[times.len() / 2]),
        micros(times[0]),
        times.len()
    );
}

fn main() {
    let mut empty = Game::new(0);
    report(
        "a tick without a container",
        (0..RUNS).map(|_| empty.tick()).collect(),
    );

    let mut game = Game::new(CONTAINERS);
    report(
        "a tick with 10,000 containers, none opened",
        (0..RUNS).map(|_| game.tick()).collect(),
    );
    game.look_into(OPENED);
    let first = game.tick();
    report(
        "the tick in which 100 are opened for the first time",
        vec![first],
    );
    assert_eq!(game.opened(), OPENED as usize);
    report(
        "a tick with 10,000 containers, 100 opened",
        (0..RUNS).map(|_| game.tick()).collect(),
    );

    let (one, other) = (id(0, FIRST_CONTAINER), id(0, FIRST_CONTAINER + 1));
    let held = game.sim.world().stores().get(HELD).get(one);
    let (thing, _) = held.and_then(|held| held.stacks().next()).expect("a stack");
    let thing = *thing;
    let moves = (0..RUNS).map(|run| {
        let (from, to) = if run % 2 == 0 {
            (one, other)
        } else {
            (other, one)
        };
        let count = 1;
        let moves = move_::Command {
            from,
            to,
            thing,
            count,
        };
        game.send(Command::Items(moves.into()));
        game.tick()
    });
    report("the same with one move", moves.collect());

    let cell = id(0, CELL);
    let resets = (0..RUNS / 10).map(|_| {
        game.look_into(OPENED);
        for command in [
            enter::Command { cell }.into(),
            leave::Command { cell }.into(),
            expire::Command { cell }.into(),
        ] {
            game.send(Command::Time(command));
        }
        game.tick();
        assert_eq!(game.opened(), OPENED as usize);
        game.send(Command::Time(enter::Command { cell }.into()));
        let time = game.tick();
        assert_eq!(game.opened(), 0);
        game.send(Command::Time(leave::Command { cell }.into()));
        game.tick();
        time
    });
    report(
        "the tick in which the cell of all 100 is reset",
        resets.collect(),
    );
}
