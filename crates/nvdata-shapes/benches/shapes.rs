// SPDX-License-Identifier: GPL-3.0-only
//! Hand-run benchmark: `cargo bench -p nvdata-shapes --bench shapes`.
//!
//! How long a shape takes from a picture that code draws. The middle of nine runs for each. Not run in CI (docs/testing.md).

use std::hint::black_box;
use std::time::Instant;

use nvdata_shapes::{bent_card, tree, tuft};

#[path = "../src/tests/made.rs"]
mod made;

fn middle(what: &str, run: impl Fn()) {
    let mut times: Vec<f64> = (0..9)
        .map(|_| {
            let start = Instant::now();
            run();
            start.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    times.sort_by(f64::total_cmp);
    println!("{what:44} {:6.1} ms", times[times.len() / 2]);
}

fn main() {
    let leaf = made::leaves(256, 9);
    for size in [256, 512, 1024, 2048] {
        let grass = made::thick_tuft(size, 16, 11);
        middle(&format!("a tuft of {size} by {size} pixels"), || {
            drop(black_box(tuft(&grass.picture(), [0.6, 0.6])));
        });
        let thick = made::thick_tuft(size, 40, 21);
        middle(&format!("a thick tuft of {size} by {size} pixels"), || {
            drop(black_box(tuft(&thick.picture(), [0.6, 0.6])));
        });
        let maze = made::maze(size);
        middle(
            &format!("a refused maze of {size} by {size} pixels"),
            || {
                drop(black_box(tuft(&maze.picture(), [0.6, 0.6])));
            },
        );
        let twig = made::leaves(size, 9);
        middle(
            &format!("a card with leaves of {size} by {size} pixels"),
            || {
                drop(black_box(bent_card(&twig.picture(), [0.6, 0.6])));
            },
        );
        let whole = made::tree(size, 5);
        middle(&format!("a tree of {size} by {size} pixels"), || {
            drop(black_box(tree(
                &whole.picture(),
                Some(&leaf.picture()),
                [5.0, 6.0],
            )));
        });
    }
}
