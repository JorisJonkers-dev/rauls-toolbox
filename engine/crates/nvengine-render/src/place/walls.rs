// SPDX-License-Identifier: GPL-3.0-only

//! What stands around a lamp and stops its light.

use bevy::math::{Vec2, Vec3};

use super::Shared;
use crate::digest::{LIGHT, digest};

/// What stands around a lamp and stops its light.
#[derive(Debug, Clone, PartialEq)]
pub struct WallsState {
    /// How far something is in each direction. There are [`Self::SIDE`] numbers in a row and as many rows. [`Self::map`] makes them,
    /// and [`Self::parts`] says what one of them says.
    pub far: Shared<[u32]>,
    /// How much of the shadows is there, from 0 to 1. So those of a lamp can come in softly.
    pub share: f32,
}

/// All sides of a lamp are a square of so many numbers in a row, without its rim.
const INNER: u16 = WallsState::SIDE - 2;
/// Where the edge of a thing goes through a number, one looks so many times within it. A thin board is narrower than one number, so
/// with a single look it would be in some of a row and not in others, and its shadow a row of dots.
const LOOKS: usize = 13;
/// Two things lie one behind the other when they are farther apart than this, in metres. A choice of this engine.
const APART: f32 = 0.1;
/// Nothing is nearer to a lamp than this, in metres.
const NEAREST: f32 = 0.001;
/// The two distances of a number and its share: how many bits each of them has.
const BITS: [u32; 3] = [13, 13, 6];

impl WallsState {
    /// So many numbers a row has, and so many rows there are. Those of the rim are the ones across the edge, so whoever mixes four
    /// neighbours needs not know of the edges.
    pub const SIDE: u16 = 64;

    /// The directions in which one looks first, whose length is 1: one for each number within the rim, a row after the other.
    pub fn ways() -> impl Iterator<Item = Vec3> {
        inner().map(|at| way(middle(at)))
    }

    /// Which one of [`Self::ways`] looks this way. The length does not count.
    #[must_use]
    pub fn number(way: Vec3) -> usize {
        let part = (folded(way) + 1.0) / 2.0 * f32::from(INNER);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is from 0 to 61"
        )]
        let [column, row] = part
            .to_array()
            .map(|part| part.clamp(0.0, f32::from(INNER) - 1.0) as usize);
        row * usize::from(INNER) + column
    }

    /// The numbers of a lamp whose light reaches `radius` metres. `far` is how far something is in each of [`Self::ways`], and `look`
    /// says it for any other direction, both at most the radius.
    ///
    /// It looks again only where a thing ends, and goes on along that edge. So a board that one look has found is there over its
    /// whole length, and what no look has found is not there at all.
    #[must_use]
    pub fn map(radius: f32, far: &[f32], look: impl FnMut(Vec3) -> f32) -> Shared<[u32]> {
        let one_thing = |far: &f32| packed(radius, [*far; 2], 1.0);
        let mut numbers: Vec<_> = far.iter().map(one_thing).collect();
        let mut looks = Looks {
            look,
            found: vec![None; numbers.len()],
            around: Vec::new(),
        };
        let mut waiting: Vec<_> = inner().filter(|at| looks.ends_at(far, *at)).collect();
        let mut is_known = vec![false; numbers.len()];
        for at in &waiting {
            is_known[index(*at)] = true;
        }
        while let Some(at) = waiting.pop() {
            looks.around(at);
            let Some((nearer, farther)) = looks.two_things(at) else {
                continue;
            };
            let all = share_of(nearer.len(), nearer.len() + farther.len());
            numbers[index(at)] = packed(radius, [mean(nearer), mean(farther)], all);
            let goes_on = |[east, south]: &[i16; 2]| {
                [nearer, farther]
                    .iter()
                    .all(|thing| reaches(thing, [*east, *south]))
            };
            for aside in AROUND.into_iter().filter(goes_on) {
                let (next, _) = beside(at, aside);
                if !std::mem::replace(&mut is_known[index(next)], true) {
                    waiting.push(next);
                }
            }
        }
        let side = 0..Self::SIDE;
        let with_rim = side
            .clone()
            .flat_map(|row| side.clone().map(move |column| [column, row]));
        with_rim
            .map(|at| numbers[index(across(at).0)])
            .collect::<Vec<_>>()
            .into()
    }

    /// [`Self::map`] for whoever has nothing to ask between the first looks and the others.
    #[must_use]
    pub fn around(radius: f32, mut look: impl FnMut(Vec3) -> f32) -> Shared<[u32]> {
        let far: Vec<_> = Self::ways().map(&mut look).collect();
        Self::map(radius, &far, look)
    }

    /// What a number says: how far the nearest thing is there and how far what is beside it, both as a part of the radius of the lamp,
    /// and how much of the number is that nearest thing. At 1 nothing is there. The lowest 13 bits are the first, the next 13 the
    /// second, and the last 6 the third.
    #[must_use]
    pub fn parts(number: u32) -> [f32; 3] {
        let mut left = number;
        BITS.map(|bits| {
            let part = u16::try_from(left & most(bits)).unwrap_or(u16::MAX);
            left = left.checked_shr(bits).unwrap_or(0);
            f32::from(part) / whole(bits)
        })
    }
}

/// See [`WallsState::parts`]. The two are in metres.
fn packed(radius: f32, two: [f32; 2], share: f32) -> u32 {
    let parts = [two[0] / radius, two[1] / radius, share];
    let mut number = 0;
    for (part, bits) in parts.into_iter().zip(BITS).rev() {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is from 0 to 8191"
        )]
        let part = (part.clamp(0.0, 1.0) * whole(bits)).round() as u32;
        number = number << bits | part;
    }
    number
}

/// The largest number with so many bits.
const fn most(bits: u32) -> u32 {
    (1 << bits) - 1
}

fn whole(bits: u32) -> f32 {
    f32::from(u16::try_from(most(bits)).unwrap_or(u16::MAX))
}

/// The numbers within the rim, a row after the other.
fn inner() -> impl Iterator<Item = [u16; 2]> {
    (1..=INNER).flat_map(|row| (1..=INNER).map(move |column| [column, row]))
}

/// Where a number within the rim is among them.
fn index([column, row]: [u16; 2]) -> usize {
    usize::from(row - 1) * usize::from(INNER) + usize::from(column - 1)
}

/// The middle of a number on the square.
fn middle(at: [u16; 2]) -> Vec2 {
    Vec2::from(at.map(f32::from))
}

/// A number and all that touch it: how far they are to the east and to the south.
const AROUND: [[i16; 2]; 9] = [
    [-1, -1],
    [0, -1],
    [1, -1],
    [-1, 0],
    [0, 0],
    [1, 0],
    [-1, 1],
    [0, 1],
    [1, 1],
];

/// What one look has found.
#[derive(Debug, Clone, Copy)]
struct Found {
    /// One by how far it is, in metres.
    near: f32,
    /// Where that is on the square, from the middle of the number that it is for.
    aside: Vec2,
}

/// All that was seen of the edges of things.
struct Looks<F> {
    look: F,
    /// What was found within each number, one by how far it is. A number looks into its neighbours too, so all of them share it.
    found: Vec<Option<[f32; LOOKS]>>,
    /// What was found last around one number, the nearest first.
    around: Vec<Found>,
}

impl<F: FnMut(Vec3) -> f32> Looks<F> {
    /// Finds what is around a number: in it and in the nearer half of all that touch it. That is twice as wide as a number is, and then
    /// the shadow of something thin is as dark where it lies between two rows of numbers as where it lies in the middle of one.
    fn around(&mut self, at: [u16; 2]) {
        self.around.clear();
        for step in AROUND {
            let (next, is_turned) = beside(at, step);
            let found = *self.found[index(next)].get_or_insert_with(|| {
                within().map(|aside| nearness((self.look)(way(middle(next) + aside))))
            });
            let step = Vec2::from(step.map(f32::from));
            let all = found.into_iter().zip(within()).map(|(near, aside)| Found {
                near,
                aside: if is_turned {
                    step - aside
                } else {
                    step + aside
                },
            });
            self.around
                .extend(all.filter(|found| found.aside.abs().max_element() < 1.0));
        }
        self.around
            .sort_by(|one, other| other.near.total_cmp(&one.near));
    }

    /// The two things that are around a number, one behind the other. Nothing when all of it is one.
    fn two_things(&mut self, at: [u16; 2]) -> Option<(&[Found], &[Found])> {
        let steps = self.around.windows(2).map(|two| two[0].near - two[1].near);
        let (first, _) = (1..)
            .zip(steps)
            .max_by(|one, other| one.1.total_cmp(&other.1))?;
        let (nearer, farther) = self.around.split_at(first);
        let last = nearer.last()?;
        if 1.0 / farther.first()?.near - 1.0 / last.near <= APART {
            return None;
        }
        // What is next to it on the square, of all that is farther away.
        let apart = |found: &Found| found.aside.distance_squared(last.aside);
        let next = farther
            .iter()
            .min_by(|one, other| apart(one).total_cmp(&apart(other)))?;
        are_two(&mut self.look, at, *last, *next).then_some((nearer, farther))
    }

    /// Whether something ends between the middle of a number and that of one beside it. `far` is what was found in these.
    fn ends_at(&mut self, far: &[f32], at: [u16; 2]) -> bool {
        let find = |aside: [i16; 2]| Found {
            near: nearness(far[index(beside(at, aside).0)]),
            aside: Vec2::from(aside.map(f32::from)),
        };
        let here = find([0, 0]);
        let mut are_two = |other| are_two(&mut self.look, at, here, other);
        [[[-1, 0], [1, 0]], [[0, -1], [0, 1]]]
            .into_iter()
            .any(|sides| {
                let [one, other] = sides.map(find);
                // On a flat surface one by the distance goes up or down evenly, however slant it is seen. So most need no other look.
                let bend = one.near.midpoint(other.near) - here.near;
                bend.abs() > APART * here.near.powi(2) && (are_two(one) || are_two(other))
            })
    }
}

/// Whether two that were found around a number are on two things. One looks again in the middle between them, and then between that
/// and the one of them that is not like it. Most of the step stays when something ends there. On a surface that only goes back quickly,
/// or that has a corner, it gets smaller each time.
fn are_two(
    look: &mut impl FnMut(Vec3) -> f32,
    at: [u16; 2],
    mut one: Found,
    mut other: Found,
) -> bool {
    let step = (one.near - other.near).abs();
    for _ in 0..4 {
        let aside = one.aside.midpoint(other.aside);
        let near = nearness(look(way(middle(at) + aside)));
        let between = Found { near, aside };
        if (near - one.near).abs() < (near - other.near).abs() {
            one = between;
        } else {
            other = between;
        }
    }
    let left = (one.near - other.near).abs();
    left > step / 4.0 && left > APART * one.near * other.near
}

fn nearness(far: f32) -> f32 {
    1.0 / far.max(NEAREST)
}

/// How far a thing is where it was seen, in metres. The mean of one by it is where a flat surface is in the middle.
fn mean(thing: &[Found]) -> f32 {
    let near: f32 = thing.iter().map(|found| found.near).sum();
    count(thing.len()) / near
}

fn share_of(part: usize, all: usize) -> f32 {
    count(part) / count(all)
}

fn count(looks: usize) -> f32 {
    f32::from(u16::try_from(looks).unwrap_or(u16::MAX))
}

/// Whether some of a thing is seen in what a number and the one beside it both look at.
fn reaches(thing: &[Found], aside: [i16; 2]) -> bool {
    let aside = Vec2::from(aside.map(f32::from));
    let is_there = |found: &Found| {
        let that_way = found.aside * aside;
        (aside.x == 0.0 || that_way.x > 0.0) && (aside.y == 0.0 || that_way.y > 0.0)
    };
    thing.iter().any(is_there)
}

/// Where in a number one looks, from its middle. No two are in the same row or column of it, and beside those of its neighbours they
/// are an even pattern without wide gaps in any direction, because 5 and 13 are two of the numbers of Fibonacci. So the part of an edge
/// that they find hardly depends on where it lies.
fn within() -> [Vec2; LOOKS] {
    std::array::from_fn(|one| {
        let place = |one: usize| (count(one) + 0.5) / count(LOOKS) - 0.5;
        Vec2::new(place(one), place(one * 5 % LOOKS))
    })
}

/// The number that is so far beside another one within the rim, and whether it is turned around there: see [`across`].
fn beside([column, row]: [u16; 2], [east, south]: [i16; 2]) -> ([u16; 2], bool) {
    across([
        column.saturating_add_signed(east),
        row.saturating_add_signed(south),
    ])
}

/// The number within the rim that looks where this one does. Whoever goes over an edge of the square comes in again on the other side
/// of the middle of that edge and goes the other way, so there everything is turned by half a turn.
fn across([mut column, mut row]: [u16; 2]) -> ([u16; 2], bool) {
    const LAST: u16 = WallsState::SIDE - 1;
    let mut is_turned = false;
    if column == 0 || column == LAST {
        (column, row) = (column.clamp(1, INNER), LAST - row);
        is_turned = !is_turned;
    }
    if row == 0 || row == LAST {
        (column, row) = (LAST - column, row.clamp(1, INNER));
        is_turned = !is_turned;
    }
    ([column, row], is_turned)
}

/// The direction of a place on the square, whose length is 1. The middle of the first number within the rim is at 1.
///
/// The square is a folded octahedron. Its middle is straight up, its four corners are straight down, and the middles of its edges are
/// the four sides of the world. So every number stands for nearly as much of what is around as any other.
fn way(at: Vec2) -> Vec3 {
    let mut at = (at - 0.5) / f32::from(INNER) * 2.0 - 1.0;
    // What is over the edge is on the other side of the middle of that edge.
    if at.x.abs() > 1.0 {
        at = Vec2::new(at.x.signum() * 2.0 - at.x, -at.y);
    }
    if at.y.abs() > 1.0 {
        at = Vec2::new(-at.x, at.y.signum() * 2.0 - at.y);
    }
    let up = 1.0 - at.x.abs() - at.y.abs();
    if up < 0.0 {
        at = turned(at);
    }
    Vec3::new(at.x, up, at.y).normalize()
}

/// Where a direction is on the square, from -1 to 1. Its length does not count.
fn folded(way: Vec3) -> Vec2 {
    let way = way / way.abs().element_sum().max(f32::MIN_POSITIVE);
    let at = Vec2::new(way.x, way.z);
    if way.y < 0.0 { turned(at) } else { at }
}

/// The lower half of the octahedron is folded over the edges of the upper one.
fn turned(at: Vec2) -> Vec2 {
    (1.0 - Vec2::new(at.y, at.x).abs()) * Vec2::new(at.x.signum(), at.y.signum())
}

digest!(WallsState { far, share in LIGHT });

#[cfg(test)]
mod tests;
