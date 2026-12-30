// SPDX-License-Identifier: GPL-3.0-only

//! The picture with the letters of a font, for a title that is drawn much larger than its letters are there.
//!
//! Between two pixels of a file a graphics card mixes both. So the edge of a large letter is as soft as those pixels are large, and
//! the glow around it grows over it. Here the picture gets more pixels on a curve through those of the file, then an edge that is
//! as narrow as one of the new ones, and less of the glow. The shape of the letters is that of the file.

use super::solid_in_light;

/// So many times as wide and as high as the file it is.
pub const TIMES: usize = 3;
/// How bright and solid a pixel is where the edge of a letter begins, and where the letter is full.
const EDGE: [f32; 2] = [0.55, 0.85];
/// So much of the glow around a letter is left.
const GLOW: f32 = 0.5;

/// Red, green, blue and how solid it is, from 0 to 1. The colours are as strong as it is solid.
type Pixel = [f32; 4];

/// The same picture with [`TIMES`] as many pixels in both directions. `pixels` has four bytes for each, line by line.
pub fn enlarged(pixels: &[u8], width: usize) -> Vec<u8> {
    let (stored, _) = pixels.as_chunks::<4>();
    let strong = |[red, green, blue, solid]: [u8; 4]| {
        let solid = f32::from(solid) / 255.0;
        let colour = |number: u8| f32::from(number) / 255.0 * solid;
        [colour(red), colour(green), colour(blue), solid]
    };
    let all: Vec<Pixel> = stored.iter().copied().map(strong).collect();
    let height = all.len() / width;
    // Turned twice it is as before.
    let all = wider_and_turned(&wider_and_turned(&all, width), height);
    let wide = width * TIMES;
    let all = all.iter().enumerate();
    let all = all.flat_map(|(at, pixel)| {
        let from = at / wide / TIMES * width + at % wide / TIMES;
        cut_out(*pixel, stored[from])
    });
    all.collect()
}

/// More pixels in each line, on a curve through those that are there (Catmull and Rom). The lines of what comes back are the
/// columns of what was given.
fn wider_and_turned(all: &[Pixel], width: usize) -> Vec<Pixel> {
    /// The four pixels around a new one, by its place between two old ones: how much there is of each.
    fn shares(way: f32) -> [f32; 4] {
        let (square, cube) = (way * way, way * way * way);
        [
            -0.5 * cube + square - 0.5 * way,
            1.5 * cube - 2.5 * square + 1.0,
            -1.5 * cube + 2.0 * square + 0.5 * way,
            0.5 * cube - 0.5 * square,
        ]
    }
    // The middle one of three is where the old one was. The one before it lies between that and the one before.
    let places: [_; TIMES] = [(2, 2.0 / 3.0), (1, 0.0), (1, 1.0 / 3.0)];
    let places = places.map(|(back, way)| (back, shares(way)));
    let mut wider = Vec::with_capacity(all.len() * TIMES);
    for column in 0..width {
        for (back, shares) in places {
            let from = [0, 1, 2, 3].map(|next| (column + next).saturating_sub(back).min(width - 1));
            for line in all.chunks_exact(width) {
                let part = |channel: usize| {
                    let four = from.iter().zip(shares);
                    four.map(|(from, share)| line[*from][channel] * share).sum()
                };
                wider.push([part(0), part(1), part(2), part(3)]);
            }
        }
    }
    wider
}

/// A pixel with a clear edge and with less glow. What nobody sees gets the colour of the file, because it is mixed with the pixels
/// beside it.
fn cut_out([red, green, blue, solid]: Pixel, stored: [u8; 4]) -> [u8; 4] {
    let solid = solid.clamp(0.0, 1.0);
    if solid < 0.004 {
        let [red, green, blue, _] = stored;
        return [red, green, blue, 0];
    }
    let strong = red.max(green).max(blue).clamp(0.0, 1.0);
    let way = ((strong - EDGE[0]) / (EDGE[1] - EDGE[0])).clamp(0.0, 1.0);
    let full = way * way * (3.0 - 2.0 * way);
    // Where the letter is full its colour is as bright as it can be.
    let bright = (strong / solid).clamp(0.004, 1.0);
    let brighter = 1.0 + (1.0 / bright - 1.0) * full;
    let solid_before = solid;
    let solid = (GLOW * solid).max(full);
    let is_mixed = solid > 0.0 && solid < 1.0;
    let mixed = if is_mixed {
        solid_in_light(bright * brighter, solid)
    } else {
        solid
    };
    let of = |strong: f32| byte(strong / solid_before * brighter);
    [of(red), of(green), of(blue), byte(mixed)]
}

fn byte(share: f32) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is from 0 to 255"
    )]
    let byte = (share.clamp(0.0, 1.0) * 255.0).round() as u8;
    byte
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDTH: usize = 24;
    const HEIGHT: usize = 16;

    /// A white block with a glow around it that gets weaker with each pixel.
    fn block() -> Vec<u8> {
        let mut pixels = Vec::new();
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let out = |at: usize, from: usize, to: usize| {
                    from.saturating_sub(at).max(at.saturating_sub(to))
                };
                let away = out(x, 8, 15).max(out(y, 5, 10));
                let glow = [255, 120, 60, 20];
                let light = glow.get(away).copied().unwrap_or(0);
                pixels.extend([light, light, light, light]);
            }
        }
        pixels
    }

    fn pixel(all: &[u8], x: usize, y: usize) -> [u8; 4] {
        all.as_chunks::<4>().0[y * WIDTH * TIMES + x]
    }

    #[test]
    fn a_letter_has_its_shape_with_a_narrow_edge_and_half_the_glow() {
        let large = enlarged(&block(), WIDTH);
        assert_eq!(large.len(), block().len() * TIMES * TIMES);
        let across: Vec<_> = (0..WIDTH * TIMES).map(|x| pixel(&large, x, 24)).collect();
        let is_full = |pixel: &&[u8; 4]| pixel[3] > 250;
        let full = across.iter().filter(is_full).count();
        // Eight pixels of the file are full, and each is three here. Its edge takes a little of the outer ones.
        assert!((22..=24).contains(&full), "{full}");
        let first = across.iter().position(|pixel| pixel[3] > 250).unwrap();
        let edge = across[first - 4..first].iter();
        // Two pixels before it there is only glow, less than half as solid as in the file.
        let weak = edge.take(2).all(|pixel| pixel[3] < 100);
        assert!(weak, "{across:?}");
        assert_eq!(pixel(&large, 0, 0)[3], 0);
        // It is the same on both sides, and above as below.
        for at in 0..WIDTH * TIMES / 2 {
            let other = across[WIDTH * TIMES - 1 - at];
            assert!(across[at][3].abs_diff(other[3]) < 2, "{at}");
        }
    }

    #[test]
    fn an_even_picture_stays_even_and_keeps_its_colour() {
        let full = [200, 100, 50, 255].repeat(6 * 4);
        let large = enlarged(&full, 6);
        let first = large.as_chunks::<4>().0[0];
        assert!(large.as_chunks::<4>().0.iter().all(|pixel| *pixel == first));
        // It is brighter, and red is still twice as strong as green.
        assert!(
            first[0] > 200 && first[0].abs_diff(first[1] * 2) < 3,
            "{first:?}"
        );
        // What nobody sees has the colour that is stored.
        let none = enlarged(&[9, 8, 7, 0].repeat(4), 2);
        assert!(
            none.as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| *pixel == [9, 8, 7, 0])
        );
    }
}
