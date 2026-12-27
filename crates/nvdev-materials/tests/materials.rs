// SPDX-License-Identifier: GPL-3.0-only

//! What holds for every material: the same bytes everywhere, no seam, no flat colour, no tile that an eye finds, and files
//! that can be read back.

#![allow(
    clippy::cast_precision_loss,
    reason = "a picture here has 128 pixels a side at most"
)]

use std::time::{Duration, Instant};

use nvdata_dds::{Format, Image, decode};
use nvdev_materials::{Group, Kind, Order, Pictures, Repeats, Through, make};
use rayon::prelude::*;

/// Every material once, with much wear, for the tests that only look.
fn all(wear: f32, size: u32) -> Vec<Pictures> {
    Kind::ALL
        .par_iter()
        .map(|kind| make(*kind, wear, 7, size))
        .collect()
}

/// FNV-1a.
fn sum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |sum, byte| {
        (sum ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn light(pixel: [u8; 4]) -> f32 {
    let [red, green, blue, _] = pixel.map(f32::from);
    0.3 * red + 0.6 * green + 0.1 * blue
}

/// How much two columns (or rows) differ from each other, for the mean of their pixels.
fn differ(image: &Image, across: bool, one: u32, other: u32) -> f32 {
    let long = if across {
        image.height()
    } else {
        image.width()
    };
    let at = |line: u32, along: u32| {
        let (x, y) = if across { (line, along) } else { (along, line) };
        image.pixel(x, y).unwrap()
    };
    let far = (0..long).map(|along| {
        let (one, other) = (at(one, along), at(other, along));
        (0..4)
            .map(|n| f32::from(one[n].abs_diff(other[n])))
            .sum::<f32>()
    });
    far.sum::<f32>() / long as f32
}

/// How much the last line differs from the first, as a part of the most that two lines beside each other differ inside.
fn seam(image: &Image, across: bool) -> f32 {
    let count = if across {
        image.width()
    } else {
        image.height()
    };
    let inside = (1..count).map(|line| differ(image, across, line - 1, line));
    differ(image, across, count - 1, 0) / inside.fold(1.0, f32::max)
}

#[test]
fn the_same_order_gives_the_same_bytes_on_every_system() {
    let sums: Vec<String> = all(0.7, 32)
        .iter()
        .map(|made| {
            let bytes = [made.colour.rgba(), made.bumps.rgba()].concat();
            format!("{} {:016x}", made.kind.facts().name, sum(&bytes))
        })
        .collect();
    let before: Vec<&str> = include_str!("sums.txt").lines().collect();
    assert!(
        sums == before,
        "a material looks different now; if that was wanted, this is the new tests/sums.txt:\n{}\n",
        sums.join("\n")
    );
}

#[test]
fn the_number_of_cores_does_not_matter() {
    let one = rayon::ThreadPoolBuilder::new()
        .num_threads(1)
        .build()
        .unwrap();
    for kind in [Kind::PaintedBoards, Kind::Asphalt, Kind::RustRuns] {
        // The files are written in more than one piece from 128 pixels on.
        let order = Order::new(kind).size(256);
        assert_eq!(
            one.install(|| order.make().files("a")),
            order.make().files("a")
        );
    }
}

#[test]
fn the_seed_the_wear_and_the_colour_change_the_picture() {
    let order = Order::new(Kind::CarPaint).size(32);
    let made = order.make();
    assert_ne!(made, order.seed(2).make());
    assert_ne!(made, order.wear(0.9).make());
    // Less than nothing, more than all, and what is no number.
    let held = [-1.0, 2.0, f32::NAN].map(|wear| order.wear(wear));
    assert_eq!(held, [0.0, 1.0, 0.0].map(|wear| order.wear(wear)));
    let red = order.colour([160, 40, 30]).make();
    let mean = |image: &Image, n: usize| {
        image
            .rgba()
            .iter()
            .skip(n)
            .step_by(4)
            .map(|v| f32::from(*v))
            .sum::<f32>()
    };
    assert!(mean(&red.colour, 0) > 1.2 * mean(&red.colour, 2));
    assert!(mean(&made.colour, 0) < mean(&made.colour, 2));
}

#[test]
fn no_material_has_a_seam() {
    for made in all(0.6, 128) {
        let facts = made.kind.facts();
        for (picture, image) in [("colour", &made.colour), ("bumps", &made.bumps)] {
            let across = seam(image, true);
            assert!(
                across < 1.3,
                "{} {picture}: {across} at the sides",
                facts.name
            );
            if facts.repeats == Repeats::Both {
                let down = seam(image, false);
                assert!(
                    down < 1.3,
                    "{} {picture}: {down} above and below",
                    facts.name
                );
            }
        }
    }
}

#[test]
fn no_material_is_one_flat_colour_even_without_wear() {
    for wear in [0.0, 0.5] {
        for made in all(wear, 64) {
            let facts = made.kind.facts();
            let pixels = || {
                made.colour
                    .rgba()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|pixel| pixel[3] > 8)
            };
            let count = pixels().count() as f32;
            let mean = pixels().map(|pixel| light(*pixel)).sum::<f32>() / count;
            let far = pixels()
                .map(|pixel| (light(*pixel) - mean).powi(2))
                .sum::<f32>();
            let far = (far / count).sqrt() / mean;
            assert!(
                far > 0.02,
                "{} at wear {wear} is flat: {far} of {mean}",
                facts.name
            );
        }
    }
}

#[test]
fn no_eye_finds_the_tile_from_20_metres() {
    let seen: Vec<_> = all(0.5, 128)
        .iter()
        // A layer lies on something else, and a floor in two colours is a pattern before it is a tile.
        .filter(|made| made.kind.facts().group != Group::Layers && made.kind != Kind::CheckedFloor)
        .map(|made| (made.kind.facts().name, made.blots()))
        .filter(|(_, blots)| *blots >= 0.10)
        .collect();
    assert!(seen.is_empty(), "{seen:?}");
}

#[test]
fn a_pattern_that_everybody_sees_gives_a_high_number() {
    let mut made = make(Kind::Concrete, 0.5, 1, 64);
    let before = made.blots();
    let black = (0..64_u32 * 64).flat_map(|number| {
        let pixel = made.colour.pixel(number % 64, number / 64).unwrap();
        if number % 64 < 20 && number / 64 < 20 {
            [10, 10, 10, 255]
        } else {
            pixel
        }
    });
    made.colour = Image::new(64, 64, black.collect()).unwrap();
    assert!(
        made.blots() > 0.20 && made.blots() > 3.0 * before,
        "{}",
        made.blots()
    );
}

#[test]
fn what_is_through_says_the_alpha() {
    for made in all(0.6, 64) {
        let facts = made.kind.facts();
        let alpha: Vec<u8> = made
            .colour
            .rgba()
            .iter()
            .skip(3)
            .step_by(4)
            .copied()
            .collect();
        let hidden =
            alpha.iter().map(|alpha| f32::from(*alpha)).sum::<f32>() / (255.0 * alpha.len() as f32);
        match facts.through {
            Through::No => assert!(alpha.iter().all(|alpha| *alpha == 255), "{}", facts.name),
            Through::Holes => assert!((0.5..0.99).contains(&hidden), "{}: {hidden}", facts.name),
            Through::Mixed => assert!((0.003..0.95).contains(&hidden), "{}: {hidden}", facts.name),
        }
    }
}

#[test]
fn the_bumps_point_out_of_the_picture_and_are_one_long() {
    for made in all(0.9, 64) {
        let name = made.kind.facts().name;
        let mut longest = 0.0_f32;
        for pixel in made.bumps.rgba().as_chunks::<4>().0 {
            let to = [0, 1, 2].map(|n| f32::from(pixel[n]) / 127.5 - 1.0);
            let long = to.iter().map(|part| part * part).sum::<f32>().sqrt();
            assert!((long - 1.0).abs() < 0.02 && to[2] > 0.0, "{name}: {to:?}");
            longest = longest.max(to[0].hypot(to[1]));
        }
        // A film of dirt or paint is thinner than what a picture of this size can show.
        if made.kind.facts().group != Group::Layers {
            assert!(longest > 0.03, "{name} is flat: {longest}");
        }
    }
}

#[test]
fn the_files_can_be_read_back_with_all_sizes() {
    for kind in [Kind::Brick, Kind::NailedBoards, Kind::PoleWood, Kind::Kerb] {
        let made = make(kind, 0.5, 3, 64);
        let facts = kind.facts();
        let [colour, bumps] = made.files("textures\\town");
        assert_eq!(colour.0, format!("textures\\town\\{}.dds", facts.name));
        assert_eq!(bumps.0, format!("textures\\town\\{}_n.dds", facts.name));
        let format = if facts.through == Through::No {
            Format::Bc1
        } else {
            Format::Bc3
        };
        for (file, format, image) in [
            (&colour.1, format, &made.colour),
            (&bumps.1, Format::Bc3, &made.bumps),
        ] {
            let read = decode(file).unwrap();
            assert_eq!(read.format, format);
            assert_eq!(read.levels.len(), 7, "{}", facts.name);
            let sizes = [image.width(), image.height()];
            assert_eq!([read.levels[0].width(), read.levels[0].height()], sizes);
            let long = sizes[0].max(sizes[1]);
            assert_eq!(long, 64);
            let channels: &[usize] = if format == Format::Bc1 {
                &[0, 1, 2]
            } else {
                &[0, 1, 2, 3]
            };
            let near = nvdata_dds::psnr(&read.levels[0], image, channels);
            assert!(near > 24.0, "{}: {near} dB", facts.name);
        }
    }
}

#[test]
fn the_facts_fit_each_other() {
    let mut names: Vec<_> = Kind::ALL.iter().map(|kind| kind.facts().name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), Kind::ALL.len());
    for kind in Kind::ALL {
        let facts = kind.facts();
        let [across, down] = facts.shape;
        assert!(
            across.is_power_of_two() && down.is_power_of_two(),
            "{}",
            facts.name
        );
        // A pixel is as wide as it is high.
        let pixel = [
            facts.metres[0] / across as f32,
            facts.metres[1] / down as f32,
        ];
        assert!((pixel[0] / pixel[1] - 1.0).abs() < 0.01, "{}", facts.name);
        let made = make(*kind, 0.5, 1, 16);
        let sizes = [made.colour.width(), made.colour.height()];
        assert_eq!(
            sizes,
            facts
                .shape
                .map(|part| (16 * part / across.max(down)).max(4)),
            "{}",
            facts.name
        );
    }
}

/// How long one material takes, best of three. Only an optimised build on a machine with nothing else to do can say it.
#[test]
#[ignore = "timing guard: cargo test --release -p nvdev-materials --test materials -- --ignored"]
fn a_material_of_1024_pixels_takes_less_than_a_second() {
    for kind in Kind::ALL {
        let once = || {
            let start = Instant::now();
            drop(Order::new(*kind).make());
            start.elapsed()
        };
        let best = (0..3).map(|_| once()).min().unwrap();
        println!("{:18} {best:.0?}", kind.facts().name);
        assert!(best < Duration::from_secs(1), "{}", kind.facts().name);
    }
}
