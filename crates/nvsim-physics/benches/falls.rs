// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of falling bodies: `cargo bench -p nvsim-physics --bench falls`.
//!
//! One, ten and twenty made-up people fall at once from where they stand, on hills with 400 boxes and on stairs, in several rounds.
//! Each line gives the best and the middle of the rounds: the machine may do other things too. A round is the mean of its first
//! two seconds, and the worst is its slowest tick. After that a hundred of them lie still, and the whole system runs over them.
//! Not run in CI (docs/testing.md); the numbers in the README come from here.

#[path = "../tests/game/mod.rs"]
#[allow(dead_code, reason = "the tests ask for more")]
mod game;

use std::sync::Arc;
use std::time::{Duration, Instant};

use game::{block, cell, land};
use nvdata_resolve::FormId;
use nvsim_core::{
    Access, Change, EventLog, EventSeq, FormKinds, FormTable, Origin, SimSystem as _, Start,
    Stores, SystemId, Tick,
};
use nvsim_physics::limp::{Begins, Fall, Fallen, Hit, Limbs, Limp, Stands, fall_on};
use nvsim_physics::stores::fallen::{FALLEN, fall};
use nvsim_physics::{
    Around, CellKey, Contents, Moving, PhysicsEvent, Rules, Solids, SolidsCache, Thing,
};
use nvsim_testkit::{Plugins, UPRIGHT, id, limbs, schema};

const ROUNDS: usize = 15;
const TICKS: u32 = 120;

fn contents(stairs: bool) -> Contents {
    let hills = |x: u16, y: u16| f32::from((x * 7 + y * 3) % 11 + (y * 5) % 7) * 8.0;
    let step = |number: u16| -> Thing {
        let along = f32::from(number) * 24.0;
        let high = 640.0 - f32::from(number) * 16.0;
        block(
            1 + u32::from(number),
            [0.0, along, 0.0],
            [2000.0, along + 24.0, high],
        )
    };
    let crate_of = |number: u16| -> Thing {
        let [x, y] = [number % 20, number / 20].map(|at| f32::from(at) * 100.0);
        block(
            1 + u32::from(number),
            [x, y, 0.0],
            [x + 40.0, y + 60.0, 90.0],
        )
    };
    if stairs {
        Contents {
            land: Some(land(|_, _| 0.0)),
            things: (0..40).map(step).collect(),
        }
    } else {
        Contents {
            land: Some(land(hills)),
            things: (0..400).map(crate_of).collect(),
        }
    }
}

fn main() {
    let limbs = Limbs::of(&limbs(&UPRIGHT), 1.0).expect("a sound person");
    println!(
        "{:<40} {:>10} {:>10} {:>10}",
        "a tick, µs", "best", "middle", "worst"
    );
    for (what, stairs) in [("boxes on hills", false), ("stairs", true)] {
        let solids = [Arc::new(Solids::of(cell([0, 0]), contents(stairs)))];
        for people in [1_u16, 5, 10, 20] {
            let mut rounds = Vec::new();
            let mut worst = Duration::ZERO;
            for _ in 0..ROUNDS {
                let mut fallen: Vec<_> = (0..people)
                    .map(|person| {
                        let high = if stairs { 640.0 } else { 150.0 };
                        let at = [70.0 + f32::from(person) * 90.0, 80.0, high];
                        let hit = Hit {
                            push: [0.0, 9000.0, 0.0],
                            place: Some([at[0], at[1] - 8.0, at[2] + 90.0]),
                        };
                        let speed = [0.0; 3];
                        let mut fallen = Fallen {
                            begins: Some(Begins { speed, hit }),
                            ..Fallen::default()
                        };
                        fallen.begin(&limbs, &Stands::turned(at, 0.0));
                        fallen
                    })
                    .collect();
                let mut all = Duration::ZERO;
                for _ in 0..TICKS {
                    let start = Instant::now();
                    for fallen in &mut fallen {
                        fall_on(fallen, &limbs, &Rules::default(), 1.0 / 60.0, &solids);
                    }
                    let time = start.elapsed();
                    all += time;
                    worst = worst.max(time);
                }
                rounds.push(all / TICKS);
            }
            say(&format!("{people} falling, {what}"), rounds, worst);
        }
    }
    rests(Arc::new(limbs));
}

fn say(what: &str, mut rounds: Vec<Duration>, worst: Duration) {
    rounds.sort();
    let micros = |time: Duration| time.as_secs_f64() * 1e6;
    let (best, middle) = (micros(rounds[0]), micros(rounds[rounds.len() / 2]));
    println!(
        "{what:<40} {best:>10.2} {middle:>10.2} {:>10.2}",
        micros(worst)
    );
}

/// Many people who lie on boxes on hills.
struct Lies {
    limbs: Arc<Limbs>,
    contents: Contents,
}

impl Lies {
    fn at(body: FormId) -> [f32; 3] {
        let number = u16::try_from(body.as_u64() % 1000).unwrap_or(0);
        let [x, y] = [number % 10, number / 10].map(|at| 600.0 + f32::from(at) * 130.0);
        [x, y, 150.0]
    }
}

impl Around<PhysicsEvent> for Lies {
    fn access(&self, access: Access) -> Access {
        access
    }

    fn bodies(&self, _: &Change<'_, PhysicsEvent>) -> Option<Vec<Moving>> {
        None
    }

    fn contents(&self, _: &Change<'_, PhysicsEvent>, key: CellKey) -> Contents {
        if key == cell([0, 0]) {
            self.contents.clone()
        } else {
            Contents::default()
        }
    }

    fn limp(&self, _: &Change<'_, PhysicsEvent>, body: FormId) -> Option<Limp> {
        Some(Limp {
            space: cell([0, 0]).space,
            room: false,
            stands: Stands::turned(Self::at(body), 0.0),
            limbs: Some(Arc::clone(&self.limbs)),
            on: None,
        })
    }

    fn moved(&self, _: &mut Change<'_, PhysicsEvent>, _: FormId, _: [f32; 3]) {}
}

/// The stores of this domain.
fn empty() -> Stores {
    let plugins = Plugins::new(&[]);
    let open = |plugin: &_| plugins.open(plugin);
    let kinds = FormKinds::new();
    let table = FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open);
    let table = Arc::new(table.expect("no plugin, no fault").0);
    let mut start = Start::new(&table);
    nvsim_physics::stores::register(&mut start);
    start.finish().expect("the stores of one domain")
}

/// Lets a hundred fall, waits until all lie still, and measures what the system costs from then on.
fn rests(limbs: Arc<Limbs>) {
    const PEOPLE: u32 = 100;
    let mut stores = empty();
    let mut events = EventLog::new(1000, EventSeq(0));
    let lies = Lies {
        limbs,
        contents: contents(false),
    };
    let system = Fall::new(lies, Rules::default(), Arc::new(SolidsCache::new()));
    let mut tick = 0;
    let mut go = |stores: &mut Stores, make: &dyn Fn(&mut Change<'_, PhysicsEvent>)| {
        tick += 1;
        let origin = Origin::System(SystemId("bench"));
        let mut change = Change::new(stores, &mut events, Tick(tick), origin);
        let start = Instant::now();
        make(&mut change);
        start.elapsed()
    };
    go(&mut stores, &|change| {
        for person in 0..PEOPLE {
            fall(change, id(0, person), Hit::default()).expect("a push of nothing");
        }
    });
    for _ in 0..600 {
        go(&mut stores, &|change| system.run(change));
    }
    assert!(stores.get(FALLEN).iter().all(|(_, fallen)| fallen.rests));
    let mut worst = Duration::ZERO;
    let rounds = (0..ROUNDS).map(|_| {
        let ticks = (0..TICKS).map(|_| go(&mut stores, &|change| system.run(change)));
        let all = ticks
            .inspect(|time| worst = worst.max(*time))
            .sum::<Duration>();
        all / TICKS
    });
    let rounds = rounds.collect();
    say(&format!("{PEOPLE} at rest, boxes on hills"), rounds, worst);
}
