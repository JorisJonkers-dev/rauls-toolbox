// SPDX-License-Identifier: GPL-3.0-only

//! A picture that is painted on a shape: for each pixel the place on the shape that it covers is worked out, and a brush
//! that knows only that place says the colour, the height and the shine there. So nothing has a seam where the picture has
//! one, and the bumps are as deep as they are in metres.

use super::maths::{V3, cross, dot, long, mix, sub, times, unit};
use crate::kit::Part;
use nvdev_materials::nvdata_dds::{
    EncodeOptions, Filter, Format, Image, Quality, encode_with_threads,
};

/// What each point of the shape knows besides its place.
pub type Marks = [f32; 9];

/// A place on the shape.
#[derive(Debug, Clone, Copy)]
pub struct Spot {
    /// Where it is, in metres.
    pub at: V3,
    /// Where it faces.
    pub faces: V3,
    /// What the points around it know.
    pub marks: Marks,
}

/// What is painted at a place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    /// Red, green and blue as a screen has them, from 0 to 1.
    pub colour: V3,
    /// How far it stands out, in metres.
    pub height: f32,
    /// How strongly it shines, from 0 to 1.
    pub shine: f32,
}

/// What a pixel covers: a place, and how far one goes on the shape with a pixel to the right and one down.
#[derive(Clone, Copy)]
struct Covered {
    spot: Spot,
    right: f32,
    down: f32,
}

/// The pixels of a sheet with what they cover.
pub struct Sheet {
    size: usize,
    pixels: Vec<Option<Covered>>,
}

/// The colours, and the bumps with the shine in the alpha.
#[derive(Debug, Clone)]
pub struct Painted {
    pub colour: Image,
    pub bumps: Image,
}

/// So many threads paint at once.
pub fn hands() -> usize {
    std::thread::available_parallelism()
        .map_or(1, usize::from)
        .min(8)
}

/// Does something for each row of a picture on several threads.
pub fn rows<T: Send>(count: usize, each: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let hands = hands().min(count.max(1));
    let mut all: Vec<(usize, T)> = std::thread::scope(|scope| {
        let each = &each;
        let threads: Vec<_> = (0..hands)
            .map(|first| {
                scope.spawn(move || {
                    let mine = (first..count).step_by(hands);
                    mine.map(|row| (row, each(row))).collect::<Vec<_>>()
                })
            })
            .collect();
        let done = threads.into_iter().flat_map(|thread| {
            thread
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
        });
        done.collect()
    });
    all.sort_by_key(|(row, _)| *row);
    all.into_iter().map(|(_, one)| one).collect()
}

#[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
fn number(n: usize) -> f32 {
    n as f32
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "held between the ends of the picture"
)]
fn within(n: f32, size: usize) -> usize {
    n.clamp(0.0, number(size)) as usize
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "held between 0 and 255"
)]
pub fn byte(n: f32) -> u8 {
    (n * 255.0 + 0.5).clamp(0.0, 255.0) as u8
}

impl Sheet {
    /// A square picture for these parts, whose points know this.
    pub fn new(size: usize, parts: &[(&Part, &[Marks])]) -> Self {
        let mut pixels = vec![None; size * size];
        for (part, marks) in parts {
            for corners in &part.triangles {
                cover(&mut pixels, size, part, marks, corners.map(|n| n as usize));
            }
        }
        Self { size, pixels }
    }

    /// Paints every pixel.
    pub fn paint(&self, brush: impl Fn(&Spot) -> Paint + Sync) -> Painted {
        let size = self.size;
        let painted: Vec<Option<Paint>> = rows(size, |row| {
            let row = &self.pixels[row * size..][..size];
            row.iter()
                .map(|one| one.map(|one| brush(&one.spot)))
                .collect::<Vec<_>>()
        })
        .into_iter()
        .flatten()
        .collect();
        let at = |x: usize, y: usize| painted[y * size + x];
        let lines = rows(size, |y| {
            (0..size)
                .map(|x| {
                    let here = at(x, y)?;
                    let covered = self.pixels[y * size + x]?;
                    // How much higher the next pixel is than the one before, for each metre between them.
                    let slope = |before: Option<Paint>, next: Option<Paint>, metres: f32| {
                        let (low, one) = before.map_or((here.height, 0.0), |p| (p.height, 1.0));
                        let (high, two) = next.map_or((here.height, 0.0), |p| (p.height, 1.0));
                        (high - low) / ((one + two) * metres).max(1e-6)
                    };
                    let next = |n: usize| (n + 1 < size).then_some(n + 1);
                    let right = slope(
                        x.checked_sub(1).and_then(|x| at(x, y)),
                        next(x).and_then(|x| at(x, y)),
                        covered.right,
                    );
                    let down = slope(
                        y.checked_sub(1).and_then(|y| at(x, y)),
                        next(y).and_then(|y| at(x, y)),
                        covered.down,
                    );
                    let faces = unit([-right, -down, 1.0]);
                    let colour = here.colour.map(byte);
                    let bumps = faces.map(|n| byte(n * 0.5 + 0.5));
                    Some((
                        [colour[0], colour[1], colour[2], 255],
                        [bumps[0], bumps[1], bumps[2], byte(here.shine)],
                    ))
                })
                .collect::<Vec<_>>()
        });
        let mut all: Vec<_> = lines.into_iter().flatten().collect();
        spread(&mut all, size);
        let none = ([128, 100, 86, 255], [128, 128, 255, 60]);
        let (colour, bumps): (Vec<[u8; 4]>, Vec<[u8; 4]>) =
            all.into_iter().map(|one| one.unwrap_or(none)).unzip();
        Painted {
            colour: image(size, &colour),
            bumps: image(size, &bumps),
        }
    }

    /// The colours alone, for places that are covered, and nothing elsewhere.
    pub fn colours(&self, brush: impl Fn(&Spot) -> V3 + Sync) -> Vec<V3> {
        let size = self.size;
        let lines = rows(size, |row| {
            let row = &self.pixels[row * size..][..size];
            row.iter()
                .map(|one| one.map(|one| brush(&one.spot)))
                .collect::<Vec<_>>()
        });
        let mut all: Vec<_> = lines.into_iter().flatten().collect();
        spread(&mut all, size);
        all.into_iter().map(Option::unwrap_or_default).collect()
    }
}

/// A picture of these pixels.
pub fn image(size: usize, pixels: &[[u8; 4]]) -> Image {
    let side = u32::try_from(size).unwrap_or(0);
    let bytes = pixels.as_flattened().to_vec();
    Image::new(side, side, bytes).expect("a square has as many pixels as it was painted with")
}

/// The pixels beside what is covered get the colour of their neighbours, so that a smaller picture has no dark edge.
fn spread<T: Copy>(pixels: &mut [Option<T>], size: usize) {
    for _ in 0..size / 48 + 2 {
        let before = pixels.to_vec();
        for (number, pixel) in pixels.iter_mut().enumerate() {
            if pixel.is_some() {
                continue;
            }
            let (x, y) = (number % size, number / size);
            let near = [
                (x > 0).then(|| number - 1),
                (x + 1 < size).then(|| number + 1),
                (y > 0).then(|| number.saturating_sub(size)),
                (y + 1 < size).then(|| number + size),
            ];
            *pixel = near.into_iter().flatten().find_map(|other| before[other]);
        }
    }
}

fn cover(
    pixels: &mut [Option<Covered>],
    size: usize,
    part: &Part,
    marks: &[Marks],
    corners: [usize; 3],
) {
    let places = corners.map(|n| part.uv[n].map(|n| n * number(size)));
    let [a, b, c] = places;
    let [one, two] = [b, c].map(|p| [p[0] - a[0], p[1] - a[1]]);
    let twice = one[0] * two[1] - one[1] * two[0];
    if twice.abs() < 1e-9 {
        return;
    }
    let points = corners.map(|n| part.at[n]);
    let [along, up] = [sub(points[1], points[0]), sub(points[2], points[0])];
    // How far one goes on the shape with a pixel to the right, and with one down.
    let way = |x: f32, y: f32| {
        let (s, t) = (
            (x * two[1] - y * two[0]) / twice,
            (one[0] * y - one[1] * x) / twice,
        );
        long([0, 1, 2].map(|n| along[n] * s + up[n] * t))
    };
    let (right, down) = (way(1.0, 0.0), way(0.0, 1.0));
    let least = |n: usize| places.iter().map(|p| p[n]).fold(f32::MAX, f32::min);
    let most = |n: usize| places.iter().map(|p| p[n]).fold(f32::MIN, f32::max);
    for y in within(least(1).floor(), size)..within(most(1).ceil() + 1.0, size) {
        for x in within(least(0).floor(), size)..within(most(0).ceil() + 1.0, size) {
            let here = [number(x) + 0.5 - a[0], number(y) + 0.5 - a[1]];
            let s = (here[0] * two[1] - here[1] * two[0]) / twice;
            let t = (one[0] * here[1] - one[1] * here[0]) / twice;
            if s < -1e-4 || t < -1e-4 || s + t > 1.0002 {
                continue;
            }
            let share = [1.0 - s - t, s, t];
            let of = |value: &dyn Fn(usize) -> f32| -> f32 {
                (0..3).map(|n| share[n] * value(corners[n])).sum()
            };
            let spot = Spot {
                at: [0, 1, 2].map(|k| of(&|n| part.at[n][k])),
                faces: unit([0, 1, 2].map(|k| of(&|n| part.normals[n][k]))),
                marks: std::array::from_fn(|k| of(&|n| marks[n][k])),
            };
            pixels[y * size + x] = Some(Covered { spot, right, down });
        }
    }
}

/// How hollow the shape is at each of these points: above 0 in a fold, below 0 on a ridge. Wide says how many times the
/// neighbours of the neighbours count.
pub fn hollows(at: &[V3], normals: &[V3], around: &[Vec<u32>], wide: usize) -> Vec<f32> {
    let mut all: Vec<f32> = around
        .iter()
        .enumerate()
        .map(|(point, near)| {
            let mut sum = 0.0;
            for other in near {
                let way = sub(at[*other as usize], at[point]);
                sum += dot(unit(way), normals[point]);
            }
            sum / number(near.len().max(1))
        })
        .collect();
    for _ in 0..wide {
        let before = all.clone();
        for (point, near) in around
            .iter()
            .enumerate()
            .filter(|(_, near)| !near.is_empty())
        {
            let sum: f32 = near.iter().map(|other| before[*other as usize]).sum();
            all[point] = mix(before[point], sum / number(near.len()), 0.6);
        }
    }
    all
}

/// The file of a picture with all its smaller sizes.
pub fn file(image: &Image, alpha: bool) -> Vec<u8> {
    let options = EncodeOptions {
        format: if alpha { Format::Bc3 } else { Format::Bc1 },
        mips: true,
        filter: Filter::Box,
        quality: Quality::Normal,
    };
    encode_with_threads(image, &options, hands()).expect("a sheet has a size that a file can have")
}

/// The two directions of a picture on a shape at each point, for a file with bumps: to the right, and down.
pub fn directions(part: &Part) -> [Vec<V3>; 2] {
    let mut all = [vec![[0.0; 3]; part.at.len()], vec![[0.0; 3]; part.at.len()]];
    for corners in &part.triangles {
        let [a, b, c] = corners.map(|n| n as usize);
        let [one, two] = [b, c].map(|n| sub(part.at[n], part.at[a]));
        let [p, q] = [b, c].map(|n| [part.uv[n][0] - part.uv[a][0], part.uv[n][1] - part.uv[a][1]]);
        let twice = p[0] * q[1] - p[1] * q[0];
        if twice.abs() < 1e-14 {
            continue;
        }
        let much = long(cross(one, two)) / twice;
        let right = times(
            unit(times(sub(times(one, q[1]), times(two, p[1])), much)),
            much.abs(),
        );
        let down = times(
            unit(times(sub(times(two, p[0]), times(one, q[0])), much)),
            much.abs(),
        );
        for n in [a, b, c] {
            all[0][n] = super::maths::add(all[0][n], right);
            all[1][n] = super::maths::add(all[1][n], down);
        }
    }
    let [right, down] = &mut all;
    for (n, normal) in part.normals.iter().enumerate() {
        for way in [&mut right[n], &mut down[n]] {
            *way = unit(super::maths::plus(*way, *normal, -dot(*way, *normal)));
        }
    }
    all
}
