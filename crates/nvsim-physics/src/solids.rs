// SPDX-License-Identifier: GPL-3.0-only

//! [`Solids`]: what is solid in a cell.

use std::sync::Arc;

use nvdata_land::heights::{CellHeights, SIDE as POINTS};
use nvdata_resolve::FormId;
use parry3d::bounding_volume::{Aabb, BoundingVolume as _};
use parry3d::math::{Pose, Rotation, Vector};
use parry3d::partitioning::{Bvh, BvhBuildStrategy};
use parry3d::shape::{Cuboid, Triangle};

use crate::cell::{CellKey, SIDE};

/// The squares along one side of the ground of a cell.
const SQUARES: u8 = 32;
const _: () = assert!(SQUARES as usize + 1 == POINTS);
/// The side of a square.
const SQUARE: f32 = SIDE / 32.0;
const AXES: [Vector; 3] = [Vector::X, Vector::Y, Vector::Z];

/// A thing that is solid: the box around it, until the shapes inside models are read.
#[derive(Debug, Clone, Copy)]
pub struct Thing {
    /// The reference.
    pub id: FormId,
    /// Where it stands, with the axes and the unit of a plugin file.
    pub at: [f32; 3],
    /// How it is turned: a quaternion X, Y, Z, W. `[0.0, 0.0, 0.0, 1.0]` is not turned.
    pub turn: [f32; 4],
    /// The corner of the box with the smallest numbers, seen from where the thing stands and before it is turned.
    pub low: [f32; 3],
    /// The corner with the greatest numbers.
    pub high: [f32; 3],
}

impl Thing {
    fn numbers(&self) -> impl Iterator<Item = f32> {
        let places = [self.at, self.low, self.high].into_iter().flatten();
        places.chain(self.turn)
    }
}

/// Two things are equal when every bit is, so that what is made of one is exactly what is made of the other.
impl PartialEq for Thing {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && same_bits(self.numbers(), other.numbers())
    }
}

/// What the solids of a cell are made from. It is cheap to clone.
#[derive(Debug, Clone, Default)]
pub struct Contents {
    /// The heights of its ground. A room has none, and neither has a cell without land.
    pub land: Option<Arc<CellHeights>>,
    /// The things in it that are solid.
    pub things: Arc<[Thing]>,
}

/// Bit for bit. What is shared is not looked at, so whoever hands in the same list every tick pays nothing.
impl PartialEq for Contents {
    fn eq(&self, other: &Self) -> bool {
        let land = match (&self.land, &other.land) {
            (None, None) => true,
            (Some(one), Some(other)) => {
                let [one_by_one, others] = [one, other].map(|land| land.as_slice().iter().copied());
                Arc::ptr_eq(one, other) || same_bits(one_by_one, others)
            }
            _ => false,
        };
        land && (Arc::ptr_eq(&self.things, &other.things) || self.things == other.things)
    }
}

fn same_bits(one: impl Iterator<Item = f32>, other: impl Iterator<Item = f32>) -> bool {
    one.map(f32::to_bits).eq(other.map(f32::to_bits))
}

/// What is solid in a cell, made from its [`Contents`] and from nothing else.
///
/// It is no state. A machine can make it before it is needed, on any thread, or in the tick that needs it, and it is the
/// same thing each time.
#[derive(Debug, Clone)]
pub struct Solids {
    cell: CellKey,
    contents: Contents,
    /// In the order of the ids of their things.
    blocks: Vec<Block>,
    /// Finds the blocks near a place, which is counted from the corner of the cell.
    tree: Bvh,
}

/// The box of a thing.
#[derive(Debug, Clone, Copy)]
struct Block {
    /// Where the thing stands.
    at: [f32; 3],
    /// The middle of the box, seen from there.
    middle: Vector,
    turn: Rotation,
    half: Vector,
}

/// One convex piece of what is solid, seen from a body.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Piece {
    /// A piece of the ground, whose corners go against the clock when they are seen from above.
    Ground(Triangle),
    /// A box, with half of its sides.
    Block(Pose, Cuboid),
}

impl Piece {
    /// The upright box around it.
    pub(crate) fn bounds(&self) -> Aabb {
        match self {
            Self::Ground(triangle) => triangle.local_aabb(),
            Self::Block(pose, block) => block.aabb(pose),
        }
    }

    /// The way that each of its sides faces. The ground has one, and it is here six times.
    pub(crate) fn sides(&self) -> [Vector; 6] {
        match self {
            Self::Ground(triangle) => [triangle.normal().unwrap_or(Vector::Z); 6],
            Self::Block(pose, _) => {
                let [x, y, z] = AXES.map(|axis| pose.transform_vector(axis));
                [x, y, z, -x, -y, -z]
            }
        }
    }

    /// How far a point is behind the side that faces there. It is less than nothing in front of it.
    pub(crate) fn behind(&self, side: Vector, point: Vector) -> f32 {
        match self {
            Self::Ground(triangle) => (triangle.a - point).dot(side),
            Self::Block(pose, block) => {
                let half = pose
                    .inverse_transform_vector(side)
                    .abs()
                    .dot(block.half_extents);
                half - (point - pose.translation).dot(side)
            }
        }
    }
}

impl Solids {
    /// Makes the solids of a cell.
    ///
    /// A thing with a number that is infinite or none, or whose box is inside out, is not solid.
    #[must_use]
    pub fn of(cell: CellKey, contents: Contents) -> Self {
        let mut things: Vec<&Thing> = contents.things.iter().collect();
        things.sort_by_key(|thing| thing.id);
        let blocks: Vec<_> = things.into_iter().filter_map(Block::of).collect();
        let [west, south] = cell.corner();
        let bounds = |block: &Block| {
            let (pose, shape) = block.seen_from([west, south, 0.0]);
            shape.aabb(&pose)
        };
        let bounds: Vec<_> = blocks.iter().map(bounds).collect();
        Self {
            tree: Bvh::from_leaves(BvhBuildStrategy::Binned, &bounds),
            cell,
            contents,
            blocks,
        }
    }

    /// Whose solids they are.
    #[must_use]
    pub const fn cell(&self) -> CellKey {
        self.cell
    }

    /// Whether they are those of these contents.
    #[must_use]
    pub fn are_of(&self, contents: &Contents) -> bool {
        self.contents == *contents
    }

    /// Adds every piece that may touch an area to a list. The area and the pieces are seen from `eye`, a place in the
    /// world, so that their numbers are small however far out it is.
    ///
    /// Neighbours have the points on their border both, and both get the same bits here. So there is no gap between them.
    pub(crate) fn near(&self, eye: [f32; 3], area: &Aabb, into: &mut Vec<Piece>) {
        let [west, south] = self.cell.corner();
        let from_corner = Vector::new(eye[0] - west, eye[1] - south, eye[2]);
        // One unit more on each side, for what is lost in the rounding of numbers.
        let here = area.translated(from_corner).loosened(1.0);
        self.ground(eye, &here, area, into);
        let mut found: Vec<u32> = self.tree.intersect_aabb(&here).collect();
        found.sort_unstable();
        for number in found {
            let (pose, block) = self.blocks[number as usize].seen_from(eye);
            into.push(Piece::Block(pose, block));
        }
    }

    /// The height of the ground under a place in the world, when it is over the ground of this cell.
    pub(crate) fn ground_below(&self, [x, y, _]: [f32; 3]) -> Option<f32> {
        let eye = [x, y, 0.0];
        let [west, south] = self.cell.corner();
        let squares = [x - west, y - south].map(square);
        let [Some(from_west), Some(from_south)] = squares else {
            return None;
        };
        let triangles = self.triangles(eye, from_west, from_south)?;
        triangles
            .into_iter()
            .find_map(|triangle| height_at_zero(&triangle))
    }

    fn ground(&self, eye: [f32; 3], here: &Aabb, area: &Aabb, into: &mut Vec<Piece>) {
        let along = |low: f32, high: f32| {
            let last = f32::from(SQUARES - 1);
            let number = |place: f32| square(place.clamp(0.0, last * SQUARE)).unwrap_or(0);
            let is_here = low <= SIDE && high >= 0.0;
            is_here.then(|| number(low)..=number(high))
        };
        let (low, high) = (here.mins, here.maxs);
        let (Some(columns), Some(rows)) = (along(low.x, high.x), along(low.y, high.y)) else {
            return;
        };
        for row in rows {
            for column in columns.clone() {
                let triangles = self.triangles(eye, column, row).into_iter().flatten();
                let pieces = triangles.map(Piece::Ground);
                into.extend(pieces.filter(|piece| piece.bounds().loosened(1.0).intersects(area)));
            }
        }
    }

    /// The two triangles of a square, counted from the west and from the south, seen from `eye`.
    ///
    /// A body stands on what is drawn, so they are those of `GroundState::triangles` in `nvengine-render`: which way a
    /// square is cut changes from one to the next, and the one in the south-west corner is cut from there to the
    /// north-east. How the game cuts them is open.
    fn triangles(&self, eye: [f32; 3], column: u8, row: u8) -> Option<[Triangle; 2]> {
        let land = self.contents.land.as_ref()?;
        self.cell.grid?;
        let [west, south] = self.cell.corner();
        let point = |east: u8, north: u8| {
            let [x, y] = [column + east, row + north];
            // Both are whole numbers in every world, so the point is the same one for the cell next to this one.
            let place = [
                west + f32::from(x) * SQUARE,
                south + f32::from(y) * SQUARE,
                land.get(x.into(), y.into()),
            ];
            seen(place, eye)
        };
        let [south_west, south_east] = [point(0, 0), point(1, 0)];
        let [north_west, north_east] = [point(0, 1), point(1, 1)];
        Some(if (column + row).is_multiple_of(2) {
            [
                Triangle::new(south_west, south_east, north_east),
                Triangle::new(south_west, north_east, north_west),
            ]
        } else {
            [
                Triangle::new(south_west, south_east, north_west),
                Triangle::new(south_east, north_east, north_west),
            ]
        })
    }
}

impl Block {
    fn of(thing: &Thing) -> Option<Self> {
        let (low, high) = (
            Vector::from_array(thing.low),
            Vector::from_array(thing.high),
        );
        let [x, y, z, w] = thing.turn;
        let length = (x * x + y * y + z * z + w * w).sqrt();
        if !length.is_normal() {
            return None;
        }
        let turn = Rotation::from_xyzw(x / length, y / length, z / length, w / length);
        let block = Self {
            at: thing.at,
            middle: turn * ((low + high) / 2.0),
            turn,
            half: (high - low) / 2.0,
        };
        let numbers = [block.middle, block.half, Vector::from_array(block.at)];
        let sound = numbers.iter().all(|vector| vector.is_finite()) && turn.is_finite();
        (sound && block.half.min_element() >= 0.0).then_some(block)
    }

    fn seen_from(&self, eye: [f32; 3]) -> (Pose, Cuboid) {
        let middle = seen(self.at, eye) + self.middle;
        (Pose::from_parts(middle, self.turn), Cuboid::new(self.half))
    }
}

/// A place in the world, seen from another one.
fn seen(place: [f32; 3], eye: [f32; 3]) -> Vector {
    Vector::from_array(place) - Vector::from_array(eye)
}

/// The number of the square at this way from the corner, or nothing outside the cell.
fn square(along: f32) -> Option<u8> {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is a whole number from 0 to 31"
    )]
    (0.0..SIDE).contains(&along).then(|| (along / SQUARE) as u8)
}

/// How high a triangle is over the zero of its plane, when it is there.
fn height_at_zero(triangle: &Triangle) -> Option<f32> {
    let Triangle { a, b, c } = *triangle;
    // Twice the area, as seen from above, of the triangle that two corners make with the zero.
    let part = |one: Vector, other: Vector| one.x * other.y - one.y * other.x;
    let [to_a, to_b, to_c] = [part(b, c), part(c, a), part(a, b)];
    let whole = to_a + to_b + to_c;
    let is_there = to_a >= 0.0 && to_b >= 0.0 && to_c >= 0.0 && whole > 0.0;
    is_there.then(|| (to_a * a.z + to_b * b.z + to_c * c.z) / whole)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{WORLD, at, block, id, land};

    fn solids(grid: [i32; 2], land: Option<Arc<CellHeights>>, things: &[Thing]) -> Solids {
        let things = things.into();
        Solids::of(at(grid), Contents { land, things })
    }

    fn near(solids: &Solids, eye: [f32; 3], reach: f32) -> Vec<Piece> {
        let reach = Vector::splat(reach);
        let mut pieces = Vec::new();
        solids.near(eye, &Aabb::new(-reach, reach), &mut pieces);
        pieces
    }

    /// The corners of the ground near a place, as whole numbers of the world.
    fn corners(solids: &Solids, eye: [f32; 3], reach: f32) -> Vec<[[f32; 3]; 3]> {
        let ground = near(solids, eye, reach).into_iter().filter_map(|piece| {
            let Piece::Ground(triangle) = piece else {
                return None;
            };
            let place = |corner: Vector| (corner + Vector::from_array(eye)).to_array();
            Some(triangle.vertices().map(place))
        });
        ground.collect()
    }

    /// The four squares in the corner of a cell, as `GroundState::triangles` in `nvengine-render` gives them for its
    /// first points: 0, 1 and 2 are the first row from the south, 17, 18 and 19 the second. Whoever cuts the ground another
    /// way there has to do it here, or a body stands beside what is drawn.
    #[test]
    fn a_body_stands_on_the_triangles_that_are_drawn() {
        const DRAWN: [[u16; 3]; 8] = [
            [0, 1, 18],
            [0, 18, 17],
            [1, 2, 18],
            [2, 19, 18],
            [17, 18, 34],
            [18, 35, 34],
            [18, 19, 36],
            [18, 36, 35],
        ];
        let height = |x: u16, y: u16| f32::from(x * 16 + y * 40);
        let solids = solids([2, -3], Some(land(height)), &[]);
        let drawn = DRAWN.map(|triangle| {
            triangle.map(|point| {
                let [x, y] = [point % 17, point / 17];
                let [east, north] = [x, y].map(|steps| f32::from(steps) * 128.0);
                [8192.0 + east, north - 12_288.0, height(x, y)]
            })
        });
        assert_eq!(corners(&solids, [8320.0, -12_160.0, 50.0], 120.0), drawn);
    }

    #[test]
    fn two_neighbours_have_the_same_bits_on_their_border() {
        // Far out, and seen from a place with a broken number.
        let height = |along: u16| f32::from(along * 7 % 5) * 24.0;
        let west = solids([30, -31], Some(land(|_, y| height(y))), &[]);
        let east = solids([31, -31], Some(land(|_, y| height(y))), &[]);
        let border = 31.0 * SIDE;
        let eye = [border - 0.3, -30.5 * SIDE + 7.7, 40.1];
        let on_border = |solids: &Solids| {
            let pieces = near(solids, eye, 200.0);
            let corners = pieces.iter().flat_map(|piece| match piece {
                Piece::Ground(triangle) => triangle.vertices().to_vec(),
                Piece::Block(..) => Vec::new(),
            });
            let there = corners.filter(|corner| corner.x.to_bits() == (border - eye[0]).to_bits());
            let mut bits: Vec<_> = there.map(|at| at.to_array().map(f32::to_bits)).collect();
            bits.sort_unstable();
            bits.dedup();
            bits
        };
        assert_eq!(on_border(&west), on_border(&east));
        assert!(on_border(&west).len() >= 4);
    }

    #[test]
    fn boxes_come_in_the_order_of_their_ids_and_only_those_that_are_near() {
        let post = |local: u32, x: f32| block(local, [x, 0.0, 0.0], [x + 10.0, 10.0, 10.0]);
        let things = [post(9, 30.0), post(2, 60.0), post(5, 0.0), post(7, 3000.0)];
        let solids = solids([0, 0], None, &things);
        let middles = |pieces: Vec<Piece>| {
            let middle = |piece: Piece| piece.bounds().center().x;
            pieces.into_iter().map(middle).collect::<Vec<_>>()
        };
        assert_eq!(middles(near(&solids, [0.0; 3], 100.0)), [65.0, 5.0, 35.0]);
        assert_eq!(middles(near(&solids, [3000.0, 0.0, 0.0], 100.0)), [5.0]);
        assert!(near(&solids, [0.0, 0.0, 500.0], 100.0).is_empty());
    }

    #[test]
    fn a_box_turns_around_the_place_of_its_thing() {
        // A quarter turn to the left around the Z axis, with a length that is not 1.
        let thing = Thing {
            id: id(1),
            at: [100.0, 200.0, 0.0],
            turn: [0.0, 0.0, 3.0, 3.0],
            low: [0.0, 0.0, 0.0],
            high: [40.0, 10.0, 20.0],
        };
        let solids = solids([0, 0], None, &[thing]);
        let bounds = near(&solids, [100.0, 200.0, 0.0], 100.0)[0].bounds();
        assert!(bounds.mins.distance(Vector::new(-10.0, 0.0, 0.0)) < 0.001);
        assert!(bounds.maxs.distance(Vector::new(0.0, 40.0, 20.0)) < 0.001);
    }

    #[test]
    fn the_ground_is_as_high_as_its_triangle() {
        let slope = solids([0, 0], Some(land(|x, _| f32::from(x) * 64.0)), &[]);
        assert_eq!(slope.ground_below([256.0, 700.0, 9e9]), Some(128.0));
        let between = slope.ground_below([300.0, 700.0, 0.0]).unwrap();
        assert!((between - 150.0).abs() < 0.01, "{between}");
        assert_eq!(slope.ground_below([-1.0, 700.0, 0.0]), None);
        assert_eq!(solids([0, 0], None, &[]).ground_below([1.0; 3]), None);
        // A room has no ground, whatever is said of it.
        let room = CellKey {
            space: WORLD,
            grid: None,
        };
        let land = Some(land(|_, _| 0.0));
        let things = Arc::default();
        let room = Solids::of(room, Contents { land, things });
        assert!(near(&room, [0.0; 3], 100.0).is_empty());
    }
}
