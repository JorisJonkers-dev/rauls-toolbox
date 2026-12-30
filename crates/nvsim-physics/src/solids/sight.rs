// SPDX-License-Identifier: GPL-3.0-only

//! [`Sight`]: how far one sees from a place.

use std::sync::Arc;

use nvdata_resolve::FormId;
use parry3d::bounding_volume::Aabb;
use parry3d::math::Vector;
use parry3d::partitioning::{Bvh, BvhBuildStrategy};
use parry3d::query::Ray;

use super::{Kind, Piece, Solids};

/// The things around a place, for whoever looks from there in many directions.
///
/// No rule of the simulation asks it. Whoever draws does, such as for the light of a lamp that ends on a wall. A thing without shapes
/// of its own is not among them, because the box in their place is often larger than what is seen. The ground is no thing.
#[derive(Debug)]
pub struct Sight<'a> {
    /// As they are seen from the place, each with the second-longest side of the model that it is of.
    pieces: Vec<(Piece<'a>, f32)>,
    tree: Bvh,
    reach: f32,
}

/// Two surfaces that are nearer to each other than this, in units of a plugin file, are one: some four centimetres.
const ONE: f32 = 3.0;

/// Which things are too small and too near to count, such as what holds a lamp. A larger one always counts, however near it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Small {
    /// Its model is less long than this along each of its axes.
    pub side: f32,
    /// It comes at least so near to the place.
    pub near: f32,
}

impl<'a> Sight<'a> {
    /// That from a place in the world, over `reach`. `counts` says which kinds of shapes of which thing one cannot see through.
    pub fn from(
        eye: [f32; 3],
        reach: f32,
        solids: impl IntoIterator<Item = &'a Arc<Solids>>,
        small: Small,
        counts: impl Fn(FormId, Kind) -> bool,
    ) -> Self {
        let area = Aabb::from_half_extents(Vector::ZERO, Vector::splat(reach));
        let mut all = Vec::new();
        for solids in solids {
            solids.things_near(eye, &area, &counts, |[_, second, longest], pieces| {
                let is_large = longest >= small.side;
                if is_large || !pieces.iter().any(|piece| away(piece) <= small.near) {
                    all.extend(pieces.drain(..).map(|piece| (piece, second)));
                }
            });
        }
        let bounds: Vec<_> = all.iter().map(|(piece, _)| piece.bounds()).collect();
        Self {
            tree: Bvh::from_leaves(BvhBuildStrategy::Binned, &bounds),
            pieces: all,
            reach,
        }
    }

    /// How far one sees in a direction whose length is 1. It is 0 in the middle of a thing, and nothing where the first one is out of
    /// reach.
    #[must_use]
    pub fn far(&self, way: [f32; 3]) -> Option<f32> {
        self.first(Vector::from_array(way)).map(|(_, far)| far)
    }

    /// The first thing in a direction whose length is 1, and how far light comes that way when it goes a little way into large things.
    ///
    /// The solid shape of a wall often goes straight over a window that lies deeper, and that of a ceiling runs below its beams. `deep`
    /// says how far light goes into a thing, by the second-longest side of its model and by the way that the side faces which it
    /// meets. It never comes out of it again, but ends at the next surface, whatever that belongs to.
    pub fn light(&self, way: [f32; 3], deep: impl Fn(f32, [f32; 3]) -> f32) -> Option<[f32; 2]> {
        let way = Vector::from_array(way);
        let (number, far) = self.first(way)?;
        let (piece, second) = &self.pieces[number as usize];
        let Some(faces) = piece.faces(way) else {
            return Some([far; 2]);
        };
        let deep = deep(*second, faces.to_array());
        if deep <= 0.0 {
            return Some([far; 2]);
        }
        // So much of the way for each unit into the thing. Hardly anything is seen where light only grazes a side.
        let slant = 1.0 / -faces.dot(way).min(-0.01);
        let (after, most) = (far + ONE.min(deep) * slant, far + deep * slant);
        let ray = Ray::new(Vector::ZERO, way);
        let next = |number: u32, _| self.pieces[number as usize].0.far_after(way, after);
        let next = self.tree.cast_ray(&ray, most, next);
        Some([far, next.map_or(most, |(_, next)| next.min(most))])
    }

    /// The number of the first piece in a direction, and how far it is.
    fn first(&self, way: Vector) -> Option<(u32, f32)> {
        let ray = Ray::new(Vector::ZERO, way);
        let piece = |number: u32, _| self.pieces[number as usize].0.far(way);
        self.tree.cast_ray(&ray, self.reach, piece)
    }
}

/// How far the box around a piece is from the zero.
fn away(piece: &Piece<'_>) -> f32 {
    let bounds = piece.bounds();
    bounds.mins.max(-bounds.maxs).max(Vector::ZERO).length()
}

#[cfg(test)]
mod tests {
    use nvdata_nif::solid::{Filter, Form as Read, SolidBody, SolidModel};

    use super::*;
    use crate::Shapes;
    use crate::cell::CellKey;
    use crate::solids::{Contents, Thing};
    use crate::testing::{WORLD, block, crate_of_triangles, hull, id, shape, shaped, shapes};

    /// Every thing counts.
    const ALL: Small = Small {
        side: 0.0,
        near: 0.0,
    };
    const EAST: [f32; 3] = [1.0, 0.0, 0.0];
    const REACH: f32 = 500.0;

    fn solids(things: &[Thing]) -> [Arc<Solids>; 1] {
        let contents = Contents {
            land: None,
            things: things.into(),
        };
        let cell = CellKey::at(WORLD, false, [0.0; 3]).unwrap();
        [Arc::new(Solids::of(cell, contents))]
    }

    fn is_near(far: Option<f32>, expected: f32) {
        assert!(
            far.is_some_and(|far| (far - expected).abs() < 0.01),
            "{far:?} and not {expected}"
        );
    }

    #[test]
    fn one_sees_as_far_as_the_first_thing_whatever_its_form_is() {
        // The board is 100 units to the east, and as it is turned by a quarter its long side is in the way.
        let quarter = [std::f32::consts::FRAC_1_SQRT_2; 2];
        let half = [50.0, 10.0, 50.0];
        let low = half.map(|half| -half);
        let forms = [
            Read::Box { half, shell: 0.0 },
            hull(low, half),
            crate_of_triangles(low, half),
        ];
        let eye = [1000.0, 1000.0, 100.0];
        for form in forms {
            let shapes = shapes(&[form]);
            let board =
                |local, east| shaped(local, [eye[0] + east, 1000.0, 100.0], quarter, &shapes);
            let there = solids(&[board(1, 300.0), board(2, 100.0)]);
            let sight = Sight::from(eye, REACH, &there, ALL, |_, _| true);
            is_near(sight.far(EAST), 90.0);
            // A little to the side of it, and the other way.
            is_near(sight.far([0.96, 0.0, 0.28]), 90.0 / 0.96);
            assert_eq!(sight.far([-1.0, 0.0, 0.0]), None);
            assert_eq!(sight.far([0.0, 0.0, 1.0]), None);
            // What is out of reach is not there.
            let near = Sight::from(eye, 80.0, &there, ALL, |_, _| true);
            assert_eq!(near.far(EAST), None);
            // Without the nearer one.
            let but = Sight::from(eye, REACH, &there, ALL, |thing, _| thing != id(2));
            is_near(but.far(EAST), 290.0);
        }
    }

    #[test]
    fn a_ball_and_a_thing_that_is_larger_than_its_model_are_as_near_as_they_look() {
        let ball = shapes(&[Read::Ball { radius: 10.0 }]);
        let mut large = shaped(1, [200.0, 0.0, 0.0], [0.0, 1.0], &ball);
        large.size = 3.0;
        let there = solids(&[large]);
        let sight = Sight::from([0.0; 3], REACH, &there, ALL, |_, _| true);
        is_near(sight.far(EAST), 170.0);
    }

    #[test]
    fn within_a_box_one_sees_nothing_and_within_a_room_of_triangles_its_walls() {
        let (low, high) = ([-50.0; 3], [50.0; 3]);
        let far = |form: Read| {
            let there = solids(&[shaped(1, [500.0; 3], [0.0, 1.0], &shapes(&[form]))]);
            let sight = Sight::from([510.0, 500.0, 500.0], REACH, &there, ALL, |_, _| true);
            sight.far(EAST)
        };
        assert_eq!(far(hull(low, high)), Some(0.0));
        is_near(far(crate_of_triangles(low, high)), 40.0);
    }

    #[test]
    fn what_holds_the_lamp_is_not_in_the_way_and_the_wall_beside_it_is() {
        let holder = shapes(&[hull([-10.0; 3], [10.0; 3])]);
        let wall = shapes(&[hull([-5.0, -300.0, -100.0], [5.0, 300.0, 100.0])]);
        let straight = [0.0, 1.0];
        let there = solids(&[
            shaped(1, [115.0, 100.0, 100.0], straight, &holder),
            shaped(2, [200.0, 100.0, 100.0], straight, &holder),
            shaped(3, [85.0, 100.0, 100.0], straight, &wall),
        ]);
        let small = Small {
            side: 140.0,
            near: 21.0,
        };
        let sight = Sight::from([100.0; 3], REACH, &there, small, |_, _| true);
        // The one that is as small and farther away is in the way.
        is_near(sight.far(EAST), 90.0);
        is_near(sight.far([-1.0, 0.0, 0.0]), 10.0);
        // A wall of which only a small part is within reach is no small thing.
        let near = Sight::from([100.0; 3], 30.0, &there, small, |_, _| true);
        is_near(near.far([-1.0, 0.0, 0.0]), 10.0);
    }

    #[test]
    fn light_goes_a_little_way_into_a_large_thing_and_not_out_of_it_again() {
        let straight = [0.0, 1.0];
        let board = |thick: f32, wide: f32| {
            let half = [thick / 2.0, wide / 2.0, 100.0];
            let low = half.map(|half| -half);
            [hull(low, half), crate_of_triangles(low, half)].map(|form| shapes(&[form]))
        };
        let (thin, thick, narrow) = (board(20.0, 300.0), board(80.0, 300.0), board(80.0, 60.0));
        for form in 0..2 {
            // A wall in the east, a thick one behind it, and something narrow in the west.
            let there = solids(&[
                shaped(1, [210.0, 100.0, 100.0], straight, &thin[form]),
                shaped(2, [340.0, 100.0, 100.0], straight, &thick[form]),
                shaped(3, [-40.0, 100.0, 100.0], straight, &narrow[form]),
            ]);
            let light = |first: u32, way| {
                let counts = |thing, _| thing == id(3) || thing >= id(first);
                let sight = Sight::from([100.0; 3], REACH, &there, ALL, counts);
                let deep = |second: f32, faces: [f32; 3]| {
                    assert_eq!(faces.map(f32::abs), EAST);
                    if second > 150.0 { 35.0 } else { 0.0 }
                };
                sight.light(way, deep).unwrap()
            };
            let is = |[first, light]: [f32; 2], expected: [f32; 2]| {
                is_near(Some(first), expected[0]);
                is_near(Some(light), expected[1]);
            };
            // It ends at the other side of the thin one, and within the thick one.
            is(light(1, EAST), [100.0, 120.0]);
            is(light(2, EAST), [200.0, 235.0]);
            // At a slant it is as deep in it.
            is(
                light(2, [0.96, 0.0, 0.28]).map(|far| far * 0.96),
                [200.0, 235.0],
            );
            is(light(1, [-1.0, 0.0, 0.0]), [100.0, 100.0]);
        }
    }

    #[test]
    fn whoever_asks_says_which_kinds_one_sees_through_and_a_thing_without_shapes_is_none() {
        let body = |layer: u8, east: f32| SolidBody {
            filter: Filter {
                layer,
                ..Filter::default()
            },
            shapes: vec![shape(hull([east, -20.0, -20.0], [east + 5.0, 20.0, 20.0]))],
            ..SolidBody::default()
        };
        let model = SolidModel {
            bodies: vec![body(3, 50.0), body(1, 80.0)],
            left_out: Vec::new(),
        };
        let model = Arc::new(Shapes::of(&model));
        let there = solids(&[
            shaped(1, [100.0; 3], [0.0, 1.0], &model),
            block(2, [120.0, 0.0, 0.0], [130.0, 200.0, 200.0]),
        ]);
        let see = |through: u8| {
            let counts = |_, kind: crate::Kind| kind.body.layer != through;
            Sight::from([100.0; 3], REACH, &there, ALL, counts).far(EAST)
        };
        is_near(see(0), 50.0);
        is_near(see(3), 80.0);
    }
}
