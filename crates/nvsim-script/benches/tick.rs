// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of the scripts of a tick: `cargo bench -p nvsim-script --bench tick`.
//!
//! A whole game has 1,000 references with a script and as many things without one as the line says. Its script is made
//! up: it counts, decides in three arms, reads and sets a global and a variable of another reference. Each line gives
//! the middle and the best of the ticks. Not run in CI (docs/testing.md); the numbers in the README come from here.

use std::time::{Duration, Instant};

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::Grants;
use nvsim_game::{Setup, Simulation};
use nvsim_script::STEPS_OF_A_TICK;
use nvsim_script::vm::rules::GAME_MODE;
use nvsim_testkit::script::{
    Line, On, Part, Script, Var, a_global, count, global, num, op, scripted, set, set_global, var,
};
use nvsim_testkit::{Plugins, placed, schema};

const SCRIPTED: u32 = 1_000;
const TICKS: u32 = 300;

/// About what a small script does.
fn small() -> Vec<Line> {
    let is = |number| vec![var("n"), num("10"), op("%"), num(number), op("==")];
    vec![
        count("n"),
        Line::If(is("0")),
        set("x", [var("n"), num("0.5"), op("*")]),
        Line::ElseIf(is("5")),
        set_global(0x10, [global(0x10), num("1"), op("+")]),
        Line::Else,
        set("x", [Part::Var(Var::Of(On::Form(0x1000), 1))]),
        Line::EndIf,
    ]
}

/// A game in which every script has this block.
fn game(block: Vec<Line>, others: u32) -> Simulation {
    let script = Script::new().int("n").float("x").block(GAME_MODE, block);
    let mut records = vec![
        script.record(0x20),
        scripted(0x21, 0x20),
        RecordSpec::new(b"STAT", 0x22),
        a_global(0x10, b'f', 0.0),
    ];
    let with = (0..SCRIPTED).map(|at| placed(0x1000 + at, 0x21, [0.0; 3]));
    let without = (0..others).map(|at| placed(0x10_0000 + at, 0x22, [0.0; 3]));
    records.extend(with.chain(without));
    let plugins = Plugins::new(&[("Base.esm", &[], &records)]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [0; 32].into(),
        mods: Vec::new(),
        grants: Grants::new(),
        systems: Vec::new(),
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    started.expect("the simulation starts").0
}

fn report(what: &str, mut game: Simulation) {
    let sim = game.sim_mut();
    sim.run(20, |_| ());
    let mut times: Vec<Duration> = (0..TICKS)
        .map(|_| {
            let start = Instant::now();
            sim.run(1, |_| ());
            start.elapsed()
        })
        .collect();
    times.sort();
    let micros = |time: Duration| time.as_secs_f64() * 1e6;
    println!(
        "{what:<60} {:>8.0} µs middle {:>8.0} µs best",
        micros(times[times.len() / 2]),
        micros(times[0]),
    );
}

fn main() {
    report("1,000 small scripts", game(small(), 0));
    report(
        "the same among 100,000 other things",
        game(small(), 100_000),
    );
    let long = (0..20).flat_map(|_| small()).collect();
    let bounded = format!("20 times as long, which reaches {STEPS_OF_A_TICK} steps");
    report(&bounded, game(long, 0));
}
