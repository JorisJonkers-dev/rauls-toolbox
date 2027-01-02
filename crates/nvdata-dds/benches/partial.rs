// SPDX-License-Identifier: GPL-3.0-only
//! Hand-run benchmark of reading a part of a texture file: `cargo bench -p nvdata-dds --bench partial`.
//!
//! A synthetic 4096 by 4096 BC1 texture with all thirteen sizes, made by the testkit: the places of every size
//! from the header alone, then every size read through a reader, then only the three smallest. The middle of
//! nine runs for each. Not run in CI (docs/testing.md).

use nvdata_dds::{PartialTexture, level_places};
use nvdata_testkit::dds::{bc1_block, blocks_of_levels, coded_header};
use std::hint::black_box;
use std::io::Cursor;
use std::time::Instant;

fn middle(run: impl Fn()) -> f64 {
    let mut times: Vec<f64> = (0..9)
        .map(|_| {
            let start = Instant::now();
            run();
            start.elapsed().as_secs_f64() * 1e6
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

fn main() {
    let mut file = coded_header(4096, 4096, 13, *b"DXT1");
    file.extend(blocks_of_levels(4096, 4096, 13, |_| bc1_block(0xF800)));
    let places = middle(|| drop(black_box(level_places(&file).expect("places"))));
    let whole = middle(|| {
        let mut cursor = Cursor::new(&file);
        let partial = PartialTexture::read(&mut cursor).expect("header");
        drop(black_box(
            partial.read_from(&mut cursor, 0, 0).expect("every size"),
        ));
    });
    let small = middle(|| {
        let mut cursor = Cursor::new(&file);
        let partial = PartialTexture::read(&mut cursor).expect("header");
        drop(black_box(
            partial
                .read_from(&mut cursor, 0, 10)
                .expect("the three smallest"),
        ));
    });
    println!(
        "places {places:6.1} us, every size {whole:6.1} us, the three smallest {small:6.1} us"
    );
}
