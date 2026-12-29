// SPDX-License-Identifier: GPL-3.0-only

//! How far each place is from a skin: a grid of distances, so that cloth finds the body below it at once.

use super::math::{V, cross, dot, less, mix, plus, real, unit};
use crate::kit::Part;

/// From one node of the grid to the next.
const STEP: f32 = 0.014;
/// How far the grid goes beyond the skin.
const ROOM: f32 = 0.11;
/// The triangle of a node that has none yet.
const NONE: u32 = u32::MAX;

/// The distances from some of the triangles of a skin, below 0 inside of it.
#[derive(Debug, Clone)]
pub(super) struct Field {
    low: V,
    size: [usize; 3],
    far: Vec<f32>,
    near: Vec<u32>,
    corners: Vec<[Corner; 3]>,
    numbers: Vec<[u32; 3]>,
}

#[derive(Debug, Clone, Copy)]
struct Corner {
    at: V,
    normal: V,
}

/// The spot of a skin that is nearest to a point.
#[derive(Debug, Clone, Copy)]
pub(super) struct Near {
    /// How far it is, below 0 from inside.
    pub(super) far: f32,
    /// The points of the triangle, and how much each has of the spot.
    pub(super) of: [(u32, f32); 3],
}

impl Field {
    /// The field of these triangles of a skin.
    pub(super) fn new(skin: &Part, triangles: impl Iterator<Item = [u32; 3]>) -> Self {
        let numbers: Vec<[u32; 3]> = triangles.collect();
        let corner = |number: u32| Corner {
            at: skin.at[number as usize],
            normal: skin.normals[number as usize],
        };
        let corners: Vec<[Corner; 3]> = numbers.iter().map(|three| three.map(corner)).collect();
        let points = corners.iter().flatten().map(|corner| corner.at);
        let (mut low, mut high) = ([f32::MAX; 3], [f32::MIN; 3]);
        for at in points {
            low = [0, 1, 2].map(|n| low[n].min(at[n]));
            high = [0, 1, 2].map(|n| high[n].max(at[n]));
        }
        if corners.is_empty() {
            (low, high) = ([0.0; 3], [0.0; 3]);
        }
        // All fields have their nodes at the same places, so one can ask another.
        let low = low.map(|n| ((n - ROOM) / STEP).floor() * STEP);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a body is a few hundred steps high"
        )]
        let size = [0, 1, 2].map(|n| ((high[n] + ROOM - low[n]) / STEP).ceil() as usize + 2);
        let mut field = Self {
            low,
            size,
            far: vec![f32::MAX; size[0] * size[1] * size[2]],
            near: vec![NONE; size[0] * size[1] * size[2]],
            corners,
            numbers,
        };
        field.begin();
        field.spread();
        field.sign();
        field
    }

    const fn node(&self, [x, y, z]: [usize; 3]) -> usize {
        (z * self.size[1] + y) * self.size[0] + x
    }

    fn at(&self, node: [usize; 3]) -> V {
        [0, 1, 2].map(|n| self.low[n] + real(node[n]) * STEP)
    }

    /// The nodes beside each triangle learn how far it is.
    fn begin(&mut self) {
        for number in 0..self.corners.len() {
            let three = self.corners[number].map(|corner| corner.at);
            let ends = [0, 1, 2].map(|n| {
                let all = three.map(|at| (at[n] - self.low[n]) / STEP);
                let [least, most] = [
                    all.iter().copied().fold(f32::MAX, f32::min),
                    all.iter().copied().fold(f32::MIN, f32::max),
                ];
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "every corner is within the grid"
                )]
                let ends = [
                    (least - 0.5).max(0.0) as usize,
                    ((most + 1.5) as usize).min(self.size[n] - 1),
                ];
                ends
            });
            for z in ends[2][0]..=ends[2][1] {
                for y in ends[1][0]..=ends[1][1] {
                    for x in ends[0][0]..=ends[0][1] {
                        self.offer([x, y, z], number);
                    }
                }
            }
        }
    }

    fn offer(&mut self, node: [usize; 3], triangle: usize) {
        let place = self.node(node);
        #[allow(
            clippy::cast_possible_truncation,
            reason = "a skin has fewer than 2^32 triangles"
        )]
        let name = triangle as u32;
        if self.near[place] == name {
            return;
        }
        let at = self.at(node);
        let way = less(at, self.spot(triangle, at).0);
        let far = dot(way, way);
        if far < self.far[place] {
            (self.far[place], self.near[place]) = (far, name);
        }
    }

    /// Every other node asks its neighbours which triangle is the nearest to them, from all eight corners of the grid.
    fn spread(&mut self) {
        for corner in 0..8_u8 {
            let up = [0, 1, 2].map(|n| (corner >> n) & 1 == 0);
            let along =
                |n: usize, step: usize, size: usize| if up[n] { step } else { size - 1 - step };
            let [wide, high, deep] = self.size;
            // The place of a node in `far` and `near`, and how the place of the neighbour behind it in each way differs
            // from it, so that the sweep adds instead of working the place out for every node.
            let flat = wide;
            let row = wide * high;
            let way = [1, flat, row];
            for z in 0..deep {
                let plane = along(2, z, deep);
                for y in 0..high {
                    let line = along(1, y, high);
                    for x in 0..wide {
                        let node = [along(0, x, wide), line, plane];
                        let place = self.node(node);
                        for n in 0..3 {
                            let behind = if up[n] {
                                node[n].checked_sub(1)
                            } else {
                                Some(node[n] + 1).filter(|there| *there < self.size[n])
                            };
                            let Some(behind) = behind else { continue };
                            let near = self.near[if behind == node[n] + 1 {
                                place + way[n]
                            } else {
                                place - way[n]
                            }];
                            if near != NONE {
                                self.offer(node, near as usize);
                            }
                        }
                    }
                }
            }
        }
    }

    fn sign(&mut self) {
        let [wide, high, _] = self.size;
        for place in 0..self.far.len() {
            let node = [place % wide, place / wide % high, place / wide / high];
            let triangle = self.near[place];
            if triangle != NONE {
                self.far[place] = self.signed(triangle as usize, self.at(node)).0;
            }
        }
    }

    /// Takes from the field of a whole body what is inside. A limb alone is open where it joins the rest, and there it does
    /// not know. What is in the body but nearer to another limb is outside of this one. `own` says for a point of the skin
    /// whether it belongs to it.
    pub(super) fn within(&mut self, whole: &Self, own: impl Fn(u32) -> bool) {
        let [wide, high, _] = self.size;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the grid of a limb lies in that of its body"
        )]
        let from =
            [0, 1, 2].map(|n| ((self.low[n] - whole.low[n]) / STEP).round().max(0.0) as usize);
        for place in 0..self.far.len() {
            let node = [place % wide, place / wide % high, place / wide / high];
            let there = [0, 1, 2].map(|n| (node[n] + from[n]).min(whole.size[n] - 1));
            let there = whole.node(there);
            let far = self.far[place].abs();
            let inside = whole.far[there] < 0.0
                && whole.near[there] != NONE
                && whole.numbers[whole.near[there] as usize]
                    .iter()
                    .any(|point| own(*point));
            self.far[place] = if inside { -far } else { far };
        }
    }

    /// The nearest point of a triangle, and how much each corner has of it.
    fn spot(&self, triangle: usize, at: V) -> (V, V) {
        let [a, b, c] = self.corners[triangle].map(|corner| corner.at);
        nearest(at, a, b, c)
    }

    fn signed(&self, triangle: usize, at: V) -> (f32, V) {
        let (spot, parts) = self.spot(triangle, at);
        let three = &self.corners[triangle];
        let normal = (0..3).fold([0.0; 3], |sum, n| plus(sum, three[n].normal, parts[n]));
        let way = less(at, spot);
        let far = dot(way, way).sqrt();
        (if dot(way, normal) < 0.0 { -far } else { far }, parts)
    }

    /// The cell of a point, and where in it the point is. A point beyond the grid is moved to its edge.
    fn cell(&self, at: V) -> ([usize; 3], V, f32) {
        let mut beyond = 0.0;
        let place = [0, 1, 2].map(|n| {
            let place = (at[n] - self.low[n]) / STEP;
            let held = place.clamp(0.0, real(self.size[n] - 1) - 0.001);
            beyond += (place - held) * (place - held);
            held
        });
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it was moved into the grid"
        )]
        let cell = place.map(|n| n as usize);
        let part = [0, 1, 2].map(|n| place[n] - real(cell[n]));
        (cell, part, beyond.sqrt() * STEP)
    }

    /// The eight corners of the cell of a point, in the order `[z][y][x]`.
    /// The corners of the cell of a point, in the order `[z][y][x]`, and where in it the point is.
    fn around(&self, cell: [usize; 3], place: V) -> ([[[f32; 2]; 2]; 2], V) {
        let [wide, high, _] = self.size;
        let base = self.node(cell);
        let deep = wide * high;
        let corner = |place: usize| self.far[base + place];
        let all = [
            [
                [corner(0), corner(1)],
                [corner(wide), corner(wide + 1)],
            ],
            [
                [corner(deep), corner(deep + 1)],
                [corner(deep + wide), corner(deep + wide + 1)],
            ],
        ];
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it was moved into the grid"
        )]
        let whole = place.map(|n| n as usize);
        let part = [0, 1, 2].map(|n| place[n] - real(whole[n]));
        (all, part)
    }

    /// How far a point is from the skin, and the way out of it.
    pub(super) fn far(&self, at: V) -> (f32, V) {
        if self.corners.is_empty() {
            return (f32::MAX, [0.0, 1.0, 0.0]);
        }
        let (cell, place, beyond) = self.cell(at);
        let (all, [x, y, z]) = self.around(cell, place);
        let rows = all.map(|two| two.map(|[a, b]| mix(a, b, x)));
        let planes = rows.map(|[a, b]| mix(a, b, y));
        let slope_x = all.map(|two| two.map(|[a, b]| b - a));
        let slope_x = slope_x.map(|[a, b]| mix(a, b, y));
        let slope_y = rows.map(|[a, b]| b - a);
        let out = [
            mix(slope_x[0], slope_x[1], z),
            mix(slope_y[0], slope_y[1], z),
            planes[1] - planes[0],
        ];
        (mix(planes[0], planes[1], z) + beyond, unit(out))
    }

    /// How far a point is from the skin, and the way out of it, when the skin comes nearer than `gap`. The value is
    /// left out when every corner of the cell around the point is at least `gap` away: the field between the corners
    /// cannot be nearer than the nearest of them, so `far` could not be less than `gap` either.
    pub(super) fn push(&self, at: V, gap: f32) -> Option<(f32, V)> {
        if self.corners.is_empty() {
            return None;
        }
        let mut beyond = 0.0;
        let place = [0, 1, 2].map(|n| {
            let place = (at[n] - self.low[n]) / STEP;
            let held = place.clamp(0.0, real(self.size[n] - 1) - 0.001);
            beyond += (place - held) * (place - held);
            held
        });
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it was moved into the grid"
        )]
        let cell = place.map(|n| n as usize);
        let (all, [x, y, z]) = self.around(cell, place);
        if all.iter().flatten().flatten().all(|far| *far >= gap) {
            return None;
        }
        let rows = all.map(|two| two.map(|[a, b]| mix(a, b, x)));
        let planes = rows.map(|[a, b]| mix(a, b, y));
        let far = mix(planes[0], planes[1], z) + beyond.sqrt() * STEP;
        if far >= gap {
            return None;
        }
        let slope_x = all.map(|two| two.map(|[a, b]| b - a));
        let slope_x = slope_x.map(|[a, b]| mix(a, b, y));
        let slope_y = rows.map(|[a, b]| b - a);
        let out = [
            mix(slope_x[0], slope_x[1], z),
            mix(slope_y[0], slope_y[1], z),
            planes[1] - planes[0],
        ];
        Some((far, unit(out)))
    }



    /// The spot of the skin that is nearest to a point.
    pub(super) fn nearest(&self, at: V) -> Option<Near> {
        let (cell, ..) = self.cell(at);
        let mut best: Option<(f32, usize, V)> = None;
        let mut asked = [NONE; 8];
        for corner in 0..8 {
            let node = [
                cell[0] + (corner & 1),
                cell[1] + (corner >> 1 & 1),
                cell[2] + (corner >> 2),
            ];
            let name = self.near[self.node(node)];
            if name == NONE || asked.contains(&name) {
                continue;
            }
            asked[corner] = name;
            let (far, parts) = self.signed(name as usize, at);
            if best.is_none_or(|(least, ..)| far.abs() < least.abs()) {
                best = Some((far, name as usize, parts));
            }
        }
        best.map(|(far, triangle, parts)| Near {
            far,
            of: [0, 1, 2].map(|n| (self.numbers[triangle][n], parts[n])),
        })
    }
}

/// The point of a triangle that is nearest to `at`, and how much each corner has of it.
#[allow(
    clippy::many_single_char_names,
    reason = "the corners of a triangle and their shares"
)]
fn nearest(at: V, a: V, b: V, c: V) -> (V, V) {
    let [ab, ac, ap] = [less(b, a), less(c, a), less(at, a)];
    let [d1, d2] = [dot(ab, ap), dot(ac, ap)];
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, [1.0, 0.0, 0.0]);
    }
    let bp = less(at, b);
    let [d3, d4] = [dot(ab, bp), dot(ac, bp)];
    if d3 >= 0.0 && d4 <= d3 {
        return (b, [0.0, 1.0, 0.0]);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let part = d1 / (d1 - d3).max(1e-12);
        return (plus(a, ab, part), [1.0 - part, part, 0.0]);
    }
    let cp = less(at, c);
    let [d5, d6] = [dot(ab, cp), dot(ac, cp)];
    if d6 >= 0.0 && d5 <= d6 {
        return (c, [0.0, 0.0, 1.0]);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let part = d2 / (d2 - d6).max(1e-12);
        return (plus(a, ac, part), [1.0 - part, 0.0, part]);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        let part = (d4 - d3) / ((d4 - d3) + (d5 - d6)).max(1e-12);
        return (plus(b, less(c, b), part), [0.0, 1.0 - part, part]);
    }
    // A triangle without an area has no inside: its first corner will do.
    let all = va + vb + vc;
    if all.abs() < 1e-20 || dot(cross(ab, ac), cross(ab, ac)) < 1e-20 {
        return (a, [1.0, 0.0, 0.0]);
    }
    let [v, w] = [vb / all, vc / all];
    (plus(plus(a, ab, v), ac, w), [1.0 - v - w, v, w])
}
