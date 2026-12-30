// SPDX-License-Identifier: GPL-3.0-only

//! [`Shapes`]: what of a model is solid.

use std::sync::Arc;

use nvdata_nif::model::Transform;
use nvdata_nif::solid::{Filter, Form as Read, SolidModel};
use parry3d::bounding_volume::{Aabb, BoundingVolume as _};
use parry3d::math::{Matrix, Pose, Rotation, Vector};
use parry3d::partitioning::{Bvh, BvhBuildStrategy};
use parry3d::shape::{Cuboid, Segment, Triangle};

use super::hull::{Hull, NARROW, faces, less, long};
use super::piece::Piece;

/// A model may have this many shapes. All of these limits are choices, meant to be far beyond what anybody makes for a game.
/// They are for a file that is damaged or made to do harm, which could hold up a tick for minutes.
const MOST_SHAPES: usize = 1 << 14;
/// So many triangles may the meshes of a model have together, or so many points when they have more of those.
const MOST_TRIANGLES: usize = 1 << 17;
/// So many points may one hull have.
const MOST_POINTS: usize = 1 << 10;
/// The time for a hull grows with the square of its points. This is how much those squares may be together: two of the
/// largest hulls, or 512 with 64 points.
const MOST_WORK: usize = 2 * MOST_POINTS * MOST_POINTS;

/// No number of a shape may be more than this, on either side of zero. It is twice as far as any world reaches.
pub(super) const FAR: f32 = 524_288.0;

/// The solid shapes of a model, ready for bodies to bump into. Every thing that has the model shares one of them.
///
/// It follows from what the file says and from nothing else, with the same bits on every system.
#[derive(Debug, Clone)]
pub struct Shapes {
    /// In the order of the file.
    all: Vec<Shape>,
    /// The pieces of the shapes, in their order: the number of the shape, and that of the triangle when it is a mesh.
    pieces: Vec<(u32, u32)>,
    /// Finds the pieces near a place, by their numbers.
    tree: Bvh,
    left_out: Vec<LeftOut>,
}

/// What stands in the file for the kind of a shape. Which kind meets which is not known, so no body goes by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kind {
    /// That of the body to which the shape belongs, with its layer.
    pub body: Filter,
    /// That of the shape itself, when the file has one.
    pub shape: Option<Filter>,
}

/// A shape that is not solid, or a part of one, because nothing can bump into what the file says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOut {
    /// The name of the node from which its body hangs. It can be empty.
    pub node: Arc<str>,
    /// The number of its body in the model.
    pub body: usize,
    /// Its number in the body.
    pub shape: usize,
    /// How many triangles of it are left out, when the rest is there.
    pub triangles: Option<usize>,
    /// Why.
    pub why: Flaw,
}

/// What is wrong with a shape or a triangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Flaw {
    /// A number that it needs is none, or is infinite.
    NoNumber,
    /// It reaches further than 524,288 units from the middle of the model.
    TooFar,
    /// It has no size, or one below nothing.
    NoSize,
    /// A hull without three points that are not on one line.
    TooFewPoints,
    /// A hull with more than 1,024 points.
    TooManyPoints,
    /// A triangle that is less wide than a 128th of a unit.
    NoArea,
    /// A triangle with a corner that the mesh does not have.
    NoCorner,
    /// The model is too large: this mesh or hull would be more than 131,072 triangles or points of meshes, or the work of
    /// two hulls with 1,024 points, together with those before it in the file. A smaller one after it can still be solid.
    TooMuch,
    /// The model has more than 16,384 shapes. This is the first of those that are left out, and all after it are as well.
    TooManyShapes,
}

/// What is left of the limits of a model.
struct Budget {
    triangles: usize,
    work: usize,
}

impl Budget {
    /// Takes what a shape needs, before anything is made of it.
    fn take(&mut self, form: &Read) -> Result<(), Flaw> {
        let (left, needs) = match form {
            Read::Hull { points, .. } if points.len() > MOST_POINTS => {
                return Err(Flaw::TooManyPoints);
            }
            Read::Hull { points, .. } => (&mut self.work, points.len().pow(2)),
            Read::Mesh {
                points, triangles, ..
            } => (&mut self.triangles, triangles.len().max(points.len())),
            _ => return Ok(()),
        };
        *left = left.checked_sub(needs).ok_or(Flaw::TooMuch)?;
        Ok(())
    }
}

/// One shape, seen from the place of the model.
#[derive(Debug, Clone, PartialEq)]
struct Shape {
    kind: Kind,
    form: Form,
}

/// Zeros have no sign here, so equal numbers are equal bits.
#[derive(Debug, Clone, PartialEq)]
enum Form {
    Block(Pose, Cuboid),
    Round(Segment, f32),
    Hull(Box<Hull>),
    Mesh {
        points: Vec<Vector>,
        triangles: Vec<[u16; 3]>,
        skin: f32,
    },
}

/// Bit for bit. The tree follows from the shapes, and what is left out holds nobody.
impl PartialEq for Shapes {
    fn eq(&self, other: &Self) -> bool {
        self.all == other.all
    }
}

impl Shapes {
    /// Makes the solid shapes of what was read of a model.
    ///
    /// It never fails. A shape that nothing can bump into is in [`Shapes::left_out`], and so is one that is too much for one
    /// model. The rest is solid.
    #[must_use]
    pub fn of(model: &SolidModel) -> Self {
        let (mut shapes, mut left_out) = (Vec::new(), Vec::<LeftOut>::new());
        let mut budget = Budget {
            triangles: MOST_TRIANGLES,
            work: MOST_WORK,
        };
        let read = model.bodies.iter().enumerate().flat_map(|(number, body)| {
            let shapes = body.shapes.iter().enumerate();
            shapes.map(move |(shape, read)| (number, body, shape, read))
        });
        for (count, (number, body, shape, read)) in read.enumerate() {
            let mut leave_out = |triangles, why| {
                // A name can be long, so there is one for all shapes of a body.
                let last = left_out.last().filter(|last| last.body == number);
                left_out.push(LeftOut {
                    node: last.map_or_else(|| body.node.as_str().into(), |last| last.node.clone()),
                    body: number,
                    shape,
                    triangles,
                    why,
                });
            };
            if count == MOST_SHAPES {
                leave_out(None, Flaw::TooManyShapes);
                break;
            }
            let kind = Kind {
                body: body.filter,
                shape: read.filter,
            };
            let form = budget.take(&read.form);
            match form.and_then(|()| Form::of(&read.form, &read.place, &mut leave_out)) {
                Ok(form) => shapes.push(Shape { kind, form }),
                Err(why) => leave_out(None, why),
            }
        }
        #[allow(
            clippy::cast_possible_truncation,
            reason = "a file is smaller than that"
        )]
        let pieces = shapes.iter().enumerate().flat_map(|(number, shape)| {
            let count = match &shape.form {
                Form::Mesh { triangles, .. } => triangles.len(),
                _ => 1,
            };
            (0..count).map(move |triangle| (number as u32, triangle as u32))
        });
        let mut made = Self {
            pieces: pieces.collect(),
            tree: Bvh::new(),
            all: shapes,
            left_out,
        };
        let bounds = made.pieces.iter();
        let bounds: Vec<_> = bounds
            .map(|piece| made.piece(*piece, &Pose::IDENTITY, 1.0).bounds())
            .collect();
        made.tree = Bvh::from_leaves(BvhBuildStrategy::Binned, &bounds);
        made
    }

    /// Whether nothing of the model is solid. A thing with such a model keeps the box around what is drawn.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }

    /// The kinds of the solid shapes, in the order of the file.
    pub fn kinds(&self) -> impl Iterator<Item = Kind> {
        self.all.iter().map(|shape| shape.kind)
    }

    /// What of the model is not solid although the file says so.
    #[must_use]
    pub fn left_out(&self) -> &[LeftOut] {
        &self.left_out
    }

    /// The box around all of it. Only for one that is not empty.
    pub(super) fn bounds(&self) -> Aabb {
        self.tree.root_aabb()
    }

    /// Adds the pieces that may touch an area to a list, in their order. `pose` is where the model stands, seen from where
    /// the area is seen from, `size` is how many times as large as the model the thing is, and `found` is only lent.
    ///
    /// `counts` says which kinds of shapes it is about. This is the place to pass over a piece that does not meet the body, once it
    /// is known which [`Kind`] meets which.
    pub(super) fn near<'a>(
        &'a self,
        (pose, size): (&Pose, f32),
        area: &Aabb,
        counts: impl Fn(Kind) -> bool,
        found: &mut Vec<u32>,
        into: &mut Vec<Piece<'a>>,
    ) {
        let here = area.transform_by(&pose.inverse()).loosened(1.0);
        // The tree knows the shapes as large as the model has them.
        let here = Aabb::new(here.mins / size, here.maxs / size);
        let start = found.len();
        found.extend(self.tree.intersect_aabb(&here));
        found[start..].sort_unstable();
        let pieces = found
            .drain(start..)
            .map(|number| self.pieces[number as usize]);
        let pieces = pieces.filter(|(shape, _)| counts(self.all[*shape as usize].kind));
        let pieces = pieces.map(|piece| self.piece(piece, pose, size));
        // The turned area is larger than the area.
        into.extend(pieces.filter(|piece| piece.bounds().loosened(1.0).intersects(area)));
    }

    /// A piece of a thing that is so many times as large as the model, and has its skin as many times as thick.
    fn piece(&self, (shape, triangle): (u32, u32), pose: &Pose, size: f32) -> Piece<'_> {
        let place = |point: Vector| pose.transform_point(point * size);
        match &self.all[shape as usize].form {
            Form::Block(inner, block) => {
                let inner = Pose::from_parts(inner.translation * size, inner.rotation);
                Piece::Block(*pose * inner, Cuboid::new(block.half_extents * size))
            }
            Form::Round(line, skin) => {
                Piece::Round(Segment::new(place(line.a), place(line.b)), *skin * size)
            }
            Form::Hull(hull) => Piece::Hull(*pose, size, hull),
            Form::Mesh {
                points,
                triangles,
                skin,
            } => {
                let corners =
                    triangles[triangle as usize].map(|corner| place(points[usize::from(corner)]));
                let [a, b, c] = corners;
                Piece::Plate(Triangle::new(a, b, c), *skin * size)
            }
        }
    }
}

impl Form {
    fn of(
        read: &Read,
        place: &Transform,
        leave_out: &mut impl FnMut(Option<usize>, Flaw),
    ) -> Result<Self, Flaw> {
        let long = |length: f32| match sound([length * place.scale])? {
            [length] if length < 0.0 => Err(Flaw::NoSize),
            [length] => Ok(length),
        };
        let point = |point: &[f32; 3]| sound(place.point(*point)).map(Vector::from_array);
        Ok(match read {
            Read::Box { half, shell } => {
                let shell = long(*shell)?;
                let [x, y, z] = *half;
                // The skin lies around it (claim C14 of `specs/nif/solid-shapes.md`, a hypothesis), and its corners
                // stay sharp: at a skin of a third of a unit that is a quarter of a unit.
                let half = Vector::new(long(x)?, long(y)?, long(z)?) + shell;
                if half == Vector::ZERO {
                    return Err(Flaw::NoSize);
                }
                Self::Block(pose(place)?, Cuboid::new(half))
            }
            Read::Ball { radius } => {
                Self::round([[0.0; 3]; 2].each_ref().map(point), long(*radius)?)?
            }
            Read::Capsule { ends, radius } => {
                Self::round(ends.each_ref().map(point), long(*radius)?)?
            }
            Read::Hull { points, shell } => {
                let points: Result<Vec<_>, _> = points.iter().map(point).collect();
                Self::Hull(Box::new(Hull::of(&points?, long(*shell)?)?))
            }
            Read::Mesh {
                points,
                triangles,
                shell,
            } => {
                let skin = long(*shell)?;
                let points: Vec<_> = points.iter().map(point).collect();
                let mut bad = std::collections::BTreeMap::new();
                let whole = |triangle: &&[u16; 3]| {
                    let corners = triangle.map(|corner| points.get(usize::from(corner)));
                    let flaw = is_whole(corners).err();
                    if let Some(flaw) = flaw {
                        *bad.entry(flaw).or_insert(0) += 1;
                    }
                    flaw.is_none()
                };
                let triangles: Vec<_> = triangles.iter().filter(whole).copied().collect();
                if triangles.is_empty() {
                    return Err(bad.pop_first().map_or(Flaw::NoSize, |(flaw, _)| flaw));
                }
                for (why, count) in bad {
                    leave_out(Some(count), why);
                }
                // What no triangle needs can be anything.
                let points = points
                    .into_iter()
                    .map(|point| point.unwrap_or(Vector::ZERO));
                Self::Mesh {
                    points: points.collect(),
                    triangles,
                    skin,
                }
            }
        })
    }

    fn round(ends: [Result<Vector, Flaw>; 2], radius: f32) -> Result<Self, Flaw> {
        let [one, other] = ends;
        let line = Segment::new(one?, other?);
        if radius > 0.0 || line.a != line.b {
            Ok(Self::Round(line, radius))
        } else {
            Err(Flaw::NoSize)
        }
    }
}

/// Numbers that can be used, without the sign of a zero.
fn sound<const N: usize>(numbers: [f32; N]) -> Result<[f32; N], Flaw> {
    if !numbers.iter().all(|number| number.is_finite()) {
        Err(Flaw::NoNumber)
    } else if numbers.iter().any(|number| number.abs() > FAR) {
        Err(Flaw::TooFar)
    } else {
        Ok(numbers.map(|number| number + 0.0))
    }
}

/// Where a box stands. Its turn may be a hundredth off in the file, and here it is one.
fn pose(place: &Transform) -> Result<Pose, Flaw> {
    let [x, y, z] = place.rotation;
    let turn = Matrix::from_cols(x.into(), y.into(), z.into()).transpose();
    let [x, y, z, w] = Rotation::from_mat3(&turn).to_array();
    let length = (x * x + y * y + z * z + w * w).sqrt();
    let [x, y, z, w] = sound([x, y, z, w].map(|part| part / length))?;
    let middle = Vector::from_array(sound(place.translation)?);
    Ok(Pose::from_parts(middle, Rotation::from_xyzw(x, y, z, w)))
}

/// Whether a triangle has three corners and an area.
fn is_whole(corners: [Option<&Result<Vector, Flaw>>; 3]) -> Result<(), Flaw> {
    let [Some(a), Some(b), Some(c)] = corners else {
        return Err(Flaw::NoCorner);
    };
    let [a, b, c] = [(*a)?, (*b)?, (*c)?].map(|corner| corner.to_array().map(f64::from));
    let area = long(faces([a, b, c]));
    let sides = [less(b, a), less(c, b), less(a, c)].map(long);
    let longest = sides.into_iter().fold(0.0, f64::max);
    if area >= NARROW * longest && longest > 0.0 {
        Ok(())
    } else {
        Err(Flaw::NoArea)
    }
}

#[cfg(test)]
mod tests {
    use nvdata_nif::solid::{SolidBody, SolidShape};

    use super::*;
    use crate::testing::shape;

    const TRIANGLE: [[f32; 3]; 3] = [[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 10.0, 0.0]];

    fn model(shapes: Vec<SolidShape>) -> SolidModel {
        let body = SolidBody {
            node: "Post".to_owned(),
            shapes,
            ..SolidBody::default()
        };
        // The first body has nothing in it.
        let bodies = vec![SolidBody::default(), body];
        SolidModel {
            bodies,
            left_out: Vec::new(),
        }
    }

    fn of(forms: impl IntoIterator<Item = Read>) -> Shapes {
        Shapes::of(&model(forms.into_iter().map(shape).collect()))
    }

    fn mesh(points: &[[f32; 3]], triangles: &[[u16; 3]]) -> Read {
        Read::Mesh {
            points: points.to_vec(),
            triangles: triangles.to_vec(),
            shell: 0.0,
        }
    }

    /// All pieces, seen from the place of the model.
    fn pieces(shapes: &Shapes) -> Vec<Piece<'_>> {
        let area = Aabb::from_half_extents(Vector::ZERO, Vector::splat(1e6));
        let mut into = Vec::new();
        let place = (&Pose::IDENTITY, 1.0);
        shapes.near(place, &area, |_| true, &mut Vec::new(), &mut into);
        into
    }

    fn close(one: Aabb, low: [f32; 3], high: [f32; 3]) -> bool {
        let far = [one.mins - Vector::from(low), one.maxs - Vector::from(high)];
        far.iter().all(|far| far.abs().max_element() < 0.001)
    }

    #[test]
    fn every_form_goes_through_the_place_of_its_shape() {
        // A quarter turn to the left about the upright axis, then twice as large, then a hundred to the east.
        let place = Transform {
            rotation: [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            scale: 2.0,
            translation: [100.0, 0.0, 0.0],
        };
        let shell = 0.5;
        let half = [1.0, 2.0, 3.0];
        let ends = [[1.0, 0.0, 0.0], [5.0, 0.0, 0.0]];
        let points = vec![[0.0; 3], [4.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 1.0]];
        let triangles = vec![[0, 1, 2]];
        let whole = points.clone();
        for (form, low, high) in [
            (
                Read::Box { half, shell },
                [95.0, -3.0, -7.0],
                [105.0, 3.0, 7.0],
            ),
            (
                Read::Ball { radius: 3.0 },
                [94.0, -6.0, -6.0],
                [106.0, 6.0, 6.0],
            ),
            (
                Read::Capsule { ends, radius: 1.0 },
                [98.0, 0.0, -2.0],
                [102.0, 12.0, 2.0],
            ),
            (
                Read::Hull { points, shell },
                [95.0, -1.0, -1.0],
                [101.0, 9.0, 3.0],
            ),
            (
                Read::Mesh {
                    points: whole,
                    triangles,
                    shell,
                },
                [95.0, -1.0, -1.0],
                [101.0, 9.0, 1.0],
            ),
        ] {
            let mut shape = shape(form.clone());
            shape.place = place;
            let shapes = Shapes::of(&model(vec![shape]));
            assert_eq!(shapes.left_out(), []);
            let pieces = pieces(&shapes);
            assert_eq!(pieces.len(), 1, "{form:?}");
            assert!(close(pieces[0].bounds(), low, high), "{form:?} {pieces:?}");
            assert!(
                close(shapes.bounds(), low, high),
                "{form:?} {:?}",
                shapes.bounds()
            );
        }
    }

    #[test]
    fn what_nothing_can_bump_into_is_left_out_by_name() {
        let [none, far, long] = [f32::NAN, 600_000.0, f32::INFINITY];
        let shell = 0.0;
        let hull = |points: &[[f32; 3]]| Read::Hull {
            points: points.to_vec(),
            shell,
        };
        let cases = [
            (
                Read::Box {
                    half: [1.0, none, 1.0],
                    shell,
                },
                Flaw::NoNumber,
            ),
            (
                Read::Box {
                    half: [1.0, 1.0, 1.0],
                    shell: long,
                },
                Flaw::NoNumber,
            ),
            (
                Read::Box {
                    half: [1.0, far, 1.0],
                    shell,
                },
                Flaw::TooFar,
            ),
            (
                Read::Box {
                    half: [1.0, -1.0, 1.0],
                    shell,
                },
                Flaw::NoSize,
            ),
            (
                Read::Box {
                    half: [0.0; 3],
                    shell,
                },
                Flaw::NoSize,
            ),
            (Read::Ball { radius: 0.0 }, Flaw::NoSize),
            (Read::Ball { radius: -1.0 }, Flaw::NoSize),
            (
                Read::Capsule {
                    ends: [[1.0; 3]; 2],
                    radius: 0.0,
                },
                Flaw::NoSize,
            ),
            (
                Read::Capsule {
                    ends: [[1.0; 3], [none; 3]],
                    radius: 1.0,
                },
                Flaw::NoNumber,
            ),
            (hull(&[]), Flaw::TooFewPoints),
            (hull(&[[0.0; 3], [5.0; 3]]), Flaw::TooFewPoints),
            (hull(&[[0.0; 3], [5.0; 3], [9.0; 3]]), Flaw::TooFewPoints),
            (
                hull(&[[0.0; 3], [5.0, 0.0, 0.0], [0.0, long, 0.0]]),
                Flaw::NoNumber,
            ),
            (mesh(&TRIANGLE, &[]), Flaw::NoSize),
            (mesh(&TRIANGLE, &[[0, 1, 3]]), Flaw::NoCorner),
            (mesh(&TRIANGLE, &[[0, 1, 1], [2, 2, 2]]), Flaw::NoArea),
        ];
        let (forms, flaws): (Vec<_>, Vec<_>) = cases.into_iter().unzip();
        let shapes = of(forms.into_iter().chain([Read::Ball { radius: 1.0 }]));
        let named: Vec<_> = shapes
            .left_out()
            .iter()
            .map(|left| (left.shape, left.why))
            .collect();
        assert_eq!(named, flaws.into_iter().enumerate().collect::<Vec<_>>());
        assert!(
            shapes
                .left_out()
                .iter()
                .all(|left| &*left.node == "Post" && left.body == 1 && left.triangles.is_none())
        );
        // The rest is solid.
        assert!(!shapes.is_empty() && pieces(&shapes).len() == 1);
        // A place without a number, and one that makes a shape too large.
        let mut nowhere = shape(Read::Box {
            half: [1.0; 3],
            shell,
        });
        nowhere.place.rotation = [[0.0, 0.0, none]; 3];
        let mut large = shape(Read::Ball { radius: 1.0 });
        large.place.scale = 1e6;
        let shapes = Shapes::of(&model(vec![nowhere, large]));
        let named = shapes.left_out().iter().map(|left| left.why);
        assert_eq!(named.collect::<Vec<_>>(), [Flaw::NoNumber, Flaw::TooFar]);
        assert!(shapes.is_empty() && pieces(&shapes).is_empty());
        assert!(Shapes::of(&SolidModel::default()).is_empty());
    }

    /// The number of every shape that is left out, and why.
    fn left(shapes: &Shapes) -> Vec<(usize, Flaw)> {
        let left = shapes.left_out().iter();
        left.map(|left| (left.shape, left.why)).collect()
    }

    #[test]
    fn the_hulls_of_a_model_have_a_limit_together() {
        // They take their part of it also when nothing comes of them, as here: all points are one.
        let same = |count| Read::Hull {
            points: vec![[7.0; 3]; count],
            shell: 0.0,
        };
        let small = || Read::Hull {
            points: TRIANGLE.to_vec(),
            shell: 0.0,
        };
        let large = || same(MOST_POINTS);
        let few = Flaw::TooFewPoints;
        // One with too many points takes nothing.
        let one_more = same(MOST_POINTS + 1);
        let shapes = of([one_more, large(), same(1023), large(), small()]);
        let first = [(0, Flaw::TooManyPoints), (1, few)];
        assert_eq!(left(&shapes)[..2], first);
        assert_eq!(left(&shapes)[2..], [(2, few), (3, Flaw::TooMuch)]);
        // A small one after it has room, and is solid.
        assert_eq!(pieces(&shapes).len(), 1);
        // Up to the last point, and nothing after it.
        let shapes = of([large(), large(), small()]);
        let named = [(0, few), (1, few), (2, Flaw::TooMuch)];
        assert_eq!(left(&shapes), named);
        assert!(shapes.is_empty());
    }

    #[test]
    fn the_meshes_of_a_model_have_a_limit_together() {
        let many = |count: usize| mesh(&TRIANGLE, &vec![[0, 1, 1]; count]);
        let whole = |count: usize| mesh(&TRIANGLE, &vec![[0, 1, 2]; count]);
        // Which one is over it is said by the order of the file. Each of the small ones has three points.
        let shapes = of([many(MOST_TRIANGLES - 3), whole(4), whole(2), whole(1)]);
        let named = [(0, Flaw::NoArea), (1, Flaw::TooMuch), (3, Flaw::TooMuch)];
        assert_eq!(left(&shapes), named);
        assert_eq!(pieces(&shapes).len(), 2);
        let shapes = of([whole(2), many(MOST_TRIANGLES - 1), whole(1)]);
        assert_eq!(left(&shapes), [(1, Flaw::TooMuch)]);
        assert_eq!(pieces(&shapes).len(), 3);
        // Points that no triangle needs count as well.
        let points = |count| mesh(&vec![[0.0; 3]; count], &[[0, 0, 0]]);
        let shapes = of([points(MOST_TRIANGLES + 1), points(MOST_TRIANGLES), whole(1)]);
        let named = [(0, Flaw::TooMuch), (1, Flaw::NoArea), (2, Flaw::TooMuch)];
        assert_eq!(left(&shapes), named);
    }

    #[test]
    fn a_model_has_a_limit_of_shapes() {
        let balls = |count| vec![shape(Read::Ball { radius: 1.0 }); count];
        let shapes = Shapes::of(&model(balls(MOST_SHAPES)));
        assert_eq!(shapes.left_out(), []);
        // One line for all of them, however many there are.
        let mut bodies = model(balls(MOST_SHAPES - 1));
        bodies.bodies.push(SolidBody {
            node: "Rail".to_owned(),
            shapes: balls(50),
            ..SolidBody::default()
        });
        let over = Shapes::of(&bodies);
        let named = LeftOut {
            node: "Rail".into(),
            body: 2,
            shape: 1,
            triangles: None,
            why: Flaw::TooManyShapes,
        };
        assert_eq!(over.left_out(), [named]);
        assert_eq!(pieces(&over).len(), MOST_SHAPES);
    }

    #[test]
    fn a_mesh_keeps_the_triangles_that_are_whole() {
        let mut points = TRIANGLE.to_vec();
        // On the edge between the second and the third corner, or a hair beside it.
        points.extend([
            [5.0, 5.0, 0.0],
            [5.005, 5.0, 0.0],
            [5.02, 5.0, 0.0],
            [f32::NAN, 0.0, 0.0],
        ]);
        let triangles = [
            [0, 1, 2],
            [1, 3, 2],
            [1, 4, 2],
            [1, 5, 2],
            [0, 1, 6],
            [0, 1, 9],
            [2, 1, 0],
        ];
        let shapes = of([mesh(&points, &triangles)]);
        let left = shapes
            .left_out()
            .iter()
            .map(|left| (left.triangles, left.why));
        let left: Vec<_> = left.collect();
        assert_eq!(
            left,
            [
                (Some(1), Flaw::NoNumber),
                (Some(2), Flaw::NoArea),
                (Some(1), Flaw::NoCorner)
            ]
        );
        assert_eq!(pieces(&shapes).len(), 3);
    }

    #[test]
    fn the_layers_are_passed_on() {
        let filter = |layer| Filter {
            layer,
            ..Filter::default()
        };
        let mut read = model(vec![
            shape(Read::Ball { radius: 1.0 }),
            shape(Read::Ball { radius: 2.0 }),
        ]);
        read.bodies[1].filter = filter(15);
        read.bodies[1].shapes[1].filter = Some(filter(4));
        let shapes = Shapes::of(&read);
        let kind = |shape| Kind {
            body: filter(15),
            shape,
        };
        assert_eq!(
            shapes.kinds().collect::<Vec<_>>(),
            [kind(None), kind(Some(filter(4)))]
        );
    }

    #[test]
    fn only_the_pieces_near_a_place_come_and_in_the_order_of_the_file() {
        // A row of balls, each in a triangle, 100 apart.
        let along = |number: u8| f32::from(number) * 100.0;
        let forms = (0..20_u8).rev().flat_map(|number| {
            let at = [along(number), 0.0, 0.0];
            let points = TRIANGLE.map(|[x, y, z]| [x + at[0], y, z]);
            [
                Read::Capsule {
                    ends: [at, at],
                    radius: 5.0,
                },
                mesh(&points, &[[0, 1, 2]]),
            ]
        });
        let shapes = of(forms);
        // The model is turned by a quarter, so the row goes to the north.
        let turn = Rotation::from_xyzw(0.0, 0.0, 0.5_f32.sqrt(), 0.5_f32.sqrt());
        let pose = Pose::from_parts(Vector::new(50.0, 0.0, 0.0), turn);
        let area = Aabb::from_half_extents(Vector::new(50.0, 550.0, 0.0), Vector::splat(60.0));
        let mut into = Vec::new();
        let mut found = vec![7];
        shapes.near((&pose, 1.0), &area, |_| true, &mut found, &mut into);
        assert_eq!(found, [7], "what was in the list stays");
        let middles: Vec<_> = into
            .iter()
            .map(|piece| {
                (
                    matches!(piece, Piece::Round(..)),
                    piece.bounds().center().y.round(),
                )
            })
            .collect();
        assert_eq!(
            middles,
            [(true, 600.0), (false, 605.0), (true, 500.0), (false, 505.0)]
        );
    }

    #[test]
    fn shapes_are_equal_when_every_number_is() {
        let ball = |radius| of([Read::Ball { radius }]);
        assert_eq!(ball(1.0), ball(1.0));
        assert_ne!(ball(1.0), ball(1.0_f32.next_up()));
        // The sign of a zero is no difference, neither here nor in what a body does.
        let corner = |zero: f32| of([mesh(&[[zero; 3], TRIANGLE[1], TRIANGLE[2]], &[[0, 1, 2]])]);
        assert_eq!(corner(0.0), corner(-0.0));
        let Piece::Plate(triangle, _) = pieces(&corner(-0.0))[0] else {
            panic!("it is a triangle");
        };
        assert_eq!(triangle.a.to_array().map(f32::to_bits), [0; 3]);
    }
}
