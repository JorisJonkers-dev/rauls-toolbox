// SPDX-License-Identifier: GPL-3.0-only

//! Hand-run benchmark of the tick: `cargo bench -p nvsim-physics --bench bodies`.
//!
//! 50 made-up people walk to and fro in one cell, up and down hills, between 400 things that stand askew, and jump now and
//! then. The things are boxes, meshes of 200 triangles, and hulls. Each line gives the middle, the worst of a hundred and the worst of all ticks. Not run in CI (docs/testing.md);
//! the numbers in the README come from here.

#[path = "../tests/game/mod.rs"]
#[allow(dead_code, reason = "the tests ask for more")]
mod game;

use std::hint::black_box;
use std::sync::Arc;
use std::time::{Duration, Instant};

use game::{Game, Order, World, block, cell, land};
use nvdata_nif::model::Transform;
use nvdata_nif::solid::{Form, Material, SolidBody, SolidModel, SolidShape};
use nvdata_testkit::rng::Rng;
use nvsim_physics::{Contents, Shapes, Solids, Thing, Wish};
use nvsim_testkit::id;

const PEOPLE: u32 = 50;
const THINGS: u32 = 400;
/// So many different models stand in the cell. The things share their shapes.
const MODELS: u32 = 40;
const TICKS: u32 = 3000;

fn report(what: &str, mut times: Vec<Duration>) {
    times.sort();
    let micros = |time: Duration| time.as_secs_f64() * 1e6;
    let at = |share: usize| micros(times[(times.len() - 1) * share / 100]);
    let (middle, late, last) = (at(50), at(99), at(100));
    println!("{what:<52} {middle:>9.1} µs {late:>9.1} µs {last:>9.1} µs");
}

/// A number from `-most` to `most`.
fn number(rng: &mut Rng, most: f32) -> f32 {
    let step = u16::try_from(rng.below(2001)).expect("small");
    (f32::from(step) / 1000.0 - 1.0) * most
}

/// A pillar with a rugged side: 11 rings of 10 points, with 200 triangles between them. Or the hull of so many of its points.
fn pillar(rng: &mut Rng, hull: Option<usize>) -> Form {
    // A 10th of a full turn.
    let (cos, sin) = (0.809_017, 0.587_785_25);
    let mut points = Vec::new();
    for ring in 0..11_u8 {
        let [mut x, mut y] = [1.0, 0.0];
        for _ in 0..10 {
            let far = 50.0 + number(rng, 10.0);
            points.push([x * far, y * far, f32::from(ring) * 10.0 - 50.0]);
            [x, y] = [x * cos - y * sin, x * sin + y * cos];
        }
    }
    let shell = 0.0;
    if let Some(count) = hull {
        let step = points.len() / count;
        let points = points.into_iter().step_by(step).collect();
        return Form::Hull { points, shell };
    }
    let squares = (0..10_u16).flat_map(|ring| (0..10_u16).map(move |side| (ring, side)));
    let triangles = squares.flat_map(|(ring, side)| {
        let [here, next] = [side, (side + 1) % 10].map(|side| ring * 10 + side);
        [[here, next, next + 10], [here, next + 10, here + 10]]
    });
    let triangles = triangles.collect();
    Form::Mesh {
        points,
        triangles,
        shell,
    }
}

fn model(form: Form) -> SolidModel {
    let shape = SolidShape {
        place: Transform::default(),
        material: Material::default(),
        filter: None,
        form,
    };
    let body = SolidBody {
        shapes: vec![shape],
        ..SolidBody::default()
    };
    SolidModel {
        bodies: vec![body],
        left_out: Vec::new(),
    }
}

/// Measures a cell with these things on hills: how long its solids take, and the ticks of the people in it.
fn cell_with(what: &str, rng: &mut Rng, shapes: &[Arc<Shapes>]) {
    let hills = land(|x, y| f32::from((x * 7 + y * 3) % 11 + (y * 5) % 7) * 16.0);
    let thing = |local: u32| {
        let mut number = |most: f32| number(rng, most);
        Thing {
            at: [
                2048.0 + number(2000.0),
                2048.0 + number(2000.0),
                100.0 + number(100.0),
            ],
            turn: [number(0.2), number(0.2), number(1.0), 1.0],
            shapes: shapes.iter().cycle().nth(local as usize).cloned(),
            ..block(1000 + local, [-40.0, -60.0, -50.0], [40.0, 60.0, 50.0])
        }
    };
    let things: Vec<_> = (0..THINGS).map(thing).collect();
    let contents = Contents {
        land: Some(hills),
        things: things.into(),
    };
    let home = cell([0, 0]);
    let made = (0..200).map(|_| {
        let start = Instant::now();
        black_box(Solids::of(home, contents.clone()));
        start.elapsed()
    });
    report(
        &format!("make the solids of a cell, {THINGS} {what}"),
        made.collect(),
    );

    let cells = [(home, contents)].into();
    let world = Arc::new(World {
        cells,
        ..World::default()
    });
    let places: Vec<_> = (0..PEOPLE)
        .map(|_| {
            [
                2048.0 + number(rng, 1500.0),
                2048.0 + number(rng, 1500.0),
                400.0,
            ]
        })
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
                let walk = [number(rng, 1.0) + home(0), number(rng, 1.0) + home(1)];
                let wish = Wish {
                    walk: if walks { walk } else { [0.0; 2] },
                    jump: walks && number(rng, 1.0) > 0.8,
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
    report(
        &format!("a tick with {PEOPLE} who walk among {what}"),
        walking,
    );
    report(
        &format!("a tick with {PEOPLE} who stand among {what}"),
        resting,
    );
}

fn main() {
    let mut rng = Rng::new(473);
    println!(
        "{:<52} {:>12} {:>12} {:>12}",
        "", "middle", "99 of 100", "worst"
    );
    cell_with("boxes", &mut rng, &[]);
    for (what, hull) in [
        ("meshes", None),
        ("hulls of 22 points", Some(22)),
        ("hulls of 110 points", Some(110)),
    ] {
        let models: Vec<_> = (0..MODELS).map(|_| model(pillar(&mut rng, hull))).collect();
        let mut times = Vec::new();
        let mut shapes = Vec::new();
        for _ in 0..20 {
            shapes.clear();
            for model in &models {
                let start = Instant::now();
                shapes.push(Arc::new(Shapes::of(model)));
                times.push(start.elapsed());
            }
        }
        assert!(shapes.iter().all(|shapes| shapes.left_out().is_empty()));
        report(&format!("make the shapes of a model, one of {what}"), times);
        cell_with(what, &mut rng, &shapes);
    }
}
