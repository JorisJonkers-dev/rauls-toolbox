// SPDX-License-Identifier: GPL-3.0-only

//! Tools that add triangles to a [`Part`], with normals and with places in the picture in true metres. The picture lies on
//! the axes of the piece, so it goes on from one block to the next.

use crate::kit::{Part, sine_and_cosine};

type Point = [f32; 3];

/// A turn about the three axes, as [`Town::put_free`](crate::kit::Town::put_free) has it: about Z first, then X, then Y.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turn([Point; 3]);

impl Turn {
    /// With these angles in radians about X, Y and Z.
    #[must_use]
    pub fn new(angles: Point) -> Self {
        let [[sx, cx], [sy, cy], [sz, cz]] = angles.map(sine_and_cosine);
        Self([
            [cy * cz + sy * sx * sz, sy * sx * cz - cy * sz, sy * cx],
            [cx * sz, cx * cz, -sx],
            [cy * sx * sz - sy * cz, sy * sz + cy * sx * cz, cy * cx],
        ])
    }

    /// The point turned about 0, 0, 0.
    #[must_use]
    pub fn of(&self, point: Point) -> Point {
        self.0.map(|row| dot(row, point))
    }
}

fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn less(a: Point, b: Point) -> Point {
    [0, 1, 2].map(|n| a[n] - b[n])
}

/// The first and so many times the second.
fn plus(a: Point, b: Point, times: f32) -> Point {
    [0, 1, 2].map(|n| a[n] + b[n] * times)
}

fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The same direction, one long. A direction without a length points up.
fn unit(a: Point) -> Point {
    let long = dot(a, a).sqrt();
    if long < 1e-9 {
        [0.0, 1.0, 0.0]
    } else {
        a.map(|n| n / long)
    }
}

/// What is to the right and what is up on a surface that faces there. On a floor "up" is to the north.
fn axes(faces: Point) -> [Point; 2] {
    let up = if faces[1].abs() > 0.9 {
        [0.0, 0.0, -1.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let right = unit(cross(up, faces));
    [right, cross(faces, right)]
}

fn along(axis: usize, sign: f32) -> Point {
    std::array::from_fn(|n| if n == axis { sign } else { 0.0 })
}

impl Part {
    fn count(&self) -> u32 {
        u32::try_from(self.at.len()).expect("a part has few points")
    }

    fn point(&mut self, at: Point, normal: Point, uv: [f32; 2]) {
        self.at.push(at);
        self.normals.push(normal);
        self.uv.push(uv);
        if !self.tint.is_empty() {
            self.tint.push([255; 4]);
        }
    }

    /// Adds a flat shape through these corners, against the clock when seen from its front, without a hollow.
    pub fn flat(&mut self, corners: &[Point]) {
        let faces = corners.windows(2).skip(1).fold([0.0; 3], |sum, pair| {
            let [a, b] = [pair[0], pair[1]].map(|corner| less(corner, corners[0]));
            plus(sum, cross(a, b), 1.0)
        });
        let faces = unit(faces);
        self.smooth(corners, &vec![faces; corners.len()], faces);
    }

    /// The same with a normal of its own for each corner; the picture lies on a surface that faces `lies`.
    pub fn smooth(&mut self, corners: &[Point], normals: &[Point], lies: Point) {
        let [right, up] = axes(lies);
        let first = self.count();
        for (at, normal) in corners.iter().zip(normals) {
            let uv = self.surface.uv(dot(*at, right), -dot(*at, up));
            self.point(*at, *normal, uv);
        }
        let rest = (first + 2)..self.count();
        self.triangles.extend(rest.map(|n| [first, n - 1, n]));
    }

    /// Adds a block with edges that are cut off by `bevel` and look round. Without a bevel it has 12 triangles, with one 44.
    pub fn block(&mut self, middle: Point, half: Point, bevel: f32) {
        self.block_turned(middle, half, bevel, &Turn::new([0.0; 3]));
    }

    /// The same, turned about its middle. The picture turns with it and begins at another place for each block.
    pub fn block_turned(&mut self, middle: Point, half: Point, bevel: f32, turn: &Turn) {
        let first = self.at.len();
        let bevel = bevel.min(half[0].min(half[1]).min(half[2]) * 0.9);
        // The corner of one side: which axis the side faces, and on which end of each axis the corner is.
        let corner = |axis: usize, ends: Point| -> Point {
            std::array::from_fn(|n| {
                middle[n] + ends[n] * (half[n] - if n == axis { 0.0 } else { bevel })
            })
        };
        let sides = (0..3).flat_map(|axis| [(axis, 1.0), (axis, -1.0)]);
        for (axis, sign) in sides {
            let one = (axis + 1) % 3;
            let faces = along(axis, sign);
            let ends = |a: f32, b: f32| -> Point {
                std::array::from_fn(|n| match n {
                    n if n == axis => sign,
                    n if n == one => a,
                    _ => b,
                })
            };
            let round = [(-sign, -1.0), (sign, -1.0), (sign, 1.0), (-sign, 1.0)];
            let corners = round.map(|(a, b)| corner(axis, ends(a, b)));
            self.smooth(&corners, &[faces; 4], faces);
            if bevel <= 0.0 {
                continue;
            }
            // The edge between this side and that along the next axis.
            for other in [1.0, -1.0] {
                let beside = along(one, other);
                let [low, high] = [-sign * other, sign * other].map(|end| ends(other, end));
                let corners = [
                    corner(axis, low),
                    corner(one, low),
                    corner(one, high),
                    corner(axis, high),
                ];
                self.smooth(&corners, &[faces, beside, beside, faces], faces);
            }
        }
        if bevel > 0.0 {
            for number in 0..8_u8 {
                let ends = [0, 1, 2].map(|n| if (number >> n) & 1 == 0 { 1.0 } else { -1.0 });
                // Against the clock, seen from outside.
                let order = if ends[0] * ends[1] * ends[2] > 0.0 {
                    [0, 1, 2]
                } else {
                    [0, 2, 1]
                };
                let normals = order.map(|axis| along(axis, ends[axis]));
                let corners = order.map(|axis| corner(axis, ends));
                self.smooth(&corners, &normals, normals[0]);
            }
        }
        // It is turned about its middle, which stays.
        let turned = turn.of(middle);
        self.turn_from(first, less(middle, turned), turn);
    }

    /// Adds a round tube through these points with their radii, closed at both ends. A pole, a pipe, a wire, a branch, or
    /// what a lathe makes: a point may come twice with two radii, and a path that goes straight back makes the inside of a cup.
    pub fn tube(&mut self, path: &[(Point, f32)], sides: u32) {
        if path.len() < 2 {
            return;
        }
        let last = path.len() - 1;
        // Where it goes from each point on. At a point that comes twice, and at the end, it goes on as before.
        let mut ways: Vec<Option<Point>> = path
            .windows(2)
            .map(|pair| {
                let way = less(pair[1].0, pair[0].0);
                (dot(way, way) > 1e-10).then(|| unit(way))
            })
            .collect();
        ways.push(None);
        let mut before = ways.iter().find_map(|way| *way).unwrap_or(along(1, 1.0));
        let start = along(usize::from(before[1].abs() <= 0.9), 1.0);
        let mut right = unit(cross(before, start));
        let widest = path
            .iter()
            .fold(0.0_f32, |most, (_, radius)| most.max(*radius));
        let mut long = 0.0;
        // -1 while the path goes back within itself, so that its rings do not turn over.
        let mut sign = 1.0;
        let first = self.count();
        for (number, (at, radius)) in path.iter().enumerate() {
            let next = ways[number].unwrap_or(before);
            let ahead = if dot(before, next) < -0.9999 {
                sign = -sign;
                before.map(|n| n * -sign)
            } else {
                unit(plus(before, next, 1.0)).map(|n| n * sign)
            };
            // What was to the right stays there as well as it can, so the tube does not twist.
            right = unit(plus(right, ahead, -dot(right, ahead)));
            let up = cross(ahead, right);
            if number > 0 {
                let way = less(*at, path[number - 1].0);
                long += dot(way, way)
                    .sqrt()
                    .max((radius - path[number - 1].1).abs());
            }
            // How the side leans: a tube that gets thinner faces a little to the front.
            let [back, on] = [number.saturating_sub(1), (number + 1).min(last)];
            let run = less(path[on].0, path[back].0);
            let way = if dot(run, ahead) < 0.0 { -1.0 } else { 1.0 };
            let lean = [dot(run, run).sqrt() * way, path[back].1 - path[on].1];
            for side in 0..=sides {
                #[allow(clippy::cast_precision_loss, reason = "a tube has few sides")]
                let around = side as f32 / sides as f32 * std::f32::consts::TAU;
                // The last point is the first one again, but for its place in the picture.
                let angle = if side == sides { 0.0 } else { around };
                let [sine, cosine] = sine_and_cosine(angle);
                let out = [0, 1, 2].map(|n| right[n] * cosine + up[n] * sine);
                let normal = unit([0, 1, 2].map(|n| out[n] * lean[0] + ahead[n] * lean[1]));
                let uv = self.surface.uv(around * widest, long);
                self.point(plus(*at, out, *radius), normal, uv);
            }
            before = next;
        }
        let ring = |number: usize| first + u32::try_from(number).unwrap_or(0) * (sides + 1);
        for (number, pair) in path.windows(2).enumerate() {
            for side in 0..sides {
                let [a, b] = [ring(number) + side, ring(number + 1) + side];
                // A ring without a width gives a point and not an edge.
                if pair[0].1 > 0.0 {
                    self.triangles.push([a, a + 1, b + 1]);
                }
                if pair[1].1 > 0.0 {
                    self.triangles.push([a, b + 1, b]);
                }
            }
        }
        for number in [0, last] {
            if path[number].1 > 0.0 {
                let from = ring(number) as usize;
                let mut edge = self.at[from..from + sides as usize].to_vec();
                if number == 0 {
                    edge.reverse();
                }
                self.flat(&edge);
            }
        }
    }

    /// Turns everything from this point on about 0, 0, 0, and then moves it.
    pub fn turn_from(&mut self, first: usize, by: Point, turn: &Turn) {
        for at in &mut self.at[first..] {
            *at = plus(turn.of(*at), by, 1.0);
        }
        for normal in &mut self.normals[first..] {
            *normal = turn.of(*normal);
        }
    }

    /// Adds all of another part without a skin. The surface stays the one of this part.
    pub fn append(&mut self, other: &Self) {
        let first = self.count();
        let tinted = !(self.tint.is_empty() && other.tint.is_empty());
        if tinted {
            self.tint.resize(self.at.len(), [255; 4]);
            self.tint.extend(&other.tint);
        }
        self.at.extend(&other.at);
        self.normals.extend(&other.normals);
        self.uv.extend(&other.uv);
        if tinted {
            self.tint.resize(self.at.len(), [255; 4]);
        }
        let more = other.triangles.iter();
        self.triangles
            .extend(more.map(|three| three.map(|number| number + first)));
    }

    /// Gives every point a tint by its place: dirt at the foot of a wall, shade in a corner.
    pub fn tinted(&mut self, tint: impl Fn(Point) -> [u8; 4]) {
        self.tint = self.at.iter().map(|at| tint(*at)).collect();
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, PI};

    use super::*;
    use crate::kit::{Material, State, Surface, turned};

    fn part() -> Part {
        Part::new(Surface::new(Material::Concrete, State::Kept))
    }

    fn corners(part: &Part) -> impl Iterator<Item = [Point; 3]> {
        let all = part.triangles.iter();
        all.map(|three| three.map(|n| part.at[n as usize]))
    }

    /// The volume within the triangles, which is above 0 when they face out.
    fn volume(part: &Part) -> f32 {
        let six = corners(part).map(|[a, b, c]| dot(a, cross(b, c)));
        six.sum::<f32>() / 6.0
    }

    /// Whether the normals look the same way as the triangles that have them.
    fn agrees(part: &Part) -> bool {
        let mut all = part.triangles.iter().zip(corners(part));
        all.all(|(three, [a, b, c])| {
            let faces = cross(less(b, a), less(c, a));
            let mut normals = three.iter().map(|n| part.normals[*n as usize]);
            normals.all(|normal| dot(normal, faces) > -1e-6)
        })
    }

    #[test]
    fn a_block_is_closed_and_faces_out_with_and_without_a_bevel() {
        let mut plain = part();
        plain.block([5.0, 1.0, 0.0], [1.0, 2.0, 0.5], 0.0);
        assert_eq!(plain.triangles.len(), 12);
        assert!((volume(&plain) - 8.0).abs() < 1e-3);
        let mut round = part();
        round.block([5.0, 1.0, 0.0], [1.0, 2.0, 0.5], 0.01);
        assert_eq!(round.triangles.len(), 44);
        assert!(volume(&round) < 8.0 && volume(&round) > 7.99);
        for one in [plain, round] {
            assert_eq!(one.problem(), None);
            assert!(agrees(&one));
        }
    }

    #[test]
    fn a_block_is_turned_about_its_middle() {
        let mut one = part();
        let turn = Turn::new([0.0, 0.0, FRAC_PI_2]);
        one.block_turned([5.0, 1.0, 0.0], [1.0, 2.0, 0.5], 0.0, &turn);
        let ends = |n: usize| {
            let all = one.at.iter().map(|at| at[n]);
            let least = all.clone().fold(f32::MAX, f32::min);
            [least, all.fold(f32::MIN, f32::max)]
        };
        assert_eq!([ends(0), ends(1)], [[3.0, 7.0], [0.0, 2.0]]);
    }

    #[test]
    fn a_tube_is_closed_and_faces_out() {
        let mut pole = part();
        pole.tube(&[([0.0; 3], 1.0), ([0.0, 3.0, 0.0], 1.0)], 64);
        assert!((volume(&pole) - PI * 3.0).abs() < 0.03, "{}", volume(&pole));
        let mut bent = part();
        let path = [[0.0; 3], [0.0, 1.0, 0.0], [1.0, 2.0, 0.0], [2.0, 2.0, 0.0]];
        bent.tube(&path.map(|at| (at, 0.1)), 8);
        let mut lathe = part();
        let foot = [0.0; 3];
        lathe.tube(&[(foot, 0.0), (foot, 1.0), ([0.0, 1.0, 0.0], 0.0)], 12);
        for one in [pole, bent, lathe] {
            assert_eq!(one.problem(), None);
            assert!(volume(&one) > 0.0);
        }
    }

    #[test]
    fn a_tube_that_goes_back_within_itself_is_a_cup() {
        let mut cup = part();
        let at = |y: f32, radius: f32| ([0.0, y, 0.0], radius);
        cup.tube(
            &[at(0.0, 1.0), at(2.0, 1.0), at(2.0, 0.8), at(0.5, 0.8)],
            64,
        );
        assert_eq!(cup.problem(), None);
        let expected = PI * (2.0 - 0.64 * 1.5);
        assert!((volume(&cup) - expected).abs() < 0.02, "{}", volume(&cup));
        // The inside of its wall faces the middle, and its floor faces up.
        let mut inside = cup
            .at
            .iter()
            .zip(&cup.normals)
            .filter(|(at, _)| (at[1] - 0.5).abs() < 1e-4);
        let [wall, floor] = [inside.next(), inside.next_back()];
        let inner = wall.map(|(at, normal)| dot(*at, *normal));
        assert!(inner.is_some_and(|inner| inner < -0.7), "{inner:?}");
        assert!(floor.is_some_and(|(_, normal)| normal[1] > 0.99));
    }

    #[test]
    fn a_picture_is_as_large_on_every_side_of_a_block() {
        let mut one = part();
        one.block([0.0; 3], [1.0, 1.0, 1.0], 0.0);
        let [across, down] = one.surface.kind.facts().metres;
        for three in &one.triangles {
            let [a, b, _] = three.map(|n| n as usize);
            let way = less(one.at[b], one.at[a]);
            let [u, v] = [0, 1].map(|n| one.uv[b][n] - one.uv[a][n]);
            let there = ((u * across).powi(2) + (v * down).powi(2)).sqrt();
            assert!((there - dot(way, way).sqrt()).abs() < 1e-3);
        }
    }

    #[test]
    fn a_turn_about_the_upright_axis_is_that_of_a_frame() {
        let point = [1.0, 2.0, 3.0];
        let turn = Turn::new([0.0, 0.7, 0.0]);
        for (a, b) in turn.of(point).into_iter().zip(turned(point, 0.7)) {
            assert!((a - b).abs() < 1e-6);
        }
        // About Z first, then about X: what is at +X goes up, and then to the south.
        let turn = Turn::new([FRAC_PI_2, 0.0, FRAC_PI_2]);
        assert_eq!(turn.of([1.0, 0.0, 0.0]), [0.0, 0.0, 1.0]);
    }

    #[test]
    fn parts_go_together_with_and_without_tints() {
        let mut one = part();
        one.block([0.0; 3], [1.0; 3], 0.0);
        let mut other = one.clone();
        let dirt = [90, 80, 70, 255];
        other.tinted(|[_, y, _]| if y < 0.0 { dirt } else { [255; 4] });
        one.append(&other);
        assert_eq!(one.problem(), None);
        assert_eq!(one.tint.len(), 48);
        assert_eq!(one.tint[0], [255; 4]);
        assert!(one.tint.contains(&dirt));
        assert_eq!(one.triangles.iter().flatten().max(), Some(&47));
    }
}
