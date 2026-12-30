// SPDX-License-Identifier: GPL-3.0-only

//! The textures of the scene, worked out from a few numbers. Each repeats without a seam and has all of its smaller sizes, so
//! that anisotropic filtering has something to choose from.

use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// A colour, as the file of a picture has it, from 0 to 1.
pub type Tone = [f32; 3];

/// Pixels along a side.
const SIDE: usize = 256;

/// A number from 0 to 1 that belongs to a place on a grid.
pub fn chance(x: i32, y: i32, seed: u32) -> f32 {
    let mut hash = seed ^ x.cast_unsigned().wrapping_mul(0x9E37_79B1);
    hash = (hash ^ (hash >> 15)).wrapping_mul(0x85EB_CA77) ^ y.cast_unsigned();
    hash = (hash ^ (hash >> 13)).wrapping_mul(0xC2B2_AE3D);
    f32::from(u16::try_from((hash ^ (hash >> 16)) & 0xFFFF).unwrap_or(0)) / 65535.0
}

fn soft(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn mix(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

/// Soft noise from 0 to 1 that repeats after `cells` cells, at a place from 0 to 1.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "the grid is small"
)]
pub fn noise([u, v]: [f32; 2], cells: i32, seed: u32) -> f32 {
    let (x, y) = (u * cells as f32, v * cells as f32);
    let (left, top) = (x.floor(), y.floor());
    let at = |dx: i32, dy: i32| {
        let on = |place: f32, step: i32| (place as i32 + step).rem_euclid(cells);
        chance(on(left, dx), on(top, dy), seed)
    };
    let (across, down) = (soft(x - left), soft(y - top));
    mix(
        mix(at(0, 0), at(1, 0), across),
        mix(at(0, 1), at(1, 1), across),
        down,
    )
}

/// Noise in four sizes, each half as strong as the one before.
pub fn rough(at: [f32; 2], cells: i32, seed: u32) -> f32 {
    let sizes = [(1, 0.53), (2, 0.27), (4, 0.13), (8, 0.07)];
    let parts =
        sizes.map(|(times, share)| share * noise(at, cells * times, seed + times.unsigned_abs()));
    parts.iter().sum()
}

/// This tone, so many times as light.
pub fn times(tone: Tone, by: f32) -> Tone {
    tone.map(|part| (part * by).clamp(0.0, 1.0))
}

/// From one tone to another.
pub fn between(from: Tone, to: Tone, share: f32) -> Tone {
    std::array::from_fn(|part| mix(from[part], to[part], share.clamp(0.0, 1.0)))
}

/// Stones or boards in rows: how far a place is from the nearest joint, from 0 to 1, and a number of its own for each stone.
/// `rows` have to be even, because every other one is shifted by half a stone.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "there are few stones"
)]
pub fn stones([u, v]: [f32; 2], [columns, rows]: [i32; 2], shifted: bool, seed: u32) -> (f32, f32) {
    let y = v * rows as f32;
    let row = y.floor() as i32;
    let shift = if shifted && row % 2 != 0 { 0.5 } else { 0.0 };
    let x = u * columns as f32 + shift;
    let edge = |t: f32| (t.fract().min(1.0 - t.fract()) * 2.0).clamp(0.0, 1.0);
    let own = chance(
        (x.floor() as i32).rem_euclid(columns),
        row.rem_euclid(rows),
        seed,
    );
    // A joint is as wide in both ways.
    let along = edge(x) * rows as f32 / columns as f32;
    (edge(y).min(along).min(1.0), own)
}

/// Plates with bent edges, as mud has when it dries: how far a place is from the nearest edge, and a number of its own for each.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "there are few plates"
)]
pub fn plates([u, v]: [f32; 2], cells: i32, seed: u32) -> (f32, f32) {
    let (x, y) = (u * cells as f32, v * cells as f32);
    let (mut near, mut next, mut own) = (f32::MAX, f32::MAX, 0.0);
    for (dx, dy) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))) {
        let cell = [x.floor() as i32 + dx, y.floor() as i32 + dy];
        let [a, b] = cell.map(|at| at.rem_euclid(cells));
        let middle = [chance(a, b, seed), chance(a, b, seed + 1)];
        let far = (cell[0] as f32 + middle[0] - x).hypot(cell[1] as f32 + middle[1] - y);
        if far < near {
            (near, next, own) = (far, near, chance(a, b, seed + 2));
        } else {
            next = next.min(far);
        }
    }
    (next - near, own)
}

/// A texture with a colour and an alpha for each place, which goes from 0 to 1 to the right and down.
pub fn texture(is_colour: bool, at: impl Fn([f32; 2]) -> [f32; 4]) -> Image {
    #[allow(clippy::cast_precision_loss, reason = "there are few pixels")]
    let place = |pixel: usize| (pixel as f32 + 0.5) / SIDE as f32;
    let rows = (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| [x, y]));
    let mut level: Vec<[f32; 4]> = rows
        .map(|pixel| at(pixel.map(place)))
        .map(|[r, g, b, a]| {
            let light = |part: f32| if is_colour { part.powf(2.2) } else { part };
            [light(r), light(g), light(b), a]
        })
        .collect();
    let (mut side, mut data, mut levels) = (SIDE, Vec::new(), 0);
    loop {
        for [r, g, b, a] in &level {
            let stored = |part: f32| {
                if is_colour {
                    part.powf(1.0 / 2.2)
                } else {
                    part
                }
            };
            data.extend([stored(*r), stored(*g), stored(*b), *a].map(byte));
        }
        levels += 1;
        if side == 1 {
            break;
        }
        let half = side / 2;
        // Light is mixed, and not the numbers of the file.
        let smaller = (0..half * half).map(|pixel| {
            let (x, y) = (pixel % half * 2, pixel / half * 2);
            let four =
                [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| level[(y + dy) * side + x + dx]);
            std::array::from_fn(|part| four.iter().map(|one| one[part]).sum::<f32>() / 4.0)
        });
        level = smaller.collect();
        side = half;
    }
    let length = u32::try_from(SIDE).unwrap_or(1);
    let format = if is_colour {
        TextureFormat::Rgba8UnormSrgb
    } else {
        TextureFormat::Rgba8Unorm
    };
    let mut image = Image::new_uninit(
        Extent3d {
            width: length,
            height: length,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        format,
        RenderAssetUsages::default(),
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..ImageSamplerDescriptor::default()
    });
    image
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "it is between 0 and 255"
)]
fn byte(part: f32) -> u8 {
    (part.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// The directions that belong to a height, with the gloss in the alpha.
pub fn directions(
    height: impl Fn([f32; 2]) -> f32,
    deep: f32,
    gloss: impl Fn([f32; 2]) -> f32,
) -> Image {
    texture(false, |[u, v]| {
        #[allow(clippy::cast_precision_loss, reason = "there are few pixels")]
        let step = 1.0 / SIDE as f32;
        let on = |u: f32, v: f32| height([u.rem_euclid(1.0), v.rem_euclid(1.0)]);
        let across = (on(u - step, v) - on(u + step, v)) * deep;
        let down = (on(u, v - step) - on(u, v + step)) * deep;
        let long = (across * across + down * down + 1.0).sqrt();
        let part = |part: f32| part / long / 2.0 + 0.5;
        [part(across), part(down), part(1.0), gloss([u, v])]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_texture_has_all_of_its_sizes_and_repeats_without_a_seam() {
        let image = texture(true, |at| {
            let grey = rough(at, 4, 7);
            [grey, grey, grey, 1.0]
        });
        assert_eq!(image.texture_descriptor.mip_level_count, 9);
        let pixels = image.data.unwrap();
        assert_eq!(pixels.len(), 4 * (256 * 256 * 4 - 1) / 3);
        // From the last pixel of a row to its first it goes on like from any one to the next.
        let row = |y: usize| &pixels[y * SIDE * 4..(y + 1) * SIDE * 4];
        for y in 0..SIDE {
            let step = row(y)[0].abs_diff(row(y)[(SIDE - 1) * 4]);
            assert!(step < 24, "row {y} has a seam of {step}");
        }
    }

    #[test]
    fn the_same_numbers_give_the_same_noise() {
        assert_eq!(
            noise([0.3, 0.7], 8, 1).to_bits(),
            noise([0.3, 0.7], 8, 1).to_bits()
        );
        assert!((noise([0.0, 0.2], 8, 1) - noise([1.0, 0.2], 8, 1)).abs() < 1e-4);
    }
}
