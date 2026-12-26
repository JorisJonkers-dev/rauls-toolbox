// SPDX-License-Identifier: GPL-3.0-only
//! The seeds of the fuzz target: plants that code draws, and pictures that are hard to follow.

use std::path::Path;

#[path = "../src/tests/made.rs"]
mod made;

use made::Sheet;

/// A picture as the target reads it: eight bytes that say what it is, and one bit for each pixel.
fn input(sheet: &Sheet, part: [u8; 4], form: u8) -> Vec<u8> {
    let side = |pixels: u32| u8::try_from(pixels - 1).unwrap();
    let mut bytes = vec![side(sheet.width), side(sheet.height)];
    bytes.extend(part);
    bytes.extend([form, 128]);
    for eight in sheet.rgba.as_chunks::<4>().0.chunks(8) {
        let bits = eight
            .iter()
            .enumerate()
            .map(|(bit, pixel)| u8::from(pixel[3] >= 128) << bit);
        bytes.push(bits.sum());
    }
    bytes
}

fn seeds() -> Vec<Vec<u8>> {
    let mut noise = 7_u32;
    let mut bits = Vec::new();
    for _ in 0..64 * 64 {
        noise = noise.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        bits.push(noise >> 16 & 3 != 0);
    }
    let noise = Sheet::from(64, 64, |x, y| bits[(y * 64 + x) as usize]);
    let net = Sheet::from(128, 128, |x, y| x % 32 < 8 || y % 32 < 8);
    vec![
        input(&made::tuft(128, 7, 2), [0; 4], 16),
        input(&made::thick_tuft(128, 30, 5), [0; 4], 24),
        input(&made::flowers(128, 5, 2), [0; 4], 14),
        input(&made::twig(128, 9, 4), [0; 4], 16),
        input(&made::tree(128, 5), [0; 4], 14),
        input(&made::bare_tree(128), [0; 4], 11),
        input(&made::fir(128), [0, 0, 100, 0], 6),
        input(&net, [0; 4], 200),
        input(&made::maze(256), [0; 4], 16),
        input(&noise, [10, 20, 30, 40], 3),
        vec![0; 8],
    ]
}

/// `UPDATE_GOLDEN=1` writes them.
#[test]
fn the_committed_fuzz_seeds_are_the_generated_ones() {
    let mut folder = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
    folder.extend(["fuzz", "seeds", "plant_picture"]);
    for (number, bytes) in seeds().iter().enumerate() {
        let path = folder.join(format!("{number:02}"));
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(&path, bytes).unwrap();
        }
        assert!(std::fs::read(&path).unwrap() == *bytes, "{number:02}");
    }
}
