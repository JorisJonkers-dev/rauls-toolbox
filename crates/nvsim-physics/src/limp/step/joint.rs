// SPDX-License-Identifier: GPL-3.0-only

//! What holds two parts of a limp body together, and how far they turn against each other.

use parry3d::math::{Matrix, Rotation, Vector};

use super::now::{Now, Taken, length};
use crate::limp::limbs::{Joint, Limits, cone_of, hinge, plane_of, twist_of};

/// A joint within one step.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Held {
    /// Its two ends, each seen from the middle of its part, before the parts were bent.
    places: [Vector; 2],
    /// How hard a push it takes to move these ends against each other.
    hard: Matrix,
    /// How far its parts can turn before any limit has to be looked at.
    free: Free,
    /// How far its ends were from each other when they were last brought together.
    pub(super) gap: f32,
}

impl Held {
    /// The joint at the beginning of the next step.
    pub(super) fn next(mut self, joint: &Joint, one: &Now, other: &Now) -> Self {
        let [first, second] = &joint.ends;
        self.places = [one.axes * first.at, other.axes * second.at];
        self.hard = (one.gives_at(self.places[0]) + other.gives_at(self.places[1])).inverse();
        self.free.next(one, other);
        self
    }
}

/// The two parts of a joint.
pub(super) fn both<'a>(now: &'a mut [Now], joint: &Joint) -> Option<[&'a mut Now; 2]> {
    now.get_disjoint_mut(joint.ends.map(|end| end.part)).ok()
}

/// Brings the two ends of a joint to one place.
pub(super) fn hold(one: &mut Now, other: &mut Now, held: &mut Held, taken: &mut Taken) {
    let [first, second] = held.places;
    let off = one.at + one.bends(first) - other.at - other.bends(second);
    held.gap = length(off);
    let push = held.hard * off;
    // The ends went apart by this much in this step. The rest was there before.
    let own = one.went_at(first) - other.went_at(second);
    let counts = held.hard * own;
    let (rest, rest_push) = (off - own, push - counts);
    let share = taken.share(own.dot(counts) / 2.0, rest.dot(rest_push) / 2.0);
    let counts = counts + rest_push * share;
    one.shove(first, -push, -counts);
    other.shove(second, push, counts);
}

/// Turns two parts against each other about an axis: the second one by the angle forward. They turn about their joint, so
/// that its ends stay together. Says whether it did.
fn turn_back(
    [one, other]: [&mut Now; 2],
    held: &Held,
    about: Vector,
    by: f32,
    taken: &mut Taken,
) -> bool {
    /// The most at once. What is left comes in the next step.
    const MOST: f32 = 0.3;
    /// A shorter axis has no direction.
    const SHORT: f32 = 1e-6;
    let long = length(about);
    if by == 0.0 || long < SHORT {
        return false;
    }
    let about = about * (by.signum() / long);
    let by = by.abs().min(MOST);
    let (first, second) = (one.turns * about, other.turns * about);
    // A turn of the strength 1 would take the ends apart by this, and this push at the joint keeps them together.
    let parts = -first.cross(held.places[0]) - second.cross(held.places[1]);
    let push = held.hard * parts;
    let alone = about.dot(first + second);
    let gives = alone - parts.dot(push);
    if gives <= alone * 1e-3 {
        return false;
    }
    let apart = one.went_at(held.places[0]) - other.went_at(held.places[1]);
    let own = push.dot(apart) + about.dot(one.turning() - other.turning());
    let counts = taken.counts(own, by, gives) / gives;
    let by = by / gives;
    one.shove(held.places[0], push * -by, push * -counts);
    other.shove(held.places[1], push * by, push * counts);
    one.bend(first, -by, -counts);
    other.bend(second, by, counts);
    true
}

/// How far a joint is from its limits, so that it is only looked at again when its parts have turned that far.
#[derive(Debug, Clone, Copy, Default)]
struct Free {
    /// How the second part was turned, seen from the first one, when the joint was looked at.
    turn: Rotation,
    /// By which angle that can change until something can be beyond its limit.
    room: f32,
    /// What is left of it in this step, as the square of the angle by which the two may be bent against each other.
    left: f32,
}

impl Free {
    /// When a part turns by an angle, the lean changes by that at most, and the twist by not more than twice that as long as
    /// the two lines do not lean by more than 120 degrees. A third of the way to the nearest limit is taken for both. `far` is
    /// its sine, which is less than the angle.
    fn looked_at(&mut self, one: &Now, other: &Now, far: f32) {
        // In the middle of a step the parts are bent already, so that much is taken off.
        let bent = length(other.bent - one.bent);
        self.turn = one.turn.conjugate() * other.turn;
        self.room = far / 3.0 - bent;
        self.left = self.room * self.room.max(0.0);
    }

    /// Works out what is left of it at the beginning of a step.
    fn next(&mut self, one: &Now, other: &Now) {
        /// What the last digits of a turn can be off.
        const DIGITS: f32 = 1e-6;
        self.left = 0.0;
        if self.room > 0.0 {
            let same = self.turn.dot(one.turn.conjugate() * other.turn);
            // The angle is at most this much more than twice the sine of its half, as long as it is less than 1.
            let turned = 2.1 * (1.0 - same * same + DIGITS).max(0.0).sqrt();
            let left = (self.room - turned).max(0.0);
            self.left = left * left;
        }
    }

    fn holds(&self, one: &Now, other: &Now) -> bool {
        (other.bent - one.bent).length_squared() < self.left
    }
}

/// In which direction the joints are gone over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Way {
    There,
    Back,
}

/// Brings a joint back between its limits. On the way back its limits come in the opposite order too.
pub(super) fn limit(
    one: &mut Now,
    other: &mut Now,
    joint: &Joint,
    held: &mut Held,
    taken: &mut Taken,
    way: Way,
) {
    let mut order = [0, 1, 2];
    if way == Way::Back {
        order.reverse();
    }
    let seen = |one: &Now, other: &Now| [one.seen(&joint.ends[0]), other.seen(&joint.ends[1])];
    match &joint.limits {
        Limits::Free => {}
        Limits::Hinge(range) => {
            for what in order {
                let [first, second] = seen(one, other);
                match (what, range) {
                    // Both lines have to be one.
                    (0, _) => {
                        let off = second.along.cross(first.along);
                        turn_back([one, other], held, off, length(off), taken);
                    }
                    (1, Some(range)) => {
                        let beyond = range.beyond(hinge(&first, &second));
                        turn_back([one, other], held, first.along, beyond, taken);
                    }
                    _ => {}
                }
            }
        }
        Limits::Ragdoll { cone, plane, twist } => {
            if held.free.holds(one, other) {
                return;
            }
            // Most joints are within all three, and then nothing of it has to be worked out again.
            let mut lines = seen(one, other);
            let mut far = f32::MAX;
            for what in order {
                let [first, second] = &lines;
                // The last one says how much of an angle the parts have to turn for it.
                let (range, at, about, share) = match what {
                    0 => {
                        // The twist is about the line in the middle of both. The more they lean, the less it takes.
                        let about = first.along + second.along;
                        (twist, twist_of(first, second), about, length(about) / 2.0)
                    }
                    1 => {
                        let leans = cone_of(first, second);
                        if leans.x < -0.5 {
                            far = 0.0;
                        }
                        (cone, leans, first.along.cross(second.along), 1.0)
                    }
                    _ => {
                        let about = second.across.cross(first.along);
                        (plane, plane_of(first, second), about, 1.0)
                    }
                };
                let by = -range.beyond(at) * share;
                if turn_back([one, other], held, about, by, taken) {
                    lines = seen(one, other);
                    far = 0.0;
                } else {
                    far = far.min(range.within(at));
                }
            }
            held.free.looked_at(one, other, far);
        }
    }
}

/// Takes away some of the speed with which two parts turn against each other.
pub(super) fn calm_down(one: &mut Now, other: &mut Now, share: f32) {
    let against = other.spin - one.spin;
    let (first, second) = (one.turns * against, other.turns * against);
    let gives = against.dot(first + second);
    if gives > 1e-9 {
        let push = against.length_squared() * share / gives;
        one.spin += first * push;
        other.spin -= second * push;
    }
}

#[cfg(test)]
mod tests;
