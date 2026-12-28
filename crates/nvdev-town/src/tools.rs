// SPDX-License-Identifier: GPL-3.0-only

//! What cars, buses and things need beside the tools of [`Part`]: sheets that bend, holes with a lip, what a lathe makes, planks with
//! their grain, and dice.

use std::collections::HashMap;

use crate::kit::{Part, Surface, sine_and_cosine};
use crate::map::noise::{chance, noise};
use crate::write::Turn;

pub(crate) type Point = [f32; 3];

/// A count as a number. All counts here are small.
#[allow(clippy::cast_precision_loss, reason = "a count of a few thousand")]
pub(crate) const fn real(count: usize) -> f32 {
    count as f32
}

pub(crate) fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn less(a: Point, b: Point) -> Point {
    [0, 1, 2].map(|n| a[n] - b[n])
}

/// The first and so many times the second.
pub(crate) fn plus(a: Point, b: Point, times: f32) -> Point {
    [0, 1, 2].map(|n| a[n] + b[n] * times)
}

pub(crate) fn mix(a: Point, b: Point, part: f32) -> Point {
    [0, 1, 2].map(|n| a[n] + (b[n] - a[n]) * part)
}

pub(crate) fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn long(a: Point) -> f32 {
    dot(a, a).sqrt()
}

/// The same direction, one long. A direction without a length points up.
pub(crate) fn unit(a: Point) -> Point {
    let far = long(a);
    if far < 1e-9 {
        [0.0, 1.0, 0.0]
    } else {
        a.map(|n| n / far)
    }
}

/// How far a point is outside a shape with straight sides whose corners go round either way. In it the number is below 0.
pub(crate) fn outside(corners: &[[f32; 2]], [x, y]: [f32; 2]) -> f32 {
    let (mut near, mut inner) = (f32::MAX, false);
    for (number, [ax, ay]) in corners.iter().enumerate() {
        let [bx, by] = corners[(number + 1) % corners.len()];
        let [ex, ey] = [bx - ax, by - ay];
        let part = ((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey);
        let part = part.clamp(0.0, 1.0);
        let [dx, dy] = [x - ax - ex * part, y - ay - ey * part];
        near = near.min(dx * dx + dy * dy);
        if (*ay > y) != (by > y) && x < ex * (y - ay) / ey + ax {
            inner = !inner;
        }
    }
    near.sqrt() * if inner { -1.0 } else { 1.0 }
}

/// Numbers by chance, which are the same for the same seed.
#[derive(Debug, Clone)]
pub(crate) struct Dice {
    seed: u32,
    thrown: i32,
}

impl Dice {
    pub(crate) const fn new(seed: u32) -> Self {
        Self { seed, thrown: 0 }
    }

    /// From 0 to 1.
    pub(crate) fn part(&mut self) -> f32 {
        self.thrown += 1;
        chance(self.thrown, 77, self.seed)
    }

    pub(crate) fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.part()
    }

    /// Up to this much to either side.
    pub(crate) fn about(&mut self, most: f32) -> f32 {
        self.between(-most, most)
    }

    /// Whether something happens that does so in this part of all cases.
    pub(crate) fn is(&mut self, part: f32) -> bool {
        self.part() < part
    }

    /// One of so many.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a number from 0 up to a small count"
    )]
    pub(crate) fn one_of(&mut self, count: usize) -> usize {
        ((self.part() * real(count)) as usize).min(count - 1)
    }
}

/// A smooth surface that a net of points pulls into its form: a cubic B-spline both ways. It goes through the edges of the
/// net. The rows go along the first way and the columns along the second.
#[derive(Debug, Clone)]
pub(crate) struct Net {
    pub(crate) rows: Vec<Vec<Point>>,
    /// Whether the first and the last column lie on the plane X 0, behind which the mirror image goes on.
    pub(crate) mirrored: [bool; 2],
}

impl Net {
    /// The point at these parts of the two ways, from 0 to 1.
    pub(crate) fn at(&self, along: f32, around: f32) -> Point {
        let [rows, columns] = [self.rows.len(), self.rows[0].len()];
        let (row, down) = span(along, rows);
        let (column, across) = span(around, columns);
        let point = |row: isize, column: isize| -> Point {
            ends(row, rows, |row| {
                let one = &self.rows[row];
                let mirror = |[x, y, z]: Point| [-x, y, z];
                if column < 0 && self.mirrored[0] {
                    return mirror(one[1]);
                }
                if column.unsigned_abs() >= columns && column > 0 && self.mirrored[1] {
                    return mirror(one[columns - 2]);
                }
                ends(column, columns, |column| one[column])
            })
        };
        let mut sum = [0.0; 3];
        for (n, by_row) in (0..).zip(down) {
            for (m, by_column) in (0..).zip(across) {
                sum = plus(sum, point(row + n, column + m), by_row * by_column);
            }
        }
        sum
    }
}

/// The first of the four points that pull at a place, and how much each does.
fn span(part: f32, count: usize) -> (isize, [f32; 4]) {
    let place = part.clamp(0.0, 1.0) * real(count - 1);
    let whole = place.floor().min(real(count) - 2.0);
    let t = place - whole;
    let [u, square, cube] = [1.0 - t, t * t, t * t * t];
    #[allow(clippy::cast_possible_truncation, reason = "a small whole number")]
    let first = whole as isize - 1;
    let pulls = [
        u * u * u / 6.0,
        (3.0 * cube - 6.0 * square + 4.0) / 6.0,
        (-3.0 * cube + 3.0 * square + 3.0 * t + 1.0) / 6.0,
        cube / 6.0,
    ];
    (first, pulls)
}

/// A point of a row, which goes on straight beyond both ends.
fn ends(number: isize, count: usize, at: impl Fn(usize) -> Point) -> Point {
    match usize::try_from(number) {
        Err(_) => plus(plus([0.0; 3], at(0), 2.0), at(1), -1.0),
        Ok(number) if number < count => at(number),
        Ok(_) => plus(plus([0.0; 3], at(count - 1), 2.0), at(count - 2), -1.0),
    }
}

/// An edge that a cut left: its two ends, and where the surface faces there.
pub(crate) type Edge = [(Point, Point); 2];

/// A point, where the surface faces there, and its place in the picture, each as whole numbers.
type Same = ([i32; 3], [i32; 3], [i32; 2]);

/// A number that is the same for points that are nearly the same.
#[allow(clippy::cast_possible_truncation, reason = "a piece is small")]
fn key(at: Point) -> [i32; 3] {
    at.map(|n| (n * 5e3).round() as i32)
}

/// More tools for a [`Part`].
pub(crate) trait Tools {
    fn sheet(&mut self, cells: [usize; 2], shape: impl Fn(f32, f32) -> Point);
    fn net(&mut self, rows: &[Vec<Point>], soft: f32);
    fn soften(&mut self, first: usize, soft: f32);
    fn cut(&self, keep: impl Fn(Point) -> f32, lip: f32) -> (Part, Vec<Edge>);
    fn mirrored(&self) -> Part;
    fn laid(&mut self, side: f32);
    fn backs(&mut self, first: usize, deep: f32);
    fn lathe(&mut self, middle: Point, turn: &Turn, profile: &[[f32; 2]], sides: usize);
    fn sweep(&mut self, path: &[Point], up: Point, profile: &[[f32; 2]]);
    fn slab(&mut self, outline: &[[f32; 2]], thick: f32, bevel: f32);
    fn plank(&mut self, middle: Point, half: Point, turn: &Turn, dice: &mut Dice);
    fn lump(&mut self, half: Point, round: f32, cells: usize, shape: impl Fn(Point) -> Point);
    fn moved(&mut self, first: usize, by: Point, turn: &Turn);
    fn shifted(&mut self, first: usize, by: [f32; 2]);
    fn shaded(&mut self, light: impl Fn(Point, Point) -> [f32; 3]);
}

impl Tools for Part {
    /// Adds a surface that a rule bends. Both parts go from 0 to 1. It faces to where the second way, turned onto the first
    /// one, drives a screw: with the first to the east and the second to the south it faces up.
    fn sheet(&mut self, cells: [usize; 2], shape: impl Fn(f32, f32) -> Point) {
        let [wide, high] = cells;
        let first = count(self);
        let place = |n: usize, of: usize| real(n) / real(of);
        // True metres along the middle of both ways.
        let run = |steps: usize, at: &dyn Fn(f32) -> Point| {
            let mut sums = vec![0.0];
            for n in 0..steps {
                let way = less(at(place(n + 1, steps)), at(place(n, steps)));
                sums.push(sums[n] + long(way));
            }
            sums
        };
        let across = run(wide, &|a| shape(a, 0.45));
        let down = run(high, &|b| shape(0.5, b));
        for (n, down) in down.into_iter().enumerate() {
            for (m, across) in across.iter().enumerate() {
                let [a, b] = [place(m, wide), place(n, high)];
                let step = 2e-3;
                let way = |low: Point, up: Point| less(up, low);
                let faces = |b: f32| {
                    let along = way(shape(a - step, b), shape(a + step, b));
                    let up = way(shape(a, b - step), shape(a, b + step));
                    cross(up, along)
                };
                let mut normal = faces(b);
                if long(normal) < 1e-7 {
                    // All of the row is one point.
                    normal = faces(if b > 0.5 { b - 0.04 } else { b + 0.04 });
                }
                self.at.push(shape(a, b));
                self.normals.push(unit(normal));
                self.uv.push(self.surface.uv(*across, -down));
            }
        }
        let row = u32::try_from(wide).unwrap_or(0) + 1;
        for n in 0..u32::try_from(high).unwrap_or(0) {
            for m in 0..row - 1 {
                let low = first + n * row + m;
                let four = [low, low + row, low + row + 1, low + 1];
                add_square(self, four);
            }
        }
        fill_tint(self);
    }

    /// Adds what lies between rows of points, each with as many. It faces as [`Tools::sheet`] does, with the rows as the
    /// second way. Edges are sharp where the surface turns by more than `soft`, which is the cosine of the angle.
    fn net(&mut self, rows: &[Vec<Point>], soft: f32) {
        let start = self.triangles.len();
        let first = count(self);
        let columns = rows[0].len();
        let mut down = 0.0;
        for (number, row) in rows.iter().enumerate() {
            if number > 0 {
                let most = row.iter().zip(&rows[number - 1]);
                down += most.fold(0.0_f32, |most, (a, b)| most.max(long(less(*a, *b))));
            }
            let mut across = 0.0;
            for (n, at) in row.iter().enumerate() {
                if n > 0 {
                    let steps = rows.iter().map(|row| long(less(row[n], row[n - 1])));
                    across += steps.fold(0.0, f32::max);
                }
                self.at.push(*at);
                self.normals.push([0.0, 1.0, 0.0]);
                self.uv.push(self.surface.uv(across, -down));
            }
        }
        let row = u32::try_from(columns).unwrap_or(0);
        for n in 0..u32::try_from(rows.len()).unwrap_or(1) - 1 {
            for m in 0..row - 1 {
                let low = first + n * row + m;
                add_square(self, [low, low + row, low + row + 1, low + 1]);
            }
        }
        fill_tint(self);
        self.soften(start, soft);
    }

    /// Gives the triangles from this one on their normals: the mean of what meets at a point, but for edges that are
    /// sharper than the angle with this cosine.
    fn soften(&mut self, first: usize, soft: f32) {
        let faces: Vec<Point> = self.triangles[first..]
            .iter()
            .map(|three| {
                let [a, b, c] = three.map(|n| self.at[n as usize]);
                cross(less(b, a), less(c, a))
            })
            .collect();
        let mut meet: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
        for (number, three) in self.triangles[first..].iter().enumerate() {
            for corner in three {
                let here = meet.entry(key(self.at[*corner as usize])).or_default();
                if here.last() != Some(&number) {
                    here.push(number);
                }
            }
        }
        // Each corner gets a point of its own, or shares the one of a corner that is the same in everything.
        let old = self.triangles.split_off(first);
        let from = old
            .iter()
            .flatten()
            .min()
            .map_or(0, |least| *least as usize);
        let least = self.triangles.iter().flatten().max();
        let from = from.max(least.map_or(0, |most| *most as usize + 1));
        let (at, places, tint) = (self.at.clone(), self.uv.clone(), self.tint.clone());
        self.at.truncate(from);
        self.normals.truncate(from);
        self.uv.truncate(from);
        self.tint.truncate(from);
        let mut made: HashMap<Same, u32> = HashMap::new();
        for (number, three) in old.iter().enumerate() {
            let own = unit(faces[number]);
            let corners = three.map(|corner| {
                let corner = corner as usize;
                let near = meet[&key(at[corner])].iter();
                let near = near.filter(|other| dot(unit(faces[**other]), own) > soft);
                let sum = near.fold([0.0; 3], |sum, other| plus(sum, faces[*other], 1.0));
                let normal = unit(sum);
                #[allow(clippy::cast_possible_truncation, reason = "a piece is small")]
                let place = places[corner].map(|n| (n * 4e3).round() as i32);
                let same = (key(at[corner]), key(normal.map(|n| n * 0.02)), place);
                *made.entry(same).or_insert_with(|| {
                    self.at.push(at[corner]);
                    self.normals.push(normal);
                    self.uv.push(places[corner]);
                    if let Some(tint) = tint.get(corner) {
                        self.tint.push(*tint);
                    }
                    count(self) - 1
                })
            });
            self.triangles.push(corners);
        }
    }

    /// What is left where `keep` is 0 or more. At the cut the surface turns in by `lip`, as pressed steel does, so a gap has
    /// a depth. The edges of the cut come with it, each with the surface to its left.
    fn cut(&self, keep: impl Fn(Point) -> f32, lip: f32) -> (Part, Vec<Edge>) {
        let mut left = Self::new(self.surface);
        let mut edges: Vec<Edge> = Vec::new();
        let mut rims: Vec<[[f32; 2]; 2]> = Vec::new();
        let whole = split(self, &keep);
        let kept: Vec<f32> = whole.at.iter().map(|at| keep(*at)).collect();
        let mut same: HashMap<u32, u32> = HashMap::new();
        for three in &whole.triangles {
            let [a, b, c] = three.map(|n| kept[n as usize]);
            if a >= 0.0 && b >= 0.0 && c >= 0.0 {
                let three = three.map(|n| {
                    *same.entry(n).or_insert_with(|| {
                        copy(&whole, n as usize, &mut left);
                        count(&left) - 1
                    })
                });
                left.triangles.push(three);
                continue;
            }
            // Around the triangle: the corners that stay, and the points where an edge leaves or comes back.
            let mut round: Vec<u32> = Vec::new();
            let (mut leaves, mut comes) = (None, None);
            for n in 0..3 {
                let [one, next] = [three[n], three[(n + 1) % 3]];
                let [here, there] = [one, next].map(|n| kept[n as usize]);
                if here >= 0.0 {
                    copy(&whole, one as usize, &mut left);
                    round.push(count(&left) - 1);
                }
                if (here >= 0.0) != (there >= 0.0) {
                    between(&whole, [one, next], [here, there], &keep, &mut left);
                    let new = count(&left) - 1;
                    round.push(new);
                    *(if here >= 0.0 { &mut leaves } else { &mut comes }) = Some(new as usize);
                }
            }
            for n in 2..round.len() {
                add_triangle(&mut left, [round[0], round[n - 1], round[n]]);
            }
            if let (Some(a), Some(b)) = (leaves, comes)
                && long(less(left.at[a], left.at[b])) > 1e-5
            {
                edges.push([a, b].map(|n| (left.at[n], left.normals[n])));
                rims.push([a, b].map(|n| left.uv[n]));
            }
        }
        if lip > 0.0 {
            for ([a, b], places) in edges.iter().zip(rims) {
                let out = unit(cross(less(b.0, a.0), plus(a.1, b.1, 1.0)));
                let first = count(&left);
                let [low, high] = [a, b].map(|(at, faces)| plus(*at, *faces, -lip));
                let down = left.surface.uv(0.0, lip)[1];
                let deep = places.map(|[u, v]| [u, v + down]);
                let four = [low, high, b.0, a.0];
                for (at, uv) in four
                    .into_iter()
                    .zip([deep[0], deep[1], places[1], places[0]])
                {
                    left.at.push(at);
                    left.normals.push(out);
                    left.uv.push(uv);
                }
                add_square(&mut left, [first, first + 1, first + 2, first + 3]);
            }
        }
        fill_tint(&mut left);
        (left, edges)
    }

    /// The same on the other side of the plane X 0.
    fn mirrored(&self) -> Part {
        let mut other = self.clone();
        for at in other.at.iter_mut().chain(&mut other.normals) {
            at[0] = -at[0];
        }
        for three in &mut other.triangles {
            three.swap(1, 2);
        }
        other
    }

    /// Lays the picture new on every triangle, from the side to which it faces most. The half of a thing that is mirrored
    /// later asks for it with -1, and then the picture goes on over the middle.
    fn laid(&mut self, side: f32) {
        for number in 0..self.triangles.len() {
            let three = self.triangles[number].map(|n| n as usize);
            let faces = three
                .iter()
                .fold([0.0; 3], |sum, n| plus(sum, self.normals[*n], 1.0));
            let faces = faces.map(f32::abs);
            let new = three.map(|n| {
                let [x, y, z] = self.at[n];
                let uv = if faces[1] > faces[0].max(faces[2]) * 0.9 {
                    [z, x * side]
                } else if faces[0] > faces[2] {
                    [z, -y]
                } else {
                    [x * side, -y]
                };
                self.at.push(self.at[n]);
                self.normals.push(self.normals[n]);
                self.uv.push(self.surface.uv(uv[0], uv[1]));
                count(self) - 1
            });
            self.triangles[number] = new;
        }
        fill_tint(self);
    }

    /// Adds the back of the triangles from this one on, so far below them.
    fn backs(&mut self, first: usize, deep: f32) {
        let mut same: HashMap<u32, u32> = HashMap::new();
        for number in first..self.triangles.len() {
            let three = self.triangles[number].map(|n| {
                *same.entry(n).or_insert_with(|| {
                    let n = n as usize;
                    let faces = self.normals[n];
                    self.at.push(plus(self.at[n], faces, -deep));
                    self.normals.push(faces.map(|n| -n));
                    self.uv.push(self.uv[n]);
                    if let Some(tint) = self.tint.get(n).copied() {
                        self.tint.push(tint);
                    }
                    count(self) - 1
                })
            });
            self.triangles.push([three[0], three[2], three[1]]);
        }
    }

    /// Adds what a lathe makes: each point of the profile has its distance from the axis and its height on it. The axis is Y
    /// before the turn. The profile goes up on the outside, and may come down again on the inside.
    fn lathe(&mut self, middle: Point, turn: &Turn, profile: &[[f32; 2]], sides: usize) {
        let rows: Vec<Vec<Point>> = profile
            .iter()
            .map(|[wide, high]| {
                let ring = |n: usize| {
                    let around = real(n % sides) / real(sides) * std::f32::consts::TAU;
                    let [sine, cosine] = sine_and_cosine(around);
                    let at = turn.of([wide * sine, *high, wide * -cosine]);
                    plus(middle, at, 1.0)
                };
                (0..=sides).map(ring).collect()
            })
            .collect();
        self.net(&rows, 0.72);
    }

    /// Adds a profile that is drawn along a path, with closed ends. The profile goes round against the clock when one looks
    /// along the path: its first number is to the left, its second up.
    fn sweep(&mut self, path: &[Point], up: Point, profile: &[[f32; 2]]) {
        let last = path.len() - 1;
        let ring = |n: usize| -> Vec<Point> {
            let way = unit(less(path[(n + 1).min(last)], path[n.saturating_sub(1)]));
            let left = unit(cross(up, way));
            let above = cross(way, left);
            let one = |[a, b]: &[f32; 2]| plus(plus(path[n], left, *a), above, *b);
            profile.iter().chain(profile.first()).map(one).collect()
        };
        let rows: Vec<Vec<Point>> = (0..=last).map(ring).collect();
        self.net(&rows, 0.72);
        let mut end = rows[last].clone();
        end.pop();
        end.reverse();
        self.flat(&end);
        let mut start = rows[0].clone();
        start.pop();
        self.flat(&start);
    }

    /// Adds a flat board of any outline without a hollow. It faces the north at Z 0, goes back by `thick`, and its
    /// edges are cut off by `bevel`. Its grain goes up.
    fn slab(&mut self, outline: &[[f32; 2]], thick: f32, bevel: f32) {
        let start = self.triangles.len();
        let count_of = outline.len();
        let pairs = (0..count_of).map(|n| [outline[n], outline[(n + 1) % count_of]]);
        let area: f32 = pairs.map(|[a, b]| a[0] * b[1] - a[1] * b[0]).sum();
        let mut outline = outline.to_vec();
        if area > 0.0 {
            outline.reverse();
        }
        let side = |n: usize| -> [f32; 2] {
            let [a, b] = [outline[n % count_of], outline[(n + 1) % count_of]];
            let [x, y] = [b[0] - a[0], b[1] - a[1]];
            let far = (x * x + y * y).sqrt().max(1e-6);
            [-y / far, x / far]
        };
        let inner = |n: usize| -> [f32; 2] {
            let [a, b] = [side(n + count_of - 1), side(n)];
            let sum = [a[0] + b[0], a[1] + b[1]];
            let part = 2.0 / (sum[0] * sum[0] + sum[1] * sum[1]).max(0.6);
            [0, 1].map(|k| outline[n % count_of][k] - sum[k] * part * bevel)
        };
        let ring = |from: &dyn Fn(usize) -> [f32; 2], z: f32| -> Vec<Point> {
            (0..=count_of)
                .map(|n| {
                    let [x, y] = from(n % count_of);
                    [x, y, z]
                })
                .collect()
        };
        let own = |n: usize| outline[n];
        let rows = if bevel > 0.0 {
            vec![
                ring(&inner, 0.0),
                ring(&own, bevel),
                ring(&own, thick - bevel),
                ring(&inner, thick),
            ]
        } else {
            vec![ring(&own, 0.0), ring(&own, thick)]
        };
        let mut front = rows[0].clone();
        front.pop();
        let mut back = rows[rows.len() - 1].clone();
        back.pop();
        back.reverse();
        let first = self.at.len();
        self.flat(&front);
        self.flat(&back);
        // The grain of a picture goes to the right, and here it goes up.
        for n in first..self.at.len() {
            let [x, y, _] = self.at[n];
            self.uv[n] = self.surface.uv(y, x);
        }
        let edge = self.at.len();
        self.net(&rows, -1.0);
        for n in edge..self.at.len() {
            let [x, y, z] = self.at[n];
            self.uv[n] = self.surface.uv(y, x + z);
        }
        self.soften(start, 0.66);
    }

    /// Adds a plank whose grain goes along its X, which is its longest side, turned about its middle. Each shows another
    /// place of the picture, and always one board of it.
    fn plank(&mut self, middle: Point, half: Point, turn: &Turn, dice: &mut Dice) {
        let first = self.at.len();
        self.block([0.0; 3], half, 0.004);
        // The boards of a picture are 10 inches wide, and those with paint 5.
        let row = if self.surface.kind == crate::kit::Material::PaintedBoards {
            0.127
        } else {
            0.254
        };
        let by = [
            dice.between(0.0, 2.0),
            row * (real(dice.one_of(8)) + 0.5) + dice.about((row / 2.0 - half[1]).max(0.0) * 0.8),
        ];
        self.shifted(first, by);
        self.moved(first, middle, turn);
    }

    /// Adds a block that is as round as `round` metres, in so many cells a side, which a rule then bends.
    fn lump(&mut self, half: Point, round: f32, cells: usize, shape: impl Fn(Point) -> Point) {
        let start = self.triangles.len();
        for axis in 0..3 {
            for sign in [1.0, -1.0] {
                let rows: Vec<Vec<Point>> = (0..=cells)
                    .map(|n| {
                        let one = |m: usize| -> Point {
                            let [a, b] = [m, n].map(|n| 2.0 * real(n) / real(cells) - 1.0);
                            let mut cube = [0.0; 3];
                            cube[axis] = sign;
                            cube[(axis + 1) % 3] = b;
                            cube[(axis + 2) % 3] = a * sign;
                            let cube: Point = std::array::from_fn(|k| cube[k] * half[k]);
                            let core: Point = std::array::from_fn(|k| {
                                let most = (half[k] - round).max(0.0);
                                cube[k].clamp(-most, most)
                            });
                            shape(plus(core, unit(less(cube, core)), round))
                        };
                        (0..=cells).map(one).collect()
                    })
                    .collect();
                self.net(&rows, -1.0);
            }
        }
        self.soften(start, 0.5);
    }

    /// Turns everything from this point on about 0, 0, 0, and then moves it.
    fn moved(&mut self, first: usize, by: Point, turn: &Turn) {
        self.turn_from(first, by, turn);
    }

    /// Takes another place of the picture, so many metres to the right and down, for everything from this point on.
    fn shifted(&mut self, first: usize, by: [f32; 2]) {
        let by = self.surface.uv(by[0], by[1]);
        for uv in &mut self.uv[first..] {
            *uv = [uv[0] + by[0], uv[1] + by[1]];
        }
    }

    /// Multiplies the tint of every point with a colour by its place and by where it faces.
    fn shaded(&mut self, light: impl Fn(Point, Point) -> [f32; 3]) {
        self.tint.resize(self.at.len(), [255; 4]);
        for (number, tint) in self.tint.iter_mut().enumerate() {
            let by = light(self.at[number], self.normals[number]);
            for (part, by) in tint.iter_mut().zip(by) {
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "held between 0 and 255"
                )]
                let now = (f32::from(*part) * by).round().clamp(0.0, 255.0) as u8;
                *part = now;
            }
        }
    }
}

fn count(part: &Part) -> u32 {
    u32::try_from(part.at.len()).expect("a part has few points")
}

fn fill_tint(part: &mut Part) {
    if !part.tint.is_empty() {
        part.tint.resize(part.at.len(), [255; 4]);
    }
}

/// Adds a triangle, but for one without an area.
fn add_triangle(part: &mut Part, three: [u32; 3]) {
    let [a, b, c] = three.map(|n| part.at[n as usize]);
    if long(cross(less(b, a), less(c, a))) > 1e-9 {
        part.triangles.push(three);
    }
}

fn add_square(part: &mut Part, [a, b, c, d]: [u32; 4]) {
    add_triangle(part, [a, b, c]);
    add_triangle(part, [a, c, d]);
}

/// The part with triangles cut in four where the middle of an edge is on the other side of a cut than both of its ends: a
/// strip that is thinner than a triangle would be lost.
fn split(part: &Part, keep: &impl Fn(Point) -> f32) -> Part {
    let mut now = part.clone();
    for _ in 0..2 {
        let old = std::mem::take(&mut now.triangles);
        let kept: Vec<bool> = now.at.iter().map(|at| keep(*at) >= 0.0).collect();
        for three in old {
            let edges = [0, 1, 2].map(|n| [three[n], three[(n + 1) % 3]].map(|n| n as usize));
            let odd = edges.iter().any(|[a, b]| {
                let middle = mix(now.at[*a], now.at[*b], 0.5);
                kept[*a] == kept[*b] && (keep(middle) >= 0.0) != kept[*a]
            });
            if !odd {
                now.triangles.push(three);
                continue;
            }
            let [ab, bc, ca] = edges.map(|[a, b]| {
                now.at.push(mix(now.at[a], now.at[b], 0.5));
                now.normals
                    .push(unit(mix(now.normals[a], now.normals[b], 0.5)));
                now.uv
                    .push([0, 1].map(|n| f32::midpoint(now.uv[a][n], now.uv[b][n])));
                count(&now) - 1
            });
            let [a, b, c] = three;
            now.triangles
                .extend([[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]);
        }
    }
    now
}

/// Adds a point of another part.
fn copy(from: &Part, number: usize, to: &mut Part) {
    to.at.push(from.at[number]);
    to.normals.push(from.normals[number]);
    to.uv.push(from.uv[number]);
}

/// Adds the point between two corners at which `keep` is 0.
fn between(
    from: &Part,
    ends: [u32; 2],
    kept: [f32; 2],
    keep: &impl Fn(Point) -> f32,
    to: &mut Part,
) {
    // Always from the lower number to the higher, so that both triangles at an edge get the same point.
    let (ends, kept) = if ends[0] < ends[1] {
        (ends, kept)
    } else {
        ([ends[1], ends[0]], [kept[1], kept[0]])
    };
    let [a, b] = ends.map(|n| n as usize);
    let (mut low, mut high, mut kept) = (0.0, 1.0, kept);
    let mut part = 0.5;
    for _ in 0..4 {
        part = low + (high - low) * (kept[0] / (kept[0] - kept[1])).clamp(0.02, 0.98);
        let here = keep(mix(from.at[a], from.at[b], part));
        if (here >= 0.0) == (kept[0] >= 0.0) {
            (low, kept[0]) = (part, here);
        } else {
            (high, kept[1]) = (part, here);
        }
    }
    to.at.push(mix(from.at[a], from.at[b], part));
    let normal = mix(from.normals[a], from.normals[b], part);
    to.normals.push(unit(normal));
    let [u, v] = [0, 1].map(|n| from.uv[a][n] + (from.uv[b][n] - from.uv[a][n]) * part);
    to.uv.push([u, v]);
}

/// Dust on what looks up, dirt near the ground, and a little light and dark by chance: what a thing in the desert gets.
pub(crate) fn weather(seed: u32, foot: f32) -> impl Fn(Point, Point) -> [f32; 3] {
    move |[x, y, z], [_, up, _]| {
        let patch = noise([x * 2.3 + z * 1.7, y * 2.9 - z * 1.1], seed);
        let low = (1.0 - y / foot.max(0.01)).clamp(0.0, 1.0);
        let dirt = (low * (0.45 + 0.5 * patch)).clamp(0.0, 0.8);
        let below = (-up).max(0.0) * 0.35;
        let light = 0.86 + 0.14 * patch - below;
        let earth = [0.62, 0.50, 0.38];
        let dust = up.max(0.0) * 0.25;
        std::array::from_fn(|n| {
            let dusty = 1.0 - dust * (1.0 - [1.0, 0.93, 0.82][n]);
            (light * dusty) * (1.0 - dirt) + earth[n] * dirt
        })
    }
}

/// A part without anything yet.
pub(crate) const fn part(surface: Surface) -> Part {
    Part::new(surface)
}

/// A turn about Z first, then about X, then about Y.
pub(crate) fn turn(x: f32, y: f32, z: f32) -> Turn {
    Turn::new([x, y, z])
}

/// Points on a smooth line that these pull at. It begins at the first and ends at the last.
pub(crate) fn curve(points: &[Point], steps: usize) -> Vec<Point> {
    let net = Net {
        rows: vec![points.to_vec(); 2],
        mirrored: [false; 2],
    };
    (0..=steps)
        .map(|n| net.at(0.0, real(n) / real(steps)))
        .collect()
}

/// Adds a tube of one width.
pub(crate) fn pipe(part: &mut Part, path: &[Point], wide: f32, sides: u32) {
    let path: Vec<(Point, f32)> = path.iter().map(|at| (*at, wide)).collect();
    part.tube(&path, sides);
}

/// Adds a chain between two points: links that lie across each other in turn.
pub(crate) fn link(part: &mut Part, from: Point, to: Point, dice: &mut Dice) {
    let way = less(to, from);
    let far = long(way);
    let count = (0..200_u8)
        .find(|n| f32::from(*n) * 0.066 >= far)
        .unwrap_or(200)
        .max(1);
    for n in 0..count {
        let at = plus(from, way, (f32::from(n) + 0.5) / f32::from(count));
        let half = if n % 2 == 0 {
            [0.012, 0.039, 0.004]
        } else {
            [0.004, 0.039, 0.012]
        };
        let lean = turn(way[2] / far, 0.0, -way[0] / far + dice.about(0.05));
        part.block_turned(at, half, 0.0, &lean);
    }
}

/// Adds a low heap of earth around the foot of something.
pub(crate) fn mound(part: &mut Part, at: Point, wide: f32, high: f32, dice: &mut Dice) {
    let shift = dice.between(0.0, 90.0);
    let rows: Vec<Vec<Point>> = [(1.0, 0.0), (0.72, 0.35), (0.40, 0.85), (0.0, 1.0)]
        .into_iter()
        .map(|(out, up)| {
            let ring = |n: u8| {
                let [sine, cosine] =
                    sine_and_cosine(f32::from(n % 10) * std::f32::consts::TAU / 10.0);
                let rough = 0.75 + 0.5 * noise([sine * 1.4 + shift, cosine * 1.4], 3);
                let far = wide * out * rough;
                [
                    at[0] + far * sine,
                    at[1] + high * up * rough,
                    at[2] - far * cosine,
                ]
            };
            (0..=10_u8).map(ring).collect()
        })
        .collect();
    part.net(&rows, 0.0);
}

/// Adds a board with this outline, whose grain goes up. It shows a place of its own of the picture, and one board of it.
pub(crate) fn board(
    part: &mut Part,
    outline: &[[f32; 2]],
    thick: f32,
    at: Point,
    by: &Turn,
    dice: &mut Dice,
) {
    let first = part.at.len();
    // Nobody sees the bevel of a thin one, and a fence has twenty.
    part.slab(outline, thick, if thick > 0.02 { 0.003 } else { 0.0 });
    // The middle of a board in the picture is where the middle of this one has to be.
    let row = if part.surface.kind == crate::kit::Material::PaintedBoards {
        0.127
    } else {
        0.254
    };
    let ends = outline
        .iter()
        .fold([f32::MAX, f32::MIN], |[low, high], [x, _]| {
            [low.min(*x), high.max(*x)]
        });
    let middle = f32::midpoint(ends[0], ends[1]);
    let spare = ((row - (ends[1] - ends[0])) / 2.0).max(0.0) * 0.7;
    let down = row * (real(dice.one_of(8)) + 0.5) - middle + dice.about(spare);
    part.shifted(first, [dice.between(0.0, 2.0), down]);
    part.moved(first, at, by);
}

/// Lays a bright frame around a window, along the edges that a cut left.
pub(crate) fn trim(all: &mut Part, edges: &[Edge], wide: f32) {
    let start = all.triangles.len();
    for [(a, up_a), (b, up_b)] in edges {
        let way = plus(*b, *a, -1.0);
        // From the hole to the steel.
        let back = |up: &Point| unit(cross(*up, way));
        let place = |at: Point, up: &Point, over: f32, high: f32| {
            plus(plus(at, back(up), over * wide), *up, high)
        };
        let rows: Vec<Vec<Point>> = [(-0.35, -0.010), (-0.05, 0.010), (1.0, 0.001)]
            .map(|(over, high)| vec![place(*b, up_b, over, high), place(*a, up_a, over, high)])
            .into();
        all.net(&rows, 0.3);
    }
    all.soften(start, 0.3);
}

/// How far a point is outside a hole with teeth. The hole has one tooth for each part, which says how deep it is.
pub(crate) fn star([x, y]: [f32; 2], teeth: &[f32], size: f32) -> f32 {
    let far = (x * x + y * y).sqrt();
    // A number that goes once around without an angle: 0 to 4.
    let sum = x.abs() + y.abs() + 1e-6;
    let quarter = y / sum;
    let around = if x >= 0.0 {
        1.0 + quarter
    } else {
        3.0 - quarter
    };
    let place = around / 4.0 * real(teeth.len());
    let whole = place.floor();
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a small number above 0"
    )]
    let number = whole as usize;
    let [a, b] = [number, number + 1].map(|n| teeth[n % teeth.len()]);
    far - size * (a + (b - a) * (place - whole))
}
