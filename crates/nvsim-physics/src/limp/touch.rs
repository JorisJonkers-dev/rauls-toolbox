// SPDX-License-Identifier: GPL-3.0-only

//! Where a ball of a limp body touches what is solid.

use parry3d::math::{Vector, Vector2};
use parry3d::query::PointQuery as _;
use parry3d::shape::{Segment, Triangle};

use crate::solids::Piece;

/// A ball in something solid.
#[derive(Debug, Clone, Copy)]
pub(super) struct Touch {
    /// How deep it is in there.
    pub deep: f32,
    /// The way out. Its length is 1.
    pub out: Vector,
}

/// What is known of a triangle beforehand. It means nothing for every other piece.
#[derive(Debug, Clone, Copy)]
pub(super) struct Face {
    /// The way that it faces.
    faces: Vector,
    /// The way out over each of its three edges, along the triangle.
    edges: [Vector; 3],
    /// The way out of what is solid under or behind it, over each edge: level for the ground, which is solid all the way down.
    walls: [Vector; 3],
}

impl Face {
    pub(super) fn of(piece: &Piece<'_>) -> Self {
        let (Piece::Ground(triangle) | Piece::Plate(triangle, _)) = piece else {
            return Self {
                faces: Vector::Z,
                edges: [Vector::ZERO; 3],
                walls: [Vector::ZERO; 3],
            };
        };
        let faces = triangle.normal().unwrap_or(Vector::Z);
        let Triangle { a, b, c } = *triangle;
        let edges = [b - a, c - b, a - c];
        let out = |up: Vector| edges.map(|edge| edge.cross(up).normalize_or_zero());
        let up = if piece.is_ground() { Vector::Z } else { faces };
        Self {
            faces,
            edges: out(faces),
            walls: out(up),
        }
    }

    /// How far a place is beyond the nearest edge, seen along the way that the triangle faces. 0 or less right over it.
    fn beside(&self, triangle: &Triangle, at: Vector) -> f32 {
        beyond(triangle, &self.edges, at)
    }
}

/// A piece near a ball, with what is known of it for a whole tick.
#[derive(Debug, Clone, Copy)]
pub(super) struct Beside<'a> {
    piece: &'a Piece<'a>,
    /// For the side of a plate on which the ball was when the tick began: 1 for the one that it faces, or -1.
    side: f32,
    face: &'a Face,
    /// Whether it only lets the ball go no deeper, and does not push it out.
    holds_only: bool,
}

impl<'a> Beside<'a> {
    /// Notes on which side of a piece a ball is.
    pub(super) fn of(piece: &'a Piece<'a>, face: &'a Face, ball: Vector) -> Self {
        let is_behind = match piece {
            Piece::Plate(triangle, _) => (ball - triangle.a).dot(face.faces) < 0.0,
            Piece::Ground(_) | Piece::Block(..) | Piece::Round(..) | Piece::Hull(..) => false,
        };
        let side = if is_behind { -1.0 } else { 1.0 };
        Self {
            piece,
            side,
            face,
            holds_only: false,
        }
    }

    /// The same for a piece that does not push a body that is in it.
    pub(super) const fn holds_only(self) -> Self {
        Self {
            holds_only: true,
            ..self
        }
    }

    /// Whether and how a ball touches it that came from another place within this step.
    pub(super) fn touch(&self, ball: Vector, from: Vector, radius: f32) -> Option<Touch> {
        let touch = self.meets(ball, from, radius)?;
        if !self.holds_only {
            return Some(touch);
        }
        // Only what the ball went into it in this step.
        let went = (from - ball).dot(touch.out);
        (went > 0.0).then(|| Touch {
            deep: touch.deep.min(went),
            ..touch
        })
    }

    fn meets(&self, ball: Vector, from: Vector, radius: f32) -> Option<Touch> {
        let kept = radius + self.piece.skin();
        match self.piece {
            Piece::Ground(triangle) => ground(triangle, self.face, ball, kept),
            Piece::Plate(triangle, _) => plate(triangle, self.face, self.side, ball, kept),
            Piece::Round(line, _) => away(ball, nearest_on_line(line, ball), kept, None),
            Piece::Block(pose, block) => {
                let own = pose.inverse_transform_point(ball);
                let half = block.half_extents;
                let on = own.clamp(-half, half);
                if (own - on).length_squared() > 0.0 {
                    let passed = passed(self.piece, from, ball, radius);
                    return passed.or_else(|| away(ball, pose.transform_point(on), kept, None));
                }
                self.inside(ball, from, kept)
            }
            Piece::Hull(pose, size, hull) => {
                let furthest = self.furthest(ball);
                if furthest.deep < -kept {
                    return passed(self.piece, from, ball, radius);
                }
                if furthest.deep >= 0.0 {
                    return self.inside(ball, from, kept);
                }
                let line = Segment::new(ball, ball);
                let (_, on) = hull.nearest_at(pose, *size, &line, kept)?;
                away(ball, on, kept, Some(furthest.out))
            }
        }
    }

    /// How far a ball can go, whichever way, and does not touch it for certain. 0 or less when it could at once.
    pub(super) fn gap(&self, ball: Vector, radius: f32) -> f32 {
        /// What the last digits of a place can be off.
        const DIGITS: f32 = 0.01;
        let far = match self.piece {
            Piece::Ground(triangle) => {
                let over = (ball - triangle.a).dot(self.face.faces);
                over.max(beyond(triangle, &self.face.walls, ball))
            }
            Piece::Plate(triangle, _) => {
                let over = (ball - triangle.a).dot(self.face.faces);
                over.abs().max(beyond(triangle, &self.face.walls, ball))
            }
            Piece::Round(line, _) => ball.distance(nearest_on_line(line, ball)),
            Piece::Block(pose, block) => {
                let own = pose.inverse_transform_point(ball);
                own.distance(own.clamp(-block.half_extents, block.half_extents))
            }
            Piece::Hull(..) => -self.furthest(ball).deep,
        };
        far - radius - self.piece.skin() - DIGITS
    }

    /// How fast something with this speed comes nearer to it, at most.
    pub(super) fn comes(&self, speed: Vector) -> f32 {
        match self.piece {
            Piece::Ground(_) | Piece::Plate(..) => -speed.dot(self.face.faces) * self.side,
            Piece::Block(..) | Piece::Round(..) | Piece::Hull(..) => speed.length(),
        }
    }

    /// The side that a point is the furthest in front of, or the least behind.
    fn furthest(&self, at: Vector) -> Touch {
        let sides = self.piece.sides().map(|side| Touch {
            deep: self.piece.behind(side, at),
            out: side.out,
        });
        let least = |one: Touch, other: Touch| if other.deep < one.deep { other } else { one };
        sides.reduce(least).unwrap_or(Touch {
            deep: 0.0,
            out: Vector::Z,
        })
    }

    /// The way out of a piece for a ball whose middle is in it: by the side through which it came.
    fn inside(&self, ball: Vector, from: Vector, kept: f32) -> Option<Touch> {
        let sides = self.piece.sides();
        let came = sides.map(|side| (self.piece.behind(side, from), side));
        let (_, side) = came.min_by(|one, other| one.0.total_cmp(&other.0))?;
        Some(Touch {
            deep: self.piece.behind(side, ball) + kept,
            out: side.out,
        })
    }
}

/// How a ball that flew through a piece within one step comes back to where it went in. Only a ball that is faster than its
/// own size can do that.
fn passed(piece: &Piece<'_>, from: Vector, to: Vector, radius: f32) -> Option<Touch> {
    if from.distance_squared(to) <= radius * radius {
        return None;
    }
    let (mut enters, mut leaves) = ((0.0, None), 1.0_f32);
    for side in piece.sides() {
        let [before, after] = [from, to].map(|at| piece.behind(side, at));
        if before < 0.0 && after < 0.0 {
            return None;
        }
        let share = before / (before - after);
        if before < 0.0 {
            if share >= enters.0 {
                enters = (share, Some(side));
            }
        } else if after < 0.0 {
            leaves = leaves.min(share);
        }
    }
    let side = enters.1.filter(|_| enters.0 <= leaves)?;
    Some(Touch {
        deep: piece.behind(side, to) + radius + piece.skin(),
        out: side.out,
    })
}

/// The way from a point to a ball that is nearer than it may be. `beside` is the way when the two are at one place.
fn away(ball: Vector, on: Vector, kept: f32, beside: Option<Vector>) -> Option<Touch> {
    let way = ball - on;
    let square = way.length_squared();
    if square >= kept * kept {
        return None;
    }
    let length = square.sqrt();
    let out = if length > 1e-4 {
        way / length
    } else {
        beside.unwrap_or(Vector::Z)
    };
    Some(Touch {
        deep: kept - length,
        out,
    })
}

/// The ground is solid all the way down: what is below it comes up.
fn ground(triangle: &Triangle, face: &Face, ball: Vector, kept: f32) -> Option<Touch> {
    let faces = face.faces;
    let over = (ball - triangle.a).dot(faces);
    if over >= kept {
        return None;
    }
    if over > 0.0 {
        return over_it(triangle, face, faces, ball, (over, kept));
    }
    let flat = |at: Vector| Vector2::new(at.x - ball.x, at.y - ball.y);
    let [a, b, c] = [triangle.a, triangle.b, triangle.c].map(flat);
    let is_over = a.perp_dot(b) >= 0.0 && b.perp_dot(c) >= 0.0 && c.perp_dot(a) >= 0.0;
    is_over.then_some(Touch {
        deep: kept - over,
        out: faces,
    })
}

/// A plate is solid from the side from which the ball came.
fn plate(triangle: &Triangle, face: &Face, side: f32, ball: Vector, kept: f32) -> Option<Touch> {
    let faces = face.faces * side;
    let over = (ball - triangle.a).dot(faces);
    if over.abs() >= kept {
        return None;
    }
    if over > 0.0 {
        return over_it(triangle, face, faces, ball, (over, kept));
    }
    // It is through. When it is beside the triangle it went around it, and nothing holds it.
    (face.beside(triangle, ball) < 0.01).then_some(Touch {
        deep: kept - over,
        out: faces,
    })
}

/// How a triangle holds a ball that is so far over the plane in which it lies.
fn over_it(
    triangle: &Triangle,
    face: &Face,
    faces: Vector,
    ball: Vector,
    (over, kept): (f32, f32),
) -> Option<Touch> {
    let beside = face.beside(triangle, ball);
    if beside >= kept {
        return None;
    }
    if beside > 0.0 {
        return away(ball, nearest_on(triangle, ball), kept, Some(faces));
    }
    Some(Touch {
        deep: kept - over,
        out: faces,
    })
}

/// How far a place is over the furthest one of three edges, each with its way out.
fn beyond(triangle: &Triangle, out: &[Vector; 3], at: Vector) -> f32 {
    let far = |corner: Vector, out: Vector| (at - corner).dot(out);
    let [a, b, c] = *out;
    let far = [far(triangle.a, a), far(triangle.b, b), far(triangle.c, c)];
    far[0].max(far[1]).max(far[2])
}

fn nearest_on_line(line: &Segment, at: Vector) -> Vector {
    let way = line.b - line.a;
    let square = way.length_squared();
    if square > 0.0 {
        let share = ((at - line.a).dot(way) / square).clamp(0.0, 1.0);
        line.a + way * share
    } else {
        line.a
    }
}

fn nearest_on(triangle: &Triangle, at: Vector) -> Vector {
    triangle.project_local_point(at, false).point
}

#[cfg(test)]
mod tests {
    use parry3d::math::Pose;
    use parry3d::shape::Cuboid;

    use super::*;

    /// A box of half 1 about the zero, and what `passed` says of a ball that flew so.
    fn flown(from: [f32; 3], to: [f32; 3]) -> Option<(f32, Vector)> {
        let piece = Piece::Block(Pose::IDENTITY, Cuboid::new(Vector::splat(1.0)));
        let (from, to) = (Vector::from_array(from), Vector::from_array(to));
        passed(&piece, from, to, 0.5).map(|touch| (touch.deep, touch.out))
    }

    #[test]
    fn a_ball_that_flew_through_a_box_comes_back_to_where_it_went_in() {
        // Through the box from +X to -X: it went in over +X a quarter of the way and out over -X
        // three quarters, so it comes back over +X, 3.5 deep.
        assert_eq!(
            flown([2.0, 0.0, 0.0], [-2.0, 0.0, 0.0]),
            Some((3.5, Vector::X))
        );
        // Past the box, above it: both ends are in front of +Y, so nothing holds it.
        assert_eq!(flown([2.0, 2.0, 0.0], [-2.0, 2.0, 0.0]), None);
        // To a place exactly on the side it went in over: it comes back over +X, 0.5 deep.
        assert_eq!(
            flown([2.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
            Some((0.5, Vector::X))
        );
    }
}
