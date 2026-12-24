// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of a store and of its hash: `cargo bench -p nvsim-core --bench store`.
//!
//! One store holds 100,000 forms with made-up values. In every tick 1 per cent of them change, a reader asks what
//! changed, and the store forgets what is older than a few ticks. Then the whole store is hashed. Each line gives the
//! middle and the best of the runs. Not run in CI (docs/testing.md); the numbers in the README come from here.

use std::hint::black_box;
use std::time::{Duration, Instant};

use nvdata_resolve::FormId;
use nvsim_core::{HashState, Origin, Precision, StateHash, Store, SystemId, Tick};

const FORMS: u32 = 100_000;
const CHANGED: u32 = FORMS / 100;
const TICKS: u64 = 300;
const KEPT: u64 = 8;

/// About what one placed thing needs: where it is, what it belongs to, and two small values.
#[derive(Clone)]
struct Row {
    owner: FormId,
    at: [f32; 3],
    count: u32,
    on: bool,
}

impl HashState for Row {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.owner);
        for part in self.at {
            hash.rounded(part, 1.0 / 64.0);
        }
        hash.put(&self.count);
        hash.put(&self.on);
    }
}

fn form(local: u32) -> FormId {
    FormId::from_parts(1, local).expect("a made-up id")
}

/// Numbers that look random and are the same in every run.
struct Dice(u64);

impl Dice {
    fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        u32::try_from(self.0 >> 33).expect("31 bits")
    }
}

fn report(what: &str, mut times: Vec<Duration>) {
    times.sort();
    let micros = |time: Duration| time.as_secs_f64() * 1e6;
    println!(
        "{what:<44} {:>10.1} µs middle {:>10.1} µs best ({} runs)",
        micros(times[times.len() / 2]),
        micros(times[0]),
        times.len()
    );
}

fn main() {
    let loader = Origin::System(SystemId("loader"));
    let rule = Origin::System(SystemId("rule"));
    let mut dice = Dice(1);

    let start = Instant::now();
    let mut store = Store::new();
    let mut write = store.at(Tick(0), &loader);
    for local in 0..FORMS {
        let at =
            [0, 1, 2].map(|axis| f32::from(u16::try_from((local + axis) % 4096).expect("small")));
        write.insert(
            form(local),
            Row {
                owner: form(local / 64),
                at,
                count: local,
                on: local % 2 == 0,
            },
        );
    }
    report(&format!("fill {FORMS} forms"), vec![start.elapsed()]);

    let (mut writes, mut reads, mut forgets) = (Vec::new(), Vec::new(), Vec::new());
    let mut told = 0;
    for tick in 1..=TICKS {
        let start = Instant::now();
        let mut write = store.at(Tick(tick), &rule);
        for _ in 0..CHANGED {
            if let Some(row) = write.get_mut(form(dice.next() % FORMS)) {
                row.at[0] += 0.5;
                row.count += 1;
            }
        }
        writes.push(start.elapsed());

        let start = Instant::now();
        let changes = black_box(store.changed_since(Tick(tick - 1)));
        reads.push(start.elapsed());
        told += changes.changed.len();

        let start = Instant::now();
        store.forget_through(Tick(tick.saturating_sub(KEPT)));
        forgets.push(start.elapsed());
    }
    report(
        &format!("change {CHANGED} of {FORMS} forms in a tick"),
        writes,
    );
    report("ask what changed since the last tick", reads);
    report("forget the ticks that are too old", forgets);
    println!(
        "a reader was told of {} changed forms a tick",
        told / usize::try_from(TICKS).expect("small")
    );

    for precision in [Precision::Exact, Precision::Rounded] {
        let mut times = Vec::new();
        for _ in 0..30 {
            let start = Instant::now();
            black_box(store.digest(precision));
            times.push(start.elapsed());
        }
        report(&format!("hash {FORMS} forms, {precision:?}"), times);
    }
}
