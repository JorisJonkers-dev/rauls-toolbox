// SPDX-License-Identifier: GPL-3.0-only
//! Hand-run benchmark of the budget over ten thousand textures:
//! `cargo bench -p nvsim-scenery --bench budget`.
//!
//! Ten thousand textures, each with eleven sizes from 1024 down to 1 pixel, each size costing its size in
//! bytes, and one thing that sees each from a distance of 0, so every need is the largest size. Run by
//! hand; no CI job runs benches. The middle of nine runs for each number, the making of the budget outside
//! the time: the first step with a limit below the smallest sizes alone, so the textures do not fit; the
//! first step with a limit that holds every size; a step of raises, with every floor reported done so ten
//! thousand raises wait; a step in which one thing goes out of sight, so the aim is worked out anew; and an
//! empty step at rest. Every load is reported as done within the picture, as a caller whose reads finish in
//! the same picture.

use nvsim_scenery::textures::{Budget, Chain, Change, Level, Setting, Sight, TextureId, ThingId};
use std::hint::black_box;
use std::time::Instant;

/// The number of textures in sight.
const N: u32 = 10_000;

/// An allowance no size of the scene reaches.
const ALLOWANCE: u64 = 1 << 60;

/// The middle of nine runs of `run` on a budget made by `make`, in milliseconds; the making is not timed.
fn middle(make: impl Fn() -> Budget, run: impl Fn(&mut Budget)) -> f64 {
    let mut times: Vec<f64> = (0..9)
        .map(|_| {
            let mut budget = make();
            let start = Instant::now();
            run(&mut budget);
            start.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

/// Eleven sizes, 1024 down to 1, each costing its size in bytes: 2047 bytes held whole, 1 byte smallest.
fn chain() -> Chain {
    Chain::new(
        (0..11_u32)
            .map(|i| {
                let size = 1024_u32 >> i;
                Level {
                    size,
                    bytes: u64::from(size),
                }
            })
            .collect(),
    )
    .expect("a chain of powers of two, each half the one before")
}

/// The setting of the scene: a right angle, one texel wanted for each pixel.
fn setting() -> Setting {
    Setting {
        fov_y: std::f64::consts::FRAC_PI_2,
        sharpness: 1.0,
    }
}

/// A thing that sees its texture from a distance of 0, so it needs the largest size.
fn near() -> Sight {
    Sight {
        distance: 0.0,
        density: 1.0,
        picture_height: 1000.0,
    }
}

/// A budget with the ten thousand textures added and nothing in sight.
fn empty(limit: u64) -> Budget {
    let mut budget = Budget::new(limit, ALLOWANCE, ALLOWANCE, setting());
    for id in 1..=N {
        assert!(budget.add_texture(TextureId(id), chain()));
    }
    budget
}

/// The changes of the first step: one thing per texture, each seeing it from a distance of 0.
fn arrivals() -> Vec<Change> {
    (1..=N)
        .map(|id| Change::Seen {
            thing: ThingId(id),
            texture: TextureId(id),
            sight: near(),
        })
        .collect()
}

/// Reports every load of the plan as done.
fn report_done(budget: &mut Budget, plan: &nvsim_scenery::textures::Plan) {
    for planned in &plan.load {
        assert!(budget.loaded(planned.texture, planned.id));
    }
}

/// A budget after its first step, with every load reported as done.
fn filled(limit: u64) -> Budget {
    let mut budget = empty(limit);
    let plan = budget.step(black_box(&arrivals()));
    assert_eq!(plan.over, budget.total().saturating_sub(limit));
    report_done(&mut budget, &plan);
    budget
}

fn main() {
    // A limit of 5000 bytes is below the smallest sizes alone, 10000 bytes: the textures do not fit.
    let small = 5_000;
    // A limit that holds every size of every texture: 2047 bytes each.
    let large = u64::from(N) * 2047;
    let changes = arrivals();

    let first_small = middle(
        || empty(small),
        |budget| {
            drop(black_box(budget.step(black_box(&changes))));
        },
    );
    let first_large = middle(
        || empty(large),
        |budget| {
            drop(black_box(budget.step(black_box(&changes))));
        },
    );
    // A step of raises: every floor is reported done, so ten thousand raises wait in the heap.
    let raises = middle(
        || filled(large),
        |budget| {
            drop(black_box(budget.step(black_box(&[]))));
        },
    );
    let gone = middle(
        || filled(small),
        |budget| {
            drop(black_box(
                budget.step(black_box(&[Change::Gone { thing: ThingId(1) }])),
            ));
        },
    );
    let idle = middle(
        || filled(small),
        |budget| {
            drop(black_box(budget.step(black_box(&[]))));
        },
    );
    println!(
        "ten thousand textures, middle of nine runs: first step, do not fit {first_small:8.3} ms; \
         first step, all fit {first_large:8.3} ms; step of raises {raises:8.3} ms; \
         one thing gone, aim anew {gone:8.3} ms; empty step {idle:8.3} ms"
    );
}
