// SPDX-License-Identifier: GPL-3.0-only

//! Draws the materials, to look at them:
//!
//! ```text
//! cargo run --release -p nvdev-materials --example sheet -- <folder> [wear] [seed] [size] [name…]
//! ```
//!
//! Each named material becomes `<name>.png`: the whole tile as a wall in the sun, a part of it as large as it is, a wall
//! of three by three tiles, and a ball. Without a name all of them become `sheet.png`, a wall and a ball of each.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "a picture has 4096 pixels a side at most"
)]

mod light;
mod png;

use std::path::Path;
use std::time::Instant;

use light::{Canvas, ball, wall};
use nvdev_materials::{Kind, Order, Pictures};

fn main() {
    let mut words = std::env::args().skip(1);
    let folder = words.next().expect("the first word is a folder");
    let mut number = |or: f32| {
        words
            .next()
            .map_or(or, |word| word.parse().expect("a number"))
    };
    let (wear, seed, size) = (number(0.5), number(1.0) as u32, number(1024.0) as u32);
    let names: Vec<String> = words.collect();
    let folder = Path::new(&folder);
    std::fs::create_dir_all(folder).expect("the folder can be made");
    let make = |kind: Kind| {
        let start = Instant::now();
        let pictures = Order::new(kind).wear(wear).seed(seed).size(size).make();
        let made = start.elapsed();
        let bytes: usize = pictures
            .files("textures")
            .iter()
            .map(|file| file.1.len())
            .sum();
        let all = start.elapsed();
        println!(
            "{:18} made in {made:.0?}, with files {all:.0?}, {bytes} bytes, blots {:.3}",
            kind.facts().name,
            pictures.blots()
        );
        pictures
    };
    let save = |name: &str, canvas: &Canvas| {
        let file = png::png(canvas.wide, &canvas.pixels);
        std::fs::write(folder.join(format!("{name}.png")), file).expect("the file can be written");
    };
    if names.is_empty() {
        save(
            "sheet",
            &sheet(&Kind::ALL.iter().map(|kind| make(*kind)).collect::<Vec<_>>()),
        );
    }
    for name in names {
        let kind = Kind::ALL.iter().find(|kind| kind.facts().name == name);
        save(&name, &page(&make(*kind.expect("a name of a material"))));
    }
}

/// One material from near and from far.
fn page(pictures: &Pictures) -> Canvas {
    const SIDE: usize = 640;
    let mut page = Canvas::new(2 * SIDE, 2 * SIDE);
    let metres = pictures.kind.facts().metres;
    let long = metres[0].max(metres[1]);
    let real = pictures.colour.width() as f32 / metres[0];
    page.put([0, 0], &wall(pictures, SIDE, long, [0.0, 0.0]));
    page.put(
        [SIDE, 0],
        &wall(
            pictures,
            SIDE,
            SIDE as f32 / real,
            [0.3 * metres[0], 0.35 * metres[1]],
        ),
    );
    page.put([0, SIDE], &wall(pictures, SIDE, 3.0 * long, [0.0, 0.0]));
    page.put([SIDE, SIDE], &ball(pictures, SIDE, long));
    page
}

/// All materials: eight beside each other, each a wall and a ball below it.
fn sheet(all: &[Pictures]) -> Canvas {
    const SIDE: usize = 240;
    const ROW: usize = 8;
    let mut sheet = Canvas::new(ROW * SIDE, all.len().div_ceil(ROW) * 2 * SIDE);
    for (number, pictures) in all.iter().enumerate() {
        let metres = pictures.kind.facts().metres;
        let long = metres[0].max(metres[1]);
        let at = [number % ROW * SIDE, number / ROW * 2 * SIDE];
        sheet.put(at, &wall(pictures, SIDE, long, [0.0, 0.0]));
        sheet.put([at[0], at[1] + SIDE], &ball(pictures, SIDE, long));
    }
    sheet
}
