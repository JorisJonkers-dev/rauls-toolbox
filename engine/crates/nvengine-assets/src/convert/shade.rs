// SPDX-License-Identifier: GPL-3.0-only

//! A soft dark shade behind what a picture shows, so that thin lines can be read over any place.
//!
//! It is a part of the picture and is made once, when the file is read. So whoever draws the picture draws nothing more for it. A
//! colour that the picture is multiplied with leaves the shade as it is, because it is black.

use super::solid_in_light;

/// How dark it is right beside a line: so much of black. The display is a little less solid than its picture, and a line is only a
/// pixel or two of a screen of 1080 lines wide, which leaves about a third.
const DARK: f32 = 0.6;
/// A pixel that is so bright and so solid throws the whole shade. A thin line has none that is full.
const FULL: f32 = 0.5;
/// How far it reaches, in pixels of the picture: two to three pixels of a screen of 1080 lines.
const REACH: usize = 3;
/// How much of it is left so far from a line, in the squares of whole pixels.
const FALLS: [(usize, f32); 8] = [
    (0, 1.0),
    (1, 1.0),
    (2, 0.85),
    (4, 0.55),
    (5, 0.45),
    (8, 0.2),
    (9, 0.12),
    (10, 0.06),
];

/// The same picture with the shade. `pixels` has four bytes for each, line by line: red, green, blue and how solid it is.
pub fn shaded(mut pixels: Vec<u8>, width: usize) -> Vec<u8> {
    let (stored, _) = pixels.as_chunks_mut::<4>();
    if width == 0 || stored.is_empty() {
        return pixels;
    }
    let height = stored.len() / width;
    let mut shade = vec![0.0_f32; stored.len()];
    for (at, pixel) in stored.iter().enumerate() {
        let strong = strength(*pixel);
        if strong < 0.02 {
            continue;
        }
        let (x, y) = (at % width, at / width);
        for near_y in y.saturating_sub(REACH)..=(y + REACH).min(height - 1) {
            for near_x in x.saturating_sub(REACH)..=(x + REACH).min(width - 1) {
                let away = near_x.abs_diff(x).pow(2) + near_y.abs_diff(y).pow(2);
                let Some((_, left)) = FALLS.iter().find(|(far, _)| *far == away) else {
                    continue;
                };
                let there = &mut shade[near_y * width + near_x];
                *there = there.max(strong * left);
            }
        }
    }
    for (pixel, shade) in stored.iter_mut().zip(shade) {
        if shade > 0.0 {
            *pixel = over(*pixel, solid_in_light(0.0, DARK * shade));
        } else if pixel[3] == 0 {
            // A card mixes a pixel with those beside it, and beside this one is the end of the shade.
            *pixel = [0; 4];
        }
    }
    pixels
}

/// How much of a line there is in a pixel: a dark edge that the file has itself throws no shade.
fn strength([red, green, blue, solid]: [u8; 4]) -> f32 {
    let bright = f32::from(red.max(green).max(blue)) / 255.0 * f32::from(solid) / 255.0;
    (bright / FULL).min(1.0)
}

/// The pixel over black that is so solid. The card mixes the light, so it is the light that is shared out here.
fn over([red, green, blue, solid]: [u8; 4], shade: f32) -> [u8; 4] {
    let own = f32::from(solid) / 255.0;
    let all = 1.0 - (1.0 - own) * (1.0 - shade);
    if all <= 0.0 {
        return [red, green, blue, solid];
    }
    let dimmed = |stored: u8| {
        let light = to_light(f32::from(stored) / 255.0) * own / all;
        byte(to_stored(light))
    };
    [dimmed(red), dimmed(green), dimmed(blue), byte(all)]
}

/// The light of a stored number of an sRGB picture, by the standard.
fn to_light(stored: f32) -> f32 {
    if stored <= 0.04045 {
        stored / 12.92
    } else {
        ((stored + 0.055) / 1.055).powf(2.4)
    }
}

/// The reverse of [`to_light`].
fn to_stored(light: f32) -> f32 {
    if light <= 0.003_130_8 {
        light * 12.92
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    }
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

    const WIDTH: usize = 15;

    /// A white line two pixels wide, from the top to the bottom, with nothing around it.
    fn line() -> Vec<u8> {
        let pixel = |at: usize| {
            if matches!(at % WIDTH, 7 | 8) {
                [255; 4]
            } else {
                [255, 255, 255, 0]
            }
        };
        (0..WIDTH * WIDTH).flat_map(pixel).collect()
    }

    fn pixel(pixels: &[u8], x: usize, y: usize) -> [u8; 4] {
        pixels.as_chunks::<4>().0[y * WIDTH + x]
    }

    #[test]
    fn a_line_stays_as_it_is_and_the_shade_beside_it_is_black_and_ends_softly() {
        let all = shaded(line(), WIDTH);
        assert_eq!(pixel(&all, 7, 7), [255; 4]);
        let beside = [6, 5, 4, 3].map(|x| pixel(&all, x, 7));
        assert!(
            beside
                .iter()
                .all(|[red, green, blue, _]| [red, green, blue] == [&0; 3])
        );
        let [near, next, far, none] = beside.map(|[.., solid]| solid);
        assert!(near > next && next > far && far > 0, "{near} {next} {far}");
        assert_eq!(none, 0);
        // It is the same on the other side.
        assert_eq!(beside[0], pixel(&all, 9, 7));
    }

    #[test]
    fn white_beside_a_line_is_darker_by_so_much_to_the_eye() {
        let [.., solid] = pixel(&shaded(line(), WIDTH), 6, 7);
        let behind = 1.0 - f32::from(solid) / 255.0;
        assert!((to_stored(behind) - (1.0 - DARK)).abs() < 0.03, "{behind}");
    }

    #[test]
    fn a_pixel_that_is_half_solid_gives_the_same_light_as_before_over_black() {
        for solid in [40, 128, 200] {
            let before = [200, 150, 90, solid];
            let after = over(before, 0.5);
            for channel in 0..3 {
                let light = |[.., solid]: [u8; 4], stored: u8| {
                    to_light(f32::from(stored) / 255.0) * f32::from(solid) / 255.0
                };
                let [old, new] = [(before, before[channel]), (after, after[channel])]
                    .map(|(pixel, stored)| light(pixel, stored));
                assert!((old - new).abs() < 0.01, "{old} {new}");
            }
        }
    }

    #[test]
    fn a_dark_edge_of_the_file_throws_no_shade_and_an_empty_picture_stays_empty() {
        let dark = [0, 0, 0, 255].repeat(WIDTH * WIDTH);
        assert_eq!(shaded(dark.clone(), WIDTH), dark);
        assert_eq!(shaded(Vec::new(), 0), Vec::<u8>::new());
    }
}
