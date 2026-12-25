// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of the tick: `cargo bench -p nvsim-physics --bench bodies`.
//!
//! 50 made-up people walk to and fro in one cell, up and down hills, between 400 boxes that stand askew, and jump now and
//! then. Each line gives the middle, the worst of a hundred and the worst of all ticks. Not run in CI (docs/testing.md);
//! the numbers in the README come from here.

#[path = "../tests/game/mod.rs"]
#[allow(dead_code, reason = "the tests ask for more")]
mod game;

use std::hint::black_box;
use std::sync::Arc;
use std::time::{Duration, Instant};

use game::{Game, Order, World, block, cell, land};
use nvdata_testkit::rng::Rng;
use nvsim_physics::{Contents, Solids, Thing, Wish};
use nvsim_testkit::id;

const PEOPLE: u32 = 50;
const BOXES: u32 = 400;
const TICKS: u32 = 3000;

fn report(what: &str, mut times: Vec<Duration>) {
    times.sort();
    let micros = |time: Duration| time.as_secs_f64() * 1e6;
    let at = |share: usize| micros(times[(times.len() - 1) * share / 100]);
    let (middle, late, last) = (at(50), at(99), at(100));
    println!("{what:<44} {middle:>9.1} µs {late:>9.1} µs {last:>9.1} µs");
}

fn main() {
    let mut rng = Rng::new(473);
    let mut number = |most: f32| {
        let step = u16::try_from(rng.below(2001)).expect("small");
        (f32::from(step) / 1000.0 - 1.0) * most
    };
    let hills = land(|x, y| f32::from((x * 7 + y * 3) % 11 + (y * 5) % 7) * 16.0);
    let boxes = |number: &mut dyn FnMut(f32) -> f32| -> Vec<_> {
        let one = |local| Thing {
            at: [
                2048.0 + number(2000.0),
                2048.0 + number(2000.0),
                100.0 + number(100.0),
            ],
            turn: [number(0.2), number(0.2), number(1.0), 1.0],
            ..block(1000 + local, [-40.0, -60.0, -50.0], [40.0, 60.0, 50.0])
        };
        (0..BOXES).map(one).collect()
    };
    let things: Vec<_> = boxes(&mut number);
    let contents = Contents {
        land: Some(hills),
        things: things.into(),
    };

    println!(
        "{:<44} {:>12} {:>12} {:>12}",
        "", "middle", "99 of 100", "worst"
    );
    let home = cell([0, 0]);
    let made = (0..200).map(|_| {
        let start = Instant::now();
        black_box(Solids::of(home, contents.clone()));
        start.elapsed()
    });
    report(
        &format!("make the solids of a cell, {BOXES} boxes"),
        made.collect(),
    );

    let cells = [(home, contents)].into();
    let world = Arc::new(World {
        cells,
        ..World::default()
    });
    let places: Vec<_> = (0..PEOPLE)
        .map(|_| [2048.0 + number(1500.0), 2048.0 + number(1500.0), 400.0])
        .collect();
    let mut game = Game::new(&world, &places, &[]);
    let [mut walking, mut resting] = [Vec::new(), Vec::new()];
    for tick in 0..TICKS {
        // For the last third everybody stands.
        let walks = tick < TICKS * 2 / 3;
        for person in 1..=PEOPLE {
            if (tick + person).is_multiple_of(50) {
                let at = game.person(person).at;
                let home = |axis: usize| (2048.0 - at[axis]) / 2000.0;
                let walk = [number(1.0) + home(0), number(1.0) + home(1)];
                let wish = Wish {
                    walk: if walks { walk } else { [0.0; 2] },
                    jump: walks && number(1.0) > 0.8,
                };
                game.tell(Order::Wish(id(0, person), wish));
            }
        }
        let start = Instant::now();
        game.tick();
        let time = start.elapsed();
        match tick {
            100..2000 => walking.push(time),
            2200.. => resting.push(time),
            _ => {}
        }
    }
    report(&format!("a tick with {PEOPLE} people who walk"), walking);
    report(&format!("a tick with {PEOPLE} people who stand"), resting);
}
