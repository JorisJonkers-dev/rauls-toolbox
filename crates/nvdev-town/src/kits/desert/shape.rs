// SPDX-License-Identifier: GPL-3.0-only

//! What this kit needs beside the tools of [`Part`]: dice, stones without a seam, leaves, and columns with ribs.

use std::f32::consts::TAU;

use super::cactus::SMOOTH;
use crate::kit::{Part, sine_and_cosine};
use crate::map::noise::{chance, hills, smooth};
use crate::write::Turn;

pub(super) type Point = [f32; 3];

/// What is seen of a piece from near and from afar.
#[derive(Default)]
pub(super) struct Seen {
    pub(super) near: Vec<Part>,
    pub(super) far: Vec<Part>,
    pub(super) solid: Vec<crate::kit::Solid>,
}

pub(super) fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn less(a: Point, b: Point) -> Point {
    [0, 1, 2].map(|n| a[n] - b[n])
}

/// The first and so many times the second.
pub(super) fn plus(a: Point, b: Point, times: f32) -> Point {
    [0, 1, 2].map(|n| a[n] + b[n] * times)
}

pub(super) fn mix(a: Point, b: Point, part: f32) -> Point {
    [0, 1, 2].map(|n| a[n] + (b[n] - a[n]) * part)
}

pub(super) fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(super) fn long(a: Point) -> f32 {
    dot(a, a).sqrt()
}

/// The same direction, one long. A direction without a length points up.
pub(super) fn unit(a: Point) -> Point {
    let far = long(a);
    if far < 1e-9 {
        [0.0, 1.0, 0.0]
    } else {
        a.map(|n| n / far)
    }
}

/// Two directions at right angles to one and to each other.
pub(super) fn beside(way: Point) -> [Point; 2] {
    let up = if way[1].abs() > 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let side = unit(cross(up, way));
    [side, cross(way, side)]
}

/// The same for the axis of a column that stands nearly upright: they turn as little as it does, so its ribs stay in line.
pub(super) fn upright(axis: Point) -> [Point; 2] {
    let east = plus([1.0, 0.0, 0.0], axis, -axis[0]);
    let side = unit(east);
    [side, cross(axis, side)]
}

/// The direction that leaves `way` by an angle, turned so far about it.
pub(super) fn off(way: Point, angle: f32, around: f32) -> Point {
    let [side, other] = beside(way);
    let [sine, cosine] = sine_and_cosine(angle);
    let [b, a] = sine_and_cosine(around);
    plus(
        plus(way.map(|n| n * cosine), side, sine * a),
        other,
        sine * b,
    )
}

/// The tint of something solid.
pub(super) fn tone(colour: [f32; 3]) -> [u8; 4] {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "each part is from 0 to 1"
    )]
    let [red, green, blue] = colour.map(|part| (part.clamp(0.0, 1.0) * 255.0).round() as u8);
    [red, green, blue, 255]
}

pub(super) fn lit(colour: [f32; 3], light: f32) -> [f32; 3] {
    colour.map(|part| part * light)
}

/// Numbers by chance, which are the same for the same seed.
#[derive(Debug, Clone)]
pub(super) struct Dice {
    seed: u32,
    thrown: i32,
}

impl Dice {
    pub(super) const fn new(seed: u32) -> Self {
        Self { seed, thrown: 0 }
    }

    /// From 0 to 1.
    pub(super) fn part(&mut self) -> f32 {
        self.thrown += 1;
        chance(self.thrown, 78, self.seed)
    }

    pub(super) fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.part()
    }

    /// Up to this much to either side.
    pub(super) fn about(&mut self, most: f32) -> f32 {
        self.between(-most, most)
    }

    /// Whether something happens that does so in this part of all cases.
    pub(super) fn is(&mut self, part: f32) -> bool {
        self.part() < part
    }

    pub(super) fn way(&mut self) -> Point {
        let up = self.about(1.0);
        let flat = (1.0 - up * up).max(0.0).sqrt();
        let [sine, cosine] = sine_and_cosine(self.between(0.0, TAU));
        [cosine * flat, up, sine * flat]
    }
}

/// Gives every point from this one on a tint, by its place and by where it faces there.
pub(super) fn paint(part: &mut Part, first: usize, tint: impl Fn(Point, Point) -> [f32; 3]) {
    part.tint.resize(first, [255; 4]);
    let points = part.at[first..].iter().zip(&part.normals[first..]);
    let tints: Vec<_> = points
        .map(|(at, normal)| tone(tint(*at, *normal)))
        .collect();
    part.tint.extend(tints);
}

/// The form of a stone: planes that broke it out of a larger one, with edges that the weather made round.
#[derive(Debug, Clone)]
pub(super) struct Stone {
    /// Where each plane faces, and how far it is from the middle.
    planes: Vec<(Point, f32)>,
    /// How often a number is squared: the more, the sharper are the edges.
    sharp: u8,
    half: Point,
    /// How far the noise pushes the surface, as a part of its size.
    rough: f32,
    seed: u32,
}

impl Stone {
    pub(super) fn new(half: Point, sharp: u8, rough: f32, dice: &mut Dice) -> Self {
        let sides = [
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
        ];
        let mut planes: Vec<(Point, f32)> = sides
            .into_iter()
            .map(|side| {
                let lean = plus(side, dice.way(), 0.26);
                (unit(lean), dice.between(0.84, 1.06))
            })
            .collect();
        planes.extend((0..5).map(|_| (dice.way(), dice.between(0.92, 1.22))));
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is from 0 to 9000"
        )]
        let seed = (dice.part() * 9000.0) as u32;
        Self {
            planes,
            sharp,
            half,
            rough,
            seed,
        }
    }

    /// Its surface in a direction from its middle.
    fn at(&self, way: Point) -> Point {
        let mut sum = 0.0_f32;
        for (faces, far) in &self.planes {
            let mut part = (dot(way, *faces) / far).max(0.0);
            for _ in 0..self.sharp {
                part *= part;
            }
            sum += part;
        }
        for _ in 0..self.sharp {
            sum = sum.sqrt();
        }
        let far = 1.0 / sum.max(1e-3);
        let small = self.half[0].min(self.half[1]).min(self.half[2]);
        let at = [0, 1, 2].map(|n| way[n] * far * self.half[n]);
        let place = at.map(|n| n / small);
        let bumps = hills(
            [
                place[0] * 0.9 + place[1] * 0.7,
                place[2] * 0.9 - place[1] * 0.5,
            ],
            3,
            self.seed,
        ) + hills(
            [place[2] * 0.8 + 31.0, place[1] * 1.1 + place[0] * 0.4],
            3,
            self.seed + 7,
        );
        plus(at, way, self.rough * small * (bumps - 1.0))
    }
}

impl Seen {
    pub(super) fn near(&mut self, part: Part) -> &mut Part {
        self.near.push(part);
        self.near.last_mut().expect("one was added")
    }
}

/// Adds a stone, with so many cells along each side of the cube that it is made of. What is deeper than `floor` is left out.
pub(super) fn stone(
    part: &mut Part,
    form: &Stone,
    middle: Point,
    turn: &Turn,
    cells: u8,
    floor: f32,
) {
    for side in 0..6_usize {
        let (axis, sign) = (side / 2, if side % 2 == 0 { 1.0 } else { -1.0 });
        let [one, two] = [(axis + 1) % 3, (axis + 2) % 3];
        let way = |a: f32, b: f32| {
            let mut way = [0.0; 3];
            way[axis] = sign;
            // Cells that are nearly as large at the corners as in the middle.
            way[one] = a * (1.25 - 0.25 * a * a);
            way[two] = b * (1.25 - 0.25 * b * b);
            form.at(unit(way))
        };
        // Along the picture the beds of the rock lie level.
        let [right, up] = match axis {
            0 => [[0.0, 0.0, -sign], [0.0, 1.0, 0.0]],
            1 => [[1.0, 0.0, 0.0], [0.0, 0.0, -sign]],
            _ => [[sign, 0.0, 0.0], [0.0, 1.0, 0.0]],
        };
        let first = part.at.len();
        let place = |n: u8| f32::from(n) / f32::from(cells) * 2.0 - 1.0;
        for n in 0..=cells {
            for m in 0..=cells {
                let [a, b] = [place(m), place(n)];
                let at = way(a, b);
                let along = less(way(a + 0.09, b), way(a - 0.09, b));
                let across = less(way(a, b + 0.09), way(a, b - 0.09));
                let normal = unit(cross(along, across).map(|n| n * sign));
                part.at.push(plus(middle, turn.of(at), 1.0));
                part.normals.push(turn.of(normal));
                let start = middle[0] * 1.7 + middle[2] * 2.3 + f32::from(cells);
                part.uv.push(
                    part.surface
                        .uv(dot(at, right) + start, middle[1] - dot(at, up)),
                );
            }
        }
        let row = usize::from(cells) + 1;
        for n in 0..usize::from(cells) {
            for m in 0..usize::from(cells) {
                let low = first + n * row + m;
                let four = [low, low + 1, low + row + 1, low + row];
                let four = if sign > 0.0 {
                    four
                } else {
                    [four[0], four[3], four[2], four[1]]
                };
                for three in [[four[0], four[1], four[2]], [four[0], four[2], four[3]]] {
                    if three.iter().any(|n| part.at[*n][1] > floor) {
                        part.triangles.push(three.map(number));
                    }
                }
            }
        }
    }
}

#[allow(clippy::cast_possible_truncation, reason = "a piece is small")]
pub(super) const fn number(n: usize) -> u32 {
    n as u32
}

/// Takes out the points that no triangle has, from this one on.
pub(super) fn tidy(part: &mut Part) {
    let mut now = vec![u32::MAX; part.at.len()];
    let mut kept = Vec::new();
    for n in part.triangles.iter_mut().flatten() {
        let old = *n as usize;
        if now[old] == u32::MAX {
            now[old] = number(kept.len());
            kept.push(old);
        }
        *n = now[old];
    }
    let tinted = !part.tint.is_empty();
    part.at = kept.iter().map(|n| part.at[*n]).collect();
    part.normals = kept.iter().map(|n| part.normals[*n]).collect();
    part.uv = kept.iter().map(|n| part.uv[*n]).collect();
    if tinted {
        part.tint = kept.iter().map(|n| part.tint[*n]).collect();
    }
}

/// Adds a leaf or a spine: one triangle from its foot to its tip, which is seen from both sides. It takes the light from where
/// `faces` points, as the whole plant does.
pub(super) fn leaf(
    part: &mut Part,
    [foot, tip]: [Point; 2],
    wide: f32,
    faces: Point,
    [low, high]: [[f32; 3]; 2],
) {
    let way = less(tip, foot);
    let mut side = cross(way, faces);
    if long(side) < 1e-6 {
        side = beside(unit(way))[0];
    }
    let side = unit(side);
    let first = number(part.at.len());
    let faces = unit(faces);
    for (at, tint, uv) in [
        (plus(foot, side, 0.5 * wide), low, [0.2, 0.3]),
        (plus(foot, side, -0.5 * wide), low, [0.24, 0.3]),
        (tip, high, [0.22, 0.42]),
    ] {
        part.at.push(at);
        part.normals.push(faces);
        part.uv.push([uv[0] + foot[0], uv[1] + foot[2]]);
        part.tint.push(tone(tint));
    }
    part.triangles.push([first, first + 2, first + 1]);
}

/// Adds a leaf that is widest in its middle: two triangles.
pub(super) fn blade(
    part: &mut Part,
    [foot, tip]: [Point; 2],
    wide: f32,
    faces: Point,
    colour: [f32; 3],
) {
    let way = less(tip, foot);
    let mut side = cross(way, faces);
    if long(side) < 1e-6 {
        side = beside(unit(way))[0];
    }
    let side = unit(side);
    let middle = mix(foot, tip, 0.45);
    let first = number(part.at.len());
    for at in [
        foot,
        plus(middle, side, 0.5 * wide),
        tip,
        plus(middle, side, -0.5 * wide),
    ] {
        part.at.push(at);
        part.normals.push(unit(faces));
        part.uv.push([at[0] + at[1], at[2] + 0.5 * at[1]]);
        part.tint.push(tone(colour));
    }
    part.triangles
        .extend([[first, first + 1, first + 2], [first, first + 2, first + 3]]);
}

/// Adds a round stem through these points with their radii, in these colours at its foot and at its end.
pub(super) fn stem(part: &mut Part, path: &[(Point, f32)], sides: u32, colours: [[f32; 3]; 2]) {
    let first = part.at.len();
    part.tint.resize(first, [255; 4]);
    part.tube(path, sides);
    let [foot, end] = [path[0].0, path[path.len() - 1].0];
    let all = dot(less(end, foot), less(end, foot)).max(1e-9);
    paint(part, first, |at, _| {
        let along = (dot(less(at, foot), less(end, foot)) / all).clamp(0.0, 1.0);
        [0, 1, 2].map(|n| colours[0][n] + (colours[1][n] - colours[0][n]) * along)
    });
}

/// Adds a column with ribs along it: the skin of a cactus. Each point of the path has the radius over the ribs.
pub(super) fn ribbed(
    part: &mut Part,
    path: &[(Point, f32)],
    ribs: u8,
    deep: f32,
    [rib, valley]: [[f32; 3]; 2],
) {
    let first = part.at.len();
    part.tint.resize(first, [255; 4]);
    let points = usize::from(ribs) * 4;
    let mut down = 0.0;
    for (n, (middle, wide)) in path.iter().enumerate() {
        let next = path[(n + 1).min(path.len() - 1)];
        let last = path[n.saturating_sub(1)];
        let way = less(next.0, last.0);
        let run = long(way).max(1e-5);
        let rises = (last.1 - next.1) / run;
        let axis = unit(way);
        let [side, other] = upright(axis);
        down += if n > 0 {
            long(less(*middle, last.0))
        } else {
            0.0
        };
        for m in 0..=points {
            let turn = f32::from(u16::try_from(m % points).unwrap_or(0)) / f32::from(ribs) / 4.0;
            let [sine, cosine] = sine_and_cosine(turn * TAU);
            let out = plus(side.map(|n| n * cosine), other, sine);
            let along = plus(other.map(|n| n * cosine), side, -sine);
            // Over the rib, down its side, in the valley, and up the next one.
            let (far, leans, tint) = match m % 4 {
                0 => (1.0, 0.0, rib),
                1 => (1.0 - 0.55 * deep, 0.9, mix(rib, valley, 0.4)),
                2 => (1.0 - deep, 0.0, valley),
                _ => (1.0 - 0.55 * deep, -0.9, mix(rib, valley, 0.4)),
            };
            part.at.push(plus(*middle, out, wide * far));
            part.normals
                .push(unit(plus(plus(out, along, leans), axis, rises)));
            // To and fro from rib to rib, so that no seam of the picture is on it.
            let across = match m % 8 {
                over @ 0..=4 => over,
                back => 8 - back,
            };
            let across = f32::from(u8::try_from(across).unwrap_or(0)) / 4.0;
            part.uv.push([
                SMOOTH[0] + SMOOTH[1] * across,
                part.surface.uv(0.0, -down)[1],
            ]);
            part.tint.push(tone(tint));
        }
    }
    for n in 0..path.len() - 1 {
        for m in 0..points {
            let low = first + n * (points + 1) + m;
            let [a, b, c, d] = [low, low + 1, low + points + 2, low + points + 1].map(number);
            part.triangles.extend([[a, b, c], [a, c, d]]);
        }
    }
}

/// How dark something is near the ground, where less light of the sky comes.
pub(super) fn shade(high: f32, over: f32) -> f32 {
    0.62 + 0.38 * smooth(high, -0.1 * over, over)
}
