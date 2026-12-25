// SPDX-License-Identifier: GPL-3.0-only

//! The way out for a body that is in something.
//!
//! Most pushes are short: a door that turns, a step that is a hair too high. [`Near::out_of_things`] does those in every
//! tick, with the pieces that the tick has in hand. A push that is longer leads to where nobody has looked, so
//! [`Far`] looks: on the way, and at its end.

use std::sync::Arc;

use parry3d::bounding_volume::BoundingVolume as _;
use parry3d::math::Vector;

use super::SAME;
use super::near::{Gap, Near, SKIN, line};
use crate::cell::SIDE;
use crate::rules::Rules;
use crate::solids::{Piece, Solids};

/// How often a body is pushed out of what it is in, in one tick.
const PUSHES: usize = 8;
/// When the nearest way out of a thing leads nowhere, those that go at least 45 degrees another way are tried. This is how
/// far two of them go the same way. A hull can have a hundred sides, and there is only room for some 14 such ways.
const APART: f32 = std::f32::consts::FRAC_1_SQRT_2;

/// A push out of a piece.
#[derive(Debug, Clone, Copy)]
struct Push {
    /// How deep the body is in it.
    depth: f32,
    way: Vector,
    /// Whether it is the ground that pushes. It lifts a body through everything, because nobody belongs under it.
    lifts: bool,
}

impl Near<'_> {
    /// Where the body is after everything in it has pushed it out, the deepest thing first. When there is no place without
    /// anything in it, it is the best one that was found, which can be where it was.
    pub(super) fn out_of_things(&self) -> Vector {
        let mut at = Vector::ZERO;
        let (mut best, mut depth) = (at, f32::MAX);
        for _ in 0..=PUSHES {
            let Some((piece, gap)) = self.deepest(at) else {
                return at;
            };
            let push = self.push(at, piece, gap);
            if push.depth < depth {
                (best, depth) = (at, push.depth);
            }
            at += push.way;
        }
        best
    }

    /// The thing in which a body is deepest, when it is in any.
    fn deepest(&self, at: Vector) -> Option<(&Piece<'_>, Gap)> {
        let touching = self.touching(at, self.rules.radius + SKIN / 2.0);
        let depths = touching.map(|(piece, gap)| (self.push(at, piece, gap).depth, piece, gap));
        let deepest = depths.max_by(|one, other| one.0.total_cmp(&other.0));
        deepest.map(|(_, piece, gap)| (piece, gap))
    }

    /// The shortest way out of a piece.
    fn push(&self, at: Vector, piece: &Piece<'_>, gap: Gap) -> Push {
        let pushes = self.pushes(at, piece, gap);
        let shortest = pushes.min_by(|one, other| one.depth.total_cmp(&other.depth));
        shortest.expect("a piece has sides")
    }

    /// Every way out of a piece: away from it, or over each of its sides when the middle of the body is in it.
    fn pushes(&self, at: Vector, piece: &Piece<'_>, gap: Gap) -> impl Iterator<Item = Push> {
        let away = match gap {
            Gap::At(touch) => Some(Push {
                depth: self.rules.radius - touch.distance,
                way: touch.out * (self.kept() - touch.distance),
                lifts: false,
            }),
            Gap::Far | Gap::Inside => None,
        };
        let line = self.line(at);
        let over = away.is_none().then(|| {
            let ways = piece.ways_out(line, self.kept(), self.rules.flat());
            ways.map(|way| Push {
                depth: way.length(),
                way,
                lifts: piece.is_ground(),
            })
        });
        away.into_iter().chain(over.into_iter().flatten())
    }

    /// Whether a wall stands between a body and the end of a push: its middle would go through a thing in which it is not
    /// yet. The ground is no wall. Whoever ends under it is lifted. And what goes on beside the side over which the push
    /// leads, in the same plane, is a part of what is left.
    fn is_walled(&self, at: Vector, push: &Push) -> bool {
        let length = push.way.length();
        let ahead = push.way / length;
        let line = self.line(at);
        !push.lifts
            && self.pieces.iter().any(|(piece, _)| {
                !piece.is_ground()
                    && self.meets(at, ahead, length, piece, SKIN).is_some()
                    && !piece.sides().any(|side| {
                        let ends = [line.a, line.b].map(|end| piece.behind(side, end) > 0.0);
                        side.out.dot(ahead) > SAME && ends[0] != ends[1]
                    })
            })
    }
}

/// The search for a place that is further away than a tick looks.
#[derive(Clone, Copy)]
pub(super) struct Far<'a> {
    /// Where the feet of the body are in the world. Every other place is seen from there.
    pub(super) eye: [f32; 3],
    pub(super) rules: &'a Rules,
    pub(super) solids: &'a [Arc<Solids>],
}

impl<'a> Far<'a> {
    /// Where a body comes that something large has appeared around: the first place outside of everything, by the shortest
    /// way that no wall crosses. There can be none.
    pub(super) fn out(self) -> Option<Vector> {
        let here = self.around(Vector::ZERO, Vector::ZERO);
        let (piece, gap) = here.deepest(Vector::ZERO)?;
        let mut pushes: Vec<_> = here.pushes(Vector::ZERO, piece, gap).collect();
        pushes.sort_by(|one, other| one.depth.total_cmp(&other.depth));
        let mut tried: Vec<Vector> = Vec::new();
        pushes.into_iter().find_map(|push| {
            let ahead = push.way.normalize_or_zero();
            if tried.iter().any(|other| other.dot(ahead) > APART) {
                return None;
            }
            tried.push(ahead);
            self.follow(push)
        })
    }

    /// Where one push leads, with the pushes of what stands there.
    fn follow(self, mut push: Push) -> Option<Vector> {
        let mut at = Vector::ZERO;
        for _ in 0..PUSHES {
            // What is further than a cell away is not known, so nobody is sent there.
            if push.way.length() > SIDE {
                return None;
            }
            let mut near = self.around(at, push.way);
            if near.is_walled(at, &push) {
                return None;
            }
            // Whoever does not come from under the land does not get there: it takes him up.
            let under = |at: Vector| self.land(at).filter(|land| *land > at.z);
            let comes_from_there = under(at).is_some_and(|land| land > at.z + self.rules.height);
            at += push.way;
            if !comes_from_there && let Some(land) = under(at) {
                at.z = land + SKIN;
                near = self.around(at, Vector::ZERO);
            }
            let Some((piece, gap)) = near.deepest(at) else {
                return Some(at);
            };
            push = near.push(at, piece, gap);
        }
        None
    }

    /// Everything that a body can touch on a way.
    fn around(self, at: Vector, way: Vector) -> Near<'a> {
        let body = line(self.rules, at).local_aabb();
        let reach = self.rules.radius + 1.0;
        let area = body.merged(&body.translated(way)).loosened(reach);
        super::around(self.eye, &area, self.rules, self.solids)
    }

    /// How high the land is there.
    fn land(self, at: Vector) -> Option<f32> {
        let [x, y, z] = self.eye;
        let land = super::land_at([x + at.x, y + at.y, z], self.solids);
        land.map(|land| land - z)
    }
}

#[cfg(test)]
mod tests {
    use nvdata_nif::solid::Form;
    use nvdata_testkit::rng::Rng;
    use parry3d::bounding_volume::Aabb;
    use parry3d::math::Vector;

    use super::super::near::SKIN;
    use crate::mover::{Body, Wish};
    use crate::testing::{World, block, crate_of_triangles, hull, shaped, shapes};
    use crate::{Motion, Thing};

    const STILL: [f32; 2] = [0.0; 2];

    /// Where a body is one tick after things have appeared around it.
    fn after(things: &[Thing], at: [f32; 3]) -> Body {
        let motion = Motion::default();
        World::flat(things).after(Body { at, motion }, STILL, 1)
    }

    fn near(one: [f32; 3], other: [f32; 3]) -> bool {
        (0..3).all(|axis| (one[axis] - other[axis]).abs() < 0.1)
    }

    /// It is higher than it is wide, so the way out is to one of its sides. The nearest of them is the west one.
    fn crate_around() -> Thing {
        block(1, [1000.0, 800.0, -10.0], [1400.0, 1200.0, 900.0])
    }

    #[test]
    fn a_long_push_leads_out_on_the_nearest_side() {
        let kept = World::default().rules.radius + SKIN;
        let body = after(&[crate_around()], [1100.0, 950.0, SKIN]);
        assert!(near(body.at, [1000.0 - kept, 950.0, SKIN]), "{body:?}");
    }

    /// Between the body and the nearest side stands a wall, which was there before the crate was.
    #[test]
    fn a_wall_on_the_way_out_of_a_thing_holds() {
        let kept = World::default().rules.radius + SKIN;
        for [west, east] in [[1040.0, 1042.0], [1040.0, 1040.0], [1010.0, 1060.0]] {
            let wall = block(2, [west, 0.0, 0.0], [east, 2000.0, 900.0]);
            let body = after(&[crate_around(), wall], [1100.0, 950.0, SKIN]);
            assert!(near(body.at, [1100.0, 800.0 - kept, SKIN]), "{body:?}");
        }
    }

    /// Behind the nearest side is a wall, and between the two there is no room for a body.
    #[test]
    fn nobody_is_pushed_into_a_wall_that_stands_beside_a_thing() {
        let kept = World::default().rules.radius + SKIN;
        for [west, east] in [[900.0, 1000.0], [900.0, 990.0], [960.0, 970.0]] {
            let wall = block(2, [west, 0.0, 0.0], [east, 2000.0, 900.0]);
            let body = after(&[crate_around(), wall], [1100.0, 950.0, SKIN]);
            assert!(near(body.at, [1100.0, 800.0 - kept, SKIN]), "{body:?}");
        }
        // Here there is just enough.
        let wall = block(
            2,
            [900.0, 0.0, 0.0],
            [1000.0 - 2.0 * kept - 0.1, 2000.0, 900.0],
        );
        let body = after(&[crate_around(), wall], [1100.0, 950.0, SKIN]);
        assert!(near(body.at, [1000.0 - kept, 950.0, SKIN]), "{body:?}");
    }

    /// The way out ends in a hill, and the ground lifts the body onto it. The ground is no wall.
    #[test]
    fn a_way_out_that_ends_under_the_ground_goes_on_upwards() {
        let hill = crate::testing::land(|x, _| f32::from(8_u16.saturating_sub(x)) * 64.0);
        let world = World::new(Some(hill), &[crate_around()]);
        let motion = Motion::default();
        let at = [1100.0, 950.0, SKIN];
        let body = world.after(Body { at, motion }, STILL, 1);
        assert!(body.at[0] < 1000.0, "{body:?}");
        let ground = world.ground(body.at).unwrap();
        assert!(
            ground > 10.0 && (0.0..10.0).contains(&(body.at[2] - ground)),
            "{body:?} {ground}"
        );
    }

    /// The line in the middle of the body goes exactly through an edge of the thing, or through the line of a capsule.
    #[test]
    fn who_stands_on_an_edge_with_his_middle_is_pushed_out() {
        let capsule = Form::Capsule {
            ends: [[-60.0, 0.0, 50.0], [60.0, 0.0, 50.0]],
            radius: 10.0,
        };
        let (low, high) = ([0.0, -90.0, 0.0], [90.0, 90.0, 60.0]);
        for form in [capsule, hull(low, high), crate_of_triangles(low, high)] {
            let thing = shaped(1, [1000.0, 1000.0, 0.0], [0.0, 1.0], &shapes(&[form]));
            let world = World::flat(&[thing]);
            let motion = Motion::default();
            let at = [1000.0, 1000.0, SKIN];
            let body = world.after(Body { at, motion }, STILL, 1);
            let area = Aabb::new(Vector::splat(-200.0), Vector::splat(200.0));
            let solids = world.solids(body.at);
            let near = super::super::around(body.at, &area, &world.rules, &solids);
            assert!(near.deepest(Vector::ZERO).is_none(), "{body:?}");
            assert_ne!(body.at, at);
        }
    }

    /// On the border of two cells one says that the land is high and the other that it is low.
    #[test]
    fn where_two_cells_do_not_agree_the_higher_land_counts() {
        let west = World::new(Some(crate::testing::land(|_, _| 0.0)), &[]);
        let hill = crate::testing::land(|_, _| 400.0);
        let world = west.with([1, 0], Some(hill), &[]);
        let mut solids = world.solids([4096.0, 1000.0, 0.0]);
        for _ in 0..2 {
            solids.reverse();
            for (x, high) in [(4095.0, 0.0), (4096.0, 400.0), (4097.0, 400.0)] {
                let (eye, rules, solids) = ([x - 40.0, 1000.0, 10.0], &world.rules, &solids);
                let far = super::Far { eye, rules, solids };
                assert_eq!(far.land(Vector::X * 40.0), Some(high - 10.0), "{x}");
                // Who fell through it is put on the same one.
                let motion = Motion {
                    speed: [0.0, 0.0, -rules.fastest],
                    on_ground: false,
                };
                let at = [x, 1000.0, -9000.0];
                let body = crate::mover::on_land(Body { at, motion }, rules, solids);
                assert_eq!(body.at, [x, 1000.0, high + SKIN]);
            }
        }
        // A hair to the west of the border of a cell, where the way from its corner is as long as the cell.
        let flat = World::flat(&[]).with([-1, 0], Some(crate::testing::land(|_, _| 8.0)), &[]);
        let at = [-1e-10, 1000.0, 0.0];
        let land = crate::mover::land_at(at, &flat.solids(at));
        assert_eq!(land, Some(8.0));
    }

    /// A room without a door, whose walls are as thin as paper. Things of any size appear in it and in its walls.
    #[test]
    fn nobody_leaves_a_room_through_a_wall() {
        let room = |local, low, high| block(local, low, high);
        let room = [
            room(2, [800.0, 800.0, 0.0], [801.0, 1200.0, 200.0]),
            room(3, [1200.0, 800.0, 0.0], [1201.0, 1200.0, 200.0]),
            room(4, [800.0, 800.0, 0.0], [1200.0, 801.0, 200.0]),
            room(5, [800.0, 1200.0, 0.0], [1200.0, 1201.0, 200.0]),
            room(6, [800.0, 800.0, 200.0], [1200.0, 1200.0, 201.0]),
        ];
        let mut rng = Rng::new(514);
        let (mut free, mut moved) = (0, 0);
        for case in 0..600 {
            let mut number = |most: f32| {
                let step = u16::try_from(rng.below(2001)).unwrap();
                (f32::from(step) / 1000.0 - 1.0) * most
            };
            let at = [1000.0 + number(170.0), 1000.0 + number(170.0), SKIN];
            let mut thing = block(1, [0.0; 3], [0.0; 3]);
            thing.at = [at[0] + number(80.0), at[1] + number(80.0), number(200.0)];
            thing.low = [number(150.0), number(150.0), number(100.0)].map(|part| -part.abs());
            thing.high = [number(150.0), number(150.0), number(100.0)].map(f32::abs);
            thing.turn = [number(0.3), number(0.3), number(1.0), 1.0];
            let things: Vec<_> = room.iter().cloned().chain([thing.clone()]).collect();
            let world = World::flat(&things);
            let motion = Motion::default();
            let walk = [number(1.0), number(1.0)];
            let first = world.step(Body { at, motion }, Wish::default());
            moved += u32::from((0..3).any(|axis| (first.at[axis] - at[axis]).abs() > 1.0));
            for body in world.go(first, walk, 20) {
                let inside = body.at[..2].iter().all(|at| (801.0..1200.0).contains(at));
                assert!(
                    inside && (-0.1..200.0).contains(&body.at[2]),
                    "{case}: {thing:?} {body:?}"
                );
            }
            let area = Aabb::new(Vector::splat(-200.0), Vector::splat(200.0));
            let solids = world.solids(first.at);
            let near = super::super::around(first.at, &area, &world.rules, &solids);
            free += u32::from(near.deepest(Vector::ZERO).is_none());
        }
        assert!(moved > 200 && free > 570, "{moved} {free}");
    }

    /// Walls stand around the body, and the crate is around them all. He stays, and he can walk about in there.
    #[test]
    fn a_body_that_no_way_leads_out_for_stays_where_it_is() {
        let room = [
            block(2, [1040.0, 850.0, 0.0], [1042.0, 1050.0, 900.0]),
            block(3, [1198.0, 850.0, 0.0], [1200.0, 1050.0, 900.0]),
            block(4, [1040.0, 850.0, 0.0], [1200.0, 852.0, 900.0]),
            block(5, [1040.0, 1048.0, 0.0], [1200.0, 1050.0, 900.0]),
            block(6, [1040.0, 850.0, 200.0], [1200.0, 1050.0, 202.0]),
        ];
        let things: Vec<_> = room.into_iter().chain([crate_around()]).collect();
        let world = World::flat(&things);
        let motion = Motion::default();
        let at = [1100.0, 950.0, SKIN];
        let stays = world.after(Body { at, motion }, STILL, 30);
        assert!(near(stays.at, at), "{stays:?}");
        let kept = world.rules.radius + SKIN;
        let walks = world.after(stays, [1.0, 0.0], 60);
        assert!(near(walks.at, [1198.0 - kept, 950.0, SKIN]), "{walks:?}");
    }

    /// A steep roof of four triangles comes up around a body, whose middle is in one of them. The way out over it goes through
    /// the plane of the one beside it, and that is no wall.
    #[test]
    fn a_body_in_a_steep_plate_comes_out_across_the_seam_to_the_next() {
        // It rises by 3 for 1 to the east. The seams go along it at the heights 60 and 90.
        let points =
            [0.0_f32, 60.0, 90.0, 300.0].map(|z| [[z / 3.0, -300.0, z], [z / 3.0, 300.0, z]]);
        let triangles = [0_u16, 2, 4].map(|low| [[low, low + 1, low + 3], [low + 3, low + 2, low]]);
        let roof = Form::Mesh {
            points: points.concat(),
            triangles: triangles.concat(),
            shell: 0.0,
        };
        let shapes = shapes(&[roof]);
        let kept = World::default().rules.radius + SKIN;
        for (east, side) in [(1016.0, -1.0), (1033.0, 1.0)] {
            let world = World::new(
                None,
                &[shaped(1, [1000.0, 1000.0, 0.0], [0.0, 1.0], &shapes)],
            );
            let motion = Motion::default();
            let at = [east, 1000.0, 0.0];
            let out = world.after(Body { at, motion }, STILL, 1);
            // How far both ends of the line in his middle are from the roof.
            let far = |z: f32| ((out.at[0] - 1000.0) * 3.0 - (out.at[2] + z)) / 10.0_f32.sqrt();
            let far = [far(18.0) * side, far(110.0) * side];
            assert!(
                (far[0].min(far[1]) - kept).abs() < 0.1,
                "{east}: {far:?} {out:?}"
            );
        }
    }

    /// A wall in between holds, whatever it is made of and however the thing around the body is made.
    #[test]
    fn a_wall_of_a_model_holds_too() {
        let kept = World::default().rules.radius + SKIN;
        let (low, high) = ([1000.0, 800.0, -10.0], [1400.0, 1200.0, 900.0]);
        for wall in [crate_of_triangles, hull] {
            let wall = shapes(&[wall([1040.0, 0.0, 0.0], [1040.0, 2000.0, 900.0])]);
            let straight = [0.0, 1.0];
            let things = [
                shaped(1, [0.0; 3], straight, &shapes(&[hull(low, high)])),
                shaped(2, [0.0; 3], straight, &wall),
            ];
            let body = after(&things, [1100.0, 950.0, SKIN]);
            assert!(near(body.at, [1100.0, 800.0 - kept, SKIN]), "{body:?}");
        }
    }

    /// A pillar with 32 sides comes up around a body, and a wall goes through it close by. The ways over the 13 nearest sides
    /// all lead through the wall, so one that goes elsewhere has to be tried.
    #[test]
    fn a_body_in_a_round_pillar_beside_a_wall_comes_out_on_another_side() {
        // A 32nd of a full turn.
        let (cos, sin) = (0.980_785_25, 0.195_090_32);
        let around = std::iter::successors(Some([200.0_f32, 0.0]), |[x, y]| {
            Some([x * cos - y * sin, x * sin + y * cos])
        });
        let points = around
            .take(32)
            .flat_map(|[x, y]| [[x, y, -10.0], [x, y, 900.0]]);
        let pillar = shapes(&[Form::Hull {
            points: points.collect(),
            shell: 0.0,
        }]);
        let wall = block(2, [900.0, 0.0, 0.0], [910.0, 2000.0, 900.0]);
        let pillar = shaped(1, [1000.0, 1000.0, 0.0], [0.0, 1.0], &pillar);
        let body = after(&[pillar, wall], [940.0, 1001.0, SKIN]);
        let kept = World::default().rules.radius + SKIN;
        let far = (body.at[0] - 1000.0).hypot(body.at[1] - 1000.0);
        assert!(body.at[0] > 910.0 + kept - 0.1, "{body:?}");
        assert!(
            (200.0 + kept - 2.0..240.0).contains(&far),
            "{far}: {body:?}"
        );
    }
}
