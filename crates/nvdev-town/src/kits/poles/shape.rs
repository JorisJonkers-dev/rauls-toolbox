// SPDX-License-Identifier: GPL-3.0-only

//! What the pieces of this kit are made of: logs that are split along the grain, beams, bolts, and turned porcelain.

use std::f32::consts::TAU;

use crate::kit::{Material, Part, State, Surface, sine_and_cosine};
use crate::write::Turn;

pub(super) type Point = [f32; 3];
/// A tint: what the colour of the surface is multiplied with.
pub(super) type Tint = [u8; 4];

pub(super) const WHITE: Tint = [255; 4];
/// The inside of a crack, a hole, or what lies in the shade.
pub(super) const DARK: Tint = [58, 50, 44, 255];
/// Porcelain with a brown glaze, porcelain with a grey one, and glass that is green with iron.
pub(super) const BROWN: Tint = [92, 60, 47, 255];
pub(super) const GREY: Tint = [196, 196, 186, 255];
pub(super) const AQUA: Tint = [132, 166, 152, 255];
/// Metal in grey, and metal that rusts.
pub(super) const DULL: Tint = [176, 176, 172, 255];
pub(super) const RUSTY: Tint = [168, 122, 92, 255];

pub(super) fn plus(a: Point, b: Point) -> Point {
    [0, 1, 2].map(|n| a[n] + b[n])
}

pub(super) fn less(a: Point, b: Point) -> Point {
    [0, 1, 2].map(|n| a[n] - b[n])
}

pub(super) fn times(a: Point, by: f32) -> Point {
    a.map(|n| n * by)
}

pub(super) fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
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

/// The same way, one long.
pub(super) fn unit(a: Point) -> Point {
    let length = long(a);
    if length < 1e-9 {
        [0.0, 1.0, 0.0]
    } else {
        times(a, 1.0 / length)
    }
}

pub(super) fn between(a: f32, b: f32, part: f32) -> f32 {
    a + (b - a) * part
}

/// A number from 0 to 1 that is the same whenever somebody asks for it.
pub(super) fn chance(seed: u32, which: u32) -> f32 {
    let mut mixed = seed.wrapping_mul(0x9e37_79b1) ^ which.wrapping_mul(0x85eb_ca77) ^ 0x27d4_eb2f;
    for _ in 0..2 {
        mixed ^= mixed >> 15;
        mixed = mixed.wrapping_mul(0xc2b2_ae3d);
        mixed ^= mixed >> 13;
    }
    #[allow(clippy::cast_possible_truncation, reason = "the upper 16 bits")]
    let upper = (mixed >> 16) as u16;
    f32::from(upper) / 65_535.0
}

/// The same between two numbers.
pub(super) fn within(seed: u32, which: u32, [from, to]: [f32; 2]) -> f32 {
    between(from, to, chance(seed, which))
}

/// Tints one by the other.
pub(super) fn over(tint: Tint, light: f32) -> Tint {
    let [red, green, blue, solid] = tint;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "from 0 to 255"
    )]
    let part = |part: u8| (f32::from(part) * light).clamp(0.0, 255.0) as u8;
    [part(red), part(green), part(blue), solid]
}

/// The pictures of a material are made for two states, whole and broken, so that the kit fits into its memory. What else a
/// state changes is in the shape and in the tint.
const fn look(state: State) -> State {
    match state {
        State::Kept | State::Worn => State::Worn,
        State::Broken | State::Ruined => State::Broken,
    }
}

/// The wood of poles and arms, bleached by the sun.
pub(super) fn wood(state: State) -> Part {
    Part::new(Surface::new(Material::PoleWood, look(state)).colour([148, 138, 124]))
}

/// Steel with zinc on it.
pub(super) fn metal(state: State) -> Part {
    Part::new(Surface::new(Material::Galvanised, look(state)))
}

/// Paint or enamel in a light grey, which a tint makes another colour.
pub(super) const CREAM: [u8; 3] = [214, 214, 200];

/// Enamel or paint on steel.
pub(super) fn paint(colour: [u8; 3], state: State) -> Part {
    Part::new(Surface::new(Material::PaintedMetal, look(state)).colour(colour))
}

/// What is glazed. No material is porcelain, and new varnish on steel is the nearest: it is smooth and shines. The tint gives
/// the colour.
pub(super) fn glaze() -> Part {
    Part::new(Surface {
        wear: 0.0,
        ..Surface::new(Material::CarPaint, State::Kept).colour([238, 238, 230])
    })
}

/// A point of a [`skin`].
#[derive(Debug, Clone, Copy)]
pub(super) struct Corner {
    pub(super) at: Point,
    pub(super) normal: Point,
    /// Where it is on the surface in metres, to the right and down.
    pub(super) on: [f32; 2],
    pub(super) tint: Tint,
}

/// Adds a point and says its number.
pub(super) fn point(part: &mut Part, corner: Corner) -> u32 {
    let number = u32::try_from(part.at.len()).expect("a part has few points");
    part.tint.resize(part.at.len(), WHITE);
    part.at.push(corner.at);
    part.normals.push(unit(corner.normal));
    part.uv.push(part.surface.uv(corner.on[0], corner.on[1]));
    part.tint.push(corner.tint);
    number
}

/// A splinter: a flat piece along the grain that ends in an edge and not in a point. `flat` is the way in which it is wide.
pub(super) fn shard(part: &mut Part, [foot, tip]: [Point; 2], flat: Point, wide: f32, tint: Tint) {
    let way = unit(less(tip, foot));
    let thin = unit(cross(way, flat));
    let flat = cross(thin, way);
    let along = long(less(tip, foot));
    let rings = [(0.0, 1.0, 0.55), (0.6, 0.86, 0.42), (1.0, 0.36, 0.05)];
    let at = |(far, a, b): (f32, f32, f32), [x, y]: [f32; 2]| {
        let on = plus(times(flat, x * a * wide), times(thin, y * b * wide));
        plus(plus(foot, times(way, far * along)), on)
    };
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    for side in 0..4 {
        let ends = [corners[side], corners[(side + 1) % 4]];
        let out = [
            f32::midpoint(ends[0][0], ends[1][0]),
            f32::midpoint(ends[0][1], ends[1][1]),
        ];
        let normal = plus(times(flat, out[0]), times(thin, out[1]));
        for pair in rings.windows(2) {
            let four = [(0, 0), (0, 1), (1, 1), (1, 0)].map(|(ring, end)| {
                let here = pair[ring];
                let corner = Corner {
                    at: at(here, ends[end]),
                    normal,
                    on: [ends[end][0] * wide + ends[end][1] * wide, -here.0 * along],
                    tint,
                };
                point(part, corner)
            });
            triangle(part, [four[0], four[1], four[2]]);
            triangle(part, [four[0], four[2], four[3]]);
        }
    }
}

/// Adds what lies between rings with the same number of points. They go round against the clock when one looks back along
/// the way from the first ring to the last. What has no width is left out.
pub(super) fn skin(part: &mut Part, rings: &[Vec<Corner>]) {
    let numbers: Vec<Vec<u32>> = rings
        .iter()
        .map(|ring| ring.iter().map(|corner| point(part, *corner)).collect())
        .collect();
    for pair in numbers.windows(2) {
        for n in 1..pair[0].len().min(pair[1].len()) {
            let [a, b, c, d] = [pair[0][n - 1], pair[0][n], pair[1][n], pair[1][n - 1]];
            triangle(part, [a, b, c]);
            triangle(part, [a, c, d]);
        }
    }
}

/// Adds a triangle between points that are there, if it has a size.
pub(super) fn triangle(part: &mut Part, corners: [u32; 3]) {
    let [a, b, c] = corners.map(|n| part.at[n as usize]);
    if long(cross(less(b, a), less(c, a))) > 1e-8 {
        part.triangles.push(corners);
    }
}

/// Two directions across a way, the second a quarter against the clock from the first when one looks back along the way. The
/// first is level.
pub(super) fn across(way: Point) -> [Point; 2] {
    let up = if way[1].abs() > 0.95 {
        [0.0, 0.0, -1.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let right = unit(cross(up, way));
    [right, cross(way, right)]
}

/// A beam or a strap between two points: `half` is half of its width and of its height, and its edges are cut off by
/// `bevel`. The grain runs along it. `rough` moves its ends in and out, as an old end of wood is.
pub(super) fn beam(part: &mut Part, ends: [Point; 2], half: [f32; 2], bevel: f32, tint: Tint) {
    let way = less(ends[1], ends[0]);
    let length = long(way);
    let way = unit(way);
    let [right, up] = across(way);
    let [wide, high] = half;
    let bevel = bevel.min(wide * 0.9).min(high * 0.9);
    // Each corner of the section with the side that it belongs to.
    let section: [([f32; 2], [f32; 2]); 9] = [
        ([wide, -high + bevel], [1.0, 0.0]),
        ([wide, high - bevel], [1.0, 0.0]),
        ([wide - bevel, high], [0.0, 1.0]),
        ([-wide + bevel, high], [0.0, 1.0]),
        ([-wide, high - bevel], [-1.0, 0.0]),
        ([-wide, -high + bevel], [-1.0, 0.0]),
        ([-wide + bevel, -high], [0.0, -1.0]),
        ([wide - bevel, -high], [0.0, -1.0]),
        ([wide, -high + bevel], [1.0, 0.0]),
    ];
    let place = |[x, y]: [f32; 2]| plus(times(right, x), times(up, y));
    let ring = |end: Point, down: f32| -> Vec<Corner> {
        let mut round = 0.0;
        let mut last = section[0].0;
        let corner = section.iter().map(|(at, side)| {
            round += (at[0] - last[0]).abs() + (at[1] - last[1]).abs();
            last = *at;
            Corner {
                at: plus(end, place(*at)),
                normal: place(*side),
                on: [round, down],
                tint,
            }
        });
        corner.collect()
    };
    skin(part, &[ring(ends[0], 0.0), ring(ends[1], length)]);
    for (end, sign) in [(ends[0], -1.0), (ends[1], 1.0)] {
        let numbers: Vec<u32> = section[..8]
            .iter()
            .map(|(at, _)| {
                point(
                    part,
                    Corner {
                        at: plus(end, place(*at)),
                        normal: times(way, sign),
                        on: *at,
                        tint: over(tint, 0.72),
                    },
                )
            })
            .collect();
        for n in 2..8 {
            let [b, c] = if sign > 0.0 {
                [numbers[n - 1], numbers[n]]
            } else {
                [numbers[n], numbers[n - 1]]
            };
            triangle(part, [numbers[0], b, c]);
        }
    }
}

/// Adds what a lathe makes: radii along a way from a point, with rings that look round. A radius of 0 closes it.
pub(super) fn lathe(
    part: &mut Part,
    from: Point,
    way: Point,
    outline: &[[f32; 2]],
    sides: u16,
    tint: Tint,
) {
    let way = unit(way);
    let [right, up] = across(way);
    let widest = outline.iter().fold(0.0_f32, |most, [_, r]| most.max(*r));
    let last = outline.len() - 1;
    let mut down = 0.0;
    let mut rings = Vec::new();
    for (n, [along, radius]) in outline.iter().enumerate() {
        let [before, after] = [outline[n.saturating_sub(1)], outline[(n + 1).min(last)]];
        // How the outline goes on here, so the normal stands on it.
        let run = [after[0] - before[0], after[1] - before[1]];
        if n > 0 {
            down += ((along - before[0]).powi(2) + (radius - before[1]).powi(2)).sqrt();
        }
        let ring = (0..=sides).map(|side| {
            let part = f32::from(side) / f32::from(sides);
            let [sine, cosine] = sine_and_cosine(if side == sides { 0.0 } else { part * TAU });
            let out = plus(times(right, cosine), times(up, sine));
            Corner {
                at: plus(from, plus(times(way, *along), times(out, *radius))),
                normal: plus(times(out, run[0]), times(way, -run[1])),
                on: [part * TAU * widest, down],
                tint,
            }
        });
        rings.push(ring.collect::<Vec<_>>());
    }
    // The way of a ring against the clock is the one that `across` gives, seen from the front.
    skin(part, &rings);
}

/// Adds a rod, a pipe or a wire through points. It is open at the ends, which lie in something else.
pub(super) fn rod(part: &mut Part, path: &[Point], radius: f32, sides: u16, tint: Tint) {
    let path: Vec<_> = path.iter().map(|at| (*at, radius)).collect();
    pipe(part, &path, sides, tint);
}

/// A round way through points: so many pieces between two of them.
pub(super) fn bend(points: &[Point], pieces: u8) -> Vec<Point> {
    let last = points.len() - 1;
    let mut all = vec![points[0]];
    for n in 0..last {
        let four = [n.saturating_sub(1), n, n + 1, (n + 2).min(last)].map(|n| points[n]);
        for piece in 1..=pieces {
            let t = f32::from(piece) / f32::from(pieces);
            all.push([0, 1, 2].map(|axis| {
                let [a, b, c, d] = four.map(|at| at[axis]);
                let [one, two, three] = [
                    c - a,
                    2.0 * a - 5.0 * b + 4.0 * c - d,
                    3.0 * (b - c) + d - a,
                ];
                b + 0.5 * t * (one + t * (two + t * three))
            }));
        }
    }
    all
}

/// The same with a radius for each point.
pub(super) fn pipe(part: &mut Part, path: &[(Point, f32)], sides: u16, tint: Tint) {
    let widest = path.iter().fold(0.0_f32, |most, (_, r)| most.max(*r));
    let last = path.len() - 1;
    let mut down = 0.0;
    let mut right: Option<Point> = None;
    let mut rings = Vec::new();
    for (n, (at, radius)) in path.iter().enumerate() {
        let way = unit(less(path[(n + 1).min(last)].0, path[n.saturating_sub(1)].0));
        // What was to the right stays there as well as it can, so nothing twists.
        let side = right.map_or_else(
            || across(way)[0],
            |old| unit(less(old, times(way, dot(old, way)))),
        );
        right = Some(side);
        let up = cross(way, side);
        if n > 0 {
            down += long(less(*at, path[n - 1].0));
        }
        let ring = (0..=sides).map(|step| {
            let part = f32::from(step) / f32::from(sides);
            let [sine, cosine] = sine_and_cosine(if step == sides { 0.0 } else { part * TAU });
            let out = plus(times(side, cosine), times(up, sine));
            Corner {
                at: plus(*at, times(out, *radius)),
                normal: out,
                on: [part * TAU * widest, down],
                tint,
            }
        });
        rings.push(ring.collect::<Vec<_>>());
    }
    skin(part, &rings);
}

/// Adds the head of a bolt with six sides, on a square washer, that sticks out of a surface.
pub(super) fn bolt(part: &mut Part, at: Point, out: Point, size: f32, tint: Tint) {
    let out = unit(out);
    let plate = [at, plus(at, times(out, size * 0.25))];
    beam(part, plate, [size * 1.5; 2], 0.0, tint);
    lathe(
        part,
        plate[1],
        out,
        &[
            [0.0, size * 0.8],
            [size * 0.7, size * 0.75],
            [size * 0.7, 0.0],
        ],
        6,
        over(tint, 0.85),
    );
}

/// Turns everything from a point on about a place.
pub(super) fn turn_about(part: &mut Part, first: usize, about: Point, turn: Point) {
    let turn = Turn::new(turn);
    part.turn_from(first, less(about, turn.of(about)), &turn);
}

/// Adds a bent sheet through rows of points, with normals that look round. The rows go as the rings of a [`skin`]; a row
/// that is `closed` ends where it began. On a dish the picture lies flat, as seen from below, and else it goes round.
pub(super) fn sheet(
    part: &mut Part,
    rows: &[Vec<Point>],
    [closed, dish]: [bool; 2],
    tint: impl Fn(Point) -> Tint,
) {
    let last_row = rows.len() - 1;
    let mut rings = Vec::new();
    let mut down = 0.0;
    for (n, row) in rows.iter().enumerate() {
        let last = row.len() - 1;
        if n > 0 {
            down += long(less(row[0], rows[n - 1][0]));
        }
        let mut round = 0.0;
        let mut ring = Vec::new();
        for (step, at) in row.iter().enumerate() {
            let [before, after] = if closed && (step == 0 || step == last) {
                [row[last - 1], row[1]]
            } else {
                [row[step.saturating_sub(1)], row[(step + 1).min(last)]]
            };
            let [below, above] = [
                rows[n.saturating_sub(1)][step],
                rows[(n + 1).min(last_row)][step],
            ];
            if step > 0 {
                round += long(less(*at, row[step - 1]));
            }
            ring.push(Corner {
                at: *at,
                normal: cross(less(after, before), less(above, below)),
                on: if dish { [at[0], at[2]] } else { [round, down] },
                tint: tint(*at),
            });
        }
        rings.push(ring);
    }
    skin(part, &rings);
}
