// SPDX-License-Identifier: GPL-3.0-only

//! The cliffs of the table mountains, and what fell from them.
//!
//! The rock lies in beds: hard ones that stand out, and soft ones between them that are washed back. Joints go down through
//! all of them. It breaks along both, so a cliff is made of blocks with sharp sides, and its upper edge is a broken line. How
//! thick the beds are and how far the joints are apart is a choice.

use super::rock::{beds, hull};
use super::shape::{
    Dice, Point, Seen, Stone, cross, dot, less, lit, long, number, paint, plus, shade, stone, tidy,
    tone, unit,
};
use crate::kit::{Map, Part, Solid, sine_and_cosine};
use crate::map::noise::{chance, noise, smooth};
use crate::write::Turn;

use std::f32::consts::TAU;

/// The land ends here: in the west, the east, the north and the south.
const ENDS: [f32; 4] = [-409.0, 409.0, -584.5, 233.5];
/// From one place to the next where the ground beside a cliff is measured, in metres.
const APART: f32 = 2.4;
/// About how long a piece of a cliff is.
const LONG: f32 = 86.0;
/// How far back a wall may go, so that the slope of the land stays behind it.
const BACK: f32 = -1.5;

/// The walls around the table mountain with this number, as pieces with their names and where they are in the town. The
/// picture of the land would be drawn out on what is so steep.
pub(super) fn cliffs(map: &Map, table: u8) -> Vec<(String, [f32; 2], Seen)> {
    let wall = Wall::new(map, table);
    let columns = wall.columns();
    let mut all = Vec::new();
    let mut first = 0;
    while first + 1 < columns.len() {
        // A piece ends where a joint is.
        let far_enough = |n: &usize| columns[*n].along - columns[first].along > LONG;
        let ends =
            (first + 1..columns.len()).find(|n| far_enough(n) && columns[*n].place == Place::Last);
        let rest = |n: &usize| wall.around - columns[*n].along > 0.4 * LONG;
        let last = ends.filter(rest).unwrap_or(columns.len() - 1);
        let mine = &columns[first..=last];
        let ends = [mine[0].along, mine[mine.len() - 1].along];
        let mut near = wall.part(mine, &wall.rows());
        first = last;
        if near.triangles.is_empty() {
            continue;
        }
        let few: Vec<Column> = mine
            .iter()
            .filter(|column| column.place == Place::Middle)
            .copied()
            .collect();
        let few: Vec<Column> = [&mine[..1], &few, &mine[mine.len() - 1..]].concat();
        let mut far = wall.part(&few, &wall.few_rows());
        let mut solid = vec![Solid::Mesh(near.at.clone(), near.triangles.clone())];
        let seed = 0x900 + 32 * u32::from(table) + number(all.len());
        wall.rubble(map, ends, [&mut near, &mut far], &mut solid, seed);
        let [west, east, north, south] = near.at.iter().fold(
            [f32::MAX, f32::MIN, f32::MAX, f32::MIN],
            |[west, east, north, south], [x, _, z]| {
                [west.min(*x), east.max(*x), north.min(*z), south.max(*z)]
            },
        );
        let middle = [f32::midpoint(west, east), f32::midpoint(north, south)];
        let from_here = |at: &mut Point| *at = [at[0] - middle[0], at[1], at[2] - middle[1]];
        near.at.iter_mut().for_each(from_here);
        far.at.iter_mut().for_each(from_here);
        for one in &mut solid {
            match one {
                Solid::Mesh(points, _) | Solid::Hull(points) => {
                    points.iter_mut().for_each(from_here);
                }
                Solid::Box { .. } => {}
            }
        }
        let seen = Seen {
            solid,
            far: vec![far],
            near: vec![near],
        };
        all.push((format!("cliff_{table}_{}", all.len()), middle, seen));
    }
    all
}

/// All the walls as they are seen from where they are not loaded: behind the others, each block with one column.
pub(super) fn afar(map: &Map, [middle_x, middle_z]: [f32; 2]) -> Part {
    let mut all = Part::new(beds());
    for table in 0..Map::TABLES {
        let wall = Wall::new(map, table);
        let columns = wall.columns();
        let columns = columns
            .into_iter()
            .filter(|column| column.place == Place::Middle);
        let mut few: Vec<Column> = columns
            .map(|column| Column {
                lean: BACK - 0.4 - 0.35 * (2.4 - column.lean).max(0.0),
                place: Place::Behind,
                ..column
            })
            .collect();
        few.push(Column {
            along: few[0].along + wall.around,
            ..few[0]
        });
        all.append(&wall.part(&few, &wall.few_rows()));
    }
    for (at, uv) in all.at.iter_mut().zip(&mut all.uv) {
        *at = [at[0] - middle_x, at[1], at[2] - middle_z];
        // So small that a picture of the whole rock has one colour: from afar one would see how it goes on and on.
        *uv = uv.map(|n| 12.0 * n);
    }
    // The light of the sky fills the shadows between here and there.
    for normal in &mut all.normals {
        *normal = unit(plus(*normal, [0.0, 1.0, 0.0], 0.6));
    }
    all
}

/// A bed of the rock: its lowest and its highest place, how far it stands out, and its colour.
struct Bed {
    from: f32,
    to: f32,
    out: f32,
    colour: [f32; 3],
}

/// A column of points from the foot of a wall to its edge.
#[derive(Clone, Copy)]
struct Column {
    /// How far along the wall it is.
    along: f32,
    /// How far its block stands out.
    lean: f32,
    /// So much is broken off at the edge.
    lower: f32,
    /// The number of its block, from which comes what is broken in it.
    block: i32,
    place: Place,
}

/// Where a column is in its block.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Anywhere,
    /// In the middle, where the far model has one too.
    Middle,
    /// The last one before a joint.
    Last,
    /// Inside a joint that has opened.
    Joint,
    /// In the wall that stands behind the others.
    Behind,
}

/// How high a row of points is: at the foot, at this height, or on the edge and behind it.
#[derive(Clone, Copy)]
enum Row {
    Foot,
    At(f32),
    Edge(f32),
    Behind,
}

/// The wall around one mountain.
struct Wall {
    table: u8,
    around: f32,
    /// Places at even distances along it, with the ground beside them.
    stands: Vec<Stands>,
    beds: Vec<Bed>,
}

impl Wall {
    fn new(map: &Map, table: u8) -> Self {
        let (edge, around) = outline(map, table);
        let count = edge.len();
        let mut stands: Vec<Stands> = (0..count)
            .map(|n| {
                let [before, after] = [edge[(n + count - 1) % count], edge[(n + 1) % count]];
                Stands::new(map, edge[n], [before, after])
            })
            .collect();
        // The ground has steps that a cliff has not.
        let even = |of: fn(&Stands) -> f32| -> Vec<f32> {
            let near = |n: usize| (0..7).map(move |m| (n + count + m - 3) % count);
            (0..count)
                .map(|n| near(n).map(|n| of(&stands[n])).sum::<f32>() / 7.0)
                .collect()
        };
        let [feet, tops] = [even(|one| one.foot), even(|one| one.top)];
        let high = map.table(table)[2];
        for (one, (foot, top)) in stands.iter_mut().zip(feet.into_iter().zip(tops)) {
            one.foot = foot.min(one.foot) - 0.9;
            one.top = top.max(one.foot + 0.3 * high);
        }
        let low = stands.iter().map(|one| one.foot).fold(f32::MAX, f32::min);
        let high = stands.iter().map(|one| one.top).fold(f32::MIN, f32::max);
        Self {
            table,
            around,
            stands,
            beds: lie(low, high + 1.0, &mut Dice::new(0x600 + u32::from(table))),
        }
    }

    /// The blocks between the joints, each with a column at both sides and some between them.
    fn columns(&self) -> Vec<Column> {
        let mut dice = Dice::new(0x640 + u32::from(self.table));
        let mut all: Vec<Column> = Vec::new();
        let mut from = 0.0;
        let mut block = 0;
        while from < self.around {
            let mut wide = dice.between(2.4, 9.0);
            if self.around - from - wide < 2.4 {
                wide = self.around - from;
            }
            // Some towers stand out together.
            let tower = noise([from / 21.0, 0.5], 700 + u32::from(self.table));
            let out = 2.6 * (smooth(tower, 0.25, 0.75) - 0.5) + dice.about(1.0);
            let turns = dice.about(0.11);
            let lower = if dice.is(0.34) {
                dice.between(0.5, 2.6)
            } else {
                dice.between(0.0, 0.3)
            };
            let open = dice.is(0.42);
            let gap = if open { 0.32 } else { 0.10 };
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a block is some metres wide"
            )]
            let many = (wide / 3.0).round().max(1.0) as u8 + 1;
            for n in 0..=many {
                let part = f32::from(n) / f32::from(many);
                let along = from + gap + (wide - 2.0 * gap) * part;
                let inner = n > 0 && n < many;
                all.push(Column {
                    along,
                    lean: out
                        + turns * wide * (part - 0.5)
                        + if inner { dice.about(0.22) } else { 0.0 },
                    lower,
                    block,
                    place: if n == many {
                        Place::Last
                    } else if n == many.div_ceil(2).min(many - 1) {
                        Place::Middle
                    } else {
                        Place::Anywhere
                    },
                });
            }
            from += wide;
            if open && from < self.around - 0.01 {
                all.push(Column {
                    along: from,
                    lean: out.min(0.2) - dice.between(1.0, 2.0),
                    lower: lower + 0.7,
                    block,
                    place: Place::Joint,
                });
            }
            block += 1;
        }
        // Around the mountain it ends where it began.
        all.push(Column {
            along: all[0].along + self.around,
            ..all[0]
        });
        all
    }

    /// Every bed has a row at its foot and one at its upper end, so its edges are sharp.
    fn rows(&self) -> Vec<Row> {
        let beds = self.beds.iter();
        let beds = beds.flat_map(|bed| [bed.from + 0.05, bed.to - 0.05]);
        let all = [Row::Foot].into_iter().chain(beds.map(Row::At));
        all.chain([Row::Edge(0.0), Row::Edge(1.2), Row::Behind])
            .collect()
    }

    /// One row in the middle of each bed.
    fn few_rows(&self) -> Vec<Row> {
        let beds = self.beds.iter().map(|bed| f32::midpoint(bed.from, bed.to));
        let all = [Row::Foot].into_iter().chain(beds.map(Row::At));
        all.chain([Row::Edge(0.0), Row::Behind]).collect()
    }

    fn bed(&self, up: f32) -> usize {
        let below = self.beds.iter().take_while(|bed| bed.to < up).count();
        below.min(self.beds.len() - 1)
    }

    /// The ground beside a place along the wall.
    fn stand(&self, along: f32) -> Here<'_> {
        let count = self.stands.len();
        #[allow(clippy::cast_precision_loss, reason = "a wall has some hundred places")]
        let at = along / self.around * count as f32;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "along a wall every number is positive"
        )]
        let first = at as usize;
        #[allow(clippy::cast_precision_loss, reason = "a wall has some hundred places")]
        let part = at - first as f32;
        let two = [first % count, (first + 1) % count].map(|n| &self.stands[n]);
        let mix = |of: fn(&Stands) -> f32| of(two[0]) + (of(two[1]) - of(two[0])) * part;
        Here {
            at: [mix(|one| one.at[0]), mix(|one| one.at[1])],
            out: unit(plus(two[0].out.map(|n| n * (1.0 - part)), two[1].out, part)),
            foot: mix(|one| one.foot),
            top: mix(|one| one.top),
            two,
        }
    }

    /// Joins these columns and rows. What lies beyond the land is left out.
    fn part(&self, columns: &[Column], rows: &[Row]) -> Part {
        let mut part = Part::new(beds());
        for column in columns {
            let here = self.stand(column.along);
            for row in rows {
                self.point(&mut part, column, &here, *row);
            }
        }
        part.normals = vec![[0.0; 3]; part.at.len()];
        let high = rows.len();
        for column in 0..columns.len() - 1 {
            let beyond = [column, column + 1].iter().any(|column| {
                let [x, _, z] = part.at[column * high];
                x < ENDS[0] || x > ENDS[1] || z < ENDS[2] || z > ENDS[3]
            });
            if beyond {
                continue;
            }
            for row in 0..high - 1 {
                let low = column * high + row;
                let [a, b, c, d] = [low, low + high, low + high + 1, low + 1].map(number);
                for three in [[a, c, b], [a, d, c]] {
                    let [a, b, c] = three.map(|n| part.at[n as usize]);
                    if long(cross(less(b, a), less(c, a))) > 1e-3 {
                        part.triangles.push(three);
                    }
                }
            }
        }
        sharpen(&mut part);
        tidy(&mut part);
        part
    }

    fn point(&self, part: &mut Part, column: &Column, here: &Here, row: Row) {
        let seed = 200 + 10 * u32::from(self.table);
        // The one behind is a little lower, so that it is not seen over the edge of the other.
        let afar = column.place == Place::Behind;
        let less = if afar { 0.45 } else { 0.0 };
        let edge = (here.top + 0.35 - column.lower).max(here.foot + 1.0) - less;
        let up = match row {
            Row::Foot => here.foot,
            Row::At(up) => up.clamp(here.foot, edge),
            Row::Edge(_) | Row::Behind => edge,
        };
        let high = (up - here.foot) / (edge - here.foot);
        // What is left of a bed at the edge breaks off with the one below it.
        let last = self.bed(edge);
        let thin = last > 0 && self.beds[last].from > edge - 0.7;
        let number = self.bed(up).min(if thin { last - 1 } else { last });
        let bed = &self.beds[number];
        let along = column.along;
        let lean = if afar {
            column.lean
        } else {
            // In some blocks a whole bed broke out.
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_possible_wrap,
                reason = "a wall has fewer than 40 beds"
            )]
            let [gone, much] = [0, 90].map(|n| chance(column.block, number as i32 + n, seed + 1));
            let gone = if gone < 0.13 { 0.6 + 0.9 * much } else { 0.0 };
            let small = noise([along / 1.7, up / 1.3], seed + 2) - 0.5;
            let lean = 1.5 - 1.2 * high + column.lean + bed.out - gone + 0.35 * small;
            // Where the land comes down less steeply the wall stands before it.
            lean.max(BACK).max(here.covers(up))
        };
        let (far, up) = match row {
            // It goes on below the ground, for where that is too far away to be loaded.
            Row::Foot => (lean, up - 5.0),
            Row::At(_) => (lean, up),
            Row::Edge(back) if back <= 0.0 => (lean, up),
            Row::Edge(back) => ((lean - back).max(-3.6), up + 0.08),
            Row::Behind => (-7.5, up - 0.5),
        };
        let [x, z] = here.at;
        part.at
            .push([x + here.out[0] * far, up, z + here.out[2] * far]);
        // The picture is twice as large as it is on a stone, for a wall that is seen from far away.
        let down = if matches!(row, Row::Edge(_) | Row::Behind) {
            up - far
        } else {
            up
        };
        part.uv.push(
            part.surface
                .uv(f32::midpoint(along, lean), -0.5 * (down + 0.6 * lean)),
        );
        // Curtains of the dark film are where water runs over the edge, and a joint is dark.
        let runs = noise([along / 1.9, up / 30.0], seed + 6);
        let wet = noise([along / 24.0, 0.5], seed + 7);
        let curtain = smooth(runs + 0.45 * (wet - 0.5), 0.60, 0.86) * smooth(high, 0.10, 0.65);
        let soft = if bed.out < 0.0 { 0.80 } else { 1.0 };
        let below = if up > bed.to - 0.2 && bed.out < 0.0 {
            0.82
        } else {
            1.0
        };
        let own = 0.90 + 0.12 * chance(column.block, 71, seed);
        let joint = if column.place == Place::Joint {
            0.55
        } else {
            1.0
        };
        let light = own * soft * below * joint * (1.0 - 0.30 * curtain) * (0.88 + 0.12 * high);
        let [red, green, blue] = lit(bed.colour, light);
        part.tint
            .push(tone([red, green + 0.02 * curtain, blue + 0.05 * curtain]));
    }

    /// Adds what fell from a part of the wall: a few blocks as large as a car, which rolled farthest, more of the size of a
    /// chest, and many small ones that lie beside those that stopped them.
    fn rubble(
        &self,
        map: &Map,
        [from, to]: [f32; 2],
        [near, far]: [&mut Part; 2],
        solid: &mut Vec<Solid>,
        seed: u32,
    ) {
        let mut dice = Dice::new(seed);
        // So many of each size, and half of the size of the smallest and the largest of them.
        let kinds = [
            (9_u8, [0.8, 1.9], 4),
            (80, [0.22, 0.7], 2),
            (250, [0.07, 0.22], 1),
        ];
        // Most of it came down in a few places, where the wall broke last.
        let falls: Vec<f32> = (0..4).map(|_| dice.between(from + 4.0, to - 4.0)).collect();
        let mut lies: Vec<([f32; 2], f32)> = Vec::new();
        for (many, [small, large], cells) in kinds {
            for _ in 0..many {
                let chosen = dice.part();
                // There are more small ones than large ones of every kind.
                let size = small + (large - small) * chosen * chosen;
                let mut along = dice.between(from, to);
                if dice.is(0.62) {
                    let fall = falls[usize::from(dice.is(0.5)) + 2 * usize::from(dice.is(0.4))];
                    along = (fall + dice.about(5.0) + dice.about(4.0)).clamp(from, to);
                }
                let here = self.stand(along);
                let away = 2.2 + dice.part() * (10.0 + 18.0 * (size / 1.2).min(1.0));
                let mut at = [0, 1].map(|n| here.at[n] + here.out[2 * n] * away);
                if cells == 1 && !lies.is_empty() && dice.is(0.5) {
                    #[allow(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        clippy::cast_precision_loss,
                        reason = "a number of a stone"
                    )]
                    let beside = (dice.part() * lies.len().min(50) as f32) as usize % lies.len();
                    let (middle, wide) = lies[beside];
                    let [sine, cosine] = sine_and_cosine(dice.between(0.0, TAU));
                    let away = 0.7 * wide + 1.6 * dice.part();
                    at = [middle[0] + cosine * away, middle[1] + sine * away];
                }
                let half = [
                    size * dice.between(0.95, 1.5),
                    size * dice.between(0.55, 0.95),
                    size * dice.between(0.7, 1.1),
                ];
                let form = Stone::new(half, 5, 0.14, &mut dice);
                let turn = Turn::new([dice.about(0.5), dice.about(3.0), dice.about(0.5)]);
                let deep = dice.between(0.15, 0.6);
                let light = dice.between(0.74, 1.0);
                let bed = &self.beds[usize::from(many) * lies.len() % self.beds.len()];
                let own = lit(bed.colour, light);
                let [x, z] = at;
                if !lies_free(map, at) {
                    continue;
                }
                lies.push((at, half[0]));
                let ground = map.height(x, z);
                let middle = [x, ground + half[1] * deep, z];
                let add = |part: &mut Part, cells: u8| {
                    let first = part.at.len();
                    stone(part, &form, middle, &turn, cells, ground - 0.8);
                    paint(part, first, |at, normal| {
                        let below = 0.80 + 0.20 * smooth(normal[1], -0.8, 0.3);
                        lit(own, below * shade(at[1] - ground, 0.35))
                    });
                    first
                };
                let first = add(near, cells);
                if cells == 4 {
                    solid.push(hull(near, first));
                    add(far, 1);
                }
            }
        }
        tidy(near);
        tidy(far);
    }
}

/// Whether a stone may lie there: on the slope, and not in a wash or in the town.
fn lies_free(map: &Map, [x, z]: [f32; 2]) -> bool {
    let desert = map.desert(x, z);
    let on_land = x > ENDS[0] + 2.0 && x < ENDS[1] - 2.0 && z > ENDS[2] + 2.0 && z < ENDS[3] - 2.0;
    on_land && desert.table < -1.0 && desert.wash > 1.5 && desert.from_town > 14.0
}

/// Lays beds from one height to another.
fn lie(low: f32, high: f32, dice: &mut Dice) -> Vec<Bed> {
    /// What the colour of the rock is multiplied with.
    const RED: [f32; 3] = [1.0, 0.80, 0.68];
    const BUFF: [f32; 3] = [1.0, 0.96, 0.89];
    const SHALE: [f32; 3] = [0.92, 0.78, 0.68];
    let mut all = Vec::new();
    let mut from = low;
    let mut hard = true;
    while from < high {
        let [thick, out] = if hard {
            // Now and then one is as thick as a house is high.
            let thick = if dice.is(0.38) {
                dice.between(4.6, 8.0)
            } else {
                dice.between(1.1, 3.0)
            };
            [thick, dice.between(0.15, 0.75)]
        } else {
            [dice.between(0.45, 1.2), dice.between(-0.80, -0.25)]
        };
        // Most hard beds are red, and one in four is pale.
        let pale = if dice.is(0.26) {
            dice.between(0.7, 1.0)
        } else {
            dice.between(0.0, 0.35)
        };
        let colour = if hard {
            [0, 1, 2].map(|n| RED[n] + (BUFF[n] - RED[n]) * pale)
        } else {
            SHALE
        };
        all.push(Bed {
            from,
            to: from + thick,
            out,
            colour,
        });
        from += thick;
        hard = !hard;
    }
    all
}

/// The ground at one place of a cliff.
struct Stands {
    at: [f32; 2],
    out: Point,
    foot: f32,
    top: f32,
    /// How high it is at every half metre from 2 metres behind the edge on.
    ground: [f32; 21],
}

impl Stands {
    fn new(map: &Map, [x, z]: [f32; 2], [before, after]: [[f32; 2]; 2]) -> Self {
        // The outline goes from the east over the south, so outside is to the left of who follows it.
        let way = unit([after[0] - before[0], 0.0, after[1] - before[1]]);
        let out = [way[2], 0.0, -way[0]];
        let ground = |far: f32| map.height(x + out[0] * far, z + out[2] * far);
        // Farther in the next step of the mountain begins.
        let [edge, back] = [ground(-5.0), ground(-7.0)];
        Self {
            at: [x, z],
            out,
            foot: ground(1.6),
            top: if back > edge + 1.5 { edge } else { back },
            ground: std::array::from_fn(|n| {
                ground(0.5 * f32::from(u8::try_from(n).unwrap_or(0)) - 2.0)
            }),
        }
    }

    /// How far out something of this height has to be so that no steep land is before it.
    fn covers(&self, up: f32) -> f32 {
        let steep = |n: usize| {
            let next = self.ground[(n + 2).min(20)];
            self.ground[n] > up - 0.1 && self.ground[n] - next > 0.95
        };
        let last = (0..19_u8).rev().find(|n| steep(usize::from(*n)));
        last.map_or(f32::MIN, |n| 0.5 * f32::from(n) - 1.2)
    }
}

/// A place between two of those.
struct Here<'a> {
    at: [f32; 2],
    out: Point,
    foot: f32,
    top: f32,
    two: [&'a Stands; 2],
}

impl Here<'_> {
    fn covers(&self, up: f32) -> f32 {
        self.two[0].covers(up).max(self.two[1].covers(up))
    }
}

/// Gives a wall the normals of its own triangles. Those that meet in a flat angle are one face, and between the others is an
/// edge.
fn sharpen(part: &mut Part) {
    let faces: Vec<Point> = part
        .triangles
        .iter()
        .map(|three| {
            let [a, b, c] = three.map(|n| part.at[n as usize]);
            cross(less(b, a), less(c, a))
        })
        .collect();
    let mut around = vec![Vec::new(); part.at.len()];
    for (n, three) in part.triangles.iter().enumerate() {
        for point in three {
            around[*point as usize].push(n);
        }
    }
    // The points that each one became, with the normal of each.
    let mut now: Vec<Vec<(Point, u32)>> = vec![Vec::new(); part.at.len()];
    for n in 0..part.triangles.len() {
        let own = unit(faces[n]);
        for corner in 0..3 {
            let old = part.triangles[n][corner] as usize;
            let near = around[old].iter().map(|n| faces[*n]);
            let near = near.filter(|face| dot(unit(*face), own) > 0.80);
            let normal = unit(near.fold([0.0; 3], |sum, face| plus(sum, face, 1.0)));
            let same = now[old]
                .iter()
                .find(|(other, _)| dot(*other, normal) > 0.999);
            part.triangles[n][corner] = if let Some((_, point)) = same {
                *point
            } else {
                let point = if now[old].is_empty() {
                    part.normals[old] = normal;
                    number(old)
                } else {
                    part.at.push(part.at[old]);
                    part.uv.push(part.uv[old]);
                    part.tint.push(part.tint[old]);
                    part.normals.push(normal);
                    number(part.at.len() - 1)
                };
                now[old].push((normal, point));
                point
            };
        }
    }
}

/// Where the cliff of a mountain is, all around it, as places at even distances, and how long it is.
fn outline(map: &Map, table: u8) -> (Vec<[f32; 2]>, f32) {
    const WAYS: u16 = 720;
    let [middle_x, middle_z, _] = map.table(table);
    let fine: Vec<[f32; 2]> = (0..WAYS)
        .map(|n| {
            let [sine, cosine] = sine_and_cosine(f32::from(n) / f32::from(WAYS) * TAU);
            let at = |far: f32| [middle_x + cosine * far, middle_z + sine * far];
            let inside = |far: f32| {
                let [x, z] = at(far);
                map.in_table(table, x, z).is_some_and(|inside| inside > 0.0)
            };
            // From the middle on until it ends.
            let mut far = 2.0;
            while far < 170.0 && inside(far + 1.0) {
                far += 1.0;
            }
            let [mut low, mut most] = [far, far + 1.0];
            for _ in 0..6 {
                let half = f32::midpoint(low, most);
                if inside(half) {
                    low = half;
                } else {
                    most = half;
                }
            }
            at(low)
        })
        .collect();
    let step = |[from, to]: [[f32; 2]; 2]| long([to[0] - from[0], 0.0, to[1] - from[1]]);
    let sides = || {
        let next = fine.iter().skip(1).chain(&fine[..1]);
        fine.iter().zip(next).map(|(from, to)| [*from, *to])
    };
    let around: f32 = sides().map(step).sum();
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a mountain is smaller than a kilometre"
    )]
    let count = (around / APART).round() as u16;
    let mut wanted = (0..count).map(|n| around * f32::from(n) / f32::from(count));
    let mut even = Vec::new();
    let mut next = wanted.next();
    let mut gone = 0.0;
    for [from, to] in sides() {
        let long = step([from, to]);
        while let Some(at) = next.filter(|at| *at < gone + long) {
            let part = (at - gone) / long;
            even.push([0, 1].map(|n| from[n] + (to[n] - from[n]) * part));
            next = wanted.next();
        }
        gone += long;
    }
    (even, around)
}
