// SPDX-License-Identifier: GPL-3.0-only

//! [`Piece`]: one part of what is solid, as a body meets it.
//!
//! Every piece is a shape without a hollow, and some have a skin around them. A ball is a point with a thick skin, and a
//! capsule a line with one. So the mover knows no kinds. It asks each piece for its nearest point and for its flat sides,
//! and a round one has none of those.

use parry3d::bounding_volume::{Aabb, BoundingVolume as _};
use parry3d::math::{Pose, Vector};
use parry3d::query::{Ray, RayCast as _};
use parry3d::shape::{Capsule, Cuboid, Segment, Triangle};

use super::hull::Hull;
use super::{grown, height_at_zero};

const AXES: [Vector; 3] = [Vector::X, Vector::Y, Vector::Z];

/// One convex piece of what is solid, seen from a body.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Piece<'a> {
    /// A piece of the ground, whose corners go against the clock when they are seen from above.
    Ground(Triangle),
    /// A box, with half of its sides.
    Block(Pose, Cuboid),
    /// A triangle of a mesh, with its skin. It is solid from both sides.
    Plate(Triangle, f32),
    /// Everything that is as near as this to a line. When the line is only a point, it is a ball.
    Round(Segment, f32),
    /// A hull, so many times as large as it is in the model. Its skin is in it.
    Hull(Pose, f32, &'a Hull),
}

/// A flat side of a piece.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Side {
    /// The way that it faces.
    pub(crate) out: Vector,
    number: usize,
}

impl Piece<'_> {
    /// The upright box around it.
    pub(crate) fn bounds(&self) -> Aabb {
        match self {
            Self::Ground(triangle) => triangle.local_aabb(),
            Self::Block(pose, block) => block.aabb(pose),
            Self::Plate(triangle, skin) => triangle.local_aabb().loosened(*skin),
            Self::Round(line, skin) => line.local_aabb().loosened(*skin),
            Self::Hull(pose, size, hull) => grown(&hull.bounds, *size).transform_by(pose),
        }
    }

    /// How thick the skin around it is. Its nearest point and its sides are those without the skin.
    pub(crate) fn skin(&self) -> f32 {
        match self {
            Self::Ground(_) | Self::Block(..) => 0.0,
            Self::Plate(_, skin) | Self::Round(_, skin) => *skin,
            Self::Hull(_, size, hull) => hull.skin * size,
        }
    }

    /// Whether it is the ground, under which nobody belongs.
    pub(crate) fn is_ground(&self) -> bool {
        matches!(self, Self::Ground(_))
    }

    /// Its flat sides. What is round has none.
    pub(crate) fn sides(&self) -> impl Iterator<Item = Side> {
        let count = match self {
            Self::Ground(_) => 1,
            Self::Plate(..) => 2,
            Self::Block(..) => 6,
            Self::Hull(.., hull) => hull.sides.len(),
            Self::Round(..) => 0,
        };
        (0..count).map(|number| self.side(number))
    }

    fn side(&self, number: usize) -> Side {
        let turned = |out: Vector| if number.is_multiple_of(2) { out } else { -out };
        let out = match self {
            Self::Ground(triangle) => triangle.normal().unwrap_or(Vector::Z),
            Self::Plate(triangle, _) => turned(triangle.normal().unwrap_or(Vector::Z)),
            Self::Block(pose, _) => {
                let out = pose.transform_vector(AXES[number % 3]);
                if number < 3 { out } else { -out }
            }
            Self::Hull(pose, _, hull) => pose.transform_vector(hull.sides[number].out),
            Self::Round(..) => turned(AXES[number / 2 % 3]),
        };
        Side { out, number }
    }

    /// How far a point is behind a side. It is less than nothing in front of it.
    pub(crate) fn behind(&self, side: Side, point: Vector) -> f32 {
        let Side { out, number } = side;
        match self {
            Self::Ground(triangle) | Self::Plate(triangle, _) => (triangle.a - point).dot(out),
            Self::Block(pose, block) => {
                let half = pose.inverse_transform_vector(out).abs();
                half.dot(block.half_extents) - (point - pose.translation).dot(out)
            }
            Self::Hull(pose, times, hull) => {
                hull.sides[number].far * times - (point - pose.translation).dot(out)
            }
            Self::Round(line, _) => (line.a - point).dot(out).max((line.b - point).dot(out)),
        }
    }

    /// Whether a side is wide enough to stand on. A hull has strips that are as thin as a hair where two sides meet.
    pub(crate) fn is_wide(&self, side: Side) -> bool {
        match self {
            Self::Hull(.., hull) => !hull.sides[side.number].is_narrow,
            _ => true,
        }
    }

    /// How high its highest point is on the upright line through the zero, when the line meets it. Nothing for the ground.
    pub(crate) fn top_at_zero(&self) -> Option<f32> {
        match self {
            Self::Ground(_) => None,
            Self::Plate(triangle, skin) => {
                let Triangle { a, b, c } = *triangle;
                let height = height_at_zero(triangle);
                let height = height.or_else(|| height_at_zero(&Triangle::new(a, c, b)));
                height.map(|height| height + skin)
            }
            Self::Round(line, skin) => {
                let above = self.bounds().maxs.z + 1.0;
                let down = Ray::new(Vector::Z * above, -Vector::Z);
                let ball_or_capsule = Capsule::new(line.a, line.b, *skin);
                let way = ball_or_capsule.cast_local_ray(&down, f32::MAX, true)?;
                Some(above - way)
            }
            Self::Block(..) | Self::Hull(..) => {
                let [_, high] = self.along(Vector::Z)?;
                (high < f32::MAX).then_some(high)
            }
        }
    }

    /// How far it is from the zero to it that way, whose length is 1, with its skin. It is 0 within it. Nothing when the way
    /// goes past.
    pub(crate) fn far(&self, way: Vector) -> Option<f32> {
        let from_here = Ray::new(Vector::ZERO, way);
        match self {
            Self::Ground(triangle) => triangle.cast_local_ray(&from_here, f32::MAX, true),
            Self::Plate(triangle, skin) => {
                // The skin beside a triangle is left out: nobody sees anything that thin.
                let far = triangle.cast_local_ray(&from_here, f32::MAX, true)?;
                Some((far - skin).max(0.0))
            }
            Self::Round(line, skin) => {
                Capsule::new(line.a, line.b, *skin).cast_local_ray(&from_here, f32::MAX, true)
            }
            Self::Block(..) | Self::Hull(..) => {
                let [low, high] = self.along(way)?;
                (high >= 0.0).then_some(low.max(0.0))
            }
        }
    }

    /// The next surface that way after so much of it: another side of it, or its first one when that is farther away.
    pub(crate) fn far_after(&self, way: Vector, after: f32) -> Option<f32> {
        match self {
            Self::Block(..) | Self::Hull(..) => {
                let ends = self.along(way)?;
                ends.into_iter().find(|end| *end > after)
            }
            Self::Ground(_) | Self::Plate(..) | Self::Round(..) => {
                self.far(way).filter(|far| *far > after)
            }
        }
    }

    /// The way the side faces that a line from the zero meets first. What is round has no sides.
    pub(crate) fn faces(&self, way: Vector) -> Option<Vector> {
        match self {
            Self::Round(..) => None,
            Self::Ground(triangle) | Self::Plate(triangle, _) => {
                let out = triangle.normal()?;
                Some(if out.dot(way) > 0.0 { -out } else { out })
            }
            Self::Block(..) | Self::Hull(..) => {
                let far = |side: &Side| {
                    (self.behind(*side, Vector::ZERO) + self.skin()) / side.out.dot(way)
                };
                let before = self.sides().filter(|side| side.out.dot(way) < -1e-5);
                let first = before.max_by(|one, other| far(one).total_cmp(&far(other)));
                first.map(|side| side.out)
            }
        }
    }

    /// From where to where a line through the zero is in a box or a hull, with its skin. Nothing when the line goes past, and
    /// for all other pieces.
    fn along(&self, way: Vector) -> Option<[f32; 2]> {
        match self {
            Self::Block(..) => between(self.sides().map(|side| {
                let behind = self.behind(side, Vector::ZERO) + self.skin();
                (behind, side.out.dot(way))
            })),
            Self::Hull(pose, size, hull) => {
                // A hull can have hundreds of sides, so the line is turned and not each of them.
                let from = pose.inverse_transform_point(Vector::ZERO);
                let way = pose.inverse_transform_vector(way);
                between(hull.sides.iter().map(|side| {
                    let behind = side.far * size + self.skin() - from.dot(side.out);
                    (behind, side.out.dot(way))
                }))
            }
            Self::Ground(_) | Self::Plate(..) | Self::Round(..) => None,
        }
    }

    /// The ways out for a line that goes through it, each so far that all of the line is `kept` in front of a side, skin
    /// included. What is round is left along the axes of the world.
    ///
    /// The ground lets nobody out but straight up, so that he does not come out of a hill beside it. A plate that is as
    /// flat as `flat` lets him out straight up and down, so that he does not go through the one next to it.
    pub(crate) fn ways_out(
        &self,
        line: Segment,
        kept: f32,
        flat: f32,
    ) -> impl Iterator<Item = Vector> {
        let count = if let Self::Round(..) = self { 6 } else { 0 };
        let axes = (0..count).map(|number| self.side(number));
        self.sides().chain(axes).map(move |side| {
            let deepest = self.behind(side, line.a).max(self.behind(side, line.b));
            let way = deepest + kept + self.skin();
            let is_upright = match self {
                Self::Ground(_) => true,
                Self::Plate(..) => side.out.z.abs() >= flat,
                _ => false,
            };
            if is_upright {
                Vector::Z * (way / side.out.z)
            } else {
                side.out * way
            }
        })
    }
}

/// What of a line is behind every side. Each side says how far the zero of the line is behind it, and how fast the line goes
/// out through it.
fn between(sides: impl Iterator<Item = (f32, f32)>) -> Option<[f32; 2]> {
    let (mut low, mut high) = (f32::MIN, f32::MAX);
    for (behind, out) in sides {
        if out.abs() < 1e-5 {
            if behind < 0.0 {
                return None;
            }
        } else if out > 0.0 {
            high = high.min(behind / out);
        } else {
            low = low.max(behind / out);
        }
        if low > high {
            return None;
        }
    }
    Some([low, high])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The corners of a box between these corners.
    fn box_points(low: [f32; 3], high: [f32; 3]) -> Vec<Vector> {
        let ends = [low, high];
        (0..8_usize)
            .map(|corner| {
                Vector::from_array(std::array::from_fn(|axis| ends[corner >> axis & 1][axis]))
            })
            .collect()
    }

    #[test]
    fn a_hull_reaches_as_far_as_its_sides_and_its_skin() {
        // A box from -1 to 1, from -2 to 2 and from -3 to 3, with a skin of 0.5: the upright line
        // through the zero meets its highest side at 3, and with the skin at 3.5.
        let hull = Hull::of(&box_points([-1.0, -2.0, -3.0], [1.0, 2.0, 3.0]), 0.5).unwrap();
        let piece = Piece::Hull(Pose::IDENTITY, 1.0, &hull);
        assert_eq!(piece.top_at_zero(), Some(3.5));
        // A box from 2 to 4 along X and from -1 to 1 along the others, with a skin of 0.5: the zero
        // is 2 from its nearest side, so it is 2 - 0.5 = 1.5 from the hull with its skin.
        let hull = Hull::of(&box_points([2.0, -1.0, -1.0], [4.0, 1.0, 1.0]), 0.5).unwrap();
        let piece = Piece::Hull(Pose::IDENTITY, 1.0, &hull);
        assert_eq!(piece.far(Vector::X), Some(1.5));
    }
}
