// SPDX-License-Identifier: GPL-3.0-only

//! Eyes: a ball with a cornea that stands out, a picture of the iris and the white of it by code, and the lashes.

use super::body::Human;
use super::maths::{Chance, V3, add, long, mix, mix3, noise, rough, smooth, sub, times, unit};
use super::mesh::{Source, normals};
use super::sheet::{byte, image, rows};
use crate::kit::{Material, Part, State, Surface, sine_and_cosine};
use nvdev_materials::nvdata_dds::Image;

/// The colours of eyes: the piece, and the iris at its edge and at the pupil.
pub const COLOURS: [(&str, V3, V3); 4] = [
    ("eyes_brown", [0.130, 0.075, 0.042], [0.260, 0.150, 0.075]),
    ("eyes_blue", [0.165, 0.200, 0.235], [0.345, 0.385, 0.395]),
    ("eyes_green", [0.150, 0.180, 0.115], [0.320, 0.290, 0.160]),
    ("eyes_grey", [0.190, 0.205, 0.210], [0.370, 0.375, 0.355]),
];

/// Around the ball, and from the front to behind the lids.
const SIDES: u8 = 20;
const RINGS: u8 = 10;
/// How much of the picture's half the iris takes.
const IRIS: f32 = 0.49;

/// The ball of an eye: `helper-l-eye` or `helper-r-eye`.
pub fn ball(source: &Source, human: &Human, name: &str) -> Part {
    let points = source.points_of(name);
    let middle = source.middle(&human.at, name);
    let radius = points
        .iter()
        .map(|point| long(sub(human.at[*point as usize], middle)))
        .fold(0.0, f32::max);
    let mut part = Part::new(Surface::new(Material::Glass, State::Kept));
    for ring in 0..=RINGS {
        // Closer rings at the front, where the cornea is. The last one is behind the lids.
        let share = f32::from(ring) / f32::from(RINGS);
        let [sine, cosine] = sine_and_cosine(share * mix(0.75, 1.0, share) * 1.85);
        // The cornea is a smaller ball in the front of the large one.
        let out = radius
            * (1.0 + 0.075 * smooth(IRIS * 1.15, 0.0, sine) * f32::from(u8::from(cosine > 0.0)));
        for side in 0..SIDES {
            let [y, x] =
                sine_and_cosine(f32::from(side) / f32::from(SIDES) * std::f32::consts::TAU);
            let way = [x * sine, y * sine, -cosine];
            part.at.push(add(middle, times(way, out)));
            part.normals.push(way);
            // From the front the picture is seen as it is painted.
            part.uv.push([0.5 - way[0] * 0.5, 0.5 - way[1] * 0.5]);
            // The upper lid and the lashes throw a shade on the ball.
            let shade = 1.0
                - 0.66 * smooth(0.02, 0.52, y * sine)
                - 0.18 * smooth(0.25, 0.75, (x * sine).abs());
            let shade = byte(shade.max(0.12));
            part.tint.push([shade, shade, shade, 255]);
        }
    }
    let number = |ring: u8, side: u8| u32::from(ring) * u32::from(SIDES) + u32::from(side % SIDES);
    for ring in 0..RINGS {
        for side in 0..SIDES {
            let [a, b, c, d] = [
                number(ring, side),
                number(ring + 1, side),
                number(ring + 1, side + 1),
                number(ring, side + 1),
            ];
            part.triangles.push([a, c, b]);
            if ring > 0 {
                part.triangles.push([a, d, c]);
            }
        }
    }
    part
}

/// The lashes of an eye. They hang on two bands of the model, which begin at the edges of the lids.
pub fn lashes(source: &Source, human: &Human, side: &str) -> Part {
    let mut part = Part::new(Surface::new(Material::Wool, State::Kept));
    let eye = source.middle(&human.at, &format!("helper-{side}-eye"));
    for band in ["1", "2"] {
        let name = format!("helper-{side}-eyelashes-{band}");
        let faces = source.group(&name);
        let points = source.points_of(&name);
        let looks = normals(&human.at, faces);
        let far = |point: u32| long(sub(human.at[point as usize], eye));
        let near = points.iter().map(|p| far(*p)).fold(f32::MAX, f32::min);
        let most = points.iter().map(|p| far(*p)).fold(0.0, f32::max);
        let first = u32::try_from(part.at.len()).unwrap_or(0);
        for point in &points {
            let at = human.at[*point as usize];
            part.at.push(at);
            part.normals.push(unit(looks[*point as usize]));
            // Along the lid to the right, and from the root at the bottom to the tip at the top.
            let along = (at[0] - eye[0]) / 0.03 + 0.5;
            let tip = (far(*point) - near) / (most - near).max(1e-6);
            part.uv.push([along, 1.0 - tip]);
        }
        let number = |point: u32| {
            let found = points.binary_search(&point).unwrap_or(0);
            first + u32::try_from(found).unwrap_or(0)
        };
        for face in faces {
            let [a, b, c, d] = face.map(|[point, _]| number(point));
            part.triangles.extend([[a, b, c], [a, c, d]]);
        }
    }
    part
}

fn place(n: usize, size: usize) -> f32 {
    #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
    let share = (n as f32 + 0.5) / size as f32;
    share * 2.0 - 1.0
}

/// The picture of an eye: the white with its veins, the iris with its fibres, and the pupil.
pub fn iris(size: usize, edge: V3, inner: V3) -> Image {
    let pixels = rows(size, |row| {
        let y = place(row, size);
        (0..size)
            .map(|column| {
                let x = place(column, size);
                let far = (x * x + y * y).sqrt();
                let way = [x / far.max(1e-4), y / far.max(1e-4)];
                // The white is not white: a little yellow, red at the corners, with veins that come in from there.
                let bend = 0.10 * rough([x * 5.0, y * 5.0, 3.0], 3, 201);
                let vein = smooth(
                    0.035,
                    0.0,
                    rough([x * 2.2 + bend, y * 7.0, 1.0], 3, 202).abs(),
                ) * smooth(0.52, 0.95, x.abs());
                let white = [0.660, 0.630, 0.595]
                    .map(|n: f32| n * (1.0 + 0.03 * noise([x * 9.0, y * 9.0, 2.0], 203)));
                let white = mix3(
                    white,
                    [0.70, 0.42, 0.38],
                    0.55 * smooth(0.55, 1.05, x.abs()) * smooth(0.7, 0.2, y.abs()),
                );
                let white = mix3(white, [0.62, 0.22, 0.19], vein * 0.5);
                // The iris: fibres that run to the pupil, a dark ring at its edge.
                let deep = far / IRIS;
                let fibre = rough([way[0] * 17.0, way[1] * 17.0, deep * 1.3], 3, 204);
                let coarse = rough([way[0] * 6.0, way[1] * 6.0, deep * 2.2], 2, 205);
                let colour = mix3(inner, edge, smooth(0.35, 0.85, deep + 0.18 * coarse));
                let colour = colour.map(|n| n * (1.0 + 0.42 * fibre));
                let colour = mix3(colour, times(edge, 0.30), smooth(0.80, 1.0, deep));
                let ruff = smooth(0.52, 0.44, deep + 0.05 * fibre) * smooth(0.30, 0.38, deep);
                let colour = mix3(colour, times(inner, 1.35), ruff * 0.35);
                let colour = mix3(colour, [0.012, 0.010, 0.010], smooth(0.36, 0.325, deep));
                let all = mix3(colour, white, smooth(0.965, 1.05, deep));
                [byte(all[0]), byte(all[1]), byte(all[2]), 255]
            })
            .collect::<Vec<_>>()
    });
    image(size, &pixels.concat())
}

/// The picture of lashes: single hairs that bend, thick at the root below and thin at the tip above.
pub fn lash_picture(size: usize) -> Image {
    let mut solid = vec![0.0_f32; size * size];
    let mut chance = Chance::new(301);
    let hairs = 46_u8;
    for hair in 0..hairs {
        let root = (f32::from(hair) + chance.between(0.1, 0.9)) / f32::from(hairs);
        let (long, lean) = (
            chance.between(0.62, 1.0),
            (root - 0.5) * 0.16 + chance.between(-0.03, 0.03),
        );
        for row in 0..size {
            let up = 1.0 - f32::midpoint(place(row, size), 1.0);
            if up > long {
                continue;
            }
            let share = up / long;
            let at = root + lean * share * share;
            let wide = mix(0.0085, 0.0018, share);
            for column in 0..size {
                let x = f32::midpoint(place(column, size), 1.0);
                let much = smooth(wide, wide * 0.35, (x - at).abs());
                let one = &mut solid[row * size + column];
                *one = one.max(much);
            }
        }
    }
    let pixels: Vec<[u8; 4]> = solid.iter().map(|one| [30, 22, 18, byte(*one)]).collect();
    image(size, &pixels)
}
