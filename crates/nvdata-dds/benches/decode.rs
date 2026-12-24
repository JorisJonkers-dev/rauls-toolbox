// SPDX-License-Identifier: GPL-3.0-only
//! Hand-run decoder benchmark: `cargo bench -p nvdata-dds --bench decode`.
//!
//! A synthetic 2048 by 2048 texture with all its levels, read whole and by its largest level alone. The middle of
//! nine runs for each. Not run in CI (docs/testing.md).

use nvdata_dds::{
    EncodeOptions, Filter, Format, Image, Quality, decode_image, decode_texture, encode,
};
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::image::gradient_rgba;
use std::hint::black_box;
use std::time::Instant;

fn middle(run: impl Fn()) -> f64 {
    let mut times: Vec<f64> = (0..9)
        .map(|_| {
            let start = Instant::now();
            run();
            start.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

fn main() {
    let image = Image::new(2048, 2048, gradient_rgba(2048, 2048)).expect("synthetic image");
    let mut files: Vec<_> = [Format::Bc1, Format::Bc3, Format::Bc5]
        .into_iter()
        .map(|format| {
            let options = EncodeOptions {
                format,
                mips: true,
                filter: Filter::Box,
                quality: Quality::Fast,
            };
            let file = encode(&image, &options).expect("encode");
            (format!("{format:?}"), file)
        })
        .collect();
    let plain = masked_file(2048, 2048, 12, &Layout::ARGB8888, |level, x, y| {
        level + x * y
    });
    files.push(("32 bit".to_owned(), plain));
    for (kind, file) in files {
        let every = middle(|| drop(black_box(decode_texture(&file).expect("every level"))));
        let one = middle(|| drop(black_box(decode_image(&file).expect("the largest level"))));
        println!("{kind:7} every level {every:6.1} ms, the largest {one:6.1} ms");
    }
}
