// SPDX-License-Identifier: GPL-3.0-only
//! Writes pictures of solid plants: `cargo run -p nvdata-shapes --example shapes -- <folder>`.
//!
//! The plants are drawn by code. Each row is one of them: its flat picture, then the shape from the front, from the side, from
//! above and from a corner. The pictures go to a folder of your choice and not into the repository.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "its pictures are a few hundred pixels wide, and a colour is from 0 to 1"
)]

use std::path::Path;

#[path = "../../src/tests/look.rs"]
mod look;
#[path = "../../src/tests/made.rs"]
mod made;
mod png;

use look::{Drawn, View, draw};
use made::Sheet;
use nvdata_shapes::{Shape, bent_card, tree, tuft};

/// Each view is so many pixels wide and high.
const SIDE: usize = 340;
/// Each pixel is the middle of so many by so many.
const FINE: usize = 3;

/// A row of views of one plant.
fn row(flat: &Sheet, size: [f32; 2], shapes: &[(&Shape, &Sheet)]) -> Vec<Drawn> {
    let high = f64::from(size[1]);
    let scale = (SIDE * FINE) as f64 / f64::from(size[0].max(size[1])) * 0.92;
    let middle = [0.0, high / 2.0, 0.0];
    let card = made::card(size);
    let mut views = vec![draw(
        &[(&card, flat)],
        View::Front,
        [SIDE * FINE; 2],
        middle,
        scale,
    )];
    for view in [View::Front, View::Side, View::Above, View::Corner] {
        views.push(draw(shapes, view, [SIDE * FINE; 2], middle, scale));
    }
    views
}

fn write(folder: &Path, name: &str, rows: &[Vec<Drawn>]) {
    let wide = SIDE * rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut rgb = vec![255; wide * SIDE * rows.len() * 3];
    for (down, row) in rows.iter().enumerate() {
        for (right, view) in row.iter().enumerate() {
            for y in 0..SIDE {
                for x in 0..SIDE {
                    let mut sum = [0.0; 3];
                    for fine in 0..FINE * FINE {
                        let from = (y * FINE + fine / FINE) * view.width + x * FINE + fine % FINE;
                        for (sum, side) in sum.iter_mut().zip(view.rgb[from]) {
                            *sum += side.min(1.0) / (FINE * FINE) as f64;
                        }
                    }
                    let to = ((down * SIDE + y) * wide + right * SIDE + x) * 3;
                    for (at, sum) in sum.iter().enumerate() {
                        rgb[to + at] = (sum * 255.0) as u8;
                    }
                }
            }
        }
    }
    let path = folder.join(name);
    let bytes = png::write(wide, SIDE * rows.len(), &rgb);
    match std::fs::write(&path, bytes) {
        Ok(()) => println!("{}", path.display()),
        Err(error) => println!("{}: {error}", path.display()),
    }
}

fn grass(folder: &Path) {
    let plants = [
        ("a tuft of 9 blades", made::tuft(512, 9, 3), [0.6, 0.6]),
        (
            "a thick one of 16",
            made::thick_tuft(512, 16, 11),
            [0.6, 0.6],
        ),
        (
            "a thick one of 30",
            made::thick_tuft(512, 30, 5),
            [0.9, 0.6],
        ),
        (
            "a thick one of 40",
            made::thick_tuft(512, 40, 21),
            [0.9, 0.6],
        ),
        ("a wide one of 24", made::thick_tuft(512, 24, 8), [0.6, 0.6]),
        ("flowers", made::flowers(512, 5, 2), [0.5, 0.6]),
    ];
    let mut rows = Vec::new();
    for (name, sheet, size) in &plants {
        match tuft(&sheet.picture(), *size) {
            Ok(made) => {
                let triangles = made.shape.triangles.len();
                println!(
                    "{name}: {} blades, {triangles} triangles, covers {:.3}",
                    made.blades, made.covered
                );
                rows.push(row(sheet, *size, &[(&made.shape, sheet)]));
            }
            Err(reason) => println!("{name}: {reason}"),
        }
    }
    write(folder, "shapes-grass.png", &rows);
}

/// A bush as a model has it: cards with the same twig all around, one in the other.
fn bush(folder: &Path) {
    let twigs = [
        ("a twig", made::twig(256, 14, 4)),
        ("a branch with leaves", made::leaves(256, 9)),
    ];
    let mut rows = Vec::new();
    for (name, sheet) in &twigs {
        let size = [0.5, 0.5];
        let bent = match bent_card(&sheet.picture(), size) {
            Ok(bent) => bent,
            Err(reason) => {
                println!("{name}: {reason}");
                continue;
            }
        };
        println!("{name}: {} triangles", bent.triangles.len());
        rows.push(row(sheet, size, &[(&bent, sheet)]));
        let mut whole = Shape::default();
        for (turn, lean) in made::AROUND {
            made::place(&mut whole, &bent, turn, lean);
        }
        whole.light_as_ball([0.0, 0.15, 0.0], 0.8);
        rows.push(row(sheet, [0.9, 0.7], &[(&whole, sheet)]));
    }
    write(folder, "shapes-bush.png", &rows);
}

fn trees(folder: &Path) {
    let leaf = made::leaves(128, 9);
    let plants = [
        ("a tree", made::tree(512, 5), [5.0, 6.0]),
        ("another tree", made::tree(512, 12), [7.0, 6.0]),
        ("a fir", made::fir(512), [4.0, 6.0]),
        ("a tree without leaves", made::bare_tree(512), [4.0, 6.0]),
    ];
    let mut rows = Vec::new();
    for (name, sheet, size) in &plants {
        match tree(&sheet.picture(), Some(&leaf.picture()), *size) {
            Ok(made) => {
                let [wood, leaves] = [&made.wood, &made.leaves].map(|shape| shape.triangles.len());
                println!("{name}: {wood} triangles of wood, {leaves} of leaves");
                rows.push(row(
                    sheet,
                    *size,
                    &[(&made.wood, sheet), (&made.leaves, &leaf)],
                ));
            }
            Err(reason) => println!("{name}: {reason}"),
        }
    }
    write(folder, "shapes-tree.png", &rows);
}

fn main() {
    let Some(folder) = std::env::args_os().nth(1) else {
        println!("say into which folder the pictures should go");
        return;
    };
    let folder = Path::new(&folder);
    grass(folder);
    bush(folder);
    trees(folder);
}
