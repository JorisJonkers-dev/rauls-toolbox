// SPDX-License-Identifier: GPL-3.0-only

//! The picture of small waves that goes over water whose record names none.
//!
//! It is a sum of plain waves that each go a whole number of times into the picture, so it repeats without a seam. Most of them go
//! along the picture, because wind blows one way. No picture of anybody else is in it.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::image::Image;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// The pixels along each side.
const SIDE: usize = 256;
/// How many waves are added up.
const WAVES: u16 = 72;
/// The longest and the shortest go so many times into the picture.
const TIMES: [f32; 2] = [2.0, 52.0];
/// How much lower a wave is that is half as long. With 1 all of them would be equally steep.
const LOWER: f32 = 1.25;

/// Of one place: how steep the surface is along the picture and across it, how high it is, and the square of how steep it is.
///
/// The height goes from -1 to 1, and the steepness is that of a picture with a side of 1. In the smaller pictures the first two and
/// the last tell what is lost: how steep the waves are that are too small to be seen.
type Point = [f32; 4];

/// A wave: how many times it goes into the picture along and across, where it begins, and how high it is.
struct Wave {
    times: [usize; 2],
    begin: usize,
    height: f32,
}

/// Always the same ones, spread evenly over lengths and directions.
fn waves() -> impl Iterator<Item = Wave> {
    // Steps of the golden ratio never come back to the same place.
    let even = |number: u16, step: f32| (f32::from(number) * step).fract();
    (0..WAVES).map(move |number| {
        let part = f32::from(number) / f32::from(WAVES - 1);
        let times = TIMES[0] * (TIMES[1] / TIMES[0]).powf(part);
        // More of them go along the picture than to its sides.
        let side = 2.0 * even(number, 0.618_034) - 1.0;
        let angle = side * side.abs() * TAU / 4.0;
        let whole = |times: f32| {
            // A wave that goes backwards is one that goes around the other way.
            #[allow(clippy::cast_possible_truncation, reason = "they are few")]
            let times = times.round() as i32;
            usize::try_from(times.rem_euclid(256)).expect("it is not below 0")
        };
        let begin = even(number, 0.754_877_7) * 256.0;
        Wave {
            times: [whole(times * angle.cos()), whole(times * angle.sin())],
            begin: whole(begin.min(255.0)),
            height: times.powf(-LOWER),
        }
    })
}

fn points() -> Vec<Point> {
    let sine: Vec<f32> = (0..256_u16)
        .map(|part| (f32::from(part) * TAU / 256.0).sin())
        .collect();
    let mut points = vec![[0.0; 4]; SIDE * SIDE];
    for Wave {
        times: [along, across],
        begin,
        height,
    } in waves()
    {
        // 254 times around is 2 times around the other way.
        let steep = |times: usize| {
            let times = i16::try_from(times).expect("it is below 256");
            height * TAU * f32::from(if times > 128 { times - 256 } else { times })
        };
        let steep = [steep(along), steep(across)];
        for (place, point) in points.iter_mut().enumerate() {
            let turn = begin + along * (place % SIDE) + across * (place / SIDE);
            let [sine, cosine] = [sine[turn % 256], sine[(turn + 64) % 256]];
            point[0] += steep[0] * cosine;
            point[1] += steep[1] * cosine;
            point[2] += height * sine;
        }
    }
    let highest = points
        .iter()
        .fold(0.0_f32, |highest, point| highest.max(point[2].abs()));
    for point in &mut points {
        *point = point.map(|value| value / highest);
        point[3] = point[0] * point[0] + point[1] * point[1];
    }
    points
}

/// The same picture with half as many pixels along each side.
fn half(points: &[Point], side: usize) -> Vec<Point> {
    let small = side / 2;
    let of = |place: usize| {
        let first = place / small * 2 * side + place % small * 2;
        let four = [first, first + 1, first + side, first + side + 1];
        let sum = |part: usize| four.iter().map(|at| points[*at][part]).sum::<f32>();
        [0, 1, 2, 3].map(|part| sum(part) / 4.0)
    };
    (0..small * small).map(of).collect()
}

/// A number with half of the bits. Too large ones become the largest, and tiny ones 0.
fn half_float(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = bits >> 16 & 0x8000;
    // The exponent of the short form begins at -14, that of the long one at -126.
    let rounded = (bits & 0x7fff_ffff) + 0x1000;
    let short = match rounded {
        0..0x3880_0000 => 0,
        0x3880_0000..0x4780_0000 => (rounded - 0x3800_0000) >> 13,
        _ => 0x7bff,
    };
    u16::try_from(sign | short).expect("it has 16 bits")
}

/// The picture with all its smaller ones.
pub fn picture() -> Image {
    let mut level = points();
    let mut side = SIDE;
    let mut bytes = Vec::with_capacity(SIDE * SIDE * 8 * 4 / 3 + 8);
    let mut levels = 0;
    loop {
        let numbers = level.iter().flatten();
        bytes.extend(numbers.flat_map(|value| half_float(*value).to_le_bytes()));
        levels += 1;
        if side == 1 {
            break;
        }
        level = half(&level, side);
        side /= 2;
    }
    let side = u32::try_from(SIDE).expect("it is small");
    let mut image = Image::new_uninit(
        Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(bytes);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        // Water is nearly always seen from the side.
        anisotropy_clamp: 8,
        ..ImageSamplerDescriptor::default()
    });
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mean(points: &[Point], part: usize) -> f32 {
        let count = f32::from(u16::try_from(points.len() / 16).unwrap()) * 16.0;
        points.iter().map(|point| point[part]).sum::<f32>() / count
    }

    #[test]
    fn it_goes_up_and_down_evenly_and_repeats_without_a_seam() {
        let points = points();
        for part in 0..3 {
            assert!(mean(&points, part).abs() < 1.0e-3, "{part}");
        }
        let steepest = points.iter().flat_map(|point| [point[0], point[1]]);
        let steepest = steepest.fold(0.0_f32, |most, steep| most.max(steep.abs()));
        // From one pixel to the next it rises no more than its steepest place says, also over the edge.
        let most = steepest / 256.0 * 1.01;
        for line in 0..SIDE {
            for step in 0..SIDE {
                let next = (step + 1) % SIDE;
                let along = points[line * SIDE + step][2] - points[line * SIDE + next][2];
                let across = points[step * SIDE + line][2] - points[next * SIDE + line][2];
                assert!(along.abs() < most && across.abs() < most, "{line} {step}");
            }
        }
    }

    /// Between two pixels the shortest waves have a good part of their way, so it is not the same.
    #[test]
    fn how_steep_it_is_belongs_to_how_high_it_is() {
        let points = points();
        let near = mean(&points, 3).sqrt() * 0.2;
        for place in [257, 5000, 40_000] {
            let [along, across, ..] = points[place];
            let rise = |step: usize| (points[place + step][2] - points[place - step][2]) * 128.0;
            assert!((rise(1) - along).abs() < near, "{} {along}", rise(1));
            assert!(
                (rise(SIDE) - across).abs() < near,
                "{} {across}",
                rise(SIDE)
            );
        }
    }

    #[test]
    fn the_smaller_pictures_keep_how_steep_it_was() {
        let points = points();
        let mut small = points.clone();
        let mut side = SIDE;
        while side > 1 {
            small = half(&small, side);
            side /= 2;
        }
        let [along, across, height, steep] = small[0];
        assert!(along.abs().max(across.abs()).max(height.abs()) < 1.0e-3);
        let expected = mean(&points, 3);
        assert!((steep - expected).abs() < expected * 1.0e-3);
    }

    #[test]
    fn a_short_number_is_the_nearest_one() {
        let of = [0.0, 1.0, -2.0, 0.333_333_34, 65504.0, 1.0e9, 1.0e-9];
        let short = [0x0000, 0x3c00, 0xc000, 0x3555, 0x7bff, 0x7bff, 0x0000];
        assert_eq!(of.map(half_float), short);
    }

    #[test]
    fn the_picture_has_all_its_bytes() {
        let image = picture();
        let pixels: usize = (0..9).map(|level| (SIDE >> level).pow(2)).sum();
        assert_eq!(image.texture_descriptor.mip_level_count, 9);
        assert_eq!(image.data.map(|data| data.len()), Some(pixels * 8));
    }
}
