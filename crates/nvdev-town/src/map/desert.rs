// SPDX-License-Identifier: GPL-3.0-only

//! The desert around the town: washes that water dug, a field of dunes, table mountains with a cliff over a slope of
//! rubble, and swells of rock on which boulders lie.
//!
//! What is sourced: loose sand lies at 34 degrees at most, that is the lee side of a dune, and its other side has about 10
//! ([Sand dune geology](https://www.nps.gov/slbe/learn/nature/sand-dune-geology.htm), National Park Service, and
//! [Sand Dunes](https://pubs.usgs.gov/of/1998/0131a/report.pdf), Geological Survey, both read 27 December 2026). The wind
//! comes from the west. Where everything lies and how large it is, is a choice.

use std::sync::LazyLock;

use super::Ground;
use super::noise::{chance, hills, noise, smooth};
use crate::kit::sine_and_cosine;

/// What the desert is at a place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Desert {
    /// How far the town, its lots and its roads are, in metres.
    pub from_town: f32,
    /// How far the edge of the bed of the nearest wash is. In the bed it is below 0.
    pub wash: f32,
    /// Which way that wash runs there, and how wide half of its bed is.
    pub runs: [f32; 2],
    /// Half of the width of its bed.
    pub half: f32,
    /// How much of the field of dunes is there, from 0 to 1.
    pub dunes: f32,
    /// How high the sand of the dunes is.
    pub sand: f32,
    /// How far inside the edge of a table mountain it is. Outside it is below 0.
    pub table: f32,
    /// How high the next table mountain is.
    pub table_high: f32,
    /// How much of a swell of rock is there, from 0 to 1.
    pub rock: f32,
}

/// A point of a wash: where it is, half of the width of its bed, and how deep that lies.
type Bend = [f32; 4];

/// The large one comes down between two mountains, goes under the county road where its culvert is, and turns to the dunes.
const LARGE: [Bend; 19] = [
    [-150.0, -430.0, 1.6, 0.40],
    [-168.0, -372.0, 2.4, 0.70],
    [-200.0, -312.0, 3.2, 0.90],
    [-172.0, -240.0, 3.6, 1.00],
    [-126.0, -186.0, 3.9, 1.00],
    [-118.0, -128.0, 4.2, 1.05],
    [-84.0, -84.0, 4.2, 1.00],
    [-71.0, -44.0, 3.8, 0.80],
    [-64.0, -14.0, 3.0, 0.45],
    [-64.0, 0.0, 3.0, 0.40],
    [-64.0, 14.0, 3.0, 0.45],
    [-74.0, 46.0, 4.4, 0.90],
    [-46.0, 82.0, 5.0, 1.10],
    [-2.0, 94.0, 5.4, 1.15],
    [34.0, 128.0, 5.6, 1.10],
    [84.0, 146.0, 5.2, 1.00],
    [118.0, 192.0, 6.0, 0.90],
    [186.0, 216.0, 6.5, 0.80],
    [262.0, 250.0, 7.0, 0.70],
];
/// The small one goes through the culvert in the east.
const SMALL: [Bend; 11] = [
    [120.0, -300.0, 1.2, 0.40],
    [128.0, -232.0, 1.6, 0.50],
    [104.0, -176.0, 2.0, 0.60],
    [110.0, -120.0, 2.2, 0.60],
    [96.0, -70.0, 2.2, 0.55],
    [70.0, -26.0, 2.0, 0.45],
    [64.0, -14.0, 1.8, 0.40],
    [64.0, 14.0, 1.8, 0.40],
    [70.0, 44.0, 2.2, 0.50],
    [58.0, 84.0, 2.6, 0.60],
    [40.0, 124.0, 2.8, 0.70],
];
/// One that comes from the rocks in the west.
const ARM: [Bend; 6] = [
    [-330.0, 60.0, 1.0, 0.35],
    [-262.0, 82.0, 1.5, 0.50],
    [-200.0, 70.0, 1.8, 0.60],
    [-140.0, 98.0, 2.2, 0.70],
    [-96.0, 92.0, 2.4, 0.70],
    [-58.0, 78.0, 2.6, 0.80],
];

/// So many straight pieces are between two points of a wash.
const PARTS: u8 = 10;

/// A piece of a curve that goes through its points: from the second to the third.
fn between(points: [Bend; 4], part: f32) -> Bend {
    std::array::from_fn(|n| {
        let [before, from, to, after] = points.map(|point| point[n]);
        let bend = 2.0 * before - 5.0 * from + 4.0 * to - after;
        let twist = 3.0 * (from - to) + after - before;
        f32::midpoint(
            2.0 * from,
            part * (to - before + part * (bend + part * twist)),
        )
    })
}

/// The points of a wash with the box around those of one piece of it, so that a place far from there asks nothing more.
struct Course(Vec<([f32; 4], Vec<Bend>)>);

impl Course {
    fn new(bends: &[Bend]) -> Self {
        let last = bends.len() - 1;
        let piece = |n: usize| {
            let four = [n.saturating_sub(1), n, n + 1, (n + 2).min(last)].map(|n| bends[n]);
            let points: Vec<_> = (0..=PARTS)
                .map(|part| between(four, f32::from(part) / f32::from(PARTS)))
                .collect();
            let around = points.iter().fold(
                [f32::MAX, f32::MIN, f32::MAX, f32::MIN],
                |[west, east, north, south], [x, z, ..]| {
                    [west.min(*x), east.max(*x), north.min(*z), south.max(*z)]
                },
            );
            (around, points)
        };
        Self((0..last).map(piece).collect())
    }

    /// How far its middle is, on which side of it the place is, which way it runs, half of its width, and how deep it is.
    fn at(&self, [x, z]: [f32; 2]) -> Near {
        let mut best = Near {
            away: f32::MAX,
            side: 1.0,
            runs: [1.0, 0.0],
            half: 1.0,
            deep: 0.0,
        };
        for ([west, east, north, south], points) in &self.0 {
            let aside = (west - x).max(x - east).max(0.0);
            let along = (north - z).max(z - south).max(0.0);
            if aside * aside + along * along >= best.away {
                continue;
            }
            for two in points.windows(2) {
                let way = [two[1][0] - two[0][0], two[1][1] - two[0][1]];
                let from = [x - two[0][0], z - two[0][1]];
                let long = way[0] * way[0] + way[1] * way[1];
                let part = ((from[0] * way[0] + from[1] * way[1]) / long).clamp(0.0, 1.0);
                let off = [from[0] - part * way[0], from[1] - part * way[1]];
                let away = off[0] * off[0] + off[1] * off[1];
                if away < best.away {
                    let mix = |n: usize| two[0][n] + (two[1][n] - two[0][n]) * part;
                    best = Near {
                        away,
                        side: (way[0] * off[1] - way[1] * off[0]).signum(),
                        runs: way.map(|part| part / long.sqrt()),
                        half: mix(2),
                        deep: mix(3),
                    };
                }
            }
        }
        best.away = best.away.sqrt();
        best
    }
}

#[derive(Debug, Clone, Copy)]
struct Near {
    away: f32,
    side: f32,
    runs: [f32; 2],
    half: f32,
    deep: f32,
}

static COURSES: LazyLock<[Course; 3]> =
    LazyLock::new(|| [Course::new(&LARGE), Course::new(&SMALL), Course::new(&ARM)]);

/// What a wash does to the land.
#[derive(Debug, Clone, Copy)]
struct Wash {
    /// How deep it is dug. Beside the bank it is below 0, because water left something there.
    dug: f32,
    /// How far the edge of its bed is.
    edge: f32,
    runs: [f32; 2],
    half: f32,
}

fn wash([x, z]: [f32; 2]) -> Wash {
    let mut all = Wash {
        dug: 0.0,
        edge: f32::MAX,
        runs: [1.0, 0.0],
        half: 1.0,
    };
    let bends = 2.2 * (noise([x / 11.0, z / 11.0], 31) - 0.5);
    let bends = bends + noise([x / 4.3, z / 4.3], 32) - 0.5;
    let turns = 2.0 * noise([x / 45.0, z / 45.0], 33) - 1.0;
    // None before a culvert, or no water would get through.
    let bars = smooth(noise([x / 6.5, z / 14.0], 34), 0.52, 0.75) * smooth(z.abs(), 14.0, 24.0);
    for course in COURSES.iter() {
        let near = course.at([x, z]);
        let away = near.away + bends;
        // One bank is cut steep and the other one is flat, in turn.
        let bank = if near.side * turns > 0.0 { 1.5 } else { 4.5 };
        let bed = 1.0 - smooth(away, near.half - 0.4, near.half - 0.4 + bank);
        let bar = 0.28 * bars * (1.0 - smooth(away, 0.55 * near.half, near.half));
        // What the water threw out lies beside it, highest a little behind the edge.
        let behind = (away - near.half - bank - 1.2) / 2.4;
        let left = 0.16 * (1.0 - behind * behind).max(0.0);
        all.dug = if all.dug > 0.0 || bed > 0.0 {
            all.dug.max(bed * (near.deep - bar) - left)
        } else {
            all.dug.min(-left)
        };
        if away - near.half < all.edge {
            all.edge = away - near.half;
            all.runs = near.runs;
            all.half = near.half;
        }
    }
    all
}

/// A table mountain: its middle, half of its length to the east and to the south before it is turned, that turn, and its
/// height.
type Table = [f32; 6];

pub(super) const TABLES: u8 = 10;

const ALL_TABLES: [Table; TABLES as usize] = [
    [0.0, -530.0, 120.0, 38.0, 0.08, 36.0],
    [218.0, -470.0, 70.0, 48.0, -0.35, 24.0],
    [372.0, -345.0, 70.0, 95.0, 0.25, 33.0],
    [-262.0, -478.0, 92.0, 56.0, 0.25, 29.0],
    [-398.0, -250.0, 62.0, 96.0, -0.12, 38.0],
    [418.0, 128.0, 46.0, 66.0, 0.15, 27.0],
    [-398.0, 196.0, 48.0, 58.0, 0.20, 20.0],
    [262.0, -232.0, 15.0, 12.0, 0.40, 19.0],
    [-292.0, -150.0, 24.0, 14.0, 1.10, 16.0],
    [300.0, -262.0, 26.0, 12.0, 0.80, 12.0],
];

/// The middle and the height of one.
pub(super) fn table(number: u8) -> [f32; 3] {
    let [x, z, _, _, _, high] = ALL_TABLES[usize::from(number)];
    [x, z, high]
}

/// How far inside the edge of this mountain a place is, or None where nothing of it is near.
pub(super) fn inside(number: u8, [x, z]: [f32; 2]) -> Option<f32> {
    let [middle_x, middle_z, long, wide, turn, _] = ALL_TABLES[usize::from(number)];
    let seed = u32::from(number) + 1;
    let [sine, cosine] = sine_and_cosine(turn);
    let [east, south] = [x - middle_x, z - middle_z];
    let reach = long.max(wide) + 170.0;
    if east * east + south * south > reach * reach {
        return None;
    }
    let [a, b] = [
        (east * cosine - south * sine) / long,
        (east * sine + south * cosine) / wide,
    ];
    let round = (a * a + b * b).sqrt().max(1e-4);
    let steep = ((a / long) * (a / long) + (b / wide) * (b / wide)).sqrt() / round;
    let small = long.min(wide);
    let inside = if round < 0.3 {
        0.7 * small
    } else {
        (1.0 - round) / steep.max(1e-5)
    };
    // Bays and spurs. A small one has small ones.
    let much = (small / 60.0).min(1.0);
    Some(
        inside
            + much * 34.0 * (2.0 * hills([x / 62.0, z / 62.0], 2, 40 + seed) - 1.0)
            + much * 13.0 * (2.0 * noise([x / 19.0, z / 19.0], 60 + seed) - 1.0),
    )
}

/// How high the mountains are there, how far inside the edge of one the place is, and how high that one is.
fn tables([x, z]: [f32; 2]) -> [f32; 3] {
    let mut all = [0.0, f32::MIN, 0.0_f32];
    for number in 0..TABLES {
        let Some(inside) = inside(number, [x, z]) else {
            continue;
        };
        let [_, _, long, wide, _, high] = ALL_TABLES[usize::from(number)];
        let much = (long.min(wide) / 60.0).min(1.0);
        // The rubble below the cliff lies as steep as it can, and water cut gullies into it.
        let rubble = 0.84 * high;
        let gully = 7.0 * much * (noise([x / 7.5, z / 7.5], 81 + u32::from(number)) - 0.5);
        let low = inside + gully * (1.0 - smooth(inside, -4.0, 2.0));
        let part = ((low + rubble) / rubble).clamp(0.0, 1.0);
        let slope = 0.52 * high * part * (0.55 + 0.45 * part);
        // Not steeper than the file can say it. A kit puts a wall before it.
        let cliff =
            0.40 * high * smooth(inside, -0.5, 4.5) + 0.08 * high * smooth(inside, 10.0, 12.0);
        let foot = smooth(inside, -rubble - 75.0, 4.0 - rubble);
        all[0] = f32::max(all[0], 3.0 * foot * foot + slope + cliff);
        if inside > all[1] {
            all[1] = inside;
            all[2] = high;
        }
    }
    all
}

/// The middle of the field of dunes, and half of its length and of its width.
const FIELD: [f32; 4] = [226.0, 112.0, 122.0, 92.0];
/// From one dune to the next.
const APART: f32 = 44.0;

/// How much of the field is there, from 0 to 1.
fn field([x, z]: [f32; 2]) -> f32 {
    let [east, south] = [(x - FIELD[0]) / FIELD[2], (z - FIELD[1]) / FIELD[3]];
    let out = east * east + south * south + noise([x / 40.0, z / 40.0], 51) - 0.5;
    1.0 - smooth(out, 0.35, 1.10)
}

/// One dune: a ridge that goes from the north to the south, by its number to the east.
#[derive(Debug, Clone, Copy)]
struct Ridge(i16);

impl Ridge {
    /// Where its crest is, on the way across the dunes. Each goes its own way.
    fn crest(self, z: f32) -> f32 {
        let n = f32::from(self.0);
        (n + 0.5) * APART
            + 24.0 * (noise([z / 33.0 + n * 7.13, n * 0.71], 52) - 0.5)
            + 5.0 * (noise([z / 16.0 + n * 3.3, n * 0.37], 53) - 0.5)
            + 12.0 * (chance(i32::from(self.0), 5, 54) - 0.5)
    }

    /// How high it is there. It is high in some places and gone in others.
    fn top(self, z: f32) -> f32 {
        let n = f32::from(self.0);
        let rises = 0.86 * noise([z / 50.0 + n * 5.19, n * 1.31], 56)
            + 0.14 * noise([z / 20.0 + n * 2.1, n * 0.9], 58)
            + 0.18 * chance(i32::from(self.0), 7, 55);
        7.4 * smooth(rises, 0.22, 0.80) * field([self.crest(z) - LEANS * z, z])
    }
}

/// How steep the lee side lies: 32 degrees, and a little more where two of its bends meet.
const LEE: f32 = 0.63;

/// How far the ridges turn from the south to the west: so many metres for each.
const LEANS: f32 = 0.30;

/// How high the sand is, and how much of the field is there.
fn dunes([x, z]: [f32; 2]) -> [f32; 2] {
    let field = field([x, z]);
    if field <= 0.0 {
        return [0.0, 0.0];
    }
    let along = x + LEANS * z;
    #[allow(clippy::cast_possible_truncation, reason = "the field is small")]
    let here = (along / APART).floor() as i16;
    let mut high = 0.0_f32;
    for ridge in (here - 1..=here + 2).map(Ridge) {
        let from = along - ridge.crest(z);
        let top = ridge.top(z);
        // A crest that runs aside is nearer than this says, and sand lies no steeper there.
        let turns = LEANS - (ridge.crest(z + 3.0) - ridge.crest(z - 3.0)) / 6.0;
        let true_way = (1.0 + turns * turns).sqrt();
        let side = if from < 0.0 {
            0.10 + 0.013 * top
        } else {
            // Where the crest itself comes down, the lee side is that much less steep.
            let falls = (ridge.top(z + 3.0) - ridge.top(z - 3.0)) / 6.0;
            -(LEE * LEE - falls * falls).max(0.09).sqrt()
        };
        high = high.max(top + side * from / true_way);
    }
    let high = (high * high + 0.05).sqrt() - 0.2236;
    [high + 1.3 * field * noise([x / 27.0, z / 19.0], 57), field]
}

/// The crests of the dunes that are higher than half a metre, each as a line of places so many metres apart.
pub(super) fn crests(apart: f32) -> Vec<Vec<[f32; 2]>> {
    let [middle_x, middle_z, long, wide] = FIELD;
    let mut all = Vec::new();
    #[allow(clippy::cast_possible_truncation, reason = "the field is small")]
    let ends = [-1.3, 1.3].map(|side| ((middle_x + side * long) / APART) as i16);
    for ridge in (ends[0]..=ends[1] + 2).map(Ridge) {
        let mut line = Vec::new();
        let mut z = middle_z - 1.2 * wide;
        while z < middle_z + 1.2 * wide {
            let at = [ridge.crest(z) - LEANS * z, z];
            let top = ridge.top(z);
            // Where another one covers it there is no crest.
            if top > 0.5 && dunes([at[0] + 0.02, at[1]])[0] < top + 1.35 {
                line.push(at);
            } else if !line.is_empty() {
                all.push(std::mem::take(&mut line));
            }
            z += apart;
        }
        all.push(line);
    }
    all.retain(|line| line.len() > 5);
    all
}

/// Swells of rock: the middle, half of the length and of the width, and the height.
const SWELLS: [[f32; 5]; 6] = [
    [-205.0, 112.0, 40.0, 26.0, 7.5],
    [-262.0, 150.0, 34.0, 30.0, 11.0],
    [-150.0, 176.0, 22.0, 16.0, 5.0],
    [-118.0, 40.0, 9.0, 7.0, 1.6],
    [-232.0, 46.0, 16.0, 12.0, 3.2],
    [-300.0, 70.0, 24.0, 18.0, 8.0],
];

/// How high the rock is, and how much of a swell is there.
fn swells([x, z]: [f32; 2]) -> [f32; 2] {
    let rough = 0.5 * (hills([x / 17.0, z / 17.0], 2, 71) - 0.5);
    let mut all = [0.0_f32; 2];
    for [middle_x, middle_z, long, wide, high] in SWELLS {
        let [a, b] = [(x - middle_x) / long, (z - middle_z) / wide];
        let part = 1.0 - smooth((a * a + b * b).sqrt() + rough, 0.1, 1.15);
        all = [all[0].max(high * part), all[1].max(part)];
    }
    all
}

/// How high the land is without the holes in it, before a grid, and then what there is. `from` is how far the town is.
pub(super) fn land(at: [f32; 2], from: f32) -> f32 {
    let [x, z] = at;
    let [sand, field] = dunes(at);
    let [table, ..] = tables(at);
    let [rock, _] = swells(at);
    let small = 2.6 * noise([x / 34.0, z / 21.0], 11) + 0.9 * noise([x / 9.0, z / 7.0], 12) - 1.2;
    // Far from the town the small swells are lower and the long ones higher.
    let small = small * (1.0 - 0.55 * smooth(from, 40.0, 90.0)) * (1.0 - field);
    let long = 2.4 * (hills([x / 150.0, z / 150.0], 2, 61) - 0.5) * smooth(from, 40.0, 140.0);
    let wash = wash(at);
    let level = (small + long + table + rock + sand) * smooth(from, 4.0, 60.0);
    // The land falls to a wash from both sides.
    level * (1.0 - 0.75 * (1.0 - smooth(wash.edge, 0.0, 14.0))) - wash.dug * smooth(from, 1.0, 14.0)
}

pub(super) fn desert(at: [f32; 2], from_town: f32) -> Desert {
    let wash = wash(at);
    let [sand, dunes] = dunes(at);
    let [_, table, table_high] = tables(at);
    let [_, rock] = swells(at);
    Desert {
        from_town,
        wash: wash.edge,
        runs: wash.runs,
        half: wash.half,
        dunes,
        sand,
        table,
        table_high,
        rock,
    }
}

/// What lies on the ground there. `steep` is how many metres the land rises for each metre, `hollow` how much lower it is than
/// what is around it, and `tint` what the colour would be without what the desert does to it.
pub(super) fn ground(
    at: [f32; 2],
    desert: &Desert,
    [steep, hollow]: [f32; 2],
    tint: [f32; 3],
) -> Ground {
    let [x, z] = at;
    let fine = noise([x / 4.5, z / 4.5], 101) - 0.5;
    let wide = hills([x / 47.0, z / 47.0], 2, 102);
    let Desert { wash, half, .. } = *desert;
    // The bed of a wash: sand, bars of gravel along it, and mud in what is deepest, where water stood last.
    let bed = 1.0 - smooth(wash, -0.6, 0.8);
    let bars = smooth(noise([x / 6.5, z / 14.0], 34) + 0.35 * fine, 0.46, 0.66);
    let pools = noise([x / 15.0, z / 15.0], 103) + 0.4 * fine;
    let mud =
        bed * smooth(pools, 0.58, 0.72) * smooth(-wash, 0.15 * half, 0.45 * half) * (1.0 - bars);
    // Water carries it a little over the banks.
    let beside = (1.0 - smooth(wash + 4.0 * fine, 1.0, 7.0)) * (1.0 - bed);
    let dunes = smooth(desert.sand + 0.8 * fine, 0.10, 0.55);
    // Between two dunes the old ground shows, and in some of these flats a puddle dried.
    let flats = desert.dunes * (1.0 - dunes);
    let mud = mud.max(flats * smooth(desert.dunes, 0.5, 0.9) * smooth(pools, 0.60, 0.70));
    // The wind lays sand in the lee of every swell.
    let blown = smooth(noise([x / 31.0, z / 12.0], 104) + 0.5 * fine, 0.60, 0.84);
    let near_dunes = smooth(desert.dunes, 0.0, 0.25);
    let sand = dunes
        .max(0.85 * bed * (1.0 - bars))
        .max(0.9 * near_dunes * (1.0 - dunes) * smooth(wide + fine, 0.30, 0.6))
        .max(0.75 * blown * (1.0 - smooth(steep, 0.15, 0.4)));
    // Rubble below the cliffs, and fans of it that thin out into the plain.
    let slope = smooth(steep + 0.12 * fine, 0.20, 0.42) * (1.0 - smooth(desert.dunes, 0.02, 0.2));
    let fan = 0.8 * smooth(desert.table + 40.0 * (wide - 0.5), -78.0, -26.0);
    let around_rock = 0.85 * smooth(desert.rock + 0.6 * fine, 0.25, 0.7);
    let gravel = slope
        .max(fan)
        .max(around_rock)
        .max(bed * bars)
        .max(0.5 * beside);
    // Old flats have a skin of dark stones, with a sharp border.
    let old = noise([x / 58.0, z / 58.0], 105) + 0.22 * (wide - 0.5) + 0.16 * fine;
    let pavement = smooth(old, 0.55, 0.62)
        * (1.0 - smooth(steep, 0.10, 0.22))
        * smooth(wash, 5.0, 14.0)
        * (1.0 - near_dunes)
        * smooth(desert.from_town, 9.0, 24.0);
    // Grass and low bushes are thick beside a wash and in some patches, and thin on the flat.
    let patches = smooth(hills([x / 26.0, z / 26.0], 2, 106), 0.30, 0.70);
    let banks = (1.0 - smooth(wash, 4.0, 16.0)) * smooth(wash, 0.2, 1.5);
    let scrub = (0.30 + 0.55 * patches).max(banks);

    // What is seen from afar: the colour of the rock below, the gullies in the rubble, and bushes that are too small to be
    // seen one by one.
    let table = smooth(desert.table, -34.0, 2.0);
    // Rubble has the colour of the rock above it, with light and dark stones.
    let rubble = table * slope;
    let stones = noise([x / 3.1, z / 3.1], 109) + 0.6 * noise([x / 6.7, z / 6.7], 110) - 0.8;
    let red =
        0.55 * table + 0.90 * rubble + 0.35 * smooth(noise([x / 120.0, z / 120.0], 107), 0.45, 0.8);
    let gully = (0.40 * hollow).clamp(-0.12, 0.20) * slope;
    let light = 1.0 + 0.13 * dunes - 0.12 * slope - 0.07 * mud - gully + 0.24 * stones * rubble;
    let small = noise([x / 2.3, z / 2.3], 108);
    let bush = smooth(small + 0.25 * (patches - 0.5), 0.66, 0.84)
        * smooth(desert.from_town, 70.0, 160.0)
        * (1.0 - dunes.max(0.8 * slope).max(pavement).max(bed));
    let colour = [
        1.0 - 0.30 * bush,
        1.0 - 0.10 * red - 0.22 * bush - 0.09 * rubble,
        1.0 - 0.22 * red - 0.34 * bush - 0.10 * rubble,
    ];
    Ground {
        scrub,
        pavement,
        gravel,
        sand,
        mud,
        tint: [0, 1, 2].map(|n| (tint[n] * light * colour[n] * 1.06).min(1.0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::Map;

    /// The height of the rule at every metre along a line.
    fn along(from: [f32; 2], to: [f32; 2], steps: u16) -> Vec<f32> {
        let at = |n: u16| {
            let part = f32::from(n) / f32::from(steps);
            [0, 1].map(|n| from[n] + (to[n] - from[n]) * part)
        };
        (0..=steps).map(|n| land(at(n), 200.0)).collect()
    }

    #[test]
    fn a_wash_is_dug_and_goes_through_both_culverts() {
        for [x, deep] in [[-64.0, 0.25], [64.0, 0.2]] {
            for z in [-13.0, 13.0] {
                let wash = wash([x, z]);
                assert!(wash.edge < 0.0 && wash.dug > deep, "{x} {z}: {wash:?}");
            }
        }
        // Along the large one the bed is lower than what is 12 metres beside it.
        let map = Map::tamarisk();
        for [x, z, half, _] in LARGE.into_iter().skip(11) {
            let near = wash([x, z]);
            let beside = [near.runs[1], -near.runs[0]].map(|n| n * (half + 12.0));
            let banks =
                [1.0, -1.0].map(|side| map.height(x + side * beside[0], z + side * beside[1]));
            let bed = map.height(x, z);
            assert!(
                banks.iter().all(|bank| *bank > bed + 0.2),
                "{x} {z}: {banks:?} and {bed}"
            );
        }
    }

    #[test]
    fn a_dune_rises_slowly_and_falls_as_steep_as_sand_lies() {
        let mut highest = 0.0_f32;
        let mut steepest = 0.0_f32;
        let mut rises = 0.0_f32;
        for row in 0..60_u8 {
            let z = 40.0 + 2.5 * f32::from(row);
            for column in 0..240_u8 {
                let x = 120.0 + f32::from(column);
                let high = |x: f32, z: f32| dunes([x, z])[0];
                let slope = [
                    (high(x + 0.5, z) - high(x - 0.5, z)),
                    (high(x, z + 0.5) - high(x, z - 0.5)),
                ];
                let steep = (slope[0] * slope[0] + slope[1] * slope[1]).sqrt();
                highest = highest.max(high(x, z));
                if slope[0] < 0.0 {
                    steepest = steepest.max(steep);
                } else {
                    rises = rises.max(steep);
                }
            }
        }
        assert!((6.0..11.0).contains(&highest), "{highest}");
        // 34 degrees, with a little more where two ridges meet.
        assert!((0.55..0.80).contains(&steepest), "{steepest}");
        println!("{highest} high, {steepest} down and {rises} up");
    }

    #[test]
    fn a_table_mountain_is_flat_on_top_and_ends_in_a_cliff() {
        let [x, z, high] = table(0);
        let top = along([x - 30.0, z], [x + 30.0, z], 60);
        assert!(top.iter().all(|height| *height > 0.85 * high), "{top:?}");
        let side = along([x, z], [x, z + 160.0], 160);
        let steepest = side
            .windows(2)
            .map(|two| two[0] - two[1])
            .fold(0.0, f32::max);
        assert!(steepest > 0.10 * high, "{steepest}");
        assert!(side[160] < 0.25 * high, "{}", side[160]);
    }

    #[test]
    fn the_ground_of_the_city_is_flat_and_no_mountain_reaches_it() {
        let map = Map::tamarisk();
        let [west, east, north, south] = super::super::city::FLAT;
        for row in 0..=20_u8 {
            for column in 0..=20_u8 {
                let [across, along] = [column, row].map(|n| f32::from(n) / 20.0);
                let [x, z] = [
                    west + (east - west) * across,
                    north + (south - north) * along,
                ];
                assert_eq!(map.from_town(x, z), 0.0);
                // The land, and not the street or the walk that lies on it.
                let high = super::super::land::height(x, z);
                assert!(high.abs() < 0.12, "{x} {z}: {high}");
                assert!(map.desert(x, z).table < -20.0, "{x} {z}");
            }
        }
    }

    #[test]
    fn what_lies_on_the_ground_goes_by_what_is_there() {
        let map = Map::tamarisk();
        let here = |x: f32, z: f32| (map.desert(x, z), map.ground(x, z));
        let (mut dunes, mut beds, mut old) = (0_u16, 0_u16, 0_u16);
        for row in 0..100_u8 {
            for column in 0..160_u8 {
                let [x, z] = [
                    f32::from(column) * 4.0 - 320.0,
                    f32::from(row) * 4.0 - 190.0,
                ];
                let (desert, ground) = here(x, z);
                if desert.from_town < 30.0 {
                    continue;
                }
                if desert.sand > 1.5 {
                    dunes += 1;
                    assert!(
                        ground.sand > 0.8 && ground.pavement < 0.05,
                        "{x} {z}: {ground:?}"
                    );
                }
                if desert.wash < -1.0 {
                    beds += 1;
                    assert!(
                        ground.sand + ground.gravel + ground.mud > 0.7,
                        "{x} {z}: {ground:?}"
                    );
                }
                old += u16::from(ground.pavement > 0.8);
            }
        }
        assert!(
            dunes > 200 && beds > 60 && old > 300,
            "{dunes} {beds} {old}"
        );
    }
}
