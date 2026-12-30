// SPDX-License-Identifier: GPL-3.0-only

//! Where a part of a limp body is within one step, and what a push does to it.

use parry3d::math::{Matrix, Rotation, Vector};

use crate::limp::fallen::Part;
use crate::limp::limbs::{End, Limb, Seen};
use crate::rules::Rules;

/// How fast a part turns at most, in radians in a second.
pub(super) const WHIRL: f32 = 40.0;

/// Where a part is in the middle of a tick.
///
/// Within a step it only turns by a little. So that is a vector which the joints and the contacts add to, and it goes into
/// [`turn`](Self::turn) at the end of the step.
#[derive(Debug, Clone, Copy)]
pub(super) struct Now {
    pub(super) at: Vector,
    pub(super) turn: Rotation,
    pub(super) speed: Vector,
    pub(super) spin: Vector,
    /// Where it was when the step began.
    pub(super) from: Vector,
    /// How it turned in this step before anything was put right.
    pub(super) came: Vector,
    /// By how much it was turned in this step to put it right, about the axes of the world.
    pub(super) bent: Vector,
    /// How much of its way in this step put right what earlier steps had left, and gives it no speed.
    pub(super) shoved: Vector,
    /// The same of what it was bent.
    pub(super) tilted: Vector,
    /// The turn as a matrix, without what it was bent.
    pub(super) axes: Matrix,
    /// How easily it turns, about the axes of the world.
    pub(super) turns: Matrix,
    pub(super) light: f32,
}

impl Now {
    pub(super) fn of(part: &Part, limb: &Limb, rules: &Rules) -> Self {
        let at = Vector::from_array(part.at);
        Self {
            at,
            turn: Rotation::from_array(part.turn).normalize(),
            speed: at_most(Vector::from_array(part.speed), rules.fastest),
            spin: at_most(Vector::from_array(part.spin), WHIRL),
            from: at,
            came: Vector::ZERO,
            bent: Vector::ZERO,
            shoved: Vector::ZERO,
            tilted: Vector::ZERO,
            axes: Matrix::IDENTITY,
            turns: Matrix::ZERO,
            light: limb.light,
        }
    }

    /// Lets it go where its speed takes it.
    pub(super) fn go(&mut self, limb: &Limb, rules: &Rules, step: f32, tired: f32) {
        let [slows, slows_turning] = limb.slows;
        let left = |slows: f32| (1.0 - (slows + tired * 0.5) * step).max(0.0);
        self.speed = (self.speed - Vector::Z * (rules.pull * step)) * left(slows);
        self.spin *= left(slows_turning);
        self.from = self.at;
        self.at += self.speed * step;
        self.came = self.spin * step;
        self.bent = Vector::ZERO;
        self.shoved = Vector::ZERO;
        self.tilted = Vector::ZERO;
        self.turn = turned(self.turn, self.came);
        self.axes = Matrix::from_quat(self.turn);
        self.turns = self.axes * limb.turns * self.axes.transpose();
    }

    /// Where something is now that was here, seen from the middle, before the part was bent.
    pub(super) fn bends(&self, place: Vector) -> Vector {
        place + self.bent.cross(place)
    }

    /// What a push does at a place that is seen from its middle, when it goes this way.
    pub(super) fn at(&self, place: Vector, way: Vector) -> Arm {
        let about = place.cross(way);
        let turns = self.turns * about;
        Arm {
            way,
            about,
            turns,
            gives: self.light * way.length_squared() + about.dot(turns),
        }
    }

    /// How far it went in this step in the way of a push, as far as its speed goes.
    pub(super) fn went(&self, arm: &Arm) -> f32 {
        (self.at - self.from - self.shoved).dot(arm.way) + self.turning().dot(arm.about)
    }

    /// How far it turned in this step, as far as its spin goes.
    pub(super) fn turning(&self) -> Vector {
        self.came + self.bent - self.tilted
    }

    /// How far a place of it went in this step, as far as its speed goes.
    pub(super) fn went_at(&self, place: Vector) -> Vector {
        self.at - self.from - self.shoved + self.turning().cross(place)
    }

    /// Moves it by a push at a place and a turn, of which so much counts for its speed.
    pub(super) fn shove(&mut self, place: Vector, push: Vector, counts: Vector) {
        let free = push - counts;
        self.at += push * self.light;
        self.shoved += free * self.light;
        self.bent += self.turns * place.cross(push);
        self.tilted += self.turns * place.cross(free);
    }

    /// How a place of it gives way to a push there.
    pub(super) fn gives_at(&self, place: Vector) -> Matrix {
        // The cross product with the place, as a matrix.
        let across = Matrix::from_cols(
            Vector::new(0.0, place.z, -place.y),
            Vector::new(-place.z, 0.0, place.x),
            Vector::new(place.y, -place.x, 0.0),
        );
        let turns = across * self.turns * across.transpose();
        turns + Matrix::from_diagonal(Vector::splat(self.light))
    }

    /// Ends the step. Its speeds are the way that it went, as far as that counts.
    pub(super) fn end(&mut self, step: f32) {
        self.speed = (self.at - self.from - self.shoved) / step;
        // The spin goes along with what bends the part. A part that is easier to turn about another of its lines would have
        // another energy otherwise.
        let spin = self.spin + (self.bent - self.tilted) / step;
        let more = self.bent.cross(spin);
        self.spin = spin + more + self.bent.cross(more) * 0.5;
        self.turn = turned(self.turn, self.bent);
    }

    /// Moves it by a push of this strength, of which so much counts for its speed.
    pub(super) fn push(&mut self, arm: &Arm, by: f32, counts: f32) {
        self.at += arm.way * (self.light * by);
        self.shoved += arm.way * (self.light * (by - counts));
        self.bend(arm.turns, by, counts);
    }

    /// Turns it by this, so strong, of which so much counts for its spin.
    pub(super) fn bend(&mut self, turns: Vector, by: f32, counts: f32) {
        self.bent += turns * by;
        self.tilted += turns * (by - counts);
    }

    /// The directions of an end of a joint, with the axes of the world.
    pub(super) fn seen(&self, end: &End) -> Seen {
        Seen {
            along: self.bends(self.axes * end.along),
            across: self.bends(self.axes * end.across),
        }
    }

    /// How fast a place of it is, seen from its middle.
    pub(super) fn speed_at(&self, place: Vector) -> Vector {
        self.speed + self.spin.cross(place)
    }

    pub(super) fn kick(&mut self, arm: &Arm, by: f32) {
        self.speed += arm.way * (self.light * by);
        self.spin += arm.turns * by;
    }
}

/// A push of the strength 1.
pub(super) struct Arm {
    /// Where it goes. It need not be of the length 1: then a push of the strength 1 is as strong as this is long.
    pub(super) way: Vector,
    /// The axis about which it turns the part.
    pub(super) about: Vector,
    /// By how much it turns the part.
    pub(super) turns: Vector,
    /// How easily the part gives way to it.
    pub(super) gives: f32,
}

/// What the joints and contacts have taken from the movement of a body in one step, and not given back yet.
///
/// One round does not put everything right. What it leaves over is put right in the next step, but it is no way that a part
/// went: as a speed it would be a push from nowhere. A folded body that presses all its joints at once was flung up by that, and
/// the more so the finer a tick was cut, because the same way in a shorter step is a higher speed. So a way back counts for the
/// speed only as far as it takes energy from the body, or gives back what others took in the same step.
#[derive(Debug, Default)]
pub(super) struct Taken {
    /// Below zero when the body was lifted for more than that. What it owes goes on to the next step.
    has: f32,
    /// What it costs to lift one kilogram by one unit.
    pull: f32,
}

impl Taken {
    /// Begins the next step. What the body has not got back by now is lost, as in every impact.
    pub(super) fn next(&mut self, pull: f32) {
        self.has = self.has.min(0.0);
        self.pull = pull;
    }

    /// Something was put right without a speed, and that lifted so many kilograms by one unit. Height is energy too.
    pub(super) fn lifts(&mut self, weight: f32) {
        self.has -= self.pull * weight;
    }

    /// How much of a way back counts for the speed. The parts went `own` the other way in this step, `all` is the way back, and
    /// `gives` is how easily they give way.
    pub(super) fn counts(&mut self, own: f32, all: f32, gives: f32) -> f32 {
        let costs = |way: f32| way * (way - 2.0 * own) / (2.0 * gives);
        let counts = if costs(all) <= self.has {
            all
        } else {
            let more = own * own + 2.0 * gives * self.has;
            (own + more.max(0.0).sqrt()).clamp(0.0, all)
        };
        self.has -= costs(counts);
        counts
    }

    /// The same for a way back that has two parts: to undo what the ends of a joint went apart in this step takes `took` from
    /// the body, and the rest of the way would give it `wants`. Says how much of that rest counts.
    pub(super) fn share(&mut self, took: f32, wants: f32) -> f32 {
        self.has += took.max(0.0);
        let share = if wants <= self.has.max(0.0) {
            1.0
        } else {
            (self.has.max(0.0) / wants).sqrt()
        };
        self.has -= wants * share * share;
        share
    }
}

/// The same turn, turned on by an angle about an axis of the world.
pub(super) fn turned(turn: Rotation, by: Vector) -> Rotation {
    /// Up to this square of the length one step of Newton's way to the root is enough.
    const NEAR: f32 = 1.05;
    let more = Rotation::from_xyzw(by.x, by.y, by.z, 0.0) * turn;
    let turn = turn + more * 0.5;
    let square = turn.length_squared();
    let shorter = if square < NEAR {
        1.5 - 0.5 * square
    } else {
        1.0 / square.sqrt()
    };
    turn * shorter
}

/// How long a vector is. The root of the standard library is right to the last bit on every system, and it is one instruction.
pub(super) fn length(v: Vector) -> f32 {
    v.length_squared().sqrt()
}

/// The same vector, or a shorter one that is as long as it may be.
pub(super) fn at_most(v: Vector, most: f32) -> Vector {
    let square = v.length_squared();
    if square > most * most {
        v * (most / square.sqrt())
    } else {
        v
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::rng::Rng;

    use super::*;

    /// What counts never gives more than was taken, and it is all of the way when that is enough. What a body owes for its height
    /// it pays with what is taken next.
    #[test]
    fn what_counts_gives_no_more_than_was_taken() {
        let mut rng = Rng::new(11);
        let mut number =
            |most: f32| f32::from(u16::try_from(rng.below(2001)).unwrap()) / 2000.0 * most;
        let mut taken = Taken::default();
        for _ in 0..2000 {
            let (own, all, gives) = (number(4.0) - 2.0, number(2.0), number(3.0) + 0.01);
            let before = taken.has;
            let counts = taken.counts(own, all, gives);
            assert!((0.0..=all).contains(&counts), "{counts} of {all}");
            let costs = ((own - counts) * (own - counts) - own * own) / (2.0 * gives);
            assert!(costs <= before.max(0.0) + 1e-3, "{costs} of {before}");
            assert!((taken.has - (before - costs)).abs() < 1e-3);
            // Now and then two of them share what was taken, and now and then the body was lifted in between.
            if number(1.0) < 0.7 {
                taken.next(2.0);
            }
            if number(1.0) < 0.3 {
                taken.lifts(number(0.5));
            }
        }
        let has = |has| Taken { has, pull: 1.0 };
        assert!((has(3.0).share(2.0, 5.0) - 1.0).abs() < 1e-6);
        assert!((has(0.0).share(2.0, 8.0) - 0.5).abs() < 1e-6);
        // Nothing to give is no fault, not even for one who owes.
        assert!((has(-1.0).share(0.0, 0.0) - 1.0).abs() < 1e-6);
        assert!(has(-1.0).share(0.5, 1.0).abs() < 1e-6);
    }

    /// However far something is turned at once, a turn stays one.
    #[test]
    fn a_turn_keeps_its_length() {
        let mut rng = Rng::new(7);
        let mut now = Rotation::IDENTITY;
        for at in 0..2000 {
            let most = if at % 9 == 0 { 40.0 } else { 0.3 };
            let by = [(); 3].map(|()| {
                let step = u16::try_from(rng.below(2001)).unwrap();
                (f32::from(step) / 1000.0 - 1.0) * most
            });
            now = turned(now, Vector::from_array(by));
            assert!((now.length_squared() - 1.0).abs() < 5e-3, "{now}");
        }
    }
}
