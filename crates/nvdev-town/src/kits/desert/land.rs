// SPDX-License-Identifier: GPL-3.0-only

//! What the squares of the land are too wide for, or do not reach: the sharp crests of the dunes, sand on the road, the plain
//! beyond the land, and the mountains at its end.

use std::f32::consts::TAU;

use super::shape::{Dice, Point, Seen, cross, less, lit, mix, number, plus, tidy, tone, unit};
use crate::kit::{Map, Material, Part, Solid, State, Surface, sine_and_cosine};
use crate::map::STEP;
use crate::map::noise::{hills, noise, smooth};

/// The sand and the earth of the land.
const fn ground(kind: Material) -> Surface {
    Surface {
        wear: 0.5,
        ..Surface::new(kind, State::Worn)
    }
}

/// So many metres one picture of the land covers in the engine. With the same number the ripples go on.
const TILE: f32 = 4096.0 / 70.0 / 16.0;

/// Adds the two triangles of each square between the rows of a net, whose points go from the west to the east and then to the
/// south. `keep` says which points are to be seen.
fn squares(
    part: &mut Part,
    first: usize,
    [wide, high]: [usize; 2],
    keep: impl Fn(&Part, usize) -> bool,
) {
    for n in 0..high - 1 {
        for m in 0..wide - 1 {
            let low = first + n * wide + m;
            let four = [low, low + wide, low + wide + 1, low + 1];
            if four.iter().any(|n| keep(part, *n)) {
                let [a, b, c, d] = four.map(number);
                part.triangles.extend([[a, b, c], [a, c, d]]);
            }
        }
    }
}

/// The crests of the dunes. Each has a strip of sand with narrow squares along it, which goes on into the land on both sides.
/// The piece belongs at 0, 0 of the town.
pub(super) fn crests(map: &Map, middle: [f32; 2]) -> Seen {
    let near = strips(
        map,
        middle,
        1.2,
        &[
            -6.6, -4.8, -3.4, -2.1, -1.0, -0.4, -0.05, 0.05, 0.4, 1.0, 2.1, 3.4, 4.8, 6.6,
        ],
    );
    let far = strips(map, middle, 3.6, &[-6.6, -2.4, -0.05, 0.05, 2.4, 6.6]);
    Seen {
        solid: vec![Solid::Mesh(near.at.clone(), near.triangles.clone())],
        far: vec![far],
        near: vec![near],
    }
}

/// The strips with rows so many metres apart, and with points at these distances from the crest.
fn strips(map: &Map, [middle_x, middle_z]: [f32; 2], apart: f32, across: &[f32]) -> Part {
    let mut sand = Part::new(ground(Material::Sand));
    for line in map.crests(apart) {
        let first = sand.at.len();
        let last = line.len() - 1;
        for (n, [x, z]) in line.iter().enumerate() {
            let [before, after] = [line[n.saturating_sub(1)], line[(n + 1).min(last)]];
            let way = unit([after[0] - before[0], 0.0, after[1] - before[1]]);
            // It narrows to a point where the crest ends.
            #[allow(
                clippy::cast_precision_loss,
                reason = "a crest has some hundred points"
            )]
            let ends = smooth(n.min(last - n) as f32 * apart, 0.0, 9.0);
            for aside in across {
                let [x, z] = [x + way[2] * aside, z - way[0] * aside];
                let up = |x: f32, z: f32| map.rule(x, z);
                // The land takes the light from points that are far apart. Where the strip goes into it, it does the same,
                // or the line between the two would be seen.
                let wide = 0.04 + (STEP - 0.04) * smooth(aside.abs(), 1.0, 4.4) * ends;
                let slope = [
                    (up(x + wide, z) - up(x - wide, z)) / (2.0 * wide),
                    (up(x, z + wide) - up(x, z - wide)) / (2.0 * wide),
                ];
                // At its sides and at its ends it goes below the land, whose heights are in steps of 11 centimetres.
                let edge = smooth(aside.abs(), 4.6, 6.6);
                let high = (up(x, z) + 0.07 - 0.24 * edge) * ends
                    + (map.height(x, z) - 0.12) * (1.0 - ends);
                let ground = map.ground(x, z);
                sand.at.push([x - middle_x, high, z - middle_z]);
                sand.normals.push(unit([-slope[0], 1.0, -slope[1]]));
                sand.uv.push([x / TILE, z / TILE]);
                sand.tint.push(tone(ground.tint));
            }
        }
        squares(&mut sand, first, [across.len(), line.len()], |_, _| true);
        // Which way a line goes decides which side is up.
        let from = sand.triangles.len() - 2 * (across.len() - 1) * last;
        let [a, b, c] = sand.triangles[from].map(|n| sand.at[n as usize]);
        if cross(less(b, a), less(c, a))[1] < 0.0 {
            for three in &mut sand.triangles[from..] {
                three.swap(1, 2);
            }
        }
    }
    sand
}

/// Where the land ends: in the west, the east, the north and the south.
const ENDS: [f32; 4] = [-409.6, 409.6, -585.14, 234.05];

/// What is so far away that much air lies before it. Its tint makes it any colour from rock to air. Its picture is
/// once on each metre: from there only its mean colour is left, and nobody sees how it goes on and on.
const fn distant() -> Surface {
    Surface {
        wear: 0.1,
        ..Surface::new(Material::DryEarth, State::Kept)
    }
    .colour([232, 236, 244])
}

/// The colour of rock and of dry ground on [`distant`], and that of the air before them. The air is only so light that the
/// mountains are not lighter than the sky behind them at night, because the light of the night falls on them and not on the
/// sky. By day they are blue before a paler sky.
const ROCK: [f32; 3] = [0.31, 0.255, 0.225];
const EARTH: [f32; 3] = [0.74, 0.60, 0.46];
pub(super) const AIR: [f32; 3] = [0.29, 0.355, 0.44];

/// The plain beyond the land with the mountains at its end. Nobody walks there. The farther it is, the more air lies
/// before it.
pub(super) fn beyond(map: &Map, [middle_x, middle_z]: [f32; 2]) -> Seen {
    /// How far each row is from the end of the land. The first ones have the earth of the land, and the very first is deep
    /// below it, so that no gap is there when the land is not loaded.
    const NEAR: [f32; 6] = [-16.0, -3.0, 14.0, 45.0, 120.0, 300.0];
    const FAR: [f32; 5] = [300.0, 600.0, 1200.0, 2200.0, 3600.0];
    const COLUMNS: u8 = 240;
    let [west, east, north, south] = ENDS;
    let middle = [f32::midpoint(west, east), f32::midpoint(north, south)];
    let half = [0.5 * (east - west), 0.5 * (south - north)];
    // The middle of the plain, seen from there: one goes round, at a distance from the edge.
    let on = |column: u8, out: f32| {
        let [sine, cosine] =
            sine_and_cosine(f32::from(column % COLUMNS) / f32::from(COLUMNS) * TAU);
        let round = (half[0] / cosine.abs().max(1e-3)).min(half[1] / sine.abs().max(1e-3));
        let far = round + out * (round / half[0].min(half[1])).min(1.4);
        [middle[0] + cosine * far, middle[1] + sine * far]
    };
    let high = |[x, z]: [f32; 2], out: f32| {
        // A mountain that the land cuts off does not go on here.
        let land = map.rule(x, z).min(3.0) * (1.0 - smooth(out, 20.0, 250.0));
        let below = if out < -10.0 {
            9.0
        } else if out < 0.0 {
            0.25
        } else {
            0.0
        };
        land - below + 14.0 * smooth(out, 900.0, 3600.0)
    };
    let spots = |[x, z]: [f32; 2]| 0.86 + 0.22 * hills([x / 160.0, z / 160.0], 2, 401);
    let wide = usize::from(COLUMNS) + 1;

    let mut plain = Part::new(ground(Material::DryEarth));
    let mut ranges = Part::new(distant());
    for out in NEAR {
        for column in 0..=COLUMNS {
            let [x, z] = on(column, out);
            let near = map.ground(x, z).tint;
            let own = spots([x, z]);
            plain
                .at
                .push([x - middle_x, high([x, z], out), z - middle_z]);
            plain.uv.push([x / TILE, z / TILE]);
            plain.tint.push(tone(near.map(|part| part * own)));
        }
    }
    for out in FAR {
        let air = 0.86 * smooth(out, 150.0, 3000.0);
        for column in 0..=COLUMNS {
            let [x, z] = on(column, out);
            let own = spots([x, z]);
            ranges
                .at
                .push([x - middle_x, high([x, z], out), z - middle_z]);
            ranges.uv.push([x, z]);
            ranges.tint.push(tone(hazy(lit(EARTH, own), air)));
        }
    }
    squares(&mut plain, 0, [wide, NEAR.len()], |_, _| true);
    below(map, &mut plain, [middle_x, middle_z]);
    squares(&mut ranges, 0, [wide, FAR.len()], |_, _| true);
    face_up(&mut plain);
    face_up(&mut ranges);
    let flat = ranges.triangles.len();

    // Three ranges, each with more air before it, and so with more blue.
    for (far, high, seed, air) in [
        (1900.0, 150.0, 411, 0.42),
        (2700.0, 290.0, 412, 0.68),
        (3500.0, 430.0, 413, 0.86),
    ] {
        const POINTS: u16 = 320;
        let first = ranges.at.len();
        for row in 0..4_u8 {
            for n in 0..=POINTS {
                let turn = f32::from(n % POINTS) / f32::from(POINTS);
                let [sine, cosine] = sine_and_cosine(turn * TAU);
                // Where a range is there at all, and its peaks.
                let place = [cosine * 7.0 + 20.0, sine * 7.0 + 20.0];
                let there = smooth(noise([place[0] * 0.33, place[1] * 0.33], seed), 0.34, 0.66);
                let peaks = 0.25 + 0.75 * hills(place.map(|n| 1.3 * n), 4, seed + 20);
                let top = high * there * peaks;
                let up = f32::from(row) / 3.0;
                let spur = noise([turn * 170.0, up * 1.3], seed + 40) - 0.5;
                let away = far * (1.0 + 0.10 * up + 0.045 * spur * (1.0 - up));
                ranges.at.push([
                    middle[0] + cosine * away - middle_x,
                    -6.0 + (top + 6.0) * up * (0.55 + 0.45 * up),
                    middle[1] + sine * away - middle_z,
                ]);
                ranges.uv.push([turn * TAU * far, up * high]);
                // A gully is darker than the spur beside it, and at the foot of a range the most dust is in the air.
                let light = 0.86 + 0.55 * spur + 0.10 * up;
                let air = air + 0.12 * (1.0 - up);
                ranges.tint.push(tone(hazy(lit(ROCK, light), air)));
            }
        }
        // Where a range is not there nothing is drawn.
        squares(
            &mut ranges,
            first,
            [usize::from(POINTS) + 1, 4],
            |part, n| part.at[n][1] > 1.0,
        );
    }
    face_in(&mut ranges, flat, middle_of([middle_x, middle_z], middle));
    // The light of the sky is on the mountains alike, whichever way they face. The land has the light of the sun too.
    ranges.normals = vec![[0.0, 1.0, 0.0]; ranges.at.len()];
    plain.normals = normals(&plain);
    tidy(&mut plain);
    tidy(&mut ranges);
    let parts = vec![plain, ranges, super::cliff::afar(map, [middle_x, middle_z])];
    Seen {
        near: parts.clone(),
        far: parts,
        solid: Vec::new(),
    }
}

/// Adds a coarse form of the whole land, a little below it. One sees it where the land is too far away to be loaded.
fn below(map: &Map, plain: &mut Part, [middle_x, middle_z]: [f32; 2]) {
    /// So many squares of the land are one square of this, and so many of these there are on each side.
    const WIDE: i16 = 7;
    const MANY: i16 = 64;
    /// Its first point to the east and to the north, in squares of the land.
    const FROM: [i16; 2] = [-224, -128];
    /// So far below the land it is at least.
    const UNDER: f32 = 0.4;
    // From the west to the east, and then to the south.
    let row = usize::from(MANY.unsigned_abs()) + 1;
    let points: Vec<[i16; 2]> = (0..=MANY)
        .flat_map(|down| (0..=MANY).map(move |right| [right, down]))
        .map(|[right, down]| [FROM[0] + right * WIDE, FROM[1] + (MANY - down) * WIDE])
        .collect();
    let mut high: Vec<f32> = points
        .iter()
        .map(|[east, north]| map.exact(*east, *north) - UNDER)
        .collect();
    // Nowhere may it come through what lies between its points.
    for (n, [east, north]) in points.iter().enumerate() {
        if n % row == row - 1 || n / row == row - 1 {
            continue;
        }
        let corners = [n, n + 1, n + row, n + row + 1];
        for right in 0..=WIDE {
            for down in 0..=WIDE {
                let [east_part, south_part] = [right, down].map(|n| f32::from(n) / f32::from(WIDE));
                let [first, beside, under, last] = corners.map(|n| high[n]);
                let here = if east_part > south_part {
                    first + (beside - first) * east_part + (last - beside) * south_part
                } else {
                    first + (under - first) * south_part + (last - under) * east_part
                };
                let over = here - map.exact(east + right, north - down) + UNDER;
                if over > 0.0 {
                    for corner in corners {
                        high[corner] -= over;
                    }
                }
            }
        }
    }
    let first = plain.at.len();
    for ([east, north], high) in points.iter().zip(high) {
        let [x, z] = [f32::from(*east) * STEP, f32::from(-north) * STEP];
        plain.at.push([x - middle_x, high, z - middle_z]);
        plain.uv.push([x, z]);
        plain.tint.push(tone(around(map, [x, z])));
    }
    squares(plain, first, [row, row], |_, _| true);
}

/// The mean colour of the ground around a place: what is smaller than the squares of the coarse land would be large spots there.
fn around(map: &Map, [x, z]: [f32; 2]) -> [f32; 3] {
    let places = (0..25_u8).map(|n| [n % 5, n / 5].map(|n| 2.4 * (f32::from(n) - 2.0)));
    let tints = places.map(|[east, south]| map.ground(x + east, z + south).tint);
    tints.fold([0.0; 3], |sum, tint| plus(sum, tint, 0.04))
}

/// A colour with so much of the air before it.
fn hazy(colour: [f32; 3], air: f32) -> [f32; 3] {
    mix(colour, AIR, air)
}

/// Where each point faces: the mean of its triangles.
fn normals(part: &Part) -> Vec<Point> {
    let mut sums = vec![[0.0_f32; 3]; part.at.len()];
    for three in &part.triangles {
        let [a, b, c] = three.map(|n| part.at[n as usize]);
        let faces = cross(less(b, a), less(c, a));
        for n in three {
            sums[*n as usize] = plus(sums[*n as usize], faces, 1.0);
        }
    }
    sums.into_iter().map(unit).collect()
}

fn middle_of([x, z]: [f32; 2], middle: [f32; 2]) -> Point {
    [middle[0] - x, 0.0, middle[1] - z]
}

/// Turns every triangle so that it faces up.
fn face_up(part: &mut Part) {
    let at = part.at.clone();
    for three in &mut part.triangles {
        let [a, b, c] = three.map(|n| at[n as usize]);
        if cross(less(b, a), less(c, a))[1] < 0.0 {
            three.swap(1, 2);
        }
    }
}

/// Turns every triangle from this one on so that it faces this place.
fn face_in(part: &mut Part, first: usize, middle: Point) {
    let at = part.at.clone();
    for three in &mut part.triangles[first..] {
        let [a, b, c] = three.map(|n| at[n as usize]);
        let faces = cross(less(b, a), less(c, a));
        let to = plus(middle, a, -1.0);
        if faces[0] * to[0] + faces[1] * to[1] + faces[2] * to[2] < 0.0 {
            three.swap(1, 2);
        }
    }
}

/// Sand that the wind laid over a road, thick in its middle and without an edge.
pub(super) fn drift(_state: State, dice: &mut Dice) -> Seen {
    const CELLS: u8 = 18;
    let mut all = Seen::default();
    let surface = ground(Material::Sand);
    let sand = all.near(Part::new(surface));
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is from 0 to 900"
    )]
    let seed = (dice.part() * 900.0) as u32;
    let high = |x: f32, z: f32| {
        let round = (x / 5.2) * (x / 5.2) + (z / 3.4) * (z / 3.4);
        let edge = round.sqrt() + 0.5 * (hills([x / 2.6, z / 1.7], 2, seed) - 0.5);
        1.0 - smooth(edge, 0.15, 0.98)
    };
    let place = |n: u8, half: f32| (f32::from(n) / f32::from(CELLS) * 2.0 - 1.0) * half;
    for n in 0..=CELLS {
        for m in 0..=CELLS {
            let [x, z] = [place(m, 5.6), place(n, 3.7)];
            let up = |x: f32, z: f32| 0.21 * high(x, z);
            let slope = [
                up(x + 0.1, z) - up(x - 0.1, z),
                up(x, z + 0.1) - up(x, z - 0.1),
            ];
            sand.at.push([x, up(x, z) + 0.004, z]);
            sand.normals
                .push(unit([-slope[0] / 0.2, 1.0, -slope[1] / 0.2]));
            sand.uv.push(surface.uv(x, z));
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "it is from 0 to 1"
            )]
            let solid = (smooth(high(x, z), 0.02, 0.30) * 255.0) as u8;
            sand.tint.push([255, 250, 240, solid]);
        }
    }
    let row = usize::from(CELLS) + 1;
    squares(sand, 0, [row, row], |part, n| part.tint[n][3] > 0);
    tidy(sand);
    all
}
