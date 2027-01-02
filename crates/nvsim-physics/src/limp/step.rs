// SPDX-License-Identifier: GPL-3.0-only

//! One tick of a limp body.
//!
//! The way is that of position-based dynamics with small steps (the papers are named in `docs/design/bodies-that-fall.md`):
//! a tick is cut into steps, more of them the harder something hits. In each one every part goes where its speed takes it, then
//! every joint and every contact puts its parts back where they may be, and the speed is what became of the place.
//!
//! What a step begins with is put right without a speed: a way back gives one only out of the energy that others took from the
//! body in the same step ([`Taken`]). So nothing here makes a body faster, whatever its joints press against.
//!
//! The joints are gone over from the first to the last and back again in the opposite order, with the contacts after each way.
//! What one way alone leaves to put right depends on the order, and some bodies turned on and on by it, even where they touched
//! nothing. There and back the order cancels out.

mod contact;
mod joint;
mod now;

use std::sync::Arc;

use parry3d::math::{Rotation, Vector};

use self::contact::{Near, NearBall, area, keep_apart, near, pairs, touch, touch_again};
use self::joint::{Held, Way, both, calm_down, hold, limit};
use self::now::{Now, Taken, WHIRL, at_most, length};
use super::fallen::{Fallen, Part};
use super::limbs::{Limb, Limbs};
use super::touch::{Beside, Face};
use crate::rules::Rules;
use crate::solids::Solids;

/// Into how many steps a tick is cut: at least, and at most.
const STEPS: [f32; 2] = [5.0, 24.0];
/// Up to the most steps there are so many that nothing goes further than this in one: no ball towards what it is about to
/// touch, and no end of a joint against the other one. A joint gives way when a part is stopped, and the more so the faster it
/// was. So a hard hit is worked out finely, and whoever flies or only sinks down costs little.
const STRIDE: f32 = 0.5;
/// While the ends of a joint are further from each other than this, a step goes over the joints again, at most so many times.
/// It is what a hard hit takes, and nearly no other step needs it.
const OPEN: (f32, usize) = (0.25, 8);
/// How much of the speed with which two parts turn against each other a joint takes away in a second. It is the flesh around
/// the joint: without it a body falls like a chain.
const STIFF: f32 = 6.0;
/// The same for a body that has been held for longer than [`TIRED`] ticks, for each second that it lasts longer. Its parts also
/// lose their speed itself then.
const TIRES: f32 = 6.0;
const TIRED: u16 = 90;
/// A body is calm in a tick in which no part and no end of a part goes further than at this speed, in units a second.
const CALM: f32 = 8.0;
/// After so many ticks of calm it lies still.
const REST: u8 = 20;
/// So many of them are lost by a tick that is not calm. Whoever creeps down a hill now and then slips for a tick, and whoever
/// still falls has no calm tick at all.
const SLIP: u8 = 4;
/// Before so many ticks on the ground it does not. Whoever is tall and stands on both feet begins to fall slowly.
const SOON: u16 = 60;
/// After so many ticks more, twice [`CALM`] is calm enough, then three times, and so on. A hand that trembles under its body
/// ends by it, and somebody who slides down a hill, and nobody is stopped in the middle of a movement.
const LATER: f32 = 240.0;

/// Moves a body that has its parts by one tick. `solids` are those around its origin.
pub(super) fn step(
    fallen: &mut Fallen,
    limbs: &Limbs,
    rules: &Rules,
    seconds: f32,
    solids: &[Arc<Solids>],
) {
    let now = nows(fallen, limbs, rules);
    let (mut pieces, mut own) = (Vec::new(), Vec::new());
    let area = area(&now, limbs, rules, seconds);
    for solids in solids {
        solids.near_apart(fallen.origin, &area, fallen.off, [&mut pieces, &mut own]);
    }
    let others = pieces.iter().map(|piece| Near::of(piece, false));
    let pieces: Vec<_> = others
        .chain(own.iter().map(|piece| Near::of(piece, true)))
        .collect();
    let mut body = Body {
        near: near(&now, limbs, rules, seconds, &pieces),
        pairs: pairs(&now, limbs, rules, seconds),
        held: vec![Held::default(); limbs.joints.len()],
        balls: vec![Vector::ZERO; limbs.balls()],
        taken: Taken::default(),
        limbs,
        now,
    };
    let steps = steps(&body.now, limbs, rules, seconds, &body.near);
    let tired = f32::from(fallen.held.saturating_sub(TIRED)) * seconds * TIRES;
    let mut is_held = false;
    for _ in 0..steps {
        body.step(rules, seconds / f32::from(steps), tired);
        is_held |= body.near.iter().any(|ball| ball.outs().next().is_some());
    }

    // The way that a part went, and not its speed: one that is pressed against its joint has a little of that all the time, and
    // every step takes it back.
    let later = f32::from(fallen.held.saturating_sub(SOON)) / LATER;
    let still = CALM * (1.0 + later) * seconds;
    let is_calm = |((part, now), limb): ((&Part, &Now), &Limb)| {
        let turned = Rotation::from_array(part.turn).conjugate() * now.turn;
        let turned = Vector::new(turned.x, turned.y, turned.z) * 2.0;
        length(now.at - Vector::from_array(part.at)) < still && length(turned) * limb.reach < still
    };
    let mut parts = fallen.parts.iter().zip(&body.now).zip(&limbs.parts);
    let calm = parts.all(is_calm);
    fallen.calm = if is_held && fallen.held >= SOON && calm {
        fallen.calm.saturating_add(1)
    } else {
        fallen.calm.saturating_sub(SLIP)
    };
    for (part, now) in fallen.parts.iter_mut().zip(&body.now) {
        *part = Part {
            at: now.at.to_array(),
            turn: now.turn.normalize().to_array(),
            speed: now.speed.to_array(),
            spin: now.spin.to_array(),
        };
    }
    // Whoever slides over an edge falls as fast as at first.
    fallen.held = if is_held {
        fallen.held.saturating_add(1)
    } else {
        fallen.held.saturating_sub(8)
    };
    fallen.follow();
    if fallen.calm >= REST || fallen.is_lost() {
        fallen.rest();
    }
}

fn nows(fallen: &Fallen, limbs: &Limbs, rules: &Rules) -> Vec<Now> {
    let parts = fallen.parts.iter().zip(&limbs.parts);
    parts
        .map(|(part, limb)| Now::of(part, limb, rules))
        .collect()
}

/// A body in the middle of a tick, with all that it can touch.
struct Body<'a> {
    limbs: &'a Limbs,
    now: Vec<Now>,
    near: Vec<NearBall<'a>>,
    /// The parts that can come into each other.
    pairs: Vec<[usize; 2]>,
    held: Vec<Held>,
    /// The middles of all balls, each seen from the middle of its part, before the parts were bent in this step.
    balls: Vec<Vector>,
    taken: Taken,
}

impl Body<'_> {
    fn step(&mut self, rules: &Rules, step: f32, tired: f32) {
        self.go(rules, step, tired);
        self.there();
        for pair in &self.pairs {
            let (now, taken) = (&mut self.now, &mut self.taken);
            keep_apart(now, self.limbs, &self.balls, *pair, taken);
        }
        for ball in &mut self.near {
            let (now, taken) = (&mut self.now, &mut self.taken);
            touch(now, self.limbs, &self.balls, ball, step, taken);
        }
        self.back();
        self.touch_again(step);
        let (open, most) = OPEN;
        for _ in 0..most {
            if self.held.iter().all(|held| held.gap < open) {
                break;
            }
            self.there();
            self.touch_again(step);
            self.back();
            self.touch_again(step);
        }
        self.speeds(rules, step, tired);
    }

    /// Lets every part go where its speed takes it, and looks at the joints as they are then.
    fn go(&mut self, rules: &Rules, step: f32, tired: f32) {
        self.taken.next(rules.pull * step * step);
        let mut places = self.balls.iter_mut();
        for (now, limb) in self.now.iter_mut().zip(&self.limbs.parts) {
            now.go(limb, rules, step, tired);
            // The balls first: they say when this part has all of its places.
            for (ball, place) in limb.balls.iter().zip(places.by_ref()) {
                *place = now.axes * ball.at;
            }
        }
        for (joint, held) in self.limbs.joints.iter().zip(&mut self.held) {
            let [one, other] = joint.ends.map(|end| &self.now[end.part]);
            *held = held.next(joint, one, other);
        }
    }

    /// Goes over the joints from the first one to the last.
    fn there(&mut self) {
        for (joint, held) in self.limbs.joints.iter().zip(&mut self.held) {
            if let Some([one, other]) = both(&mut self.now, joint) {
                hold(one, other, held, &mut self.taken);
                limit(one, other, joint, held, &mut self.taken, Way::There);
            }
        }
    }

    /// And from the last one to the first.
    fn back(&mut self) {
        for (joint, held) in self.limbs.joints.iter().zip(&mut self.held).rev() {
            if let Some([one, other]) = both(&mut self.now, joint) {
                limit(one, other, joint, held, &mut self.taken, Way::Back);
                hold(one, other, held, &mut self.taken);
            }
        }
    }

    fn touch_again(&mut self, step: f32) {
        for ball in &mut self.near {
            let (now, taken) = (&mut self.now, &mut self.taken);
            touch_again(now, self.limbs, &self.balls, ball, step, taken);
        }
    }

    /// Makes the speeds of what became of the places.
    fn speeds(&mut self, rules: &Rules, step: f32, tired: f32) {
        for now in &mut self.now {
            now.end(step);
        }
        for ball in &self.near {
            // Flesh does not bounce.
            for out in ball.outs() {
                let part = &mut self.now[ball.part];
                let place = ball.place(self.limbs, &self.balls, out);
                let speed = part.speed_at(place).dot(out);
                if speed > 0.0 {
                    let arm = part.at(place, out);
                    part.kick(&arm, -speed / arm.gives);
                }
            }
        }
        let share = ((STIFF + tired) * step).min(1.0);
        for joint in &self.limbs.joints {
            if let Some([one, other]) = both(&mut self.now, joint) {
                calm_down(one, other, share);
            }
        }
        for now in &mut self.now {
            now.speed = at_most(now.speed, rules.fastest);
            now.spin = at_most(now.spin, WHIRL);
        }
    }
}

/// Whether anything still holds a body that lies still.
pub(super) fn is_held(
    fallen: &Fallen,
    limbs: &Limbs,
    rules: &Rules,
    solids: &[Arc<Solids>],
) -> bool {
    /// How much nearer something counts as touched.
    const CLOSE: f32 = 1.5;
    let now = nows(fallen, limbs, rules);
    let mut pieces = Vec::new();
    let area = area(&now, limbs, rules, 0.0);
    for solids in solids {
        solids.near(fallen.origin, &area, &mut pieces);
    }
    now.iter().zip(&limbs.parts).any(|(now, limb)| {
        limb.balls.iter().any(|ball| {
            let at = now.at + now.turn * ball.at;
            pieces.iter().any(|piece| {
                let face = Face::of(piece);
                let touch = Beside::of(piece, &face, at).touch(at, at, ball.radius + CLOSE);
                touch.is_some_and(|touch| touch.out.z > 0.1)
            })
        })
    })
}

/// Into how many steps the next tick is cut: by how fast something comes to what it reaches within the tick, and by how fast
/// the parts of a joint turn against each other.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a whole number between the two of `STEPS`"
)]
fn steps(now: &[Now], limbs: &Limbs, rules: &Rules, seconds: f32, near: &[NearBall<'_>]) -> u8 {
    let mut fastest = 0.0_f32;
    for near in near {
        let (now, ball) = (&now[near.part], limbs.parts[near.part].balls[near.ball]);
        let place = now.turn * ball.at;
        let speed = now.speed_at(place) - Vector::Z * (rules.pull * seconds);
        let way = length(speed) * seconds;
        for (beside, gap) in &near.beside {
            if *gap < way {
                fastest = fastest.max(beside.comes(speed));
            }
        }
    }
    for joint in &limbs.joints {
        let [one, other] = joint.ends.map(|end| &now[end.part]);
        let arms = joint.ends.map(|end| end.at.length_squared());
        let arm = arms[0].max(arms[1]).sqrt();
        fastest = fastest.max(length(one.spin - other.spin) * arm);
    }
    let [least, most] = STEPS;
    (fastest * seconds / STRIDE).ceil().clamp(least, most) as u8
}

#[cfg(test)]
mod tests {
    use parry3d::math::{Matrix, Pose};

    use super::super::limbs::Ball;
    use super::*;
    use crate::testing::World;

    /// A part with this one ball, at rest where it stands.
    fn limb(ball: Ball, reach: f32) -> Limb {
        Limb {
            bone: String::new(),
            rest: Pose::IDENTITY,
            middle: Vector::ZERO,
            light: 1.0,
            turns: Matrix::IDENTITY,
            balls: vec![ball],
            reach,
            friction: 1.0,
            slows: [0.0; 2],
        }
    }

    #[test]
    fn a_ball_near_the_ground_holds_the_body_and_one_high_above_it_does_not() {
        // Flat ground at the height 0. The origin of the body is at (100, 100, 0) and its one part
        // at (0, -10, 2) from it, with one ball of 0.5 at (0, 0, -1) in the part, so the ball is at
        // (0, -10, 1): 1 above the ground, within the 1.5 by which something counts as touched, and
        // the ground holds the body up. Taken away instead of added, the ball would be at
        // (0, -10, 3), too high above the ground to touch it.
        let world = World::flat(&[]);
        let solids = world.solids([100.0, 100.0, 0.0]);
        let fallen = |height| Fallen {
            origin: [100.0, 100.0, 0.0],
            parts: vec![Part {
                at: [0.0, -10.0, height],
                turn: [0.0, 0.0, 0.0, 1.0],
                speed: [0.0; 3],
                spin: [0.0; 3],
            }],
            ..Fallen::default()
        };
        let limbs = Limbs {
            parts: vec![limb(
                Ball {
                    at: Vector::new(0.0, 0.0, -1.0),
                    radius: 0.5,
                },
                1.5,
            )],
            joints: Vec::new(),
            apart: Vec::new(),
            starts: vec![0],
            weight: 1.0,
            tips: Vector::ZERO,
            sunk: 0.0,
        };
        let is_held = |height| is_held(&fallen(height), &limbs, &Rules::default(), &solids);
        assert!(is_held(2.0));
        // The ball is at the height 4, and nothing is within its reach.
        assert!(!is_held(5.0));
    }
}
