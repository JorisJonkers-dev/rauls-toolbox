// SPDX-License-Identifier: GPL-3.0-only

//! [`Hull`]: the smallest shape without a hollow that has some points in it.
//!
//! The library has a hull too. It is worked out with rounded numbers, and now and then one of the points is far outside
//! of it. A test below holds that. Here the points are on a grid of whole numbers. So the question whether one of them is
//! over a side has an exact answer, and nothing can go wrong.

use std::ops::{Mul, Sub};

use parry3d::bounding_volume::{Aabb, BoundingVolume as _};
use parry3d::math::{Pose, Vector};
use parry3d::query::ClosestPoints;
use parry3d::query::details::closest_points_segment_segment;
use parry3d::shape::Segment;

use super::shapes::Flaw;

/// The points of the grid along one unit. With it no point is moved by more than a thousandth of a unit.
const GRID: f32 = 1024.0;
/// Triangles that are this near to one plane are one side.
const EVEN: f64 = 1.0 / 256.0;
/// What is less wide than this is no place to stand on, but the seam between two sides.
pub(super) const NARROW: f64 = 1.0 / 128.0;
/// Where two sides meet at less than 60 degrees, a plane goes across the edge. This is how far they face the same way.
const SHARP: f64 = -0.5;

/// A hull, by its sides and its edges.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Hull {
    pub(super) sides: Vec<Plane>,
    edges: Vec<Edge>,
    /// How thick the skin around it is.
    pub(super) skin: f32,
    /// The box around it with its skin.
    pub(super) bounds: Aabb,
}

/// The plane of a side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Plane {
    /// The way that it faces.
    pub(super) out: Vector,
    /// How far it is from the zero of the hull. No point of the hull is further that way.
    pub(super) far: f32,
    /// See [`NARROW`].
    pub(super) is_narrow: bool,
}

/// A line where two sides meet.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Edge {
    line: Segment,
    sides: [u32; 2],
}

/// A point of the grid.
type Whole = [i64; 3];
/// A point or a direction.
pub(crate) type Real = [f64; 3];

pub(crate) fn less<T: Copy + Sub<Output = T>>(one: [T; 3], other: [T; 3]) -> [T; 3] {
    [0, 1, 2].map(|axis| one[axis] - other[axis])
}

pub(crate) fn cross<T>(one: [T; 3], other: [T; 3]) -> [T; 3]
where
    T: Copy + Mul<Output = T> + Sub<Output = T>,
{
    [(1, 2), (2, 0), (0, 1)].map(|(this, that)| one[this] * other[that] - one[that] * other[this])
}

/// The way that a triangle faces, as long as twice its area.
pub(super) fn faces<T>([a, b, c]: [[T; 3]; 3]) -> [T; 3]
where
    T: Copy + Mul<Output = T> + Sub<Output = T>,
{
    cross(less(b, a), less(c, a))
}

pub(crate) fn long(way: Real) -> f64 {
    dot(way, way).sqrt()
}

/// More than nothing for a point in front of a triangle, less for one behind it, and nothing in its plane.
///
/// No point is more than 2^29 from zero along an axis. So a difference is 2^30 at most, a part of a product of two of them
/// 2^61, and the sum here 2^93.
fn over(triangle: [Whole; 3], point: Whole) -> i128 {
    let [out, way] = [faces(triangle), less(point, triangle[0])];
    let parts = out.into_iter().zip(way);
    parts
        .map(|(out, way)| i128::from(out) * i128::from(way))
        .sum()
}

#[allow(
    clippy::cast_precision_loss,
    reason = "the last bits of a direction do not matter"
)]
fn real(whole: Whole) -> Real {
    whole.map(|number| number as f64)
}

pub(crate) fn dot(one: Real, other: Real) -> f64 {
    one[0] * other[0] + one[1] * other[1] + one[2] * other[2]
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "rounding is what is wanted"
)]
fn vector(real: Real) -> Vector {
    Vector::from_array(real.map(|number| number as f32))
}

impl Hull {
    /// The hull of some points, with a skin around it. None of their numbers may be beyond [`FAR`](super::shapes::FAR).
    /// The time for it grows with the square of their number, so whoever calls it has counted them.
    ///
    /// Points in one plane give a plate, which is as thick as one step of the grid.
    pub(super) fn of(points: &[Vector], skin: f32) -> Result<Self, Flaw> {
        #[allow(
            clippy::cast_possible_truncation,
            reason = "it is a whole number that fits"
        )]
        let whole = |point: &Vector| {
            (*point * GRID)
                .to_array()
                .map(|number| number.round() as i64)
        };
        let mut points: Vec<Whole> = points.iter().map(whole).collect();
        // So it does not matter in which order they are.
        points.sort_unstable();
        points.dedup();
        let triangles = wrap(&mut points).ok_or(Flaw::TooFewPoints)?;
        Ok(Self::from_triangles(&points, &triangles, skin))
    }

    fn from_triangles(points: &[Whole], triangles: &[[usize; 3]], skin: f32) -> Self {
        let place = |number: usize| real(points[number]).map(|number| number / f64::from(GRID));
        let mut used: Vec<_> = triangles.iter().flatten().copied().collect();
        used.sort_unstable();
        used.dedup();
        let used: Vec<_> = used.into_iter().map(place).collect();
        // No point is further that way than this plane.
        let up_to = |out: Real, is_narrow| {
            let far = used.iter().map(|point| dot(*point, out));
            let far = far.fold(f64::MIN, f64::max);
            (out, far, is_narrow)
        };
        let mut sides: Vec<(Real, f64, bool)> = Vec::new();
        // The largest first, because a small one does not know well which way it faces.
        let out = |triangle: &[usize; 3]| real(faces(triangle.map(|number| points[number])));
        let sized = triangles
            .iter()
            .map(|triangle| (long(out(triangle)), triangle));
        let mut sized: Vec<_> = sized.collect();
        sized.sort_by(|one, other| other.0.total_cmp(&one.0));
        // Each edge as it goes round one triangle, with the side that this is in.
        let mut around = Vec::new();
        for (length, triangle) in sized {
            let out = out(triangle).map(|part| part / length);
            let corners = triangle.map(place);
            let is_even = |(side, far, _): &(Real, f64, bool)| {
                let is_near = |corner: &Real| far - dot(*side, *corner) <= EVEN;
                dot(*side, out) > 0.99 && corners.iter().all(is_near)
            };
            let edges = [0, 1, 2].map(|one| long(less(corners[one], corners[(one + 1) % 3])));
            let longest = edges.into_iter().fold(0.0, f64::max);
            let is_narrow = length / f64::from(GRID * GRID) / longest < NARROW;
            let side = sides.iter().position(is_even).unwrap_or_else(|| {
                sides.push(up_to(out, is_narrow));
                sides.len() - 1
            });
            // One wide triangle is enough.
            sides[side].2 &= is_narrow;
            let [a, b, c] = *triangle;
            around.extend([(a, b, side), (b, c, side), (c, a, side)]);
        }
        around.sort_unstable();
        let mut edges = Vec::new();
        for &(from, to, side) in around.iter().filter(|(from, to, _)| from < to) {
            let other = around.partition_point(|edge| (edge.0, edge.1) < (to, from));
            let Some(&(.., other)) = around.get(other) else {
                continue;
            };
            if side == other {
                continue;
            }
            let ends = [from, to].map(place);
            #[allow(clippy::cast_possible_truncation, reason = "there are few")]
            edges.push(Edge {
                line: Segment::new(vector(ends[0]), vector(ends[1])),
                sides: [side as u32, other as u32],
            });
            // Two sides that meet in a sharp edge hardly say where it is, and those of a plate do not say it at all. So
            // there is a plane across it.
            let [one, other] = [sides[side].0, sides[other].0];
            if dot(one, other) < SHARP {
                let along = less(ends[1], ends[0]);
                let [one, other] = [cross(along, one), cross(other, along)];
                // Both cross products are as long as the edge, so the sum needs no shortening.
                let out = [0, 1, 2].map(|axis| one[axis] + other[axis]);
                sides.push(up_to(out.map(|part| part / long(out)), true));
            }
        }
        #[allow(
            clippy::cast_possible_truncation,
            reason = "rounding is what is wanted"
        )]
        let planes = sides.iter().map(|(out, far, is_narrow)| Plane {
            out: vector(*out),
            far: *far as f32,
            is_narrow: *is_narrow,
        });
        Self {
            edges,
            sides: planes.collect(),
            bounds: Aabb::from_points(used.iter().copied().map(vector)).loosened(skin),
            skin,
        }
    }

    /// The nearest points of a line and of the hull without its skin, or nothing when all of the line is further than `most`
    /// in front of a side. Where the line goes through it they are the same.
    ///
    /// The nearest point of the hull is on a side that at least one end of the line is in front of. When it is not on an edge
    /// of that side, it is straight below that end, and no other side is further below it.
    pub(crate) fn nearest(&self, line: &Segment, most: f32) -> Option<(Vector, Vector)> {
        // A line goes through a plate on a very short part of it, which rounding must not take away. On a line of a hundred
        // units this is a hundredth of a unit.
        const LITTLE: f32 = 1.0 / 8192.0;
        const BESIDE: f32 = 1.0 / 64.0;
        let way = line.b - line.a;
        let over = |side: &Plane, point: Vector| point.dot(side.out) - side.far;
        // The part of the line that is behind every side.
        let (mut from, mut to) = (0.0_f32, 1.0_f32);
        let mut highest = [(f32::MIN, Vector::ZERO); 2];
        for side in &self.sides {
            let heights = [line.a, line.b].map(|end| over(side, end));
            for (highest, height) in highest.iter_mut().zip(heights) {
                if height > highest.0 {
                    *highest = (height, side.out);
                }
            }
            let [a, b] = heights;
            if a.min(b) > most {
                return None;
            }
            let share = a / (a - b);
            match (a > 0.0, b > 0.0) {
                (true, true) => from = f32::INFINITY,
                (true, false) => from = from.max(share),
                (false, true) => to = to.min(share),
                (false, false) => {}
            }
        }
        if from <= to + LITTLE {
            let through = line.a + way * from.min(1.0);
            return Some((through, through));
        }
        let below = [line.a, line.b].into_iter().zip(highest);
        let below = below.filter_map(|(end, (height, out))| {
            let below = end - out * height;
            let is_on_it =
                height > 0.0 && self.sides.iter().all(|side| over(side, below) <= LITTLE);
            is_on_it.then_some((end, below))
        });
        let edges = self.edges.iter().filter(|edge| {
            let mut sides = edge.sides.iter().map(|side| &self.sides[*side as usize]);
            // A little earlier than in front, because the sides are not further off than that.
            sides.any(|side| over(side, line.a).max(over(side, line.b)) > -BESIDE)
        });
        let along = edges.filter_map(|edge| nearest_of_lines(line, &edge.line));
        let all = below
            .chain(along)
            .map(|(body, on)| (body.distance_squared(on), body, on));
        let nearest = all.min_by(|one, other| one.0.total_cmp(&other.0));
        nearest.map(|(_, body, on)| (body, on))
    }

    /// The same for a hull that stands somewhere and is so many times as large.
    pub(crate) fn nearest_at(
        &self,
        pose: &Pose,
        size: f32,
        line: &Segment,
        most: f32,
    ) -> Option<(Vector, Vector)> {
        // To the hull it is the line that is smaller.
        let ends = [line.a, line.b].map(|end| pose.inverse_transform_point(end) / size);
        let (body, on) = self.nearest(&Segment::new(ends[0], ends[1]), most / size)?;
        let place = |point: Vector| pose.transform_point(point * size);
        Some((place(body), place(on)))
    }
}

/// The nearest points of two lines. When they meet it is one point, twice: this question of the library says nothing of
/// lines that meet, and gives them like all others. So there is nothing only for what is no number.
pub(crate) fn nearest_of_lines(line: &Segment, other: &Segment) -> Option<(Vector, Vector)> {
    match closest_points_segment_segment(&Pose::IDENTITY, line, other, f32::MAX) {
        ClosestPoints::WithinMargin(one, other) => Some((one, other)),
        ClosestPoints::Disjoint | ClosestPoints::Intersecting => None,
    }
}

/// The triangles around some points, whose corners go against the clock when they are seen from outside, or nothing when
/// all points are on one line.
///
/// It begins with four points and adds the others one by one. A new point takes away the triangles that it is in front of,
/// and is joined to the edge of the hole that this leaves. The answer to whether it is in front of one is exact, so there
/// is one hole, with one edge around it.
fn wrap(points: &mut Vec<Whole>) -> Option<Vec<[usize; 3]>> {
    let (&first, others) = points.split_first()?;
    let &second = others.first()?;
    let out = |points: &[Whole], third: usize| faces([first, second, points[third]]);
    let third = (2..points.len()).find(|third| out(points, *third) != [0; 3])?;
    let base = [first, second, points[third]];
    let fourth = (2..points.len()).find(|fourth| over(base, points[*fourth]) != 0);
    let fourth = fourth.unwrap_or_else(|| {
        // All in one plane. A point beside it makes a plate of them.
        let out = out(points, third);
        let along = (0..3).max_by_key(|axis| out[*axis].unsigned_abs());
        let mut beside = first;
        beside[along.unwrap_or(0)] += 1;
        points.push(beside);
        points.len() - 1
    });
    let [a, b, c] = if over(base, points[fourth]) > 0 {
        [1, 0, third]
    } else {
        [0, 1, third]
    };
    let mut triangles = vec![[a, b, c], [b, a, fourth], [c, b, fourth], [a, c, fourth]];
    let mut gone = Vec::new();
    for (number, point) in points.iter().enumerate() {
        gone.clear();
        triangles.retain(|triangle| {
            let is_gone = over(triangle.map(|corner| points[corner]), *point) > 0;
            if is_gone {
                let [a, b, c] = *triangle;
                gone.extend([(a, b), (b, c), (c, a)]);
            }
            !is_gone
        });
        gone.sort_unstable();
        // An edge between two that are gone goes round both, once each way.
        let is_outer = |(from, to): &&(usize, usize)| gone.binary_search(&(*to, *from)).is_err();
        triangles.extend(
            gone.iter()
                .filter(is_outer)
                .map(|(from, to)| [*from, *to, number]),
        );
    }
    Some(triangles)
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::rng::Rng;
    use parry3d::math::Rotation;

    use super::*;

    /// A number from `-most` to `most`.
    fn number(rng: &mut Rng, most: f32) -> f32 {
        let step = u16::try_from(rng.below(4097)).unwrap();
        (f32::from(step) - 2048.0) / 2048.0 * most
    }

    fn vector(rng: &mut Rng, [x, y, z]: [f32; 3]) -> Vector {
        Vector::new(number(rng, x), number(rng, y), number(rng, z))
    }

    /// Points of every nasty kind: anywhere, on a coarse grid with many in one plane, in a plane that stands askew, nearly in
    /// one, nearly on a line, and those of a box and of a pillar that stand askew.
    fn points(rng: &mut Rng, kind: u32) -> Vec<Vector> {
        let turn = vector(rng, [1.0; 3]);
        let turn = Rotation::from_xyzw(turn.x, turn.y, turn.z, 1.0).normalize();
        let count = 4 + rng.below(28);
        let mut any = |most: [f32; 3]| (0..count).map(|_| vector(rng, most)).collect::<Vec<_>>();
        let points = match kind {
            0 => any([64.0; 3]),
            1 => {
                let coarse = |point: Vector| (point / 16.0).round() * 16.0;
                return any([48.0; 3]).into_iter().map(coarse).collect();
            }
            2 => any([64.0, 64.0, 0.0]),
            3 => any([64.0, 64.0, 0.01]),
            4 => any([64.0, 0.02, 0.02]),
            5 => (0..8_u8)
                .map(|corner| {
                    let side =
                        |bit: u8, half: f32| if corner >> bit & 1 == 0 { -half } else { half };
                    Vector::new(side(0, 20.0), side(1, 50.0), side(2, 2.0))
                })
                .collect(),
            // The points of a circle, without a sine: each is the one before it, turned.
            _ => {
                let step = Rotation::from_xyzw(0.0, 0.0, 0.125, 1.0).normalize();
                let around = std::iter::successors(Some(Vector::X * 40.0), |at| Some(step * *at));
                around
                    .take(26)
                    .flat_map(|at| [at, at + Vector::Z * 100.0])
                    .collect()
            }
        };
        points.into_iter().map(|point| turn * point).collect()
    }

    /// Whether a point is in the hull of some points, as well as that can be told from many sides.
    fn is_in(rng: &mut Rng, points: &[Vector], point: Vector) -> bool {
        (0..200).all(|_| {
            let way = vector(rng, [1.0; 3]).normalize_or(Vector::X);
            let furthest = points
                .iter()
                .map(|point| point.dot(way))
                .fold(f32::MIN, f32::max);
            point.dot(way) <= furthest + 0.01
        })
    }

    #[test]
    fn a_box_has_six_sides_and_twelve_edges() {
        let corner = |number: u8| [0, 1, 2].map(|bit| f32::from(number >> bit & 1) * 10.0);
        let mut points: Vec<Vector> = (0..8).map(|number| corner(number).into()).collect();
        // Some that are in it, on a side, and there already.
        points.extend([[5.0, 5.0, 5.0], [5.0, 5.0, 10.0], [0.0; 3]].map(Vector::from));
        let hull = Hull::of(&points, 1.0).unwrap();
        assert_eq!((hull.sides.len(), hull.edges.len()), (6, 12));
        assert!(hull.sides.iter().all(|side| !side.is_narrow));
        assert_eq!(
            hull.bounds,
            Aabb::new(Vector::splat(-1.0), Vector::splat(11.0))
        );
        // In which order they are does not matter.
        points.reverse();
        assert_eq!(Hull::of(&points, 1.0).unwrap(), hull);
    }

    /// Where two sides meet in a sharp edge, at less than 60 degrees, a plane goes across the edge: the edge of a blade
    /// would hardly say where it is. See [`SHARP`].
    #[test]
    fn a_sharp_edge_gets_a_plane_across_it() {
        // A wedge: an edge along Y at the zero, and a face of it from there to (10, 1) and to (10, -1) in X and Z.
        let wedge = [
            [0.0, -5.0, 0.0],
            [0.0, 5.0, 0.0],
            [10.0, -5.0, 1.0],
            [10.0, 5.0, 1.0],
            [10.0, -5.0, -1.0],
            [10.0, 5.0, -1.0],
        ]
        .map(Vector::from_array);
        let hull = Hull::of(&wedge, 0.0).unwrap();
        let across = hull
            .sides
            .iter()
            .find(|side| side.out.x < -0.99 && side.far.abs() < 0.01);
        assert!(across.is_some(), "{:?}", hull.sides);
        // The plane across the edge is a seam, not a place to stand on.
        assert!(across.is_some_and(|side| side.is_narrow));
    }

    /// The rim of a plate is as thin as a hair where its two sides meet the ones around it, so it is no place to stand on;
    /// its two faces are. See [`NARROW`] and `Piece::is_wide`.
    #[test]
    fn only_the_faces_of_a_plate_are_wide_enough_to_stand_on() {
        let plate = [
            [-10.0, -10.0, 0.0],
            [10.0, -10.0, 0.0],
            [10.0, 10.0, 0.0],
            [-10.0, 10.0, 0.0],
        ]
        .map(Vector::from_array);
        let hull = Hull::of(&plate, 0.0).unwrap();
        let faces = hull.sides.iter().filter(|side| !side.is_narrow).count();
        assert_eq!(faces, 2, "{:?}", hull.sides);
        assert!(hull.sides.len() > faces, "{:?}", hull.sides);
        assert!(
            hull.sides
                .iter()
                .filter(|side| !side.is_narrow)
                .all(|side| side.out.z.abs() > 0.99),
            "{:?}",
            hull.sides
        );
    }

    #[test]
    fn points_without_an_area_are_no_hull() {
        let on_a_line =
            (0..9_u8).map(|step| Vector::new(f32::from(step), 2.0 * f32::from(step), 0.0));
        for points in [vec![], vec![Vector::X; 5], on_a_line.collect()] {
            assert_eq!(
                Hull::of(&points, 0.0),
                Err(Flaw::TooFewPoints),
                "{points:?}"
            );
        }
    }

    /// What is given as the nearest points is that: all of the hull is behind the plane through the one of the hull, and all of
    /// the line in front of the plane through the other.
    #[test]
    fn the_nearest_points_of_a_line_and_a_hull_are_as_near_as_any() {
        let mut rng = Rng::new(514);
        for kind in 0..7 {
            let mut through = 0;
            for case in 0..400 {
                let points = points(&mut rng, kind);
                let hull = match Hull::of(&points, 0.0) {
                    Err(Flaw::TooFewPoints) if kind == 1 => continue,
                    hull => hull.unwrap(),
                };
                let outside = |point: Vector| {
                    let over = hull.sides.iter().map(|side| point.dot(side.out) - side.far);
                    over.fold(f32::MIN, f32::max)
                };
                assert!(
                    points.iter().all(|point| outside(*point) < 0.002),
                    "{kind} {case}"
                );
                let middle = vector(&mut rng, [70.0; 3]);
                let way = vector(&mut rng, [46.0; 3]);
                let line = Segment::new(middle - way, middle + way);
                let (body, on) = hull.nearest(&line, f32::MAX).unwrap();
                assert!(hull.nearest(&line, body.distance(on) + 0.02).is_some());
                let what = || format!("{kind} {case}: {line:?} {body} {on} {points:?}");
                assert!(
                    outside(on) < 0.02 && is_in(&mut rng, &points, on),
                    "{}",
                    what()
                );
                let distance = body.distance(on);
                if distance < 1.0 / 32.0 {
                    through += 1;
                    continue;
                }
                let out = (body - on) / distance;
                let highest = points.iter().map(|point| (*point - on).dot(out));
                assert!(highest.fold(f32::MIN, f32::max) < 0.02, "{}", what());
                let lowest = [line.a, line.b].map(|end| (end - body).dot(out));
                assert!(lowest[0].min(lowest[1]) > -0.02, "{}", what());
            }
            // Hardly any line meets what is itself a line.
            assert!(through > 20 || kind == 4, "{kind}: {through}");
        }
    }

    /// Why the hull is worked out here. When this fails the library got better, and its hull may be good enough.
    #[test]
    fn the_hull_of_the_library_leaves_points_far_outside() {
        use parry3d::shape::ConvexPolyhedron;
        let mut rng = Rng::new(514);
        let (mut wrong, mut worst) = (0, 0.0_f32);
        for _ in 0..4000 {
            let points = points(&mut rng, 1);
            let Some(hull) = ConvexPolyhedron::from_convex_hull(&points) else {
                continue;
            };
            let over = hull.faces().iter().map(|face| {
                let corner = hull.vertices_adj_to_face()[face.first_vertex_or_edge as usize];
                let corner = hull.points()[corner as usize];
                let over = points
                    .iter()
                    .map(|point| (*point - corner).dot(face.normal));
                over.fold(0.0, f32::max)
            });
            let over = over.fold(0.0, f32::max);
            wrong += u32::from(over > 1.0);
            worst = worst.max(over);
        }
        assert!(wrong > 0 && worst > 10.0, "{wrong} {worst}");
    }
}
