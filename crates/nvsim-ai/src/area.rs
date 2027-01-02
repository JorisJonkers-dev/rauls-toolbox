// SPDX-License-Identifier: GPL-3.0-only

//! [`Area`]: the place of a task, once it is known where it is.

use std::cmp::Reverse;

use nvdata_resolve::FormId;

use crate::grounds::{Grounds, Piece, Spot};
use crate::lines::{Point, between, length, length_over, onto, point, stored};
use crate::luck::Luck;
use crate::numbers::{ARRIVED, DRAWS, STOREY};

/// Where a task is done.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Area {
    /// Around a place, as far as this. With 0 it is the place itself.
    Round(Spot, f32),
    /// A cell.
    Cell(FormId),
}

/// Whether somebody who stands at `at` has arrived at `goal`, whose radius is `radius`. It is the one rule for that: at a
/// bend of the way, before a door, at a marker, and at the place of a task.
///
/// He has when he is inside the radius, and [`ARRIVED`] is near enough when that is smaller. That this is how a journey
/// ends is a `[hypothesis]`: claim C21 of `specs/actors/tasks-of-a-person.md`, with the request `actor-task-arrival`.
#[must_use]
pub fn has_arrived(at: Point, goal: Point, radius: f64) -> bool {
    length_over(at, goal) <= radius.max(ARRIVED) && (at[2] - goal[2]).abs() <= radius.max(STOREY)
}

impl Area {
    /// The area around a place. Its middle is the place on the ground that is nearest to it, because nobody can stand
    /// elsewhere.
    #[must_use]
    pub fn round(grounds: &Grounds, middle: Spot, radius: f32) -> Self {
        let on = grounds.nearest(middle);
        let at = on.map_or(middle.at, |on| stored(on.at));
        Self::Round(Spot { at, ..middle }, radius)
    }

    /// Whether somebody who is here is inside.
    #[must_use]
    pub fn holds(&self, grounds: &Grounds, spot: Spot) -> bool {
        match *self {
            Self::Round(middle, radius) => {
                middle.space == spot.space
                    && has_arrived(point(spot.at), point(middle.at), radius.into())
            }
            Self::Cell(cell) => {
                let on = grounds.nearest(spot);
                on.is_some_and(|on| grounds.in_cell(cell).any(|mesh| mesh == on.mesh))
            }
        }
    }

    /// Where somebody goes who has to be inside, and how near is near enough. The middle of a cell is that of
    /// its largest mesh, and of the first of several: a small one is more often a stage that nobody reaches.
    #[must_use]
    pub fn goal(&self, grounds: &Grounds) -> Option<(Spot, f32)> {
        let cell = match *self {
            Self::Round(middle, radius) => return Some((middle, radius)),
            Self::Cell(cell) => cell,
        };
        let pieces = grounds
            .in_cell(cell)
            .map(|number| (number, &grounds.pieces()[number as usize]));
        let size =
            |&(number, piece): &(u32, &Piece)| (piece.mesh.triangles().len(), Reverse(number));
        let (_, piece) = pieces.max_by_key(size)?;
        let corners = piece.mesh.triangles().iter();
        let corners: Vec<_> = corners.map(|it| piece.mesh.corners_of(it)).collect();
        let first = corners.first()?[0];
        let (low, high) = corners
            .iter()
            .flatten()
            .fold((first, first), |(low, high), at| {
                let pick =
                    |pick: fn(f64, f64) -> f64, of: Point| [0, 1, 2].map(|it| pick(of[it], at[it]));
                (pick(f64::min, low), pick(f64::max, high))
            });
        let middle = between(low, high, 0.5);
        let places = corners.into_iter().map(|corners| onto(corners, middle));
        let nearest = places.min_by(|a, b| length(*a, middle).total_cmp(&length(*b, middle)))?;
        let at = stored(nearest);
        let space = piece.space;
        Some((Spot { space, at }, 0.0))
    }

    /// A place on the ground inside, by chance. Nothing when [`DRAWS`] draws in a row find none.
    ///
    /// That somebody who wanders picks any point of the ground inside the radius is a `[hypothesis]`: claim C22 of
    /// `specs/actors/tasks-of-a-person.md`, with the request `actor-task-wander`. Here every point of the circle, and every
    /// triangle of a cell, is as likely as any other.
    pub fn draw(&self, grounds: &Grounds, luck: &mut Luck) -> Option<Spot> {
        (0..DRAWS).find_map(|_| match *self {
            Self::Round(middle, radius) => {
                let [x, y] = [(); 2].map(|()| luck.share() * 2.0 - 1.0);
                if x * x + y * y > 1.0 {
                    return None;
                }
                let (from, radius) = (point(middle.at), f64::from(radius));
                let at = stored([from[0] + x * radius, from[1] + y * radius, from[2]]);
                let on = grounds.floor(Spot { at, ..middle }, radius)?;
                let is_inside = length(on.at, from) <= radius;
                let at = stored(on.at);
                is_inside.then_some(Spot { at, ..middle })
            }
            Self::Cell(cell) => {
                let meshes: Vec<_> = grounds.in_cell(cell).collect();
                let count = |mesh: &u32| grounds.pieces()[*mesh as usize].mesh.triangles().len();
                let all = meshes.iter().map(count).sum::<usize>();
                let mut number = luck.below(u32::try_from(all).ok()?) as usize;
                let mesh = meshes.iter().find(|mesh| {
                    let count = count(mesh);
                    let is_here = number < count;
                    number -= if is_here { 0 } else { count };
                    is_here
                })?;
                let [a, b, c] = grounds.corners(*mesh, u16::try_from(number).ok()?)?;
                let [mut along, mut up] = [luck.share(), luck.share()];
                if along + up > 1.0 {
                    (along, up) = (1.0 - along, 1.0 - up);
                }
                let at = [0, 1, 2]
                    .map(|axis| a[axis] + (b[axis] - a[axis]) * along + (c[axis] - a[axis]) * up);
                let (space, at) = (grounds.space(*mesh)?, stored(at));
                // A triangle on which nobody walks is no place.
                grounds.floor(Spot { space, at }, ARRIVED)?;
                Some(Spot { space, at })
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use nvsim_testkit::id;

    use super::*;
    use crate::made::Drawn;
    use crate::testing::{grounds, spot};

    const SIDE: f32 = 128.0;

    /// A room with the number 9 that has a hole in its middle, and another one.
    fn rooms() -> Grounds {
        let room = Drawn::squares(&["...", ".#.", "..."], SIDE, [0.0; 3]);
        let other = Drawn::squares(&["."], SIDE, [0.0; 3]);
        grounds(&[(1, 9, &room), (2, 8, &other)], &[])
    }

    #[test]
    fn who_is_inside_the_radius_has_arrived() {
        let goal = [100.0, 100.0, 0.0];
        let cases = [
            ([100.0, 200.0, 0.0], 100.0, true),
            ([100.0, 201.0, 0.0], 100.0, false),
            ([100.0, 112.0, 0.0], 0.0, true),
            ([100.0, 113.0, 0.0], 0.0, false),
            ([100.0, 100.0, 100.0], 0.0, true),
            ([100.0, 100.0, 101.0], 0.0, false),
            ([100.0, 100.0, 150.0], 200.0, true),
        ];
        for (at, radius, expected) in cases {
            assert_eq!(has_arrived(at, goal, radius), expected, "{at:?} {radius}");
        }
    }

    #[test]
    fn an_area_is_in_its_room_and_its_middle_on_the_ground() {
        let grounds = rooms();
        // The middle is beside the ground, so the nearest place on it counts.
        let area = Area::round(&grounds, spot(9, [50.0, -40.0, 30.0]), 0.0);
        assert_eq!(area, Area::Round(spot(9, [50.0, 0.0, 0.0]), 0.0));
        assert!(area.holds(&grounds, spot(9, [55.0, 5.0, 0.0])));
        assert!(!area.holds(&grounds, spot(8, [55.0, 5.0, 0.0])));
        // One where no ground is stays where it is.
        let nowhere = spot(9, [5000.0, 0.0, 0.0]);
        assert_eq!(
            Area::round(&grounds, nowhere, 7.0),
            Area::Round(nowhere, 7.0)
        );
    }

    #[test]
    fn a_cell_is_an_area_whose_goal_is_near_the_middle_of_its_ground() {
        let grounds = rooms();
        let cell = |local| Area::Cell(id(0, local));
        assert!(cell(9).holds(&grounds, spot(9, [300.0, 300.0, 0.0])));
        assert!(!cell(9).holds(&grounds, spot(8, [30.0, 30.0, 0.0])));
        let (goal, radius) = cell(9).goal(&grounds).unwrap();
        let far = length_over(point(goal.at), [192.0, 192.0, 0.0]);
        assert_eq!(
            (goal.space, radius, far),
            (crate::testing::room(9), 0.0, 64.0)
        );
        assert_eq!(cell(7).goal(&grounds), None);
        let middle = spot(9, [1.0; 3]);
        assert_eq!(Area::Round(middle, 5.0).goal(&grounds), Some((middle, 5.0)));
    }

    #[test]
    fn the_goal_in_a_cell_of_several_meshes_is_on_the_largest() {
        let stage = Drawn::squares(&["."], SIDE, [0.0, 0.0, 300.0]);
        let hall = Drawn::squares(&["...", "..."], SIDE, [0.0; 3]);
        for (first, second) in [(&stage, &hall), (&hall, &stage)] {
            let grounds = grounds(&[(1, 9, first), (2, 9, second)], &[]);
            let (goal, _) = Area::Cell(id(0, 9)).goal(&grounds).unwrap();
            assert_eq!(goal.at[2], 0.0);
        }
    }

    #[test]
    fn a_draw_gives_every_part_of_the_ground_inside_and_nothing_else() {
        let grounds = rooms();
        let mut luck = Luck::new([1, 2, 3]);
        for area in [
            Area::Round(spot(9, [192.0, 192.0, 0.0]), 180.0),
            Area::Cell(id(0, 9)),
        ] {
            let mut parts = [0; 4];
            for _ in 0..400 {
                let Some(drawn) = area.draw(&grounds, &mut luck) else {
                    continue;
                };
                assert!(area.holds(&grounds, drawn), "{drawn:?}");
                assert!(
                    grounds.floor(drawn, 1.0).is_some(),
                    "{drawn:?} is in the hole"
                );
                let [x, y, _] = drawn.at;
                parts[usize::from(x > 192.0) + 2 * usize::from(y > 192.0)] += 1;
            }
            assert!(parts.iter().all(|part| *part > 50), "{parts:?}");
        }
    }

    #[test]
    fn a_draw_outside_a_triangle_is_mirrored_back_into_it() {
        let drawn = Drawn::squares(&["."], SIDE, [0.0; 3]);
        let grounds = grounds(&[(1, 9, &drawn)], &[]);
        let area = Area::Cell(id(0, 9));
        let all = grounds
            .in_cell(id(0, 9))
            .map(|mesh| grounds.pieces()[mesh as usize].mesh.triangles().len())
            .sum::<usize>();
        // Find a seed whose first draw falls outside its triangle, so that it has to be mirrored back into it.
        for seed in 0..100u64 {
            let mut luck = Luck::new([seed, 0, 0]);
            let mut raw = Luck::new([seed, 0, 0]);
            let triangle = u16::try_from(raw.below(u32::try_from(all).unwrap())).unwrap();
            let [a, b, c] = grounds.corners(0, triangle).unwrap();
            let along = raw.share();
            let up = raw.share();
            if along + up <= 1.0 {
                continue;
            }
            let at = [0, 1, 2]
                .map(|axis| a[axis] + (b[axis] - a[axis]) * along + (c[axis] - a[axis]) * up);
            // The mirror is as far on the other side of the middle of the side from `b` to `c`.
            let mirrored = [0, 1, 2].map(|axis| b[axis] + c[axis] - at[axis]);
            let drawn = area
                .draw(&grounds, &mut luck)
                .expect("the mirrored point is on the ground");
            assert_eq!(drawn.space, crate::testing::room(9));
            let actual = point(drawn.at);
            assert!(
                length(actual, mirrored) < 1e-3,
                "seed {seed}: {actual:?} instead of {mirrored:?} (drawn at {at:?})"
            );
            return;
        }
        panic!("no seed draws outside its triangle");
    }

    #[test]
    fn where_no_ground_is_nothing_is_drawn() {
        let mut deleted = Drawn::squares(&["."], SIDE, [0.0; 3]);
        for triangle in &mut deleted.triangles {
            triangle.marks = 0x8;
        }
        let grounds = grounds(&[(1, 9, &deleted)], &[]);
        let mut luck = Luck::new([0; 3]);
        for area in [
            Area::Round(spot(9, [64.0, 64.0, 0.0]), 50.0),
            Area::Cell(id(0, 9)),
            Area::Cell(id(0, 7)),
        ] {
            assert_eq!(area.draw(&grounds, &mut luck), None, "{area:?}");
        }
    }
}
