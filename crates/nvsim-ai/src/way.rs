// SPDX-License-Identifier: GPL-3.0-only

//! [`Search`]: the way with the lowest cost over the ground.
//!
//! A person crosses a side of a triangle at one of three places: at either end, as near as a body can be, or in the middle.
//! A way goes from one such place to the next, straight over the triangle between them. The cheapest of these ways is found
//! first, exactly: it is the one with the lowest cost, and no other rule bends that. Then the line is pulled tight inside
//! the triangles that it crosses ([`tight`]), and goes straight where nothing is in between ([`straight`]). So nobody walks
//! from place to place.
//!
//! **What a step costs.** Its length in sixteenths of a unit, rounded up, times a weight for the ground on which it is. All
//! of it is counted in whole numbers. A length is made of `+`, `-`, `×` and `√`, which every system rounds in the same way.
//!
//! **Two ways of one cost.** Places are taken in the order of their cost, and those of one cost in the order of their mesh,
//! triangle and side. A way that is found later replaces an earlier one only when it is cheaper. So the choice hangs on the
//! numbers in the plugins and on nothing else.

mod gate;
mod straight;
mod tight;

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};
use std::fmt;

use nvdata_resolve::FormId;
use nvsim_world::Space;

use crate::ground::Marks;
use crate::grounds::{Exit, Grounds, On, Spot};
use crate::lines::{Point, length, stored};
use crate::numbers::{ORDINARY, PREFERRED, STEPS_IN_A_UNIT, STEPS_OF_A_SEARCH, WATER};
use gate::Gate;

/// The way from one place to another.
#[derive(Debug, Clone, PartialEq)]
pub struct Way {
    /// Where to walk, one place after the other. The last is the goal, or the place on the ground that is nearest to it.
    pub stops: Vec<Stop>,
    /// What the cheapest way costs before it is pulled tight.
    pub cost: u64,
}

/// A place to walk to in a straight line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stop {
    /// Where it is.
    pub at: [f32; 3],
    /// The door through which the way goes there. The next stop is in the space behind it.
    pub door: Option<FormId>,
}

/// Why there is no way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoWay {
    /// The person does not stand on the ground for paths.
    NoGroundHere,
    /// The goal is not on it.
    NoGroundThere,
    /// Both are, and nothing joins them.
    NotJoined,
    /// Nothing was found within [`STEPS_OF_A_SEARCH`].
    TooFar,
}

impl fmt::Display for NoWay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoGroundHere => "the person does not stand on ground for paths",
            Self::NoGroundThere => "there is no ground for paths at the goal",
            Self::NotJoined => "the ground of the goal is not joined to that of the person",
            Self::TooFar => "the goal is too far away",
        })
    }
}

impl std::error::Error for NoWay {}

/// A place at which a way can go on: a mesh, a triangle of it, a side, and which place of the side. The side after the
/// three of a triangle stands for its doors. It is one number, so that places have an order: first by mesh, then by
/// triangle, then by side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Place(u64);

const DOORS: u8 = 3;

impl Place {
    /// Where the search begins.
    const START: Self = Self(u64::MAX - 1);
    /// Where it ends.
    const END: Self = Self(u64::MAX);

    fn new(mesh: u32, triangle: u16, side: u8, number: u8) -> Self {
        let place = u64::from(mesh) << 32 | u64::from(triangle) << 16;
        Self(place | u64::from(side) << 8 | u64::from(number))
    }

    #[allow(clippy::cast_possible_truncation, reason = "each part is cut out")]
    const fn parts(self) -> (u32, u16, u8, u8) {
        let Self(place) = self;
        (
            (place >> 32) as u32,
            (place >> 16) as u16,
            (place >> 8) as u8,
            place as u8,
        )
    }
}

/// What is known of a place.
#[derive(Debug, Clone, Copy)]
struct Known {
    /// The lowest cost so far.
    cost: u64,
    /// From where.
    from: Place,
}

/// A search that can stop after any step and go on later. It is a pure function of the grounds, the two places and the
/// number of its steps.
#[derive(Debug, Clone)]
pub struct Search {
    from: On,
    to: On,
    goal: Space,
    /// How far it is at least from any place at which somebody arrives through a door in the space of the goal.
    from_a_door: f64,
    known: BTreeMap<Place, Known>,
    /// The places to look at: what a way through them costs at least, the place, and the cost up to there.
    open: BinaryHeap<Reverse<(u64, Place, u64)>>,
    steps: u32,
}

impl Search {
    /// Begins a search.
    ///
    /// # Errors
    ///
    /// Returns [`NoWay::NoGroundHere`] or [`NoWay::NoGroundThere`] when one of the two is not on the ground, and
    /// [`NoWay::NotJoined`] when their ground is not joined at all.
    pub fn new(grounds: &Grounds, from: Spot, to: Spot) -> Result<Self, NoWay> {
        let start = grounds.nearest(from).ok_or(NoWay::NoGroundHere)?;
        let goal = grounds.nearest(to).ok_or(NoWay::NoGroundThere)?;
        if !grounds.may_be_joined(&start, &goal) {
            return Err(NoWay::NotJoined);
        }
        let arrivals = grounds.arrivals(to.space).iter();
        let from_a_door = arrivals.map(|arrival| length(*arrival, goal.at));
        let mut search = Self {
            from: start,
            to: goal,
            goal: to.space,
            from_a_door: from_a_door.fold(f64::INFINITY, f64::min),
            known: BTreeMap::new(),
            open: BinaryHeap::new(),
            steps: 0,
        };
        search.enter(grounds, start, Place::START, 0, None);
        Ok(search)
    }

    /// How many steps it has made.
    #[must_use]
    pub const fn steps(&self) -> u32 {
        self.steps
    }

    /// Makes so many steps at most. Gives nothing when it is not at its end then: call it again. After its end it is done
    /// with.
    pub fn run(&mut self, grounds: &Grounds, steps: u32) -> Option<Result<Way, NoWay>> {
        for _ in 0..steps {
            if self.steps >= STEPS_OF_A_SEARCH {
                return Some(Err(NoWay::TooFar));
            }
            let Some(Reverse((_, place, cost))) = self.open.pop() else {
                return Some(Err(NoWay::NotJoined));
            };
            self.steps += 1;
            if place == Place::END {
                return Some(Ok(Way {
                    stops: self.stops(grounds),
                    cost,
                }));
            }
            // A cheaper way to this place was found after this one was noted.
            if self.known.get(&place).is_some_and(|it| it.cost < cost) {
                continue;
            }
            let (mesh, triangle, side, number) = place.parts();
            if side == DOORS {
                if let Some(exit) = exit(grounds, place) {
                    self.enter(grounds, exit.lands, place, cost, None);
                }
            } else if let Some((there, into)) = grounds.behind(mesh, triangle, side.into())
                && let Some(gate) = Gate::new(grounds, mesh, triangle, side)
                && let Some(at) = gate.crossings().nth(number.into())
            {
                let on = On {
                    mesh: there,
                    triangle: into,
                    at,
                };
                self.enter(grounds, on, place, cost, Some((mesh, triangle)));
            }
        }
        None
    }

    /// Notes every place to which one can go straight over the triangle of `on`. `behind` is the triangle from which the
    /// way comes.
    fn enter(
        &mut self,
        grounds: &Grounds,
        on: On,
        from: Place,
        cost: u64,
        behind: Option<(u32, u16)>,
    ) {
        let On { mesh, triangle, at } = on;
        let Some(space) = grounds.space(mesh) else {
            return;
        };
        let weight = weight(grounds, (mesh, triangle));
        // Rounded up, so the parts of a line are never cheaper together than the line.
        let steps = |to: Point| whole_steps((length(at, to) * STEPS_IN_A_UNIT).ceil()) * weight;
        if (mesh, triangle) == (self.to.mesh, self.to.triangle) {
            self.note(Place::END, from, cost + steps(self.to.at), 0);
        }
        for side in 0..DOORS {
            let next = grounds.behind(mesh, triangle, side.into());
            // Going along the side and back over it pays only when it is cheaper on this side.
            let goes_back = next == behind
                && behind.is_some_and(|behind| self::weight(grounds, behind) <= weight);
            if next.is_none() || goes_back {
                continue;
            }
            let gate = Gate::new(grounds, mesh, triangle, side);
            let crossings = gate.iter().flat_map(Gate::crossings);
            for (number, to) in (0..).zip(crossings) {
                if let Some(rest) = self.at_least(space, to) {
                    let place = Place::new(mesh, triangle, side, number);
                    self.note(place, from, cost + steps(to), rest);
                }
            }
        }
        for (number, exit) in (0..=u8::MAX).zip(grounds.exits(mesh, triangle)) {
            if let Some(rest) = self.at_least(exit.to.space, exit.lands.at) {
                let place = Place::new(mesh, triangle, DOORS, number);
                self.note(place, from, cost + steps(exit.before), rest);
            }
        }
    }

    /// A way to a place was found. `rest` is what it costs at least from there.
    fn note(&mut self, place: Place, from: Place, cost: u64, rest: u64) {
        if self.known.get(&place).is_none_or(|it| cost < it.cost) {
            self.known.insert(place, Known { cost, from });
            self.open.push(Reverse((cost + rest, place, cost)));
        }
    }

    /// What it costs at least from here to the goal, or nothing when the goal cannot be reached from here. It is the
    /// straight line, or the shortest one from a door to the goal, because every way through a door ends with that. So it is
    /// never more than the way costs, and the first way that is found is the cheapest.
    fn at_least(&self, space: Space, at: Point) -> Option<u64> {
        let line = if space == self.goal {
            length(at, self.to.at).min(self.from_a_door)
        } else {
            self.from_a_door
        };
        let lightest = PREFERRED.min(ORDINARY).min(WATER);
        line.is_finite()
            .then(|| whole_steps((line * STEPS_IN_A_UNIT).floor()) * lightest)
    }

    /// The places of the way that was found, pulled tight between two doors.
    fn stops(&self, grounds: &Grounds) -> Vec<Stop> {
        let mut places = Vec::new();
        let mut place = Place::END;
        while let Some(known) = self.known.get(&place) {
            place = known.from;
            places.push(place);
        }
        let mut stops = Vec::new();
        let (mut start, mut sides) = (self.from, Vec::new());
        // The last of them is the start, and the first comes before the end.
        for place in places.into_iter().rev().filter(|it| *it != Place::START) {
            let (mesh, triangle, side, _) = place.parts();
            if let Some(exit) = exit(grounds, place) {
                let before = On {
                    mesh,
                    triangle,
                    at: exit.before,
                };
                stops.extend(line(grounds, start, &sides, before, Some(exit.door)));
                sides.clear();
                start = exit.lands;
            } else {
                sides.push((mesh, triangle, side));
            }
        }
        stops.extend(line(grounds, start, &sides, self.to, None));
        stops
    }
}

/// The stops from `from` to `to` over these sides. Behind the last of them is this door.
fn line(
    grounds: &Grounds,
    from: On,
    sides: &[(u32, u16, u8)],
    to: On,
    door: Option<FormId>,
) -> Vec<Stop> {
    let gate = |&(mesh, triangle, side)| Gate::new(grounds, mesh, triangle, side);
    let gates: Vec<_> = sides.iter().filter_map(gate).map(|it| it.ends()).collect();
    let bends = tight::tight(from.at, &gates, to.at);
    let bends = bends.into_iter().filter_map(|(at, number)| {
        let &(mesh, triangle, _) = sides.get(number)?;
        Some(On { mesh, triangle, at })
    });
    let line = straight::straighten(grounds, from, bends.chain([to]).collect());
    let stop = |on: On| Stop {
        at: stored(on.at),
        door: None,
    };
    let mut stops: Vec<_> = line.into_iter().map(stop).collect();
    if let Some(last) = stops.last_mut() {
        last.door = door;
    }
    stops
}

/// The door for which this place stands.
fn exit(grounds: &Grounds, place: Place) -> Option<&Exit> {
    let (mesh, triangle, side, number) = place.parts();
    let exits = grounds.exits(mesh, triangle);
    exits.get(usize::from(number)).filter(|_| side == DOORS)
}

/// How much a step on this triangle costs.
fn weight(grounds: &Grounds, (mesh, triangle): (u32, u16)) -> u64 {
    let marks = grounds.triangle(mesh, triangle).map(|it| it.marks);
    let marks = marks.unwrap_or_default();
    if marks.has(Marks::WATER) {
        WATER
    } else if marks.has(Marks::PREFERRED) {
        PREFERRED
    } else {
        ORDINARY
    }
}

/// A count of steps that was rounded to a whole one.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "it is whole and not negative, and no ground is so large that it does not fit"
)]
const fn whole_steps(steps: f64) -> u64 {
    steps as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grounds::Doorway;
    use crate::made::Drawn;
    use crate::testing::{grounds, room};

    const SIDE: f32 = 128.0;

    fn spot(cell: u32, [x, y]: [f32; 2]) -> Spot {
        Spot {
            space: room(cell),
            at: [x, y, 0.0],
        }
    }

    /// The middle of a square.
    fn middle(column: u16, row: u16) -> [f32; 2] {
        [column, row].map(|number| (f32::from(number) + 0.5) * SIDE)
    }

    fn find(grounds: &Grounds, from: Spot, to: Spot) -> Result<Way, NoWay> {
        let mut search = Search::new(grounds, from, to)?;
        search.run(grounds, u32::MAX).expect("it ends")
    }

    /// The way over one drawing, from the middle of a square to that of another.
    fn over(picture: &[&str], from: [u16; 2], to: [u16; 2]) -> Way {
        let drawn = Drawn::squares(picture, SIDE, [0.0; 3]);
        let grounds = grounds(&[(1, 9, &drawn)], &[]);
        let [from, to] = [from, to].map(|[column, row]| spot(9, middle(column, row)));
        find(&grounds, from, to).unwrap()
    }

    fn places(way: &Way) -> Vec<[f32; 2]> {
        way.stops
            .iter()
            .map(|stop| [stop.at[0], stop.at[1]])
            .collect()
    }

    #[test]
    fn over_open_ground_the_way_is_one_straight_line() {
        let way = over(&["....", "....", "...."], [0, 0], [3, 2]);
        assert_eq!(places(&way), [middle(3, 2)]);
        let line = (f64::from(3 * 3 + 2 * 2)).sqrt() * f64::from(SIDE) * 16.0 * 4.0;
        // The cost is that of a line from side to side, which is a little longer than the straight one.
        #[allow(clippy::cast_precision_loss, reason = "it is small")]
        let share = way.cost as f64 / line;
        assert!((1.0..1.05).contains(&share), "{share}");
    }

    #[test]
    fn a_way_bends_round_a_pillar_and_keeps_away_from_its_corners() {
        let way = over(&["...", ".#.", "..."], [0, 0], [2, 2]);
        let places = places(&way);
        let (goal, bends) = places.split_last().unwrap();
        assert_eq!(*goal, middle(2, 2));
        assert_eq!(bends.len(), 2);
        for [x, y] in bends {
            // The pillar is from 128 to 256 along both.
            let kept = (x - 256.0).hypot(y - 128.0);
            assert!((kept - 24.0).abs() < 0.01, "{bends:?}");
        }
    }

    #[test]
    fn of_two_ways_of_one_cost_the_numbers_of_the_triangles_choose() {
        // The lines that cut the squares go from one goal to the other, so the ways left and right of the pillar are the
        // picture of each other in a mirror.
        let left = over(&["...", ".##", "..."], [0, 0], [2, 2]);
        let right = over(&["...", "##.", "..."], [0, 0], [2, 2]);
        assert_eq!(left.cost, right.cost);
        let either = over(&["...", ".#.", "..."], [0, 0], [2, 2]);
        assert_eq!(either.cost, left.cost);
        assert_eq!(places(&either)[0], [256.0, 104.0], "the lower numbers");
    }

    #[test]
    fn preferred_ground_is_worth_a_way_round_and_water_is_not_worth_a_short_cut() {
        let far = [[0, 0], [11, 0]];
        let plain = over(&["............"; 2], far[0], far[1]);
        assert_eq!(places(&plain), [middle(11, 0)]);
        let road = over(&["************", "............"], far[0], far[1]);
        assert!(road.cost < plain.cost && road.stops.len() == 3, "{road:?}");
        let pond = over(&["......", "..~~.."], [0, 0], [5, 0]);
        assert_eq!(places(&pond)[0], [256.0, 128.0], "{pond:?}");
        // When there is no other way it goes through, and it costs four times as much there.
        let ford = over(&[".~~~."], [0, 0], [4, 0]);
        assert_eq!(places(&ford), [middle(4, 0)]);
        assert!(ford.cost > over(&["....."], [0, 0], [4, 0]).cost * 3);
    }

    /// A step along the border counts on the cheaper side, also for somebody who comes from the dearer one.
    #[test]
    fn who_walks_beside_a_road_takes_it() {
        let way = over(&["**********", "~~~~~~~~~~"], [0, 0], [9, 0]);
        let on_the_road = 8 * 128 * 16 * PREFERRED;
        let to_and_fro = 2 * 128 * 16 * WATER;
        assert!(way.cost < on_the_road + to_and_fro, "{way:?}");
    }

    #[test]
    fn a_search_goes_on_where_it_stopped() {
        let drawn = Drawn::squares(&["......", ".####.", "......"], SIDE, [0.0; 3]);
        let grounds = grounds(&[(1, 9, &drawn)], &[]);
        let ends = [middle(2, 0), middle(3, 2)].map(|at| spot(9, at));
        let at_once = find(&grounds, ends[0], ends[1]).unwrap();
        let mut search = Search::new(&grounds, ends[0], ends[1]).unwrap();
        let mut runs = 0;
        let way = loop {
            runs += 1;
            if let Some(way) = search.run(&grounds, 7) {
                break way.unwrap();
            }
            assert_eq!(search.steps(), runs * 7);
        };
        assert_eq!(way, at_once);
        assert!(runs > 3, "{runs}");
    }

    #[test]
    fn why_there_is_no_way_is_told() {
        let drawn = Drawn::squares(&[".#."], SIDE, [0.0; 3]);
        let grounds = grounds(&[(1, 9, &drawn)], &[]);
        let [here, there] = [middle(0, 0), middle(2, 0)].map(|at| spot(9, at));
        let nowhere = spot(9, [0.0, 900.0]);
        assert_eq!(find(&grounds, nowhere, there), Err(NoWay::NoGroundHere));
        assert_eq!(find(&grounds, here, nowhere), Err(NoWay::NoGroundThere));
        assert_eq!(find(&grounds, here, there), Err(NoWay::NotJoined));
        // Without a door the goal in another room is given up at once.
        let mut other = Search::new(&grounds, here, here).unwrap();
        other.goal = room(8);
        assert_eq!(other.at_least(room(9), [0.0; 3]), None);
        let mut far = Search::new(&grounds, here, here).unwrap();
        far.steps = STEPS_OF_A_SEARCH;
        assert_eq!(far.run(&grounds, 1), Some(Err(NoWay::TooFar)));
        for why in [
            NoWay::NoGroundHere,
            NoWay::NoGroundThere,
            NoWay::NotJoined,
            NoWay::TooFar,
        ] {
            assert!(why.to_string().contains("person") || why.to_string().contains("goal"));
        }
    }

    /// A long corridor, and a room whose two doors are at its ends.
    fn with_a_short_cut() -> Grounds {
        let row = ".".repeat(20);
        let mut corridor = Drawn::squares(&[&row], SIDE, [0.0; 3]);
        corridor.doors = vec![(0x30, corridor.at(1, 0)[0]), (0x33, corridor.at(18, 0)[0])];
        let mut inside = Drawn::squares(&["."], SIDE, [0.0; 3]);
        inside.doors = vec![(0x31, 0), (0x32, 1)];
        let door = |at: [f32; 2], cell, to: [f32; 2]| Doorway {
            at: [at[0], at[1], 0.0],
            to: spot(cell, to),
            turn: 0,
        };
        grounds(
            &[(1, 9, &corridor), (2, 8, &inside)],
            &[
                (0x30, door([192.0, 0.0], 8, [64.0, 10.0])),
                (0x31, door([64.0, 0.0], 9, [192.0, 10.0])),
                (0x32, door([64.0, 128.0], 9, [2368.0, 10.0])),
                (0x33, door([2368.0, 0.0], 8, [64.0, 118.0])),
            ],
        )
    }

    #[test]
    fn a_way_goes_through_doors_when_that_is_shorter() {
        let grounds = with_a_short_cut();
        let ends = [middle(0, 0), middle(19, 0)].map(|at| spot(9, at));
        let way = find(&grounds, ends[0], ends[1]).unwrap();
        let doors: Vec<_> = way.stops.iter().filter_map(|stop| stop.door).collect();
        assert_eq!(doors, [0x30, 0x32].map(|door| nvsim_testkit::id(0, door)));
        assert_eq!(way.stops.last().unwrap().door, None);
        let near = find(&grounds, ends[0], spot(9, middle(4, 0))).unwrap();
        assert_eq!(places(&near), [middle(4, 0)]);
        // Into the room and out of it.
        let inside = spot(8, [64.0, 64.0]);
        for (from, to) in [(ends[0], inside), (inside, ends[1])] {
            let way = find(&grounds, from, to).unwrap();
            let doors = way.stops.iter().filter(|stop| stop.door.is_some());
            assert_eq!(doors.count(), 1, "{way:?}");
        }
    }

    #[test]
    fn places_are_in_the_order_of_their_numbers() {
        let place = Place::new(7, 65_535, 2, 1);
        assert_eq!(place.parts(), (7, 65_535, 2, 1));
        let order = [
            Place::new(0, 9, 3, 200),
            Place::new(1, 0, 0, 2),
            Place::new(1, 0, 1, 0),
            Place::new(1, 1, 0, 0),
            Place::START,
            Place::END,
        ];
        assert!(order.is_sorted());
    }
}
