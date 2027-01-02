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
use shapes::{FAR, Kind, Shapes};

mod hull;
mod piece;
pub(crate) mod shapes;
pub(crate) mod sight;

pub(crate) use hull::nearest_of_lines;
#[cfg(test)]
pub(crate) use hull::{Real, cross, dot, less, long};
pub(crate) use piece::{Piece, Side};

/// The squares along one side of the ground of a cell.
const SQUARES: u8 = 32;
const _: () = assert!(SQUARES as usize + 1 == POINTS);
/// The side of a square.
const SQUARE: f32 = SIDE / 32.0;

/// A thing that is solid: by the shapes of its model, or else by the box around it.
#[derive(Debug, Clone)]
pub struct Thing {
    /// The reference.
    pub id: FormId,
    /// Where it stands, with the axes and the unit of a plugin file.
    pub at: [f32; 3],
    /// How it is turned: a quaternion X, Y, Z, W. `[0.0, 0.0, 0.0, 1.0]` is not turned.
    pub turn: [f32; 4],
    /// How many times as large as its model it is, along all its axes alike and around the place where it stands. The box and
    /// the shapes are those of the model, and grow with it.
    pub size: f32,
    /// The corner of the box with the smallest numbers, seen from where the thing stands and before it is turned.
    pub low: [f32; 3],
    /// The corner with the greatest numbers.
    pub high: [f32; 3],
    /// The solid shapes of its model. With them the box does not count. Without them, or when there is none among them, the
    /// box is what is solid.
    pub shapes: Option<Arc<Shapes>>,
}

impl Thing {
    fn numbers(&self) -> impl Iterator<Item = f32> {
        let places = [self.at, self.low, self.high].into_iter().flatten();
        places.chain(self.turn).chain([self.size])
    }
}

/// Two things are equal when every bit is, so that what is made of one is exactly what is made of the other. Shapes that
/// both share are not looked at.
impl PartialEq for Thing {
    fn eq(&self, other: &Self) -> bool {
        let shapes = match (&self.shapes, &other.shapes) {
            (None, None) => true,
            (Some(one), Some(other)) => Arc::ptr_eq(one, other) || one == other,
            _ => false,
        };
        shapes && self.id == other.id && same_bits(self.numbers(), other.numbers())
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
    things: Vec<Solid>,
    /// Finds those near a place, which is counted from the corner of the cell.
    tree: Bvh,
}

/// What is solid of a thing.
#[derive(Debug, Clone)]
struct Solid {
    id: FormId,
    /// Where the thing stands.
    at: [f32; 3],
    turn: Rotation,
    form: Form,
}

#[derive(Debug, Clone)]
enum Form {
    /// Its box, as large as the thing is.
    Block {
        /// The middle, seen from where the thing stands.
        middle: Vector,
        half: Vector,
    },
    /// The shapes of its model, and how many times as large as that the thing is. All things with the model share them.
    Shapes(Arc<Shapes>, f32),
}

/// A thing that is this small beside its model, or smaller, holds nobody. The numbers of its shapes, seen from a body, would
/// be too large to count with.
const LEAST: f32 = 1.0 / 1024.0;

impl Solids {
    /// Makes the solids of a cell.
    ///
    /// A thing whose place is infinite or no number is not solid, and neither is a box with such a number or one that is
    /// inside out. The same holds for a size that is none or not above 1/1024, and for one with which the shapes would
    /// reach further than 524,288 units.
    #[must_use]
    pub fn of(cell: CellKey, contents: Contents) -> Self {
        let mut things: Vec<&Thing> = contents.things.iter().collect();
        things.sort_by_key(|thing| thing.id);
        let solids: Vec<_> = things.into_iter().filter_map(Solid::of).collect();
        let [west, south] = cell.corner();
        let bounds = |solid: &Solid| {
            let pose = solid.seen_from([west, south, 0.0]);
            match &solid.form {
                Form::Block { half, .. } => Cuboid::new(*half).aabb(&pose),
                Form::Shapes(shapes, size) => grown(&shapes.bounds(), *size).transform_by(&pose),
            }
        };
        let bounds: Vec<_> = solids.iter().map(bounds).collect();
        Self {
            tree: Bvh::from_leaves(BvhBuildStrategy::Binned, &bounds),
            cell,
            contents,
            things: solids,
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
    pub(crate) fn near<'a>(&'a self, eye: [f32; 3], area: &Aabb, into: &mut Vec<Piece<'a>>) {
        self.near_apart(eye, area, None, [into, &mut Vec::new()]);
    }

    /// The same with the pieces of one thing apart: they come into the second list.
    pub(crate) fn near_apart<'a>(
        &'a self,
        eye: [f32; 3],
        area: &Aabb,
        thing: Option<FormId>,
        [into, apart]: [&mut Vec<Piece<'a>>; 2],
    ) {
        let [west, south] = self.cell.corner();
        let from_corner = Vector::new(eye[0] - west, eye[1] - south, eye[2]);
        // One unit more on each side, for what is lost in the rounding of numbers.
        let here = area.translated(from_corner).loosened(1.0);
        self.ground(eye, &here, area, into);
        let mut found: Vec<u32> = self.tree.intersect_aabb(&here).collect();
        found.sort_unstable();
        for at in 0..found.len() {
            let number = found[at];
            let is_apart = thing.is_some_and(|thing| self.things[number as usize].id == thing);
            let into = if is_apart { &mut *apart } else { &mut *into };
            self.of_thing(number, eye, area, &mut found, into);
        }
    }

    /// The same for one thing, by its number in the tree. `found` is only lent.
    fn of_thing<'a>(
        &'a self,
        number: u32,
        eye: [f32; 3],
        area: &Aabb,
        found: &mut Vec<u32>,
        into: &mut Vec<Piece<'a>>,
    ) {
        let solid = &self.things[number as usize];
        let pose = solid.seen_from(eye);
        match &solid.form {
            Form::Block { half, .. } => into.push(Piece::Block(pose, Cuboid::new(*half))),
            Form::Shapes(shapes, size) => shapes.near((&pose, *size), area, |_| true, found, into),
        }
    }

    /// Hands over every thing that may touch an area: the sides of its model, the shortest first, and those of its pieces that may
    /// touch it. A thing without shapes of its own is not among them. `counts` says which kinds of shapes of which thing it is about.
    fn things_near<'a>(
        &'a self,
        eye: [f32; 3],
        area: &Aabb,
        counts: impl Fn(FormId, Kind) -> bool,
        mut take: impl FnMut([f32; 3], &mut Vec<Piece<'a>>),
    ) {
        let [west, south] = self.cell.corner();
        let from_corner = Vector::new(eye[0] - west, eye[1] - south, eye[2]);
        let here = area.translated(from_corner).loosened(1.0);
        let (mut found, mut pieces) = (Vec::new(), Vec::new());
        for number in self.tree.intersect_aabb(&here) {
            let solid = &self.things[number as usize];
            let Form::Shapes(shapes, size) = &solid.form else {
                continue;
            };
            let counts = |kind| counts(solid.id, kind);
            let place = (&solid.seen_from(eye), *size);
            shapes.near(place, area, counts, &mut found, &mut pieces);
            let mut sides = (shapes.bounds().extents() * *size).to_array();
            sides.sort_by(f32::total_cmp);
            take(sides, &mut pieces);
            pieces.clear();
        }
    }

    /// The height of the ground under a place in the world, when it is over the ground of this cell or on its border.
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

    /// How high the highest thing is over a place on the map, seen from above. Nothing where no thing stands. The ground is no
    /// thing.
    ///
    /// Whoever draws what comes from the sky asks it, such as rain that ends on a roof. No rule of the simulation does.
    #[must_use]
    pub fn top_of_things(&self, [x, y]: [f32; 2]) -> Option<f32> {
        let [west, south] = self.cell.corner();
        let line = |low: f32, high: f32| Aabb::new(Vector::Z * low, Vector::Z * high);
        let here = line(-FAR, FAR).translated(Vector::new(x - west, y - south, 0.0));
        let (mut found, mut pieces) = (Vec::new(), Vec::new());
        for number in self.tree.intersect_aabb(&here) {
            // The line is no longer than the thing is high. All of a leaning thing would be near an endless one.
            let Some(leaf) = self.tree.leaf_node(number) else {
                continue;
            };
            let bounds = leaf.aabb();
            let line = line(bounds.mins.z, bounds.maxs.z);
            self.of_thing(number, [x, y, 0.0], &line, &mut found, &mut pieces);
        }
        let tops = pieces.iter().filter_map(Piece::top_at_zero);
        tops.reduce(f32::max)
    }

    fn ground(&self, eye: [f32; 3], here: &Aabb, area: &Aabb, into: &mut Vec<Piece<'_>>) {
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

impl Solid {
    fn of(thing: &Thing) -> Option<Self> {
        let [x, y, z, w] = thing.turn;
        let length = (x * x + y * y + z * z + w * w).sqrt();
        if !length.is_normal() {
            return None;
        }
        let turn = Rotation::from_xyzw(x / length, y / length, z / length, w / length);
        let size = thing.size;
        if !(size > LEAST && size.is_finite()) {
            return None;
        }
        let shapes = thing.shapes.iter().find(|shapes| !shapes.is_empty());
        let form = if let Some(shapes) = shapes {
            let bounds = shapes.bounds();
            let far = bounds.mins.abs().max(bounds.maxs.abs()).max_element();
            // What the model has is near enough by itself.
            let is_near = size <= 1.0 || far * size <= FAR;
            is_near.then(|| Form::Shapes(Arc::clone(shapes), size))?
        } else {
            let [low, high] = [thing.low, thing.high].map(Vector::from_array);
            let middle = turn * ((low + high) / 2.0 * size);
            let half = (high - low) / 2.0 * size;
            let is_sound = middle.is_finite() && half.is_finite() && half.min_element() >= 0.0;
            is_sound.then_some(Form::Block { middle, half })?
        };
        let at = thing.at;
        // The turn is finite: its length was a normal number.
        let is_sound = Vector::from_array(at).is_finite();
        is_sound.then_some(Self {
            id: thing.id,
            at,
            turn,
            form,
        })
    }

    /// Where its shapes stand, or the middle of its box.
    fn seen_from(&self, eye: [f32; 3]) -> Pose {
        let at = seen(self.at, eye);
        let at = match self.form {
            Form::Block { middle, .. } => at + middle,
            Form::Shapes(..) => at,
        };
        Pose::from_parts(at, self.turn)
    }
}

/// A box that is so many times as large around the place from which it is seen.
fn grown(bounds: &Aabb, size: f32) -> Aabb {
    Aabb::new(bounds.mins * size, bounds.maxs * size)
}

/// A place in the world, seen from another one.
fn seen(place: [f32; 3], eye: [f32; 3]) -> Vector {
    Vector::from_array(place) - Vector::from_array(eye)
}

/// The number of the square at this way from the corner, or nothing outside the cell. The border on the far side is in the
/// last one, so that a place is never between two cells when its number was rounded.
fn square(along: f32) -> Option<u8> {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is a whole number from 0 to 31"
    )]
    let number = || ((along / SQUARE) as u8).min(SQUARES - 1);
    (0.0..=SIDE).contains(&along).then(number)
}

/// How high a triangle that faces up is over the zero of its plane, when it is there.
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
    use nvdata_nif::solid::{Form, SolidModel};

    use super::*;
    use crate::testing::{WORLD, at, block, hull, id, land, shaped, shapes};

    fn solids(grid: [i32; 2], land: Option<Arc<CellHeights>>, things: &[Thing]) -> Solids {
        let things = things.into();
        Solids::of(at(grid), Contents { land, things })
    }

    fn near(solids: &Solids, eye: [f32; 3], reach: f32) -> Vec<Piece<'_>> {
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

    /// Where the rain ends: on whatever is highest there, of each kind of shape, and not on the ground.
    #[test]
    fn the_top_of_things_is_that_of_the_highest_one() {
        // A roof on a post, seen from above, with a ball and a leaning sheet beside it.
        let roof = shapes(&[hull([-100.0, -100.0, 300.0], [100.0, 100.0, 310.0])]);
        let ball = shapes(&[Form::Ball { radius: 50.0 }]);
        let sheet = shapes(&[Form::Mesh {
            points: vec![[0.0, 0.0, 0.0], [100.0, 0.0, 100.0], [0.0, 100.0, 0.0]],
            // It lies on its face, and it is solid from both sides.
            triangles: vec![[0, 2, 1]],
            shell: 0.0,
        }]);
        let board = shapes(&[hull([-100.0, -100.0, 0.0], [100.0, 100.0, 10.0])]);
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let leans = Thing {
            turn: [
                (0.5 - half / 2.0).sqrt(),
                0.0,
                0.0,
                (0.5 + half / 2.0).sqrt(),
            ],
            ..shaped(5, [1000.0, 3000.0, 50.0], [0.0, 1.0], &board)
        };
        let things = [
            block(1, [990.0, 990.0, 0.0], [1010.0, 1010.0, 300.0]),
            shaped(2, [1000.0, 1000.0, 0.0], [0.0, 1.0], &roof),
            shaped(3, [2000.0, 1000.0, 100.0], [0.0, 1.0], &ball),
            shaped(4, [3000.0, 1000.0, 0.0], [0.0, 1.0], &sheet),
            leans,
        ];
        let solids = solids([0, 0], Some(land(|_, _| 40.0)), &things);
        let near = |at: [f32; 2], expected: f32| {
            let top = solids.top_of_things(at).unwrap();
            assert!((top - expected).abs() < 0.1, "{top} at {at:?}");
        };
        near([1000.0, 1000.0], 310.0);
        near([1090.0, 910.0], 310.0);
        near([2000.0, 1000.0], 150.0);
        near([2030.0, 1000.0], 140.0);
        near([3025.0, 1025.0], 25.0);
        // The board leans by an eighth of a turn, and the way up through it is longer than it is thick.
        near([1000.0, 3000.0], 50.0 + 10.0 / half);
        near([1000.0, 3050.0], 100.0 + 10.0 / half);
        // Beside the roof, beside the ball in the corner of its box, beside the sheet, and where nothing is.
        for at in [
            [1000.0, 880.0],
            [2045.0, 1045.0],
            [3075.0, 1075.0],
            [500.0, 3000.0],
        ] {
            assert_eq!(solids.top_of_things(at), None, "{at:?}");
        }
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
                _ => Vec::new(),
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
        let middles = |pieces: Vec<Piece<'_>>| {
            let middle = |piece: Piece<'_>| piece.bounds().center().x;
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
            size: 1.0,
            low: [0.0, 0.0, 0.0],
            high: [40.0, 10.0, 20.0],
            shapes: None,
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
        // Its border on the far side is its own as well, and nothing beyond it.
        assert_eq!(slope.ground_below([SIDE, SIDE, 0.0]), Some(2048.0));
        assert_eq!(slope.ground_below([SIDE + 0.001, 700.0, 0.0]), None);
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

    #[test]
    fn a_thing_is_as_solid_as_its_shapes_and_without_any_as_its_box() {
        let two = shapes(&[
            Form::Ball { radius: 5.0 },
            hull([20.0, 0.0, 0.0], [30.0, 10.0, 10.0]),
        ]);
        let none = Arc::new(Shapes::of(&SolidModel::default()));
        let with = |local: u32, shapes: &Arc<Shapes>| {
            let mut thing = shaped(local, [0.0; 3], [0.0, 1.0], shapes);
            (thing.low, thing.high) = ([0.0; 3], [1.0; 3]);
            thing
        };
        let solids = solids(
            [0, 0],
            None,
            &[with(3, &two), with(2, &none), with(1, &two)],
        );
        let kinds = near(&solids, [0.0; 3], 100.0);
        let kinds = kinds.iter().map(|piece| match piece {
            Piece::Round(..) => 'o',
            Piece::Hull(..) => 'h',
            Piece::Block(..) => 'b',
            Piece::Plate(..) | Piece::Ground(_) => '-',
        });
        assert_eq!(kinds.collect::<String>(), "ohboh");
        assert_eq!(near(&solids, [0.0, 0.0, 100.0], 20.0).len(), 0);
    }

    #[test]
    fn contents_with_the_same_shapes_are_the_same() {
        let ball = |radius: f32| shapes(&[Form::Ball { radius }]);
        let contents = |shapes: Option<&Arc<Shapes>>| {
            let mut thing = shaped(1, [0.0; 3], [0.0, 1.0], &ball(1.0));
            thing.shapes = shapes.cloned();
            let (land, things) = (None, [thing].into());
            Contents { land, things }
        };
        let one = ball(5.0);
        assert_eq!(contents(Some(&one)), contents(Some(&one)));
        // Read once more from the same file.
        assert_eq!(contents(Some(&one)), contents(Some(&ball(5.0))));
        assert_ne!(contents(Some(&one)), contents(Some(&ball(6.0))));
        assert_ne!(contents(Some(&one)), contents(None));
    }

    /// A box whose low corner is further out than its high one is inside out, and holds nobody.
    #[test]
    fn a_box_that_is_inside_out_holds_nobody() {
        let inside_out = block(1, [10.0, 0.0, 0.0], [0.0, 10.0, 10.0]);
        let solids = solids([0, 0], None, &[inside_out]);
        assert!(near(&solids, [5.0, 5.0, 5.0], 100.0).is_empty());
    }

    #[test]
    fn a_thing_with_shapes_at_no_place_is_not_solid() {
        let ball = shapes(&[Form::Ball { radius: 5.0 }]);
        let good = shaped(1, [0.0; 3], [0.0, 1.0], &ball);
        let [mut nowhere, mut unturned, mut boxless] = [good.clone(), good.clone(), good];
        nowhere.at[2] = f32::NAN;
        unturned.turn = [0.0; 4];
        // Its box does not count.
        boxless.low = [f32::NAN; 3];
        let solids = solids([0, 0], None, &[nowhere, unturned, boxless]);
        assert_eq!(near(&solids, [0.0; 3], 100.0).len(), 1);
    }
}
