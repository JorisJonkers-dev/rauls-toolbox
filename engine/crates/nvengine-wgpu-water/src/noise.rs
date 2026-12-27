// SPDX-License-Identifier: GPL-3.0-only

//! The pictures of small waves that go over water.
//!
//! The own one is for water whose record names none. It is a sum of plain waves that each go a whole number of times into the
//! picture, so it repeats without a seam. Most of them go along the picture, because wind blows one way. No picture of anybody
//! else is in it.
//!
//! A picture of a file has nothing but heights. It is turned into one of the same kind when it is read, because how steep the waves
//! are that are too small for a pixel cannot be worked out from heights any more once they are gone: far away that water would be
//! a mirror, and the image in it would fall apart into dots.

use std::f32::consts::TAU;

use bevy::asset::{Asset, Assets, Handle, RenderAssetUsages};
use bevy::ecs::system::{ResMut, SystemParamItem};
use bevy::image::Image;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::reflect::TypePath;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use nvdata_dds::{DdsError, decode_image};
use nvengine_assets::{ConvertCtx, Converter, EngineAsset};

/// The pixels along each side.
const SIDE: usize = 256;
/// A picture of a file that is larger is made smaller to this. One picture lies on some metres, so that is a pixel for each few
/// centimetres.
const MOST: usize = 512;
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

/// The next smaller picture, with half as many pixels along each side that has more than one. Its sides follow.
fn half<const PARTS: usize>(
    points: &[[f32; PARTS]],
    [width, height]: [usize; 2],
) -> (Vec<[f32; PARTS]>, [usize; 2]) {
    let small = [width, height].map(|side| (side / 2).max(1));
    // The next pixel, or the same one again where there is only one.
    let (right, down) = (width.min(2) - 1, (height.min(2) - 1) * width);
    let of = |place: usize| {
        let first = place / small[0] * 2 * width + place % small[0] * 2;
        let four = [first, first + right, first + down, first + right + down];
        let sum = |part: usize| four.iter().map(|at| points[*at][part]).sum::<f32>();
        std::array::from_fn(|part| sum(part) / 4.0)
    };
    ((0..small[0] * small[1]).map(of).collect(), small)
}

/// How steep a surface is that has these heights, from -1 to 1. It goes on beyond each side with the opposite one.
fn slopes(heights: &[[f32; 1]], [width, height]: [usize; 2]) -> Vec<Point> {
    let at = |x: usize, y: usize| heights[y % height * width + x % width][0];
    #[expect(clippy::cast_precision_loss, reason = "a picture has few pixels")]
    let [along, across] = [width as f32, height as f32];
    let of = |place: usize| {
        let (x, y) = (place % width, place / width);
        let (left, up) = (x + width - 1, y + height - 1);
        // The two lines beside count too. Heights of one byte have steps, and they would be seen as edges on the water.
        let rise = |[one, both, other]: [f32; 3]| (one + 2.0 * both + other) / 8.0;
        let to_east = rise([up, y, y + 1].map(|y| at(x + 1, y) - at(left, y))) * along;
        let to_south = rise([left, x, x + 1].map(|x| at(x, y + 1) - at(x, up))) * across;
        let steep = to_east * to_east + to_south * to_south;
        [to_east, to_south, at(x, y), steep]
    };
    (0..width * height).map(of).collect()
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

/// Waves that no file has.
pub fn picture() -> Image {
    image(points(), [SIDE; 2])
}

/// The picture with all its smaller ones.
fn image(mut level: Vec<Point>, sides: [usize; 2]) -> Image {
    let mut bytes = Vec::with_capacity(level.len() * 8 * 4 / 3 + 8);
    let (mut levels, mut now) = (0, sides);
    loop {
        let numbers = level.iter().flatten();
        bytes.extend(numbers.flat_map(|value| half_float(*value).to_le_bytes()));
        levels += 1;
        if now == [1; 2] {
            break;
        }
        (level, now) = half(&level, now);
    }
    let [width, height] = sides.map(|side| u32::try_from(side).expect("it is small"));
    let mut image = Image::new_uninit(
        Extent3d {
            width,
            height,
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

/// The picture of waves that a file holds. The red of the file is how high they are: claim C24 of `specs/records/water.md`.
#[derive(Asset, TypePath, Debug, Clone, Default)]
pub struct WavePicture {
    made: Option<Image>,
    /// Nothing when the file is missing or refused. Water has the waves of [`picture`] then.
    pub picture: Option<Handle<Image>>,
}

impl EngineAsset for WavePicture {
    type Kind = ();
    type Needs = ResMut<'static, Assets<Image>>;

    fn placeholder((): ()) -> Self {
        Self::default()
    }

    fn complete(&mut self, images: &mut SystemParamItem<'_, '_, Self::Needs>) {
        self.picture = self.made.take().map(|image| images.add(image));
    }
}

/// Reads a [`WavePicture`] from a texture, compressed or not.
#[derive(Debug)]
pub struct WaveConverter;

impl Converter for WaveConverter {
    const EXTENSION: &'static str = "dds";
    type Out = WavePicture;

    fn convert(bytes: &[u8], _: &ConvertCtx<()>) -> Result<WavePicture, String> {
        let made = of_file(bytes).map_err(|error| error.to_string())?;
        Ok(WavePicture {
            made: Some(made),
            picture: None,
        })
    }
}

/// The waves whose heights a file holds.
fn of_file(bytes: &[u8]) -> Result<Image, DdsError> {
    let file = decode_image(bytes)?;
    let reds = file.rgba().iter().step_by(4);
    let mut heights: Vec<_> = reds.map(|red| [f32::from(*red) / 127.5 - 1.0]).collect();
    let mut sides = [file.width() as usize, file.height() as usize];
    while sides[0].max(sides[1]) > MOST {
        (heights, sides) = half(&heights, sides);
    }
    Ok(image(slopes(&heights, sides), sides))
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::dds::{Layout, masked_file};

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
        let (mut small, mut sides) = (points.clone(), [SIDE; 2]);
        while sides != [1; 2] {
            (small, sides) = half(&small, sides);
        }
        let [along, across, height, steep] = small[0];
        assert!(along.abs().max(across.abs()).max(height.abs()) < 1.0e-3);
        let expected = mean(&points, 3);
        assert!((steep - expected).abs() < expected * 1.0e-3);
    }

    /// The own picture has both, so what is worked out from its heights must be what it says itself.
    #[test]
    fn heights_alone_say_how_steep_the_water_is() {
        let own = points();
        let heights: Vec<_> = own.iter().map(|point| [point[2]]).collect();
        let found = slopes(&heights, [SIDE; 2]);
        let [expected, steep] = [&own, &found].map(|points| mean(points, 3));
        // Its shortest waves are five pixels long, and those come out lower.
        assert!(
            steep < expected && steep > 0.6 * expected,
            "{steep} {expected}"
        );
        for part in 0..2 {
            let both = own.iter().zip(&found);
            let together: Vec<_> = both.map(|(one, other)| [one[part] * other[part]]).collect();
            let own = own.iter().map(|point| [point[part] * point[part]]);
            let [together, own] = [together, own.collect()].map(|all| {
                let sum: f32 = all.iter().flatten().sum();
                sum
            });
            assert!(together > 0.7 * own, "{part}: {together} {own}");
        }
    }

    #[test]
    fn a_file_of_any_form_becomes_such_a_picture() {
        let read = |width, height, pixel: fn(u32, u32) -> u32| {
            let file = masked_file(width, height, 1, &Layout::L8, |_, x, y| pixel(x, y));
            of_file(&file)
        };
        let size = |image: &Image| {
            let descriptor = &image.texture_descriptor;
            let Extent3d { width, height, .. } = descriptor.size;
            (width, height, descriptor.mip_level_count)
        };
        assert_eq!(size(&read(256, 256, |x, _| x).unwrap()), (256, 256, 9));
        assert_eq!(size(&read(1, 1, |_, _| 7).unwrap()), (1, 1, 1));
        assert_eq!(size(&read(2048, 16, |_, _| 7).unwrap()), (512, 4, 10));
        // Level water is not steep anywhere.
        let level = read(16, 16, |_, _| 200).unwrap().data.unwrap();
        for point in level.as_chunks::<8>().0 {
            assert_eq!([&point[..4], &point[6..]].concat(), [0; 6]);
        }
        assert!(of_file(b"DDS ").is_err());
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
