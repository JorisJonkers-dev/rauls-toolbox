// SPDX-License-Identifier: GPL-3.0-only

//! Makes `assets/milky_way.jpg` from the photograph of the whole sky by ESO/S. Brunier.
//!
//! Run it in `engine/`, with the file that `notices/eso-milky-way/NOTICE.md` names:
//!
//! ```sh
//! mise exec -- cargo run --release -p nvengine-sky --example milky_way -- eso0932a.jpg crates/nvengine-sky/assets/milky_way.jpg
//! ```
//!
//! It does what the notice says and nothing else:
//!
//! 1. The photograph has the equator of the galaxy as its middle line, but it is turned by a few degrees. The
//!    tool finds the bright stars in it, works out that turn from their places in the almanac, and turns it
//!    back. What is left is printed.
//! 2. Two planets were in the sky on those nights. The light around them takes their place. So it does for the
//!    brightest stars, which have a glare in the photograph.
//! 3. The engine draws the stars itself, sharper. So the others are taken out too, but for the grain of the
//!    faint ones, which stays up to a part of the light around.
//! 4. The dark sky of the photograph is not black. It is taken away, and towards it the light fades out softly.
//! 5. The picture gets smaller, and less than one step of noise hides the steps of its 256 numbers.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "a picture has few pixels, and a colour few steps"
)]

use std::f64::consts::{PI, TAU};
use std::process::ExitCode;

use bevy::math::{DMat3, DVec2, DVec3, Vec3};
use image::codecs::jpeg::JpegEncoder;
use image::{ImageError, RgbImage};
use nvbase_digest::Sha256;
use nvengine_sky::GALAXY;
use nvsim_almanac::stars;

/// The file as ESO publishes it.
const SOURCE: &str = "60400c92c54b7c1bd12299c69e83b16e5b6256e7dabacc478c021758ecd28179";
/// The year for which the places of the stars are taken.
const YEAR: i32 = 2009;
/// How high the picture becomes, in pixels. It is twice as wide.
const HEIGHT: usize = 2048;
const QUALITY: u8 = 90;

/// Where the turn is looked for first: the photograph is about so many degrees too far to the right.
const FIRST_TURN: f64 = -2.9;
/// The radius of the disc, in degrees, on which the light around a direction is taken. The middle of that light
/// has no star in it, because a star is narrower.
const STAR: f64 = 0.35;
/// How much of the grain of the faint stars stays, and how far it goes at most, as a part of that light.
const GRAIN: f32 = 0.6;
const MOST: f32 = 0.35;
/// The light of the dark sky in the photograph, and that from which on nothing fades. The dark sky is uneven,
/// so what counts for the fading is the light on a disc with this radius in degrees.
const DARK: f32 = 0.0024;
const FULL: f32 = 0.0075;
const FADE: f64 = 1.5;
/// Jupiter and Venus, by their places in the turned picture: longitude, latitude and radius in degrees. The
/// almanac has them there on 25 November 2008 and on 22 January 2009.
const PLANETS: [[f64; 3]; 2] = [[17.2, -18.0, 1.7], [75.4, -57.8, 2.4]];

/// What has a glare: the planets and the brightest stars, with its radius in degrees.
fn glaring() -> Vec<(DVec3, f64)> {
    let galaxy = DMat3::from_cols_array_2d(&GALAXY).transpose();
    let stars = stars(YEAR).filter_map(|star| {
        let place = galaxy * DVec3::from_array(star.direction);
        // Next to the band the sky is dark, so fainter ones are seen there. In the band everything around is
        // as bright. Antares is in a cloud that shines, and that belongs to the picture.
        let least = match place.z.asin().to_degrees().abs() {
            ..5.0 => return None,
            5.0..30.0 => 1.3,
            _ => 3.0,
        };
        let is = star.magnitude < least && star.name != Some("Antares");
        is.then(|| (place, (1.1 - 0.25 * f64::from(star.magnitude)).max(0.8)))
    });
    let planets = PLANETS.map(|[longitude, latitude, radius]| (unit(longitude, latitude), radius));
    planets.into_iter().chain(stars).collect()
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let [from, to] = &words[..] else {
        eprintln!("Name the photograph and the file to write.");
        return ExitCode::FAILURE;
    };
    match make(from, to) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn make(from: &str, to: &str) -> Result<(), ImageError> {
    let file = std::fs::read(from)?;
    if Sha256::of(&file).to_hex() != SOURCE {
        return Err(std::io::Error::other("This is not the file that the notice names.").into());
    }
    let photograph = Picture::read(&file)?;
    let turn = find_turn(&photograph);
    let sky = Picture::new(HEIGHT, |to| photograph.at(turn * to)).without_glare();
    let around = sky.without_stars();
    let wide = Picture::new(around.height / 2, |to| around.mean(to, FADE, 6));
    let clean = Picture::new(HEIGHT, |to| {
        let (light, around, wide) = (sky.at(to), around.at(to), wide.at(to));
        // A small cloud that is far brighter than the disc around it does not fade. A few faint stars do.
        let part = ((around * 0.4).max(wide).element_sum() / 3.0 - DARK) / (FULL - DARK);
        let part = part.clamp(0.0, 1.0);
        let fade = part * part * (3.0 - 2.0 * part);
        let most = Vec3::splat(MOST);
        let grain = ((light - around) / around * GRAIN).clamp(-most, most);
        (around - DARK).max(Vec3::ZERO) * fade * (1.0 + grain * fade)
    });
    let file = clean.write()?;
    println!(
        "{to}: {} bytes, SHA-256 {}",
        file.len(),
        Sha256::of(&file).to_hex()
    );
    std::fs::write(to, file)?;
    Ok(())
}

/// The whole sky as light. Longitude goes from 180 degrees on the left to -180 on the right, and latitude
/// from the north pole down.
struct Picture {
    height: usize,
    pixels: Vec<Vec3>,
}

impl Picture {
    fn read(file: &[u8]) -> Result<Self, ImageError> {
        let image = image::load_from_memory(file)?.to_rgb8();
        let pixels = image
            .pixels()
            .map(|pixel| Vec3::from_array(pixel.0.map(light)));
        Ok(Self {
            height: image.height() as usize,
            pixels: pixels.collect(),
        })
    }

    /// A picture with this light in every direction. All cores work on it.
    fn new(height: usize, light: impl Fn(DVec3) -> Vec3 + Sync) -> Self {
        let mut pixels = vec![Vec3::ZERO; height * height * 2];
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        let rows = height.div_ceil(cores);
        std::thread::scope(|scope| {
            for (part, pixels) in pixels.chunks_mut(rows * height * 2).enumerate() {
                let light = &light;
                scope.spawn(move || {
                    for (number, pixel) in pixels.iter_mut().enumerate() {
                        let (x, y) = (number % (height * 2), number / (height * 2));
                        let y = y + part * rows;
                        *pixel = light(direction(height, DVec2::new(x as f64, y as f64) + 0.5));
                    }
                });
            }
        });
        Self { height, pixels }
    }

    fn pixel(&self, x: i64, y: i64) -> Vec3 {
        let y = usize::try_from(y).unwrap_or(0).min(self.height - 1);
        let x = usize::try_from(x.rem_euclid(self.height as i64 * 2)).expect("it is not below 0");
        self.pixels[y * self.height * 2 + x]
    }

    /// The light in a direction, between the four pixels around it.
    fn at(&self, to: DVec3) -> Vec3 {
        let place = place(self.height, to) - 0.5;
        let (from, part) = (place.floor(), (place - place.floor()).as_vec2());
        let (x, y) = (from.x as i64, from.y as i64);
        let row = |y| self.pixel(x, y).lerp(self.pixel(x + 1, y), part.x);
        row(y).lerp(row(y + 1), part.y)
    }

    /// The light around each direction without the stars in it, at half of the size.
    fn without_stars(&self) -> Self {
        let middle = Self::new(self.height / 2, |to| self.middle(to, STAR));
        // The edges of the discs are not to be seen.
        Self::new(self.height / 2, |to| middle.mean(to, 0.12, 2))
    }

    /// The light on a disc.
    fn mean(&self, to: DVec3, radius: f64, steps: i32) -> Vec3 {
        let (sum, count) = around(to, radius, steps).fold((Vec3::ZERO, 0.0), |(sum, count), to| {
            (sum + self.at(to), count + 1.0)
        });
        sum / count
    }

    /// The same without what is far brighter or darker than the rest, colour by colour. It is the mean of a
    /// part of the numbers and not the one in their middle, because the dark sky has only a few numbers.
    fn middle(&self, to: DVec3, radius: f64) -> Vec3 {
        let mut parts: [Vec<f32>; 3] = Default::default();
        for to in around(to, radius, 7) {
            let light = self.at(to).to_array();
            for (part, light) in parts.iter_mut().zip(light) {
                part.push(light);
            }
        }
        Vec3::from_array(parts.map(|mut part| {
            part.sort_unstable_by(f32::total_cmp);
            let part = &part[part.len() / 4..part.len() * 3 / 5];
            part.iter().sum::<f32>() / part.len() as f32
        }))
    }

    /// Fills the places of what has a glare with the light around them.
    fn without_glare(&self) -> Self {
        let glaring = glaring().into_iter().map(|(middle, radius)| {
            let ring = around(middle, radius * 1.3, 9)
                .filter(|there| there.angle_between(middle).to_degrees() > radius * 1.1);
            let ring: Vec<_> = ring
                .map(|there| (there, self.middle(there, STAR)))
                .collect();
            (middle, radius, ring)
        });
        let glaring: Vec<_> = glaring.collect();
        Self::new(self.height, |to| {
            let mut light = self.at(to);
            for (middle, radius, ring) in &glaring {
                let far = to.angle_between(*middle).to_degrees() / radius;
                if far < 1.0 {
                    // The light on a ring around it, more of it from the side that is nearer.
                    let (sum, all) = ring.iter().fold((Vec3::ZERO, 0.0), |(sum, all), there| {
                        let near = 1.0 / (0.01 + there.0.distance(to) as f32);
                        (sum + there.1 * near, all + near)
                    });
                    let whole = ((1.0 - far) * 4.0).min(1.0) as f32;
                    light = light.lerp(sum / all, whole);
                }
            }
            light
        })
    }

    fn write(&self) -> Result<Vec<u8>, ImageError> {
        let (width, height) = (self.height as u32 * 2, self.height as u32);
        let image = RgbImage::from_fn(width, height, |x, y| {
            let light = self.pixel(x.into(), y.into()).to_array();
            let noise = [0, 47, 13].map(|by| noise(x + by, y + by * 5));
            image::Rgb([0, 1, 2].map(|colour| byte(light[colour], noise[colour])))
        });
        let mut file = Vec::new();
        image.write_with_encoder(JpegEncoder::new_with_quality(&mut file, QUALITY))?;
        Ok(file)
    }
}

/// How the photograph is turned: from the frame of the galaxy to that of its pixels.
fn find_turn(photograph: &Picture) -> DMat3 {
    let galaxy = DMat3::from_cols_array_2d(&GALAXY).transpose();
    let stars: Vec<(DVec3, f32, Option<&str>)> = stars(YEAR)
        .take_while(|star| star.magnitude < 3.0)
        .map(|star| {
            (
                galaxy * DVec3::from_array(star.direction),
                star.magnitude,
                star.name,
            )
        })
        .collect();
    let mut turn = DMat3::from_rotation_z(FIRST_TURN.to_radians());
    let mut left = Vec::new();
    // First with the brightest few, which nothing around is taken for, and then with more of them.
    for (faintest, radius) in [(1.0, 1.8), (2.0, 1.2), (2.5, 0.8), (3.0, 0.6), (3.0, 0.6)] {
        let stars = stars.iter().filter(|star| star.1 < faintest);
        let pairs: Vec<(DVec3, DVec3)> = stars
            .map(|star| (star.0, brightest(photograph, turn * star.0, radius)))
            .collect();
        for _ in 0..20 {
            // The small turn that brings most of them closest. One that is far off counts for little.
            let (mut weights, mut sum) = (DMat3::ZERO, DVec3::ZERO);
            for (star, found) in &pairs {
                let star = turn * *star;
                let off = star.angle_between(*found).to_degrees() / 0.3;
                let weight = 1.0 / (1.0 + off.powi(4));
                let along = DMat3::from_cols(star * star.x, star * star.y, star * star.z);
                weights += (DMat3::IDENTITY - along) * weight;
                sum += star.cross(*found) * weight;
            }
            let more = weights.inverse() * sum;
            turn = DMat3::from_axis_angle(more.normalize_or(DVec3::Z), more.length()) * turn;
        }
        left = pairs
            .iter()
            .map(|(star, found)| (turn * *star).angle_between(*found).to_degrees())
            .collect();
    }
    for ((_, magnitude, name), left) in stars.iter().zip(&left) {
        if let Some(name) = name.filter(|_| *magnitude < 1.3) {
            println!("{name:16} {left:.2} degrees off");
        }
    }
    left.sort_by(f64::total_cmp);
    let turned = ((turn.x_axis.x + turn.y_axis.y + turn.z_axis.z - 1.0) / 2.0).acos();
    println!(
        "The photograph is turned by {:.2} degrees. {} stars are then {:.2} degrees off (the middle one).",
        turned.to_degrees(),
        left.len(),
        left[left.len() / 2]
    );
    turn
}

/// The middle of the brightest spot around a direction.
fn brightest(picture: &Picture, to: DVec3, radius: f64) -> DVec3 {
    let light = |to: DVec3| {
        around(to, 0.09, 1)
            .map(|to| picture.at(to).element_sum())
            .sum::<f32>()
    };
    let spot = around(to, radius, (radius / 0.06) as i32)
        .max_by(|one, other| light(*one).total_cmp(&light(*other)))
        .expect("there is one");
    let edge = picture.middle(spot, STAR).element_sum();
    let sum = around(spot, 0.3, 6)
        .map(|to| to * f64::from((picture.at(to).element_sum() - edge).max(0.0)));
    sum.sum::<DVec3>().normalize_or(spot)
}

/// Directions on a disc with this radius in degrees: so many steps from its middle to its edge.
fn around(to: DVec3, radius: f64, steps: i32) -> impl Iterator<Item = DVec3> + Clone {
    let (right, up) = to.any_orthonormal_pair();
    let step = radius.to_radians() / f64::from(steps);
    let all = (-steps..=steps).flat_map(move |x| (-steps..=steps).map(move |y| (x, y)));
    all.filter(move |(x, y)| x * x + y * y <= steps * steps)
        .map(move |(x, y)| (to + (right * f64::from(x) + up * f64::from(y)) * step).normalize())
}

fn unit(longitude: f64, latitude: f64) -> DVec3 {
    let (longitude, latitude) = (longitude.to_radians(), latitude.to_radians());
    DVec3::new(
        longitude.cos() * latitude.cos(),
        longitude.sin() * latitude.cos(),
        latitude.sin(),
    )
}

fn direction(height: usize, place: DVec2) -> DVec3 {
    let height = height as f64;
    let longitude = (0.5 - place.x / (2.0 * height)) * TAU;
    let latitude = (0.5 - place.y / height) * PI;
    unit(longitude.to_degrees(), latitude.to_degrees())
}

fn place(height: usize, to: DVec3) -> DVec2 {
    let height = height as f64;
    let longitude = to.y.atan2(to.x) / TAU;
    DVec2::new(
        (0.5 - longitude) * 2.0 * height,
        (0.5 - to.z.clamp(-1.0, 1.0).asin() / PI) * height,
    )
}

/// The light of a number of the file.
fn light(byte: u8) -> f32 {
    let part = f32::from(byte) / 255.0;
    if part <= 0.040_45 {
        part / 12.92
    } else {
        ((part + 0.055) / 1.055).powf(2.4)
    }
}

/// The number for that light: the one below it or the one above it, as the noise from 0 to 1 says.
fn byte(light: f32, noise: f32) -> u8 {
    let light = light.clamp(0.0, 1.0);
    let part = if light <= 0.003_130_8 {
        light * 12.92
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    };
    (part * 255.0 + noise) as u8
}

/// A number from 0 to 1 that is another one in the pixels around.
fn noise(x: u32, y: u32) -> f32 {
    (52.982_918_9 * (0.067_110_56 * f64::from(x) + 0.005_837_15 * f64::from(y)).fract()).fract()
        as f32
}
