// SPDX-License-Identifier: GPL-3.0-only

//! Ground as triangles over points that lie anywhere: a road with holes in it, a drift of sand, a slab that broke in two.
//!
//! Seen from above a place has two numbers: along the street, which is X of a piece, and across it, which is Z.

use crate::kit::{Part, sine_and_cosine};
use crate::map::noise::{chance, noise, smooth};

/// A place seen from above: along and across.
pub(super) type Flat = [f32; 2];
pub(super) type Point = [f32; 3];

pub(super) fn mix(from: f32, to: f32, part: f32) -> f32 {
    from + (to - from) * part
}

pub(super) fn apart(a: Flat, b: Flat) -> f32 {
    let [x, z] = [a[0] - b[0], a[1] - b[1]];
    (x * x + z * z).sqrt()
}

/// From -1 to 1 for a place, with hills of this size.
pub(super) fn wave(at: Flat, size: f32, seed: u32) -> f32 {
    2.0 * noise(at.map(|n| n / size), seed) - 1.0
}

/// Numbers that look like chance, one after the other.
#[derive(Debug, Clone)]
pub(super) struct Dice {
    seed: u32,
    turn: i32,
}

impl Dice {
    pub(super) const fn new(seed: u32) -> Self {
        Self { seed, turn: 0 }
    }

    /// From 0 to 1.
    pub(super) fn part(&mut self) -> f32 {
        self.turn += 1;
        chance(self.turn, 7 * self.turn + 3, self.seed)
    }

    pub(super) fn between(&mut self, from: f32, to: f32) -> f32 {
        mix(from, to, self.part())
    }

    /// Below this number.
    pub(super) fn below(&mut self, count: u8) -> u8 {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "between 0 and the count"
        )]
        let number = (self.part() * f32::from(count)) as u8;
        number.min(count - 1)
    }
}

/// So many parts of a whole as numbers from 0 to 1, with both ends.
pub(super) fn parts(count: u8) -> impl Iterator<Item = f32> + Clone {
    (0..=count).map(move |n| f32::from(n) / f32::from(count))
}

/// The points of a rectangle. Those at its edges lie in even steps, and those within are moved by chance, so that no row is
/// to be seen in the light.
pub(super) fn scatter(from: Flat, to: Flat, steps: [u8; 2], dice: &mut Dice) -> Vec<Flat> {
    let mut all = Vec::new();
    let step = [0, 1].map(|n| (to[n] - from[n]) / f32::from(steps[n]));
    for x in 0..=steps[0] {
        for z in 0..=steps[1] {
            let edge = x == 0 || x == steps[0] || z == 0 || z == steps[1];
            let on = [f32::from(x), f32::from(z)];
            all.push([0, 1].map(|n| {
                let moved = if edge { 0.0 } else { dice.between(-0.33, 0.33) };
                from[n] + step[n] * (on[n] + moved)
            }));
        }
    }
    all
}

/// A triangle with the circle through its corners.
struct Round {
    corners: [usize; 3],
    middle: [f64; 2],
    square: f64,
}

fn round(at: &[[f64; 2]], corners: [usize; 3]) -> Round {
    let [a, b, c] = corners.map(|n| at[n]);
    let [bx, bz, cx, cz] = [b[0] - a[0], b[1] - a[1], c[0] - a[0], c[1] - a[1]];
    let twice = 2.0 * (bx * cz - bz * cx);
    let [bb, cc] = [bx * bx + bz * bz, cx * cx + cz * cz];
    let [x, z] = [(cz * bb - bz * cc) / twice, (bx * cc - cx * bb) / twice];
    Round {
        corners,
        middle: [a[0] + x, a[1] + z],
        square: x * x + z * z,
    }
}

/// Joins points to triangles in whose circle no other point lies (Delaunay). Each goes round against the clock, seen from
/// above.
fn join(points: &[Flat]) -> Vec<[usize; 3]> {
    let mut at: Vec<[f64; 2]> = points.iter().map(|p| p.map(f64::from)).collect();
    let mut order: Vec<usize> = (0..at.len()).collect();
    order.sort_by(|a, b| {
        let [a, b] = [at[*a], at[*b]];
        a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1]))
    });
    let first = at.len();
    // A triangle around everything, so far away that it does not matter.
    at.extend([[-9e4, -5e4], [9e4, -5e4], [0.0, 9e4]]);
    let mut open = vec![round(&at, [first, first + 1, first + 2])];
    let mut done: Vec<[usize; 3]> = Vec::new();
    for number in order {
        let here = at[number];
        let mut edges: Vec<[usize; 2]> = Vec::new();
        open.retain(|one| {
            let [x, z] = [here[0] - one.middle[0], here[1] - one.middle[1]];
            if x > 0.0 && x * x > one.square * (1.0 + 1e-9) {
                // No point that comes later can lie in this circle.
                done.push(one.corners);
                return false;
            }
            if x * x + z * z >= one.square * (1.0 - 1e-9) {
                return true;
            }
            let [a, b, c] = one.corners;
            for edge in [[a, b], [b, c], [c, a]] {
                // An edge that two of them have lies within and goes.
                let twin = |other: &[usize; 2]| *other == [edge[1], edge[0]] || *other == edge;
                match edges.iter().position(twin) {
                    Some(twice) => {
                        edges.swap_remove(twice);
                    }
                    None => edges.push(edge),
                }
            }
            false
        });
        open.extend(edges.iter().filter_map(|[a, b]| {
            let one = round(&at, [*a, *b, number]);
            one.square.is_finite().then_some(one)
        }));
    }
    done.extend(open.iter().map(|one| one.corners));
    done.retain(|corners| corners.iter().all(|n| *n < first));
    for corners in &mut done {
        let [a, b, c] = corners.map(|n| at[n]);
        if (b[1] - a[1]) * (c[0] - a[0]) < (b[0] - a[0]) * (c[1] - a[1]) {
            corners.swap(1, 2);
        }
    }
    // The order does not depend on how they were found.
    done.sort_unstable();
    done
}

/// How a point of the ground looks: its place in the picture and its tint.
#[derive(Debug, Clone, Copy)]
pub(super) struct Look {
    pub(super) uv: [f32; 2],
    pub(super) tint: [u8; 4],
}

/// Ground: points with their heights, and the triangles between them.
#[derive(Debug, Clone)]
pub(super) struct Net {
    pub(super) at: Vec<Point>,
    pub(super) triangles: Vec<[usize; 3]>,
}

impl Net {
    /// Ground over these points where `within` says so of the middle of a triangle.
    pub(super) fn over(
        flat: &[Flat],
        height: impl Fn(Flat) -> f32,
        within: impl Fn(Flat) -> bool,
    ) -> Self {
        let mut points: Vec<Flat> = Vec::with_capacity(flat.len());
        for one in flat {
            if points.iter().all(|other| apart(*one, *other) > 1e-3) {
                points.push(*one);
            }
        }
        let mut triangles = join(&points);
        triangles.retain(|corners| {
            let [a, b, c] = corners.map(|n| points[n]);
            let size = (b[1] - a[1]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[1] - a[1]);
            // Three points on a straight edge are no triangle.
            size > 1e-5 && within([0, 1].map(|n| (a[n] + b[n] + c[n]) / 3.0))
        });
        let at = points.iter().map(|p| [p[0], height(*p), p[1]]).collect();
        Self { at, triangles }
    }

    /// How high it is there, as it is drawn. Beside it: the height of the nearest point.
    pub(super) fn height(&self, at: Flat) -> f32 {
        for corners in &self.triangles {
            let [a, b, c] = corners.map(|n| self.at[n]);
            let [bx, bz, cx, cz] = [b[0] - a[0], b[2] - a[2], c[0] - a[0], c[2] - a[2]];
            let [px, pz] = [at[0] - a[0], at[1] - a[2]];
            let all = bx * cz - bz * cx;
            let [v, w] = [(px * cz - pz * cx) / all, (bx * pz - bz * px) / all];
            if v >= -1e-3 && w >= -1e-3 && v + w <= 1.001 {
                return a[1] + v * (b[1] - a[1]) + w * (c[1] - a[1]);
            }
        }
        let far = |p: &Point| apart([p[0], p[2]], at);
        let nearest = self.at.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
        nearest.map_or(0.0, |p| p[1])
    }

    /// Adds those triangles for which `keep` holds of their middle. An edge where the ground breaks stays sharp, and
    /// everything else is round. `facing` has the last word about where a point faces: two pieces that meet agree there.
    pub(super) fn draw(
        &self,
        part: &mut Part,
        look: impl Fn(Point) -> Look,
        keep: impl Fn(Point) -> bool,
        facing: impl Fn(Point) -> Option<Point>,
    ) {
        let faces: Vec<Point> = self
            .triangles
            .iter()
            .map(|corners| {
                let [a, b, c] = corners.map(|n| self.at[n]);
                cross(less(b, a), less(c, a))
            })
            .collect();
        let mut around: Vec<Vec<usize>> = vec![Vec::new(); self.at.len()];
        for (number, corners) in self.triangles.iter().enumerate() {
            for corner in corners {
                around[*corner].push(number);
            }
        }
        let mut made: Vec<Vec<(Point, u32)>> = vec![Vec::new(); self.at.len()];
        for (number, corners) in self.triangles.iter().enumerate() {
            let [a, b, c] = corners.map(|n| self.at[n]);
            if !keep([0, 1, 2].map(|n| (a[n] + b[n] + c[n]) / 3.0)) {
                continue;
            }
            let own = unit(faces[number]);
            let three = corners.map(|corner| {
                let at = self.at[corner];
                let round = || {
                    let faces = around[corner].iter().map(|other| faces[*other]);
                    let near = faces.filter(|face| dot(unit(*face), own) > 0.85);
                    unit(near.fold([0.0; 3], |sum, face| [0, 1, 2].map(|n| sum[n] + face[n])))
                };
                let normal = facing(at).unwrap_or_else(round);
                let mut there = made[corner].iter();
                if let Some((_, point)) = there.find(|(other, _)| dot(*other, normal) > 0.999) {
                    return *point;
                }
                // A steep face is folded up from the ground, so that its picture is not drawn out.
                let steep = 1.0 - smooth(normal[1], 0.55, 0.85);
                let fold = [
                    at[0] + normal[0] * steep * at[1],
                    at[1],
                    at[2] + normal[2] * steep * at[1],
                ];
                let mut seen = look(fold);
                if steep > 0.0 {
                    // Broken through it is brown between its stones, and no wheel has polished it.
                    let brown = [0.92, 0.83, 0.72];
                    for n in 0..3 {
                        let part = mix(1.0, brown[n], steep) * f32::from(seen.tint[n]) / 255.0;
                        seen.tint[n] = byte(part);
                    }
                }
                let point = push(part, at, normal, seen);
                made[corner].push((normal, point));
                point
            });
            part.triangles.push(three);
        }
    }
}

/// Adds one point and gives its number.
pub(super) fn push(part: &mut Part, at: Point, normal: Point, look: Look) -> u32 {
    let number = u32::try_from(part.at.len()).expect("a part has few points");
    // A tool that knows no tints may have added some before.
    part.tint.resize(part.at.len(), [255; 4]);
    part.at.push(at);
    part.normals.push(normal);
    part.uv.push(look.uv);
    part.tint.push(look.tint);
    number
}

pub(super) fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn less(a: Point, b: Point) -> Point {
    [0, 1, 2].map(|n| a[n] - b[n])
}

pub(super) fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(super) fn unit(a: Point) -> Point {
    let long = dot(a, a).sqrt();
    if long < 1e-12 {
        [0.0, 1.0, 0.0]
    } else {
        a.map(|n| n / long)
    }
}

/// A tint: a colour that the material is multiplied with, its light, and how solid it is, all from 0 to 1.
pub(super) fn shade(colour: [f32; 3], light: f32, solid: f32) -> [u8; 4] {
    let [red, green, blue] = colour.map(|part| byte(part * light));
    [red, green, blue, byte(solid)]
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "held between 0 and 255"
)]
fn byte(part: f32) -> u8 {
    (part * 255.0).round().clamp(0.0, 255.0) as u8
}

/// A way that wanders from one place to another, as a crack does: every step turns a little.
pub(super) fn wander(from: Flat, to: Flat, step: f32, wild: f32, dice: &mut Dice) -> Vec<Flat> {
    let long = apart(from, to);
    let across = [(from[1] - to[1]) / long, (to[0] - from[0]) / long];
    let (mut aside, mut way) = (0.0_f32, 0.0_f32);
    parts(steps(long / step).max(2))
        .map(|part| {
            // It comes back to its end.
            let free = smooth(part, 0.0, 0.12) * (1.0 - smooth(part, 0.88, 1.0));
            way = 0.55 * way + dice.between(-wild, wild);
            aside = 0.94 * aside + way * step;
            let on = [0, 1].map(|n| mix(from[n], to[n], part));
            let kink = dice.between(-0.6, 0.6) * wild * step;
            [0, 1].map(|n| on[n] + across[n] * (aside + kink) * free)
        })
        .collect()
}

/// A number of steps as a count, from 1 to 250.
pub(super) fn steps(much: f32) -> u8 {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "held between 1 and 250"
    )]
    let count = much.round().clamp(1.0, 250.0) as u8;
    count
}

/// A flat strip on the ground along a way: dirt in a crack, or tar.
pub(super) struct Strip<'a> {
    pub(super) way: &'a [Flat],
    /// Half of its width, by the part of the way.
    pub(super) half: &'a dyn Fn(f32) -> f32,
    /// How much further it goes on at both sides while it gets thin, in halves of its width. 0: its edges are sharp.
    pub(super) soft: f32,
    /// How far it lies above the ground.
    pub(super) above: f32,
    pub(super) tint: [u8; 4],
}

impl Strip<'_> {
    pub(super) fn draw(
        &self,
        part: &mut Part,
        height: impl Fn(Flat) -> f32,
        uv: impl Fn(Flat) -> [f32; 2],
    ) {
        let last = self.way.len() - 1;
        let [red, green, blue, _] = self.tint;
        let far = 1.0 + self.soft;
        let across: &[(f32, [u8; 4])] = if self.soft > 0.0 {
            let thin = [red, green, blue, 0];
            &[
                (-far, thin),
                (-1.0, self.tint),
                (1.0, self.tint),
                (far, thin),
            ]
        } else {
            &[(-1.0, self.tint), (1.0, self.tint)]
        };
        let mut before: Option<Vec<u32>> = None;
        for (number, here) in self.way.iter().enumerate() {
            let [back, on] =
                [number.saturating_sub(1), (number + 1).min(last)].map(|n| self.way[n]);
            let long = apart(back, on).max(1e-6);
            let aside = [(back[1] - on[1]) / long, (on[0] - back[0]) / long];
            #[allow(clippy::cast_precision_loss, reason = "a way has few points")]
            let half = (self.half)(number as f32 / last as f32);
            let row = across.iter().map(|(out, tint)| {
                let at = [0, 1].map(|n| here[n] + aside[n] * out * half);
                let look = Look {
                    uv: uv(at),
                    tint: *tint,
                };
                let up = height(at) + self.above;
                push(part, [at[0], up, at[1]], [0.0, 1.0, 0.0], look)
            });
            let row: Vec<u32> = row.collect();
            if let Some(old) = before {
                for (old, row) in old.windows(2).zip(row.windows(2)) {
                    part.triangles.push([old[0], old[1], row[1]]);
                    part.triangles.push([old[0], row[1], row[0]]);
                }
            }
            before = Some(row);
        }
    }
}

/// A tuft of dead grass or a small weed: blades that lean out, darker at the foot and like straw at the tip. One sees the
/// upper side of a blade, so those behind the middle are seen from everywhere.
pub(super) fn tuft(part: &mut Part, at: Point, high: f32, blades: u8, dice: &mut Dice) {
    let green = dice.part() * 0.6;
    for _ in 0..blades {
        let [sine, cosine] = sine_and_cosine(dice.between(0.0, std::f32::consts::TAU));
        let (long, lean) = (high * dice.between(0.45, 1.0), dice.between(0.15, 0.95));
        let from = dice.between(0.0, 0.16) * high;
        let wide = dice.between(0.004, 0.008) * (1.0 + high);
        let turn = dice.between(-0.9, 0.9);
        let aside = [-sine + turn * cosine, cosine + turn * sine];
        let out = |far: f32, up: f32| [at[0] + cosine * far, at[1] + up, at[2] + sine * far];
        let foot = out(from, -0.01);
        let knee = out(from + long * lean * 0.35, long * 0.62);
        let tip = out(from + long * lean, long * (1.0 - 0.45 * lean));
        let normal = unit([cosine * 0.5, 0.9, sine * 0.5]);
        let straw = [
            mix(0.94, 0.72, green),
            mix(0.92, 0.84, green),
            mix(0.80, 0.62, green),
        ];
        let mut corner = |middle: Point, side: f32, up: f32| {
            let light = mix(0.52, 1.0, up) * dice.between(0.85, 1.0);
            let place = [
                middle[0] + aside[0] * wide * side,
                middle[1],
                middle[2] + aside[1] * wide * side,
            ];
            let look = Look {
                uv: [
                    0.13 + 0.05 * side + at[0] * 0.3,
                    0.3 + 0.1 * up + at[2] * 0.3,
                ],
                tint: shade(straw, light, 1.0),
            };
            push(part, place, normal, look)
        };
        let [a, b] = [corner(foot, -1.0, 0.0), corner(foot, 1.0, 0.0)];
        let [c, d] = [corner(knee, -0.8, 0.6), corner(knee, 0.8, 0.6)];
        let e = corner(tip, 0.0, 1.0);
        let up = cross(
            less(part.at[d as usize], part.at[c as usize]),
            less(tip, part.at[c as usize]),
        )[1];
        let [a, b, c, d] = if up < 0.0 { [b, a, d, c] } else { [a, b, c, d] };
        part.triangles.extend([[a, b, d], [a, d, c], [c, d, e]]);
    }
}

/// A broken piece of something: a lump that lies on the ground.
pub(super) fn lump(part: &mut Part, at: Point, size: f32, light: f32, dice: &mut Dice) {
    let yaw = dice.between(0.0, std::f32::consts::TAU);
    let mut ring = |high: f32, wide: f32| -> [Point; 4] {
        [0_u8, 1, 2, 3].map(|n| {
            let [sine, cosine] = sine_and_cosine(yaw + f32::from(n) * std::f32::consts::FRAC_PI_2);
            let far = size * wide * dice.between(0.6, 1.1);
            let up = size * high * dice.between(0.8, 1.25);
            [at[0] + cosine * far, at[1] + up, at[2] + sine * far]
        })
    };
    let (low, top) = (ring(-0.15, 1.0), ring(0.55, 0.72));
    part.tint.resize(part.at.len(), [255; 4]);
    let first = part.at.len();
    for n in 0..4 {
        let next = (n + 1) % 4;
        part.flat(&[low[next], low[n], top[n], top[next]]);
    }
    part.flat(&[top[3], top[2], top[1], top[0]]);
    for tint in &mut part.tint[first..] {
        *tint = shade([1.0, 0.97, 0.92], light, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::{Material, State, Surface};

    const LOOK: Look = Look {
        uv: [0.0; 2],
        tint: [255; 4],
    };

    fn part() -> Part {
        Part::new(Surface::new(Material::Sand, State::Worn))
    }

    /// How large each triangle is when seen from above. Below 0: it looks down.
    fn sizes(part: &Part) -> impl Iterator<Item = f32> {
        part.triangles.iter().map(|three| {
            let [a, b, c] = three.map(|n| part.at[n as usize]);
            cross(less(b, a), less(c, a))[1] / 2.0
        })
    }

    #[test]
    fn triangles_cover_a_rectangle_once_and_look_up() {
        let points = scatter([0.0, 0.0], [4.0, 2.0], [16, 9], &mut Dice::new(5));
        let net = Net::over(&points, |_| 0.0, |_| true);
        let mut part = part();
        net.draw(&mut part, |_| LOOK, |_| true, |_| None);
        assert_eq!(part.problem(), None);
        assert_eq!(part.at.len(), 170);
        assert!(sizes(&part).all(|size| size > 0.0));
        let all: f32 = sizes(&part).sum();
        assert!((all - 8.0).abs() < 1e-3, "{all}");
        assert!(part.normals.iter().all(|n| n[1] > 0.999));
    }

    #[test]
    fn a_step_in_the_ground_stays_sharp_and_a_slope_is_round() {
        let grid: Vec<Flat> = (0..36_u8)
            .map(|n| [n % 6, n / 6].map(|n| 0.1 * f32::from(n)))
            .collect();
        let points = |height: fn(Flat) -> f32| {
            let mut part = part();
            let net = Net::over(&grid, height, |_| true);
            net.draw(&mut part, |_| LOOK, |_| true, |_| None);
            part.at.len()
        };
        assert_eq!(points(|at| 0.02 * at[0]), 36);
        assert!(points(|at| if at[0] > 0.25 { 0.2 } else { 0.0 }) > 44);
    }

    #[test]
    fn the_height_between_the_points_is_that_of_the_triangle() {
        let points = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
        let net = Net::over(&points, |at| at[0] * 2.0, |_| true);
        assert!((net.height([0.25, 0.4]) - 0.5).abs() < 1e-5);
        assert!((net.height([3.0, 0.0]) - 2.0).abs() < 1e-5);
    }

    #[test]
    fn a_way_ends_where_it_should_and_its_strip_looks_up() {
        let way = wander([0.0, 1.0], [3.0, -1.0], 0.1, 0.5, &mut Dice::new(9));
        assert!(way.len() > 30);
        assert!(apart(way[0], [0.0, 1.0]) < 1e-5);
        assert!(apart(way[way.len() - 1], [3.0, -1.0]) < 1e-5);
        let mut part = part();
        let strip = Strip {
            way: &way,
            half: &|_| 0.01,
            soft: 1.0,
            above: 0.003,
            tint: [50; 4],
        };
        strip.draw(&mut part, |_| 0.0, |at| at);
        assert_eq!(part.problem(), None);
        assert!(sizes(&part).sum::<f32>() > 0.1);
        // It is as solid as it was asked to be within, and nothing is left at its edges.
        let solid = |at: &[u8; 4]| at[3];
        assert_eq!(part.tint.iter().map(solid).max(), Some(50));
        assert_eq!(
            part.tint.iter().filter(|at| solid(at) == 0).count(),
            part.at.len() / 2
        );
    }

    #[test]
    fn a_blade_of_grass_is_seen_from_above() {
        let mut part = part();
        tuft(&mut part, [1.0, 0.0, 2.0], 0.3, 40, &mut Dice::new(3));
        assert_eq!(part.problem(), None);
        assert_eq!(part.triangles.len(), 120);
        let tips = part.triangles.iter().zip(sizes(&part)).skip(2).step_by(3);
        assert!(tips.map(|(_, size)| size).all(|size| size >= 0.0));
    }
}
