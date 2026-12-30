// SPDX-License-Identifier: GPL-3.0-only

//! What lies on the ground: heaps of what was a wall or a roof, loose boards and bricks, tins, bottles, paper, leaves, sand
//! that the wind heaped up, and marks of oil and fire.
//!
//! A brick is 8 by 3 5/8 by 2 1/4 inches with its joint, and a tin for food 4 1/4 inches high: the sizes of a store.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::looks::{Things, dull, old};
use super::yard::Maker;
use crate::kit::{Material, Part, Solid, State, Surface, sine_and_cosine};
use crate::map::noise::noise;
use crate::tools::{Dice, Point, Tools, curve, part, pipe, plus, real, turn};
use crate::write::Turn;

use State::{Broken, Ruined, Worn};

/// What there is, and the states in which it is made.
#[rustfmt::skip]
pub(super) const RUBBLE: &[(&str, Maker, &[State])] = &[
    ("tin", tin, &[Worn, Broken]), ("bottle", bottle, &[Worn, Broken]), ("paper", paper, &[Worn, Broken]),
    ("litter_1", litter, &[Worn, Broken]), ("litter_2", litter, &[Worn, Broken]),
    ("stones", stones, &[Worn, Broken]), ("leaves", leaves, &[Worn, Broken]), ("shards", shards, &[Broken]),
    ("bricks", bricks, &[Worn, Broken]), ("boards", boards, &[Worn, Broken, Ruined]),
    ("heap_brick", heap_of_bricks, &[Broken, Ruined]), ("heap_boards", heap_of_boards, &[Broken, Ruined]),
    ("heap_house", heap_of_a_house, &[Broken, Ruined]),
    ("drift_2", drift, &[Worn, Broken]), ("drift_round", drift_round, &[Worn, Broken]), ("drift_flat", drift_flat, &[Worn, Broken]),
    ("mark_oil", oil, &[Worn, Broken]), ("mark_ash", ash, &[Ruined]),
];

/// Dirt from the walls that fell down.
const DUST: [f32; 3] = [0.98, 0.93, 0.88];

/// A number between 0 and 1 that goes from 0 at `from` to 1 at `to` without a corner.
fn ramp(at: f32, from: f32, to: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A light or a part of one as a byte.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a part from 0 to 1"
)]
pub(super) const fn byte(part: f32) -> u8 {
    (part.clamp(0.0, 1.0) * 255.0) as u8
}

/// A tint through which one does not see.
pub(super) fn solid(light: [f32; 3]) -> [u8; 4] {
    let [red, green, blue] = light.map(byte);
    [red, green, blue, u8::MAX]
}

/// Multiplies the tint of all points from this one on.
pub(super) fn tone(part: &mut Part, first: usize, by: [f32; 3]) {
    part.tint.resize(part.at.len(), [255; 4]);
    for tint in &mut part.tint[first..] {
        for (one, by) in tint.iter_mut().zip(by) {
            *one = byte(f32::from(*one) / 255.0 * by);
        }
    }
}

/// The angle whose sine this is, for a thing that leans. The same bits on every system.
fn lean(sine: f32) -> f32 {
    let s = sine.clamp(-0.85, 0.85);
    let square = s * s;
    s * (1.0 + square * (1.0 / 6.0 + square * (0.075 + square * (0.0446 + square * 0.0304))))
}

/// A film on the ground: how high it is and how solid at each place of a field. It ends in nothing on every side, except at
/// a wall, which is on its far side. What one does not see is left out.
fn film(
    all: &mut Things,
    surface: Surface,
    half: [f32; 2],
    cells: [usize; 2],
    light: [f32; 3],
    wall: bool,
    look: impl Fn([f32; 2]) -> [f32; 2],
) {
    let mut one = part(surface);
    let place = |a: f32, b: f32| [(2.0 * a - 1.0) * half[0], (2.0 * b - 1.0) * half[1]];
    one.sheet(cells, |a, b| {
        let [x, z] = place(a, b);
        [x, look([x, z])[0], z]
    });
    one.tinted(|[x, _, z]| {
        let back = if wall { -z } else { z.abs() };
        let end = ramp((x / half[0]).abs().max(back / half[1]), 0.8, 1.0);
        let solid = byte(look([x, z])[1] * (1.0 - end)).min(254);
        let [red, green, blue] = light.map(byte);
        [red, green, blue, solid]
    });
    let tint = &one.tint;
    one.triangles
        .retain(|three| three.iter().any(|n| tint[*n as usize][3] > 2));
    all.parts.push(one);
}

/// A low hill of dirt below a heap.
struct Hill {
    half: [f32; 2],
    high: f32,
    seed: u32,
}

impl Hill {
    /// 0 in its middle and 1 at its foot, which is no circle.
    fn far(&self, [x, z]: [f32; 2]) -> f32 {
        let [a, b] = [x / self.half[0], z / self.half[1]];
        let rough = noise([a * 1.7 + 7.0, b * 1.7 + 3.0], self.seed);
        (a * a + b * b).sqrt() / (0.72 + 0.5 * rough)
    }

    fn height(&self, at: [f32; 2]) -> f32 {
        let far = self.far(at).min(1.0);
        let slope = 1.0 - far * far;
        let rough = 0.65 + 0.7 * noise([at[0] * 3.3, at[1] * 3.3], self.seed + 1);
        self.high * slope * (0.35 + 0.65 * slope) * rough
    }

    /// The dirt: solid in the middle, and a film around it that ends in nothing.
    fn ground(&self, all: &mut Things, surface: Surface, light: [f32; 3]) {
        let dirt = all.of(surface);
        let first = dirt.at.len();
        let side = |a: f32, half: f32| (2.0 * a - 1.0) * half * 1.2;
        dirt.sheet([12, 12], |a, b| {
            let at = [side(a, self.half[0]), side(b, self.half[1])];
            let y = if self.far(at) < 1.0 {
                self.height(at)
            } else {
                -0.03
            };
            [at[0], y, at[1]]
        });
        tone(dirt, first, light);
        film(
            all,
            surface,
            self.half.map(|half| half * 1.55),
            [14, 14],
            light,
            false,
            |at| {
                let far = self.far(at);
                let torn = 0.35 * noise([at[0] * 4.5, at[1] * 4.5], self.seed + 2);
                [
                    self.height(at) + 0.007,
                    (1.0 - ramp(far, 0.82, 1.62)) - torn * ramp(far, 0.7, 1.1),
                ]
            },
        );
    }

    /// What one bumps into: the hill without its foot.
    fn solid(&self) -> Solid {
        let ring = |out: f32, y: f32| {
            (0..8_u8).map(move |n| {
                let [sine, cosine] = sine_and_cosine(f32::from(n) * TAU / 8.0);
                [cosine * self.half[0] * out, y, sine * self.half[1] * out]
            })
        };
        Solid::Hull(
            ring(0.95, 0.0)
                .chain(ring(0.42, self.high * 0.85))
                .collect(),
        )
    }

    /// A place on it, more often near its middle. `out` is how far out they go.
    fn place(&self, dice: &mut Dice, out: f32) -> [f32; 2] {
        let [sine, cosine] = sine_and_cosine(dice.between(0.0, TAU));
        let far = out * dice.between(0.05, 1.0);
        [cosine * self.half[0] * far, sine * self.half[1] * far]
    }

    /// The middle and the turn of something long that lies there: both its ends touch the hill or the ground.
    fn lies(&self, at: [f32; 2], yaw: f32, half: f32, lift: f32, dice: &mut Dice) -> (Point, Turn) {
        let [sine, cosine] = sine_and_cosine(yaw);
        let end = |sign: f32| {
            let at = [
                at[0] + cosine * half * 0.8 * sign,
                at[1] - sine * half * 0.8 * sign,
            ];
            self.height(at)
        };
        let [low, high] = [end(-1.0), end(1.0)];
        let under = self.height(at).max(f32::midpoint(low, high));
        let by = turn(dice.about(0.10), yaw, lean((high - low) / (1.6 * half)));
        ([at[0], under + lift, at[1]], by)
    }
}

/// A brick with its long side along X, which shows one brick of the picture. A broken one is shorter, and its end is rough.
fn brick(clay: &mut Part, at: Point, by: &Turn, whole: bool, dice: &mut Dice) {
    let first = clay.at.len();
    let long = if whole {
        0.0968
    } else {
        dice.between(0.035, 0.075)
    };
    clay.block([0.0; 3], [long, 0.0286, 0.046], 0.004);
    let row = dice.one_of(24);
    let column = real(dice.one_of(8)) + if row % 2 == 1 { 0.0 } else { 0.5 };
    let middle = [column * 0.2032, (real(row) + 0.5) * 0.067_733];
    let rough = [dice.about(0.3), dice.about(0.4)];
    for n in first..clay.at.len() {
        let [x, y, z] = clay.at[n];
        let [side, up, _] = clay.normals[n].map(f32::abs);
        let [right, down] = if side > 0.75 {
            [z, y]
        } else if up > 0.75 {
            [x, z * 0.58]
        } else {
            [x, y]
        };
        clay.uv[n] = clay.surface.uv(middle[0] + right, middle[1] + down);
        if !whole && x > 0.0 {
            clay.at[n][0] = x + z * rough[0] + y * rough[1];
        }
    }
    clay.moved(first, at, by);
    let light = dice.between(0.74, 1.05);
    // Mortar still sticks to some.
    let pale = if dice.is(0.25) {
        [1.12, 1.16, 1.18]
    } else {
        [1.0; 3]
    };
    tone(clay, first, pale.map(|n| n * light));
}

/// A flat board that lies: half its length along X, its thickness and its width. A splintered one ends in long points.
fn plank(wood: &mut Part, half: Point, at: Point, by: &Turn, splinters: bool, dice: &mut Dice) {
    let first = wood.at.len();
    let [long, thick, wide] = half;
    if splinters {
        // It split along its grain, and each part broke at another place.
        let mut from = -wide;
        while from < wide - 0.004 {
            let to = (from + wide * dice.between(0.35, 0.9)).min(wide);
            let to = if wide - to < wide * 0.2 { wide } else { to };
            let ends = [
                dice.about(0.03) - long,
                long - dice.between(0.0, 0.3) * long.min(0.8),
            ];
            let start = wood.at.len();
            let middle = [
                f32::midpoint(ends[0], ends[1]),
                dice.about(0.0015),
                f32::midpoint(from, to),
            ];
            wood.block(
                middle,
                [(ends[1] - ends[0]) / 2.0, thick, (to - from) / 2.0],
                0.002,
            );
            let slant = dice.between(1.0, 5.0) * if dice.is(0.5) { 1.0 } else { -1.0 };
            for point in &mut wood.at[start..] {
                if point[0] > ends[1] - 0.004 {
                    point[0] += (point[2] - middle[2]) * slant;
                    point[1] *= 0.6;
                }
            }
            from = to;
        }
    } else {
        wood.block([0.0; 3], half, 0.003);
    }
    let row = if wood.surface.kind == Material::PaintedBoards {
        0.127
    } else {
        0.254
    };
    let spare = (row / 2.0 - wide).max(0.0) * 0.8;
    wood.shifted(
        first,
        [
            dice.between(0.0, 2.0),
            row * (real(dice.one_of(8)) + 0.5) + dice.about(spare),
        ],
    );
    wood.moved(first, at, by);
    let light = dice.between(0.68, 1.0);
    tone(wood, first, [light, light * 0.99, light * 0.97]);
}

/// The paint on the boards of the walls that fell down.
const PAINT: [[u8; 3]; 2] = [[186, 180, 158], [128, 144, 138]];

fn painted(state: State, which: usize) -> Surface {
    dull(Material::PaintedBoards, state).colour(PAINT[which % 2])
}

/// A tin for food without a label. The broken one is open and trodden flat.
pub(super) fn tin(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let kind = if state == Broken {
        Material::Rust
    } else {
        Material::Steel
    };
    let steel = all.of(dull(kind, state));
    let mut profile = vec![[0.0, 0.003], [0.031, 0.003], [0.034, 0.0], [0.034, 0.004]];
    for n in 0..4_u8 {
        let y = 0.025 + f32::from(n) * 0.018;
        profile.extend([[0.0325, y], [0.0336, y + 0.009]]);
    }
    profile.extend([
        [0.0325, 0.105],
        [0.0345, 0.109],
        [0.0325, 0.110],
        [0.031, 0.105],
    ]);
    if state == Broken {
        profile.extend([[0.0305, 0.006], [0.0, 0.006]]);
    } else {
        profile.push([0.0, 0.106]);
    }
    let first = steel.at.len();
    steel.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &profile, 12);
    if state == Broken {
        let push = dice.between(0.3, 0.6);
        for at in &mut steel.at {
            let near = 1.0 - ((at[1] - 0.07) / 0.05).powi(2);
            at[2] *= 1.0 - push * near.max(0.0);
        }
        steel.moved(first, [0.0, 0.03, 0.0], &turn(FRAC_PI_2 - 0.06, 0.0, 0.0));
    }
    all.settle();
    all
}

/// The glass of a bottle: so dark that one does not see through it.
const fn dark_glass(colour: [u8; 3]) -> Surface {
    Surface {
        wear: 0.0,
        ..Surface::new(Material::PaintedMetal, State::Kept)
    }
    .colour(colour)
}

const GREEN: [u8; 3] = [46, 62, 40];

/// A bottle that lies on its side. Of the broken one the lower half is left, with its edge in teeth.
#[rustfmt::skip]
fn bottle(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    let glass = dark_glass(GREEN);
    let mut one = part(glass);
    let body = [[0.0, 0.010], [0.020, 0.006], [0.028, 0.0], [0.0315, 0.006], [0.0315, 0.115], [0.030, 0.135], [0.021, 0.170], [0.0140, 0.195], [0.0125, 0.225], [0.0150, 0.228], [0.0150, 0.238], [0.0125, 0.240], [0.0, 0.232]];
    if state == Worn {
        one.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &body, 12);
        one.moved(0, [0.0, 0.031, 0.0], &turn(FRAC_PI_2, dice.between(0.0, TAU), 0.0));
    } else {
        one.lathe([0.0; 3], &turn(0.0, 0.0, 0.0), &[[0.0, 0.010], [0.020, 0.006], [0.028, 0.0], [0.0315, 0.006], [0.0315, 0.05], [0.0315, 0.09], [0.0315, 0.13]], 14);
        let teeth = dice.between(0.0, 50.0);
        one = one.cut(|[x, y, z]| 0.075 + 0.075 * noise([x * 55.0 + teeth, z * 55.0], 4) - y, 0.0).0;
        one.backs(0, 0.003);
    }
    all.of(glass).append(&one);
    all.settle();
    all
}

/// A sheet of paper that was wet and dried: it bends, and lies on the ground. The broken one was crumpled.
pub(super) fn paper(state: State, dice: &mut Dice) -> Things {
    let mut all = Things::default();
    if state == Broken {
        crumpled(&mut all, [0.0; 3], 0.045, dice);
    } else {
        sheet_of_paper(&mut all, [0.0; 2], dice.is(0.5), dice);
    }
    all
}

/// Old paper. Its picture is that of thin cloth, whose folds look like those of wet paper.
const fn pulp() -> Surface {
    old(Material::Cotton, 0.5).colour([198, 190, 166])
}

fn sheet_of_paper(all: &mut Things, at: [f32; 2], small: bool, dice: &mut Dice) {
    let seed = u32::try_from(dice.one_of(90)).unwrap_or(0);
    let [wide, long] = if small { [0.108, 0.14] } else { [0.19, 0.29] };
    let sheet = all.of(pulp());
    let first = sheet.at.len();
    let corner = [dice.is(0.4), dice.is(0.5)].map(|yes| if yes { 1.0 } else { -1.0 });
    sheet.sheet([5, 5], |a, b| {
        let [x, z] = [2.0 * a - 1.0, 2.0 * b - 1.0];
        let up = (noise([x * wide * 9.0, z * long * 7.0], seed) - 0.35).max(0.0) * 0.07;
        // The wind has turned up one corner.
        let curl = (f32::midpoint(x * corner[0], z * corner[1]) - 0.35).max(0.0);
        [
            x * wide - corner[0] * curl * 0.06,
            0.004 + up + curl * 0.12,
            z * long - corner[1] * curl * 0.06,
        ]
    });
    sheet.moved(
        first,
        [at[0], 0.0, at[1]],
        &turn(0.0, dice.between(0.0, TAU), 0.0),
    );
    let light = dice.between(0.72, 1.0);
    tone(sheet, first, [light, light * 0.98, light * 0.93]);
}

fn crumpled(all: &mut Things, at: Point, size: f32, dice: &mut Dice) {
    let shift = dice.between(0.0, 60.0);
    let paper = all.of(pulp());
    let first = paper.at.len();
    paper.lump([size, size * 0.72, size * 0.9], size * 0.7, 3, |at| {
        let rough = noise([at[0] * 60.0 + shift, at[1] * 60.0 + at[2] * 47.0], 6);
        at.map(|n| n * (0.62 + 0.75 * rough))
    });
    paper.moved(
        first,
        plus(at, [0.0, size * 0.6, 0.0], 1.0),
        &turn(dice.about(3.0), dice.about(3.0), 0.0),
    );
}

/// A stone, larger or smaller.
fn stone(rock: &mut Part, at: [f32; 2], size: f32, dice: &mut Dice) {
    let shift = dice.between(0.0, 60.0);
    let flat = dice.between(0.45, 0.8);
    let first = rock.at.len();
    rock.lump(
        [size, size * flat, size * dice.between(0.6, 1.0)],
        size * 0.5,
        2,
        |at| {
            let rough = noise(
                [
                    (at[0] + at[1]) * 0.9 / size + shift,
                    (at[2] - at[1]) * 0.9 / size,
                ],
                8,
            );
            at.map(|n| n * (0.7 + 0.6 * rough))
        },
    );
    rock.moved(
        first,
        [at[0], size * flat * 0.45, at[1]],
        &turn(dice.about(0.3), dice.between(0.0, TAU), 0.0),
    );
    let light = dice.between(0.7, 1.05);
    tone(rock, first, [light, light * 0.97, light * 0.92]);
}

/// What stones of the desert are made of.
const fn rock() -> Surface {
    dull(Material::Concrete, Broken).colour([150, 130, 108])
}

fn stones(state: State, dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    let count = if state == Worn { 9 } else { 14_u8 };
    for n in 0..count {
        let size = if n == 0 {
            dice.between(0.09, 0.16)
        } else {
            dice.between(0.015, 0.06)
        };
        let at = [dice.about(0.9), dice.about(0.6)];
        stone(all.of(rock()), at, size, dice);
    }
    all
}

/// Dry leaves of a tree, folded along their middle.
fn leaf(part: &mut Part, at: Point, size: f32, dice: &mut Dice) {
    let [sine, cosine] = sine_and_cosine(dice.between(0.0, TAU));
    let along = |out: f32, side: f32, up: f32| {
        [
            at[0] + (cosine * out - sine * side) * size,
            at[1] + up * size,
            at[2] + (sine * out + cosine * side) * size,
        ]
    };
    let curl = [dice.between(0.05, 0.5), dice.between(0.05, 0.5)];
    let corners = [
        along(-1.0, 0.0, dice.part() * 0.3),
        along(0.1, -0.5, curl[0]),
        along(1.0, 0.0, dice.part() * 0.4),
        along(0.1, 0.5, curl[1]),
    ];
    let first = part.at.len();
    // Seen from above it goes round against the clock.
    let [a, b, c, d] = corners;
    part.flat(&[a, d, c]);
    part.flat(&[a, c, b]);
    let light = dice.between(0.45, 1.0);
    let brown = dice.part();
    tone(
        part,
        first,
        [
            light,
            light * (0.72 + 0.26 * brown),
            light * (0.55 + 0.35 * brown),
        ],
    );
}

fn leaves(state: State, dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    let [count, wide, deep] = if state == Worn {
        [110.0, 1.3, 0.8]
    } else {
        [80.0, 1.0, 0.22]
    };
    let mut n = 0.0;
    while n < count {
        n += 1.0;
        // The wind has swept most of them together.
        let out = [dice.part() * dice.about(1.0), dice.part() * dice.about(1.0)];
        let near = 1.0 - (out[0] * out[0] + out[1] * out[1]).min(1.0);
        let up = 0.003 + 0.035 * near * near * dice.part();
        let size = dice.between(0.022, 0.045);
        leaf(
            all.of(old(Material::Canvas, 0.4).colour([148, 116, 72])),
            [out[0] * wide * 1.4, up, out[1] * deep * 1.4],
            size,
            dice,
        );
    }
    all
}

/// Glass from a window, in splinters.
fn shards(_state: State, dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    for _ in 0..34_u8 {
        let at = [
            dice.part() * dice.about(0.8),
            0.004,
            dice.part() * dice.about(0.6),
        ];
        shard(&mut all, at, dice.between(0.02, 0.09), dice);
    }
    all
}

fn shard(all: &mut Things, at: Point, size: f32, dice: &mut Dice) {
    let start = dice.between(0.0, TAU);
    let corners = [0.0, 1.9, 4.1].map(|angle| {
        let [sine, cosine] = sine_and_cosine(start - angle + dice.about(0.5));
        let far = size * dice.between(0.35, 1.1);
        [
            at[0] + cosine * far,
            at[1] + dice.part() * size * 0.12,
            at[2] + sine * far,
        ]
    });
    all.of(dull(Material::Glass, Worn)).flat(&corners);
}

/// What the wind brings together at a fence and in a gutter: paper, a tin, a bottle and leaves.
fn litter(state: State, dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    let place = |dice: &mut Dice| [dice.about(0.75), dice.about(0.4)];
    let papers = if state == Worn { 3 } else { 1_u8 };
    for n in 0..papers {
        let at = place(dice);
        if n == 1 {
            crumpled(
                &mut all,
                [at[0], 0.0, at[1]],
                dice.between(0.03, 0.05),
                dice,
            );
        } else {
            sheet_of_paper(&mut all, at, dice.is(0.6), dice);
        }
    }
    let thing = |all: &mut Things, mut one: Things, dice: &mut Dice| {
        let at = place(dice);
        one.moved([at[0], 0.0, at[1]], &turn(0.0, dice.between(0.0, TAU), 0.0));
        all.join(one);
    };
    let one = tin(Broken, dice);
    thing(&mut all, one, dice);
    if state == Broken {
        let one = bottle(if dice.is(0.5) { Worn } else { Broken }, dice);
        thing(&mut all, one, dice);
        let one = tin(Broken, dice);
        thing(&mut all, one, dice);
    }
    for _ in 0..20_u8 {
        let at = [dice.about(0.9), 0.004, dice.about(0.5)];
        // The brown comes from the tint, so that paper and leaves are drawn as one.
        let part = all.of(pulp());
        let first = part.at.len();
        leaf(part, at, dice.between(0.02, 0.04), dice);
        tone(part, first, [0.75, 0.6, 0.43]);
    }
    all
}

const fn clay(state: State) -> Surface {
    dull(Material::Brick, state)
}

/// Some bricks that fell from a chimney.
fn bricks(state: State, dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    let count = if state == Worn { 5 } else { 9_u8 };
    let mut taken: Vec<[f32; 2]> = Vec::new();
    for n in 0..count {
        let mut at = [dice.about(0.55), dice.about(0.4)];
        for _ in 0..12_u8 {
            if taken
                .iter()
                .all(|other| (at[0] - other[0]).abs() + (at[1] - other[1]).abs() > 0.24)
            {
                break;
            }
            at = [dice.about(0.65), dice.about(0.5)];
        }
        taken.push(at);
        // One of them lies on its narrow side.
        let (roll, y) = if n == 1 {
            (FRAC_PI_2, 0.046)
        } else {
            (0.0, 0.0286)
        };
        let by = turn(
            roll + dice.about(0.04),
            dice.between(0.0, TAU),
            dice.about(0.04),
        );
        brick(
            all.of(clay(Broken)),
            [at[0], y, at[1]],
            &by,
            dice.is(0.6),
            dice,
        );
    }
    for _ in 0..7_u8 {
        let at = [dice.about(0.7), dice.about(0.5)];
        let first = all.of(clay(Broken)).at.len();
        stone(all.of(clay(Broken)), at, dice.between(0.01, 0.025), dice);
        tone(all.of(clay(Broken)), first, [1.0; 3]);
    }
    all
}

/// Loose boards that lie over each other.
fn boards(state: State, dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    let count = match state {
        Worn => 3,
        Broken => 4,
        _ => 5_u8,
    };
    for n in 0..count {
        let surface = if n % 3 == 1 {
            painted(Broken, 0)
        } else {
            dull(Material::BareBoards, Broken)
        };
        let long = dice.between(0.45, 1.15);
        let half = [long, 0.0095, dice.between(0.045, 0.075)];
        // Each lies with one end on those before it.
        let up = if n == 0 { 0.0 } else { 0.021 };
        let by = turn(
            0.0,
            dice.about(0.55) + if n == 2 { 1.2 } else { 0.0 },
            lean(up / long),
        );
        let at = [
            dice.about(0.35),
            0.0095 + up * 1.05 * f32::from(n.min(2)),
            dice.about(0.22),
        ];
        plank(
            all.of(surface),
            half,
            at,
            &by,
            state != Worn || n == 1,
            dice,
        );
        nails(&mut all, at, &by, long, dice);
    }
    all
}

/// Rusty nails that stand out of a board near its end.
fn nails(all: &mut Things, at: Point, by: &Turn, long: f32, dice: &mut Dice) {
    let iron = all.of(dull(Material::Rust, Broken));
    for side in [-0.02, 0.025] {
        let from = [0.05 - long, 0.0, side];
        let to = plus(
            from,
            [
                dice.about(0.015),
                dice.between(0.03, 0.05),
                dice.about(0.01),
            ],
            1.0,
        );
        let [from, to] = [from, to].map(|point| plus(by.of(point), at, 1.0));
        iron.tube(&[(from, 0.0018), (to, 0.0016)], 3);
    }
}

/// The bricks of a chimney or a wall where they fell: a hill of mortar and dust, whole ones and halves, and a part of the wall
/// that still holds together.
fn heap_of_bricks(state: State, dice: &mut Dice) -> Things {
    let large = state == Ruined;
    let hill = Hill {
        half: if large { [1.25, 0.95] } else { [0.8, 0.65] },
        high: if large { 0.42 } else { 0.24 },
        seed: if large { 21 } else { 24 },
    };
    let mut all = Things {
        solid: Some(vec![hill.solid()]),
        ..Things::default()
    };
    hill.ground(&mut all, dull(Material::Gravel, Broken), [0.98, 0.86, 0.78]);
    let count = if large { 34 } else { 20_u8 };
    for n in 0..count {
        let at = hill.place(dice, 1.25);
        let yaw = dice.between(0.0, TAU);
        let (at, _) = hill.lies(at, yaw, 0.1, 0.012, dice);
        // They came to rest as they fell: flat, on an edge, or on another one.
        let by = turn(
            dice.about(0.5) + if n % 5 == 0 { FRAC_PI_2 } else { 0.0 },
            yaw,
            dice.about(0.35),
        );
        brick(all.of(clay(Broken)), at, &by, dice.is(0.62), dice);
    }
    if large {
        let at = [-0.35, hill.height([-0.35, 0.1]) + 0.05, 0.1];
        joined_bricks(&mut all, at, &turn(0.95, 0.6, 0.22), dice);
    }
    for _ in 0..12_u8 {
        let at = hill.place(dice, 1.5);
        let y = hill.height(at);
        let mortar = all.of(dull(Material::Concrete, Broken).colour([176, 162, 142]));
        let first = mortar.at.len();
        stone(mortar, at, dice.between(0.012, 0.035), dice);
        mortar.moved(first, [0.0, y, 0.0], &turn(0.0, 0.0, 0.0));
    }
    all
}

/// A part of a wall in one piece: three rows of bricks with the mortar between them.
fn joined_bricks(all: &mut Things, at: Point, by: &Turn, dice: &mut Dice) {
    let mut wall = Things::default();
    for row in 0..3_u8 {
        let y = (f32::from(row) - 1.0) * 0.0677;
        let shift = if row == 1 { 0.1016 } else { 0.0 };
        for n in 0..3_u8 {
            if (row == 2 && n == 0) || (row == 0 && n == 2) {
                continue;
            }
            let x = (f32::from(n) - 1.0) * 0.2032 + shift;
            brick(
                wall.of(clay(Broken)),
                [x, y, 0.0],
                &turn(dice.about(0.02), dice.about(0.02), dice.about(0.01)),
                true,
                dice,
            );
        }
    }
    let mortar = wall.of(dull(Material::Concrete, Broken).colour([176, 162, 142]));
    mortar.block([0.02, 0.0, 0.0], [0.26, 0.066, 0.038], 0.01);
    wall.moved(at, by);
    all.join(wall);
}

/// Boards from a wall, a floor and a roof on one heap.
fn heap_of_boards(state: State, dice: &mut Dice) -> Things {
    let large = state == Ruined;
    let hill = Hill {
        half: if large { [1.3, 1.0] } else { [0.95, 0.7] },
        high: if large { 0.36 } else { 0.2 },
        seed: if large { 31 } else { 34 },
    };
    let mut all = Things {
        solid: Some(vec![hill.solid()]),
        ..Things::default()
    };
    hill.ground(&mut all, dull(Material::Gravel, Broken), DUST);
    let count = if large { 15 } else { 10_u8 };
    for n in 0..count {
        let surface = match n % 5 {
            0 | 3 => dull(Material::BareBoards, Broken),
            1 => painted(Broken, 0),
            2 => painted(Broken, 1),
            _ => dull(Material::BareBoards, Ruined),
        };
        let beam = n % 5 == 0;
        let long = dice.between(0.45, if beam { 1.3 } else { 1.0 });
        let half = if beam {
            [long, 0.019, 0.044]
        } else {
            [long, 0.0095, dice.between(0.045, 0.085)]
        };
        let at = hill.place(dice, 0.8);
        let yaw = 0.4 + dice.about(0.7) + if n % 3 == 0 { FRAC_PI_2 } else { 0.0 };
        let lift = 0.02 + 0.10 * f32::from(n) / f32::from(count);
        let (at, by) = hill.lies(at, yaw, long, lift, dice);
        plank(all.of(surface), half, at, &by, !beam || n == 0, dice);
        if n % 2 == 0 {
            nails(&mut all, at, &by, long, dice);
        }
    }
    // One of them still stands on its end.
    let stands = turn(0.35, 2.1, 0.62);
    plank(
        all.of(dull(Material::BareBoards, Broken)),
        [0.62, 0.019, 0.044],
        [0.25, hill.high + 0.24, -0.05],
        &stands,
        true,
        dice,
    );
    shingles(&mut all, &hill, if large { 12 } else { 6 }, dice);
    all
}

/// Single shingles that slid off a roof.
fn shingles(all: &mut Things, hill: &Hill, count: u8, dice: &mut Dice) {
    for _ in 0..count {
        let at = hill.place(dice, 1.35);
        let yaw = dice.between(0.0, TAU);
        let (at, by) = hill.lies(at, yaw, 0.15, 0.03, dice);
        let felt = all.of(dull(Material::Shingles, Broken));
        let first = felt.at.len();
        felt.block([0.0; 3], [0.15, 0.003, dice.between(0.08, 0.15)], 0.0);
        felt.moved(first, at, &by);
        let light = dice.between(0.6, 1.0);
        tone(felt, first, [light; 3]);
    }
}

/// What was a room: plaster with its laths, boards, bricks, a pipe, a window without its glass.
fn heap_of_a_house(state: State, dice: &mut Dice) -> Things {
    let large = state == Ruined;
    let hill = Hill {
        half: if large { [1.7, 1.2] } else { [1.1, 0.85] },
        high: if large { 0.55 } else { 0.32 },
        seed: if large { 41 } else { 44 },
    };
    let mut all = Things {
        solid: Some(vec![hill.solid()]),
        ..Things::default()
    };
    hill.ground(&mut all, dull(Material::Gravel, Broken), DUST);
    let many = |large_one: u8, small: u8| if large { large_one } else { small };
    for _ in 0..many(10, 6) {
        let at = hill.place(dice, 0.95);
        let yaw = dice.between(0.0, TAU);
        let (at, by) = hill.lies(at, yaw, 0.2, 0.03, dice);
        plaster(&mut all, at, &by, dice.between(0.13, 0.30), dice);
    }
    for n in 0..many(9, 5) {
        let surface = if n % 3 == 0 {
            painted(Broken, usize::from(n))
        } else {
            dull(Material::BareBoards, Broken)
        };
        let long = dice.between(0.4, 1.2);
        let half = if n % 4 == 1 {
            [long, 0.019, 0.044]
        } else {
            [long, 0.0095, dice.between(0.02, 0.07)]
        };
        let at = hill.place(dice, 0.85);
        let yaw = dice.between(0.0, TAU);
        let (at, by) = hill.lies(at, yaw, long, 0.05 + 0.012 * f32::from(n), dice);
        plank(all.of(surface), half, at, &by, n % 2 == 0, dice);
    }
    for _ in 0..many(12, 7) {
        let at = hill.place(dice, 1.3);
        let yaw = dice.between(0.0, TAU);
        let (at, _) = hill.lies(at, yaw, 0.1, 0.014, dice);
        let by = turn(dice.about(0.4), yaw, dice.about(0.3));
        brick(all.of(clay(Broken)), at, &by, dice.is(0.5), dice);
    }
    shingles(&mut all, &hill, many(8, 5), dice);
    let top = hill.high;
    let pipe_of = all.of(dull(Material::Rust, Broken));
    pipe(
        pipe_of,
        &curve(
            &[
                [-0.8, 0.05, 0.5],
                [-0.35, top * 0.9, 0.3],
                [0.1, top + 0.25, 0.22],
                [0.16, top + 0.55, 0.2],
                [0.42, top + 0.62, 0.05],
            ],
            7,
        ),
        0.017,
        7,
    );
    if large {
        sash(
            &mut all,
            [0.55, top * 0.86, -0.35],
            &turn(1.05, 0.5, 0.12),
            dice,
        );
    }
    all
}

/// A plate of plaster with a broken edge, and the laths on which it was.
fn plaster(all: &mut Things, at: Point, by: &Turn, size: f32, dice: &mut Dice) {
    let start = dice.between(0.0, TAU);
    let outline: Vec<[f32; 2]> = (0..6_u8)
        .map(|n| {
            let [sine, cosine] =
                sine_and_cosine(start + f32::from(n) * TAU / 6.0 + dice.about(0.3));
            let far = size * dice.between(0.72, 1.1);
            [cosine * far, sine * far * 0.8]
        })
        .collect();
    let mut one = Things::default();
    let wall = one.of(dull(Material::Plaster, Worn));
    wall.slab(&outline, 0.019, 0.003);
    // It faces up.
    wall.moved(0, [0.0, 0.019, 0.0], &turn(FRAC_PI_2, 0.0, 0.0));
    wall.shifted(0, [dice.between(0.0, 2.0), dice.between(0.0, 2.0)]);
    let light = dice.between(0.78, 1.0);
    tone(wall, 0, [light, light * 0.99, light * 0.96]);
    for n in 0..3_u8 {
        let z = (f32::from(n) - 1.0) * 0.048 * size / 0.15;
        let half = [size * dice.between(0.8, 1.35), 0.0035, 0.018];
        plank(
            one.of(dull(Material::BareBoards, Worn)),
            half,
            [dice.about(size * 0.3), -0.004, z],
            &turn(0.0, dice.about(0.04), 0.0),
            false,
            dice,
        );
    }
    one.moved(at, by);
    all.join(one);
}

/// The frame of a window with what is left of its glass.
fn sash(all: &mut Things, at: Point, by: &Turn, dice: &mut Dice) {
    let mut one = Things::default();
    let wood = one.of(painted(Broken, 0));
    for (middle, half) in [
        ([0.0, 0.0, -0.32], [0.40, 0.018, 0.022]),
        ([0.0, 0.0, 0.32], [0.40, 0.018, 0.030]),
        ([0.0, 0.0, 0.0], [0.36, 0.012, 0.010]),
    ] {
        plank(wood, half, middle, &turn(0.0, 0.0, 0.0), false, dice);
    }
    for x in [-0.38, 0.38] {
        plank(
            wood,
            [0.31, 0.018, 0.022],
            [x, 0.0, 0.0],
            &turn(0.0, FRAC_PI_2, 0.0),
            false,
            dice,
        );
    }
    let glass = one.of(dull(Material::Glass, Worn));
    glass.flat(&[
        [-0.36, 0.0, -0.30],
        [-0.36, 0.0, -0.02],
        [-0.18, 0.0, -0.09],
        [-0.05, 0.0, -0.30],
    ]);
    glass.flat(&[
        [0.36, 0.0, 0.30],
        [0.36, 0.0, 0.04],
        [0.21, 0.0, 0.19],
        [0.24, 0.0, 0.30],
    ]);
    one.moved(at, by);
    all.join(one);
}

/// Sand without a picture of its own for each thing: that of the desert.
const fn sand() -> Surface {
    Surface::new(Material::Sand, State::Worn)
}

const PLAIN: [f32; 3] = [1.0; 3];

/// Sand that the wind heaped up against a wall, two modules long. The wall is at Z 0, and the sand lies before it.
fn drift(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    let (high, wide, seed) = if state == Worn {
        (0.16, 0.75, 51)
    } else {
        (0.34, 1.15, 53)
    };
    film(
        &mut all,
        sand(),
        [1.5, 0.75],
        [16, 9],
        PLAIN,
        true,
        |[x, z]| {
            // The far side of the field is the wall.
            let out = (0.75 - z) / wide / 1.3;
            let along = noise([x * 1.1 + 9.0, 0.5], seed);
            let ends = 1.0 - ramp(x.abs(), 0.75, 1.5);
            let much = ends * (0.45 + 0.75 * along);
            let slope = (1.0 - out / (0.25 + 0.75 * much)).clamp(0.0, 1.0);
            let ripple = 0.006 * noise([x * 2.0, z * 9.0], seed + 1);
            [
                0.006 + high * much * slope * slope + ripple * slope,
                ramp(slope * ends, 0.02, 0.4),
            ]
        },
    );
    // From the field to the wall.
    all.moved([crate::kit::MODULE, 0.0, -0.75], &turn(0.0, 0.0, 0.0));
    all
}

/// Sand around something that stands in the wind, with a tail behind it to the east.
fn drift_round(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    let hill = Hill {
        half: [1.35, 0.72],
        high: if state == Worn { 0.09 } else { 0.17 },
        seed: 57 + u32::from(state == Broken),
    };
    film(
        &mut all,
        sand(),
        [2.1, 1.1],
        [16, 10],
        PLAIN,
        false,
        |[x, z]| {
            // The tail is longer and thinner than the front.
            let at = if x > 0.0 {
                [x * 0.72, z * (1.0 + 0.35 * x)]
            } else {
                [x * 1.4, z]
            };
            let far = hill.far(at);
            [
                0.006 + hill.height(at),
                (1.0 - ramp(far, 0.55, 1.25)) * 0.98,
            ]
        },
    );
    all
}

/// A thin sheet of sand over a hard ground, in tongues.
fn drift_flat(state: State, _dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    let seed = if state == Worn { 61 } else { 64 };
    film(
        &mut all,
        sand(),
        [2.2, 1.5],
        [20, 14],
        PLAIN,
        false,
        |[x, z]| {
            let round = 1.0 - ramp((x * x / 4.84 + z * z / 2.25).sqrt(), 0.35, 1.0);
            let tongues =
                noise([x * 0.8 + 3.0, z * 2.6], seed) + 0.4 * noise([x * 3.0, z * 6.0], seed + 1);
            let much = round * ramp(tongues, 0.42, 0.95);
            [0.005 + 0.02 * much, much * 0.92]
        },
    );
    all
}

/// Oil that dripped where a car stood: a large spot and small ones.
fn oil(state: State, dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    let seed = if state == Worn { 71 } else { 75 };
    let spots: Vec<[f32; 3]> = (0..7_u8)
        .map(|n| {
            let size = if n == 0 {
                0.42
            } else {
                dice.between(0.05, 0.19)
            };
            let out = if n == 0 { 0.1 } else { 0.62 };
            [dice.about(out), dice.about(out * 0.8), size]
        })
        .collect();
    film(
        &mut all,
        old(Material::Rubber, 0.3),
        [1.0, 0.85],
        [22, 18],
        [0.42, 0.38, 0.33],
        false,
        |[x, z]| {
            let much = spots.iter().fold(0.0_f32, |most, [sx, sz, size]| {
                let far = ((x - sx) * (x - sx) + (z - sz) * (z - sz)).sqrt();
                let rough = size * (0.7 + 0.6 * noise([x * 6.0, z * 6.0], seed));
                most.max(1.0 - ramp(far, rough * 0.45, rough * 1.15))
            });
            [0.006, much * 0.78]
        },
    );
    all
}

/// Where a fire was: soot on the ground, ash, and wood that did not burn to its end.
fn ash(_state: State, dice: &mut Dice) -> Things {
    let mut all = Things {
        solid: Some(Vec::new()),
        ..Things::default()
    };
    film(
        &mut all,
        old(Material::Rubber, 0.9),
        [1.7, 1.35],
        [16, 14],
        [0.34, 0.31, 0.29],
        false,
        |[x, z]| {
            let far =
                (x * x / 2.9 + z * z / 1.8).sqrt() + 0.5 * (noise([x * 2.4, z * 2.4], 81) - 0.5);
            [
                0.006,
                (1.0 - ramp(far, 0.35, 0.95)) * (0.6 + 0.35 * noise([x * 7.0, z * 7.0], 82)),
            ]
        },
    );
    for n in 0..9_u8 {
        let [sine, cosine] = sine_and_cosine(f32::from(n) * 0.7 + dice.about(0.3));
        let far = dice.between(0.1, 0.9);
        let wood = all.of(dull(Material::BareBoards, Ruined).colour([52, 48, 45]));
        let half = [dice.between(0.12, 0.42), 0.016, dice.between(0.016, 0.03)];
        let by = turn(dice.about(0.3), PI - f32::from(n) * 0.7, dice.about(0.08));
        plank(
            wood,
            half,
            [cosine * far, 0.022, sine * far],
            &by,
            true,
            dice,
        );
    }
    all
}
