// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of the people: `cargo bench -p nvsim-ai --bench walkers`.
//!
//! 50 made-up people wander over a made-up town, and one search goes from corner to corner of a ground of 20,000 triangles.
//! Each line gives the middle, the worst of a hundred and the worst of all. Not run in CI (docs/testing.md); the numbers in
//! the README come from here.

#[path = "../tests/made/mod.rs"]
mod made;

use std::hint::black_box;
use std::time::{Duration, Instant};

use made::Drawn;
use made::game::{Fixed, Game, HALL, SIDE, place};
use made::people::{TaskSpec, WANDER, person};
use nvdata_testkit::rng::Rng;
use nvsim_ai::numbers::STEPS_IN_A_TICK;
use nvsim_ai::{Grounds, Search};
use nvsim_core::Forms;

const PEOPLE: u32 = 50;
/// A square of this many squares, each of two triangles, has 20,000 triangles.
const ACROSS: u32 = 100;
const TICKS: u32 = 6000;

fn report(what: &str, mut times: Vec<Duration>) {
    times.sort();
    let micros = |time: Duration| time.as_secs_f64() * 1e6;
    let at = |share: usize| micros(times[(times.len() - 1) * share / 100]);
    let (middle, late, last) = (at(50), at(99), at(100));
    println!("{what:<52} {middle:>9.1} µs {late:>9.1} µs {last:>9.1} µs");
}

/// A ground of so many squares each way. Of every twelve squares one is a hole, but none at the edge.
fn ground(rng: &mut Rng, across: u32) -> Drawn {
    let mut square = |column: u32, row: u32| {
        let is_edge = [column, row].iter().any(|at| [0, across - 1].contains(at));
        match rng.below(12) {
            0 if !is_edge => '#',
            1 => '*',
            _ => '.',
        }
    };
    let rows = (0..across).map(|row| (0..across).map(|column| square(column, row)).collect());
    let rows: Vec<String> = rows.collect();
    let rows: Vec<_> = rows.iter().map(String::as_str).collect();
    Drawn::squares(&rows, SIDE, [0.0; 3])
}

fn main() {
    let mut rng = Rng::new(519);
    println!(
        "{:<52} {:>12} {:>12} {:>12}",
        "", "middle", "99 of 100", "worst"
    );

    let wide = ground(&mut rng, ACROSS);
    let cells = vec![(HALL, None, vec![wide.record(0x100, HALL)])];
    let game = Game::new(cells, &[], &[], Fixed::default());
    let forms = Forms::new(game.table());
    let made = (0..20).map(|_| {
        let start = Instant::now();
        black_box(Grounds::of(forms));
        start.elapsed()
    });
    report("make the grounds of 20,000 triangles", made.collect());
    let grounds = Grounds::of(forms);
    let far = (100.0 - 0.5) * SIDE;
    let ends = [place(HALL, 64.0, 64.0), place(HALL, far, far)];
    let mut steps = 0;
    let (mut ticks, mut ends_of_it) = (Vec::new(), Vec::new());
    let searches = (0..50).map(|_| {
        let start = Instant::now();
        let mut search = Search::new(&grounds, ends[0], ends[1]).expect("both on the ground");
        let way = loop {
            let begin = Instant::now();
            let way = search.run(&grounds, STEPS_IN_A_TICK);
            if let Some(way) = way {
                ends_of_it.push(begin.elapsed());
                break way;
            }
            ticks.push(begin.elapsed());
        };
        steps = search.steps();
        black_box(way.expect("there is a way"));
        start.elapsed()
    });
    let searches = searches.collect();
    report("the way from corner to corner", searches);
    report(&format!("{STEPS_IN_A_TICK} steps of it"), ticks);
    report("the last steps, with the line pulled tight", ends_of_it);
    println!(
        "it takes {steps} steps, or {} ticks",
        steps.div_ceil(STEPS_IN_A_TICK)
    );

    let town = ground(&mut rng, 40);
    let cells = vec![(HALL, None, vec![town.record(0x100, HALL)])];
    let tasks = [
        TaskSpec::new(WANDER, (3, 0, 1000)).record(0x20),
        person(0x60, &[0x20]),
    ];
    let mut number = || f32::from(u16::try_from(rng.below(4800)).expect("small")) + 160.0;
    let people = (0..PEOPLE).map(|local| (0x200 + local, 0x60, place(HALL, number(), number())));
    let mut game = Game::new(cells, &tasks, &people.collect::<Vec<_>>(), Fixed::default());
    let whole = (0..TICKS).map(|_| {
        let start = Instant::now();
        game.tick();
        start.elapsed()
    });
    let whole: Vec<_> = whole.collect();
    let ours = std::mem::take(&mut *game.times.lock().expect("no other thread"));
    let walk = |person: &u32| game.route(0x200 + person).is_some();
    let walk = (0..PEOPLE).filter(walk).count();
    report(&format!("a tick of {PEOPLE} people who wander"), ours);
    report("the same with their bodies and the clock", whole);
    println!("{walk} of them are on their way at the end");
}
