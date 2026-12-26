// SPDX-License-Identifier: GPL-3.0-only

//! What is near a body: how far, and what it meets first on its way.
//!
//! A body is a line, from the middle of its lower half ball to the middle of the upper one, with everything around it
//! that is nearer than its radius. So everything here comes from the nearest points of that line and a piece. The library
//! has a search for those and one for the first thing that a moving shape meets, and both stop too early for a body that
//! has to stand still. A test below measures how far off they are. Here the points are calculated, and the way is found
//! with them.

use parry3d::bounding_volume::{Aabb, BoundingVolume as _};
use parry3d::math::{Pose, Vector};
use parry3d::query::PointQuery as _;
use parry3d::shape::{Cuboid, Segment, Triangle};

use crate::rules::Rules;
use crate::solids::{Piece, Side, nearest_of_lines};

/// How far a body stays away from everything. It is more than the rounding of a position is worth anywhere in a world.
pub(super) const SKIN: f32 = 1.0 / 8.0;
/// How far off that distance something may be and still counts as touched.
pub(super) const CLOSE: f32 = SKIN / 4.0;
/// Who comes nearer by less than this on one unit of his way goes along a thing and not into it.
const SIDEWAYS: f32 = 1.0 / 1024.0;
/// How often the way to one piece is measured anew. A way that takes longer ends early, which is always safe.
const TRIES: usize = 16;

/// The pieces near a body, seen from where its feet were when the tick began.
pub(super) struct Near<'a> {
    pub(super) rules: &'a Rules,
    pub(super) pieces: Vec<(Piece<'a>, Aabb)>,
}

/// Where a piece is, seen from a body.
#[derive(Debug, Clone, Copy)]
pub(super) enum Gap {
    /// Further away than was asked for.
    Far,
    /// The line in the middle of the body goes through it, so there is no way from it to the body.
    Inside,
    /// Not in the middle.
    At(Touch),
}

/// The point of a piece that is nearest to a body.
#[derive(Debug, Clone, Copy)]
pub(super) struct Touch {
    /// How far it is from the line in the middle of the body. It is less than nothing when that line is in its skin.
    pub(super) distance: f32,
    /// The direction from there to the body. Its length is 1.
    pub(super) out: Vector,
    pub(super) on: Vector,
    /// The same point under the skin of the piece. The sides of the piece go through it.
    pub(super) under: Vector,
}

/// What a body meets.
#[derive(Debug, Clone, Copy)]
pub(super) struct Hit {
    /// How far it comes until then.
    pub(super) gone: f32,
    pub(super) touch: Touch,
    /// What [`Near::faces`] says of it.
    pub(super) faces: Vector,
}

impl Near<'_> {
    /// The distance to which everything is kept.
    pub(super) fn kept(&self) -> f32 {
        self.rules.radius + SKIN
    }

    pub(super) fn line(&self, feet: Vector) -> Segment {
        line(self.rules, feet)
    }

    /// Everything that is nearer to a body than `reach` from the line in its middle, in the order of the pieces.
    pub(super) fn touching(
        &self,
        feet: Vector,
        reach: f32,
    ) -> impl Iterator<Item = (&Piece<'_>, Gap)> {
        let line = self.line(feet);
        let around = line.local_aabb().loosened(reach);
        let near = self.pieces.iter();
        let near = near.filter(move |(_, bounds)| bounds.intersects(&around));
        near.map(move |(piece, _)| (piece, gap(&line, piece, reach)))
            .filter(|(_, gap)| !matches!(gap, Gap::Far))
    }

    /// Which way a piece faces where a body touches it.
    ///
    /// That is the way out, except beside a side of the piece. There the body touches the edge of the side a little off, and
    /// the way out is a little askew. When the body is as near to the plane of the side as to its edge, it touches the
    /// side. Otherwise the edge that two triangles of one steep slope share would be a place to stand on.
    pub(super) fn faces(&self, piece: &Piece<'_>, touch: &Touch) -> Vector {
        faces(piece, touch, self.kept())
    }

    /// What a body meets first on a straight way, or nothing when the way is free. A piece in which its middle already is
    /// does not stop it: it can always walk out.
    pub(super) fn first(&self, feet: Vector, way: Vector) -> Option<Hit> {
        let length = way.length();
        if length <= 0.0 {
            return None;
        }
        let ahead = way / length;
        let start = self.line(feet).local_aabb();
        let swept = start.merged(&start.translated(way)).loosened(self.kept());
        let mut first: Option<Hit> = None;
        for (piece, bounds) in &self.pieces {
            if bounds.intersects(&swept) {
                let hit = self.meets(feet, ahead, length, piece, self.kept());
                // Of two that are met at once it is the nearer one: the side of a thing and not its edge.
                let order = |hit: &Hit| (hit.gone, hit.touch.distance);
                first = match (first, hit) {
                    (Some(first), Some(hit)) if order(&hit) >= order(&first) => Some(first),
                    (first, hit) => hit.or(first),
                };
            }
        }
        first
    }

    /// Where a body meets a piece before `end`, when it keeps `kept` away from it.
    ///
    /// A piece is convex. So all of it lies behind the plane through its nearest point, and nothing can happen before the
    /// body comes to that plane. It goes there, looks again, and is never too far.
    ///
    /// A piece counts only when the way leads into it. Two triangles of one slope share an edge, and whoever goes along
    /// the slope touches that edge of the next one. He would hang on it. So the way is followed on to where the piece is
    /// nearer than it may be, and when it never is, there is nothing to meet.
    pub(super) fn meets(
        &self,
        feet: Vector,
        ahead: Vector,
        end: f32,
        piece: &Piece<'_>,
        kept: f32,
    ) -> Option<Hit> {
        let mut gone = 0.0;
        let mut hit = None;
        for _ in 0..TRIES {
            let reach = kept + (end - gone) + CLOSE;
            let Gap::At(touch) = gap(&self.line(feet + ahead * gone), piece, reach) else {
                return None;
            };
            let nearer = -ahead.dot(touch.out);
            if nearer <= SIDEWAYS || touch.distance <= 0.0 {
                return None;
            }
            let free = touch.distance - kept;
            if free <= CLOSE {
                let faces = faces(piece, &touch, kept);
                hit = hit.or(Some(Hit { gone, touch, faces }));
            }
            let free = if hit.is_some() { free + CLOSE } else { free };
            if free <= CLOSE / 4.0 && hit.is_some() {
                return hit;
            }
            gone += free / nearer;
            if gone >= end {
                return None;
            }
        }
        // It comes nearer and nearer, and less each time. Here is as good as there.
        let touch = || match gap(&self.line(feet + ahead * gone), piece, f32::MAX) {
            Gap::At(touch) => {
                let faces = faces(piece, &touch, kept);
                Some(Hit { gone, touch, faces })
            }
            Gap::Far | Gap::Inside => None,
        };
        hit.or_else(touch)
    }
}

/// The line in the middle of a body whose feet are there.
pub(super) fn line(rules: &Rules, feet: Vector) -> Segment {
    let Rules { height, radius, .. } = *rules;
    Segment::new(
        feet + Vector::Z * radius,
        feet + Vector::Z * (height - radius).max(radius),
    )
}

/// See [`Near::faces`].
fn faces(piece: &Piece<'_>, touch: &Touch, kept: f32) -> Vector {
    let skin = piece.skin();
    let least = (kept - CLOSE + skin) / (touch.distance + skin);
    let sides = piece
        .sides()
        .map(|Side { out, .. }| (out.dot(touch.out), out));
    let nearest = sides.max_by(|one, other| one.0.total_cmp(&other.0));
    nearest
        .filter(|(near, _)| *near >= least)
        .map_or(touch.out, |(_, side)| side)
}

/// How far a piece is from the line in the middle of a body, up to `reach`.
fn gap(line: &Segment, piece: &Piece<'_>, reach: f32) -> Gap {
    // Most triangles and hulls that are asked for are told apart by one of their sides, and that is far less work.
    let most = reach + piece.skin() + CLOSE;
    let nearest = match piece {
        Piece::Ground(triangle) | Piece::Plate(triangle, _) => near_ground(line, triangle, most),
        Piece::Block(pose, block) => Some(near_block(line, pose, block)),
        Piece::Hull(pose, size, hull) => hull.nearest_at(pose, *size, line, most),
        Piece::Round(middle, _) => nearest_of_lines(line, middle),
    };
    let Some((body, under)) = nearest else {
        return Gap::Far;
    };
    let way = body - under;
    let (length, skin) = (way.length(), piece.skin());
    let distance = length - skin;
    if length < CLOSE {
        Gap::Inside
    } else if distance <= reach {
        let out = way / length;
        let on = under + out * skin;
        #[rustfmt::skip]
        let touch = Touch { distance, out, on, under };
        Gap::At(touch)
    } else {
        // What has no distance holds nobody either. No sound piece comes here.
        Gap::Far
    }
}

/// The nearest points of a line that goes straight up and of a triangle, or nothing when all of the line is further than
/// `most` from the plane of the triangle. Where the line goes through the triangle they are the same.
///
/// Seen from above an upright triangle is a line, and whether something is over it cannot be told from there. So a line that
/// seems to go through is looked at once more.
fn near_ground(line: &Segment, triangle: &Triangle, most: f32) -> Option<(Vector, Vector)> {
    const ROUNDING: f32 = 8.0 * f32::EPSILON;
    let up = triangle.scaled_normal();
    let [below, above] = [line.a, line.b].map(|end| (end - triangle.a).dot(up));
    // Which way a narrow triangle faces is not known well. This is how much all of the rounding can be worth.
    let lengths =
        [triangle.b, triangle.c, line.a, line.b].map(|at| at.distance_squared(triangle.a));
    let [one, other, below_it, above_it] = lengths;
    let lost = (one * other * below_it.max(above_it)).sqrt() * ROUNDING;
    let beside = below.min(above).max(-below.max(above)) - lost;
    if beside > 0.0 && beside * beside > most * most * up.length_squared() {
        return None;
    }
    let edges = triangle.edges();
    let is_over = |edge: &Segment| (line.a - edge.a).cross(edge.b - edge.a).z * up.z <= 0.0;
    if below.min(above) <= 0.0 && below.max(above) >= 0.0 && edges.iter().all(is_over) {
        // A line in the plane of an upright triangle goes through its edges, when neither end is on it.
        let rise = below - above;
        let share = if rise.abs() > 0.0 { below / rise } else { 0.0 };
        let through = line.a.lerp(line.b, share);
        let on = triangle.project_local_point(through, false).point;
        if on.distance_squared(through) < CLOSE * CLOSE {
            return Some((through, through));
        }
    }
    let ends = [line.a, line.b].map(|end| (end, triangle.project_local_point(end, false).point));
    let along = edges.iter().filter_map(|edge| nearest_of_lines(line, edge));
    let all = ends.into_iter().chain(along);
    all.min_by(|one, other| {
        let [one, other] = [one, other].map(|(body, on)| body.distance_squared(*on));
        one.total_cmp(&other)
    })
}

/// The nearest points of a line and of a box. Where the line goes through the box they are the same.
///
/// How far a point of the line is outside is a sum of one part for each axis of the box, and each part only ever falls and
/// then rises on the way along the line. So its slope rises all the way, in straight pieces that end where the line passes
/// a side. The place where it is zero is the nearest one.
fn near_block(line: &Segment, pose: &Pose, block: &Cuboid) -> (Vector, Vector) {
    let half = block.half_extents;
    let start = pose.inverse_transform_point(line.a);
    let way = pose.inverse_transform_vector(line.b - line.a);
    let outside = |share: f32| {
        let at = start + way * share;
        at - at.clamp(-half, half)
    };
    let slope = |share: f32| outside(share).dot(way);
    // The last place that is known to be before the nearest one, and the first that is behind it.
    let (mut before, mut behind) = (0.0, 1.0);
    let nearest = if slope(before) >= 0.0 {
        before
    } else if slope(behind) <= 0.0 {
        behind
    } else {
        for side in [-half, half] {
            for share in ((side - start) / way).to_array() {
                if share > before && share < behind {
                    if slope(share) < 0.0 {
                        before = share;
                    } else {
                        behind = share;
                    }
                }
            }
        }
        let [falls, rises] = [before, behind].map(slope);
        before + (behind - before) * (falls / (falls - rises))
    };
    let at = start + way * nearest;
    let on = at.clamp(-half, half);
    [at, on].map(|point| pose.transform_point(point)).into()
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::rng::Rng;
    use parry3d::math::Rotation;

    use super::*;
    use crate::solids::{Real, cross, dot, less, long};

    /// How far a line is from a flat piece with these corners, found slowly: the line is tried in many places, ever nearer to
    /// the best one.
    fn slowly(line: &Segment, distance: impl Fn(Vector) -> f32) -> f32 {
        let (mut from, mut to) = (0.0_f32, 1.0_f32);
        let at = |share: f32| distance(line.a.lerp(line.b, share));
        for _ in 0..80 {
            let [one, other] = [from + (to - from) / 3.0, to - (to - from) / 3.0];
            if at(one) <= at(other) {
                to = other;
            } else {
                from = one;
            }
        }
        at(f32::midpoint(from, to)).min(at(0.0)).min(at(1.0))
    }

    /// How far a point is from a triangle, with numbers of 64 bits. The library was 0.034 off once, so it is no measure.
    fn exactly(triangle: &Triangle, point: Vector) -> f32 {
        let corners = [triangle.a, triangle.b, triangle.c].map(|corner| corner.to_array());
        let [a, b, c] = corners.map(|corner| corner.map(f64::from));
        let point = point.to_array().map(f64::from);
        let up = cross(less(b, a), less(c, a));
        let edges = [(a, b), (b, c), (c, a)];
        let is_over =
            |(from, to): &(Real, Real)| dot(cross(less(*to, *from), less(point, *from)), up) >= 0.0;
        let far = if long(up) > 0.0 && edges.iter().all(is_over) {
            (dot(less(point, a), up) / long(up)).abs()
        } else {
            let from_edge = edges.map(|(from, to)| {
                let (way, there) = (less(to, from), less(point, from));
                let share = (dot(there, way) / dot(way, way)).clamp(0.0, 1.0);
                long(less(there, way.map(|part| part * share)))
            });
            from_edge.into_iter().fold(f64::MAX, f64::min)
        };
        #[allow(
            clippy::cast_possible_truncation,
            reason = "rounding is what is wanted"
        )]
        let far = far as f32;
        far
    }

    fn number(rng: &mut Rng, most: f32) -> f32 {
        let step = u16::try_from(rng.below(4097)).unwrap();
        (f32::from(step) - 2048.0) / 2048.0 * most
    }

    fn vector(rng: &mut Rng, most: f32) -> Vector {
        Vector::new(number(rng, most), number(rng, most), number(rng, most))
    }

    fn check(line: &Segment, (body, on): (Vector, Vector), slow: f32, on_piece: f32) {
        let distance = body.distance(on);
        assert!(
            (distance - slow).abs() < 0.01,
            "{distance} and not {slow}: {line:?}"
        );
        // The point is one of the piece, and the other one of the line.
        assert!(on_piece < 0.001, "{on} is {on_piece} from the piece");
        assert!(body.x.abs() < 0.001 && body.y.abs() < 0.001, "{body}");
    }

    #[test]
    fn the_nearest_points_of_a_line_and_the_ground_are_as_near_as_any() {
        let mut rng = Rng::new(473);
        let line = Segment::new(Vector::Z * 18.0, Vector::Z * 110.0);
        let mut through = 0;
        for _ in 0..4000 {
            let corner = vector(&mut rng, 130.0);
            let mut rise = |x, y| corner + Vector::new(x, y, number(&mut rng, 200.0));
            let ground = Triangle::new(corner, rise(128.0, 0.0), rise(128.0, 128.0));
            let distance = |at| ground.project_local_point(at, false).point.distance(at);
            let found = near_ground(&line, &ground, f32::MAX).unwrap();
            assert!(near_ground(&line, &ground, found.0.distance(found.1) + CLOSE).is_some());
            through += u32::from(found.0 == found.1);
            check(&line, found, slowly(&line, distance), distance(found.1));
        }
        assert!(through > 100, "{through}");
    }

    #[test]
    fn the_nearest_points_of_a_line_and_a_box_are_as_near_as_any() {
        let mut rng = Rng::new(473);
        let line = Segment::new(Vector::Z * 18.0, Vector::Z * 110.0);
        let mut through = 0;
        for case in 0..4000 {
            let half = vector(&mut rng, 80.0).abs();
            let turn = if case % 3 == 0 {
                Rotation::IDENTITY
            } else {
                let [x, y, z] = vector(&mut rng, 1.0).to_array();
                Rotation::from_xyzw(x, y, z, 0.5).normalize()
            };
            let pose = Pose::from_parts(vector(&mut rng, 130.0), turn);
            let distance = |at| {
                let at = pose.inverse_transform_point(at);
                at.distance(at.clamp(-half, half))
            };
            let found = near_block(&line, &pose, &Cuboid::new(half));
            through += u32::from(found.0.distance(found.1) < 0.001);
            check(&line, found, slowly(&line, distance), distance(found.1));
        }
        assert!(through > 100, "{through}");
    }

    /// A triangle of a mesh can stand in any way. Every third one here is upright, and every sixth is in one plane with the
    /// line. Every fifth is a hair, less than 0.05 wide. Of that the library takes an edge where the nearest point is between
    /// two of them, so it may be off by the width.
    #[test]
    fn the_nearest_points_of_a_line_and_a_triangle_that_stands_in_any_way_are_as_near_as_any() {
        let mut rng = Rng::new(514);
        let line = Segment::new(Vector::Z * 18.0, Vector::Z * 110.0);
        let mut through = 0;
        for case in 0..6000 {
            let mut corners = [(); 3].map(|()| vector(&mut rng, 130.0));
            if case % 3 == 0 {
                let middle = if case % 2 == 0 {
                    0.0
                } else {
                    number(&mut rng, 40.0)
                };
                let way = number(&mut rng, 1.0);
                corners =
                    corners.map(|corner| Vector::new(corner.x, middle + corner.x * way, corner.z));
            }
            if case % 5 == 0 {
                let [a, b, _] = corners;
                corners[2] = a.lerp(b, 0.4) + vector(&mut rng, 0.02);
            }
            let [a, b, c] = corners;
            let triangle = Triangle::new(a, b, c);
            let distance = |at| exactly(&triangle, at);
            let found = near_ground(&line, &triangle, f32::MAX).unwrap();
            assert!(near_ground(&line, &triangle, found.0.distance(found.1) + CLOSE).is_some());
            if found.0 == found.1 {
                // That is what `gap` calls inside.
                assert!(distance(found.1) < CLOSE, "{triangle:?}");
                through += 1;
            } else {
                let slow = slowly(&line, distance);
                let far = found.0.distance(found.1);
                let is_hair = case % 5 == 0 && (far - slow).abs() < 0.05;
                let slow = if is_hair { far } else { slow };
                check(&line, found, slow, distance(found.1));
            }
        }
        assert!(through > 100, "{through}");
    }

    /// Nothing is lost when the line in the middle of a body and an edge meet exactly: across, at an end, or all along.
    #[test]
    fn a_line_that_meets_an_edge_is_in_its_piece() {
        let line = Segment::new(Vector::Z * 18.0, Vector::Z * 110.0);
        let at = |x: f32, y: f32, z: f32| Vector::new(x, y, z);
        for (from, to) in [
            (at(-64.0, 0.0, 50.0), at(64.0, 0.0, 50.0)),
            (at(-64.0, -32.0, 20.0), at(64.0, 32.0, 80.0)),
            (at(0.0, 0.0, 50.0), at(64.0, 0.0, 50.0)),
            (at(0.0, 0.0, 18.0), at(0.0, 64.0, 0.0)),
            (at(0.0, 0.0, 110.0), at(0.0, 0.0, 300.0)),
            (at(0.0, 0.0, 40.0), at(0.0, 0.0, 60.0)),
            (line.a, line.b),
        ] {
            let edge = Segment::new(from, to);
            let (one, other) = nearest_of_lines(&line, &edge).unwrap();
            assert!(one.distance(other) < 0.001, "{edge:?} {one} {other}");
            let triangle = Triangle::new(from, to, at(40.0, 90.0, 70.0));
            for piece in [
                Piece::Round(edge, 0.0),
                Piece::Round(edge, 8.0),
                Piece::Plate(triangle, 0.0),
            ] {
                let gap = gap(&line, &piece, SKIN);
                assert!(matches!(gap, Gap::Inside), "{piece:?} {gap:?}");
            }
        }
    }

    /// A body between two places, and what it meets first there: by the way here and by the search of the library.
    #[test]
    fn the_search_of_the_library_is_too_far_off_for_a_body_that_stands() {
        use parry3d::query::{ShapeCastOptions, cast_shapes};
        let rules = Rules::default();
        let mut rng = Rng::new(473);
        let (mut worst, mut worst_out, mut both, mut ours_only, mut its_only) =
            (0.0_f32, 0.0_f32, 0, 0, 0);
        for case in 0..6000 {
            let corner = vector(&mut rng, 100.0);
            let piece = if case % 2 == 0 {
                let mut rise = |x, y| corner + Vector::new(x, y, number(&mut rng, 60.0));
                Piece::Ground(Triangle::new(corner, rise(128.0, 0.0), rise(128.0, 128.0)))
            } else {
                let [x, y, z] = vector(&mut rng, 0.5).to_array();
                let turn = Rotation::from_xyzw(x, y, z, 1.0).normalize();
                let half = vector(&mut rng, 60.0).abs() + 1.0;
                Piece::Block(Pose::from_parts(corner, turn), Cuboid::new(half))
            };
            let near = Near {
                rules: &rules,
                pieces: vec![(piece, piece.bounds())],
            };
            let feet = vector(&mut rng, 200.0);
            let way = vector(&mut rng, 200.0);
            if near.touching(feet, near.kept() + 1.0).next().is_some() {
                continue;
            }
            let ours = near.first(feet, way);
            let (pose, shape): (Pose, &dyn parry3d::shape::Shape) = match &piece {
                Piece::Ground(triangle) => (Pose::IDENTITY, triangle),
                Piece::Block(pose, block) => (*pose, block),
                _ => unreachable!("no other kind is made here"),
            };
            let options = ShapeCastOptions {
                max_time_of_impact: 1.0,
                target_distance: near.kept(),
                stop_at_penetration: true,
                compute_impact_geometry_on_penetration: true,
            };
            let line = near.line(feet);
            let its = cast_shapes(
                &Pose::IDENTITY,
                way,
                &line,
                &pose,
                Vector::ZERO,
                shape,
                options,
            )
            .unwrap();
            match (ours, its) {
                (Some(ours), Some(its)) => {
                    both += 1;
                    worst = worst.max((ours.gone - its.time_of_impact * way.length()).abs());
                    worst_out =
                        worst_out.max((ours.faces - pose.transform_vector(its.normal2)).length());
                }
                (Some(_), None) => ours_only += 1,
                (None, Some(_)) => its_only += 1,
                (None, None) => {}
            }
        }
        // When this fails the library got better, and its search may be good enough here.
        assert!(both > 200 && worst > 0.1 && worst_out > 0.05);
        assert_eq!((ours_only, its_only), (0, 1));
    }
}
