// SPDX-License-Identifier: GPL-3.0-only

//! What a limp body touches: the world, and itself.

use parry3d::bounding_volume::{Aabb, BoundingVolume as _};
use parry3d::math::Vector;

use super::now::{Now, Taken, length};
use crate::limp::limbs::{Limb, Limbs};
use crate::limp::touch::{Beside, Face, Touch};
use crate::rules::Rules;
use crate::solids::Piece;

/// How fast something comes out of what it is in, in units a second. A part that begins in a wall is not shot out of it.
const COMES_OUT: f32 = 120.0;
/// Further than this from its way a part can be put by its joints and contacts within a tick.
const ASIDE: f32 = 6.0;
/// How far below the ground something is looked for and brought up.
const BELOW: f32 = 64.0;
/// A ball in a corner touches so many things.
const CORNER: usize = 3;
/// What slides slower than this, in units a second, sticks: its friction is this many times as strong. So nobody creeps down a
/// slope on which a body can lie.
const STICKS: (f32, f32) = (30.0, 1.5);

/// The box around all that a body can touch within a tick.
pub(super) fn area(now: &[Now], limbs: &Limbs, rules: &Rules, seconds: f32) -> Aabb {
    let mut all = Aabb::new_invalid();
    for (now, limb) in now.iter().zip(&limbs.parts) {
        let reach = Vector::splat(limb.reach + way(now, limb, rules, seconds));
        all.merge(&Aabb::new(now.at - reach, now.at + reach));
    }
    all.maxs.z += BELOW;
    all
}

/// How far a part can come within a tick.
fn way(now: &Now, limb: &Limb, rules: &Rules, seconds: f32) -> f32 {
    let speed = length(now.speed) + length(now.spin) * limb.reach + rules.pull * seconds;
    speed.min(rules.fastest) * seconds + ASIDE
}

/// A piece near a body, with what is the same for all of its balls.
pub(super) struct Near<'a> {
    piece: &'a Piece<'a>,
    bounds: Aabb,
    face: Face,
    /// Whether it is one of what the body falls off.
    is_own: bool,
}

impl<'a> Near<'a> {
    pub(super) fn of(piece: &'a Piece<'a>, is_own: bool) -> Self {
        Self {
            bounds: piece.bounds(),
            face: Face::of(piece),
            piece,
            is_own,
        }
    }
}

/// A ball with the pieces that it can touch within a tick.
pub(super) struct NearBall<'a> {
    pub(super) part: usize,
    pub(super) ball: usize,
    /// Which one of all balls of the body it is.
    number: usize,
    /// Where it was when it was looked at.
    seen: Vector,
    /// How far it has come in this tick, all its ways together.
    path: f32,
    /// Each piece, and how far the ball has come when it can touch that one.
    pub(super) beside: Vec<(Beside<'a>, f32)>,
    /// What it touched on the first way through this step.
    touched: Touched,
}

impl NearBall<'_> {
    /// The ways out of all that it touches in this step.
    pub(super) fn outs(&self) -> impl Iterator<Item = Vector> + use<'_> {
        let planes = self.touched.planes.iter().take(self.touched.many);
        planes.map(|plane| plane.out)
    }

    /// The place of the ball that lies on something, seen from the middle of its part before that was bent.
    pub(super) fn place(&self, limbs: &Limbs, balls: &[Vector], out: Vector) -> Vector {
        balls[self.number] - out * limbs.parts[self.part].balls[self.ball].radius
    }
}

/// The planes on which a ball lies.
#[derive(Debug, Clone, Copy, Default)]
struct Touched {
    many: usize,
    planes: [Plane; CORNER],
}

/// Something flat that a ball touches in a step.
#[derive(Debug, Clone, Copy, Default)]
struct Plane {
    /// The way out of it.
    out: Vector,
    /// How far along its way out the middle of the ball has to be.
    far: f32,
    /// How far it has brought the ball out in this step.
    lifted: f32,
    /// How far its friction has brought the ball back in this step.
    held: f32,
}

/// The balls that have something near them.
pub(super) fn near<'a>(
    now: &[Now],
    limbs: &Limbs,
    rules: &Rules,
    seconds: f32,
    pieces: &'a [Near<'a>],
) -> Vec<NearBall<'a>> {
    let mut all = Vec::new();
    for (part, (now, limb)) in now.iter().zip(&limbs.parts).enumerate() {
        let way = way(now, limb, rules, seconds);
        let reach = Vector::splat(limb.reach + way);
        let mut here = Aabb::new(now.at - reach, now.at + reach);
        here.maxs.z += BELOW;
        let here: Vec<_> = pieces
            .iter()
            .filter(|near| near.bounds.intersects(&here))
            .collect();
        if here.is_empty() {
            continue;
        }
        for (ball, own) in limb.balls.iter().enumerate() {
            let at = now.at + now.turn * own.at;
            let reach = Vector::splat(own.radius + way);
            let around = Aabb::new(at - reach, at + reach);
            let mut below = around;
            below.maxs.z += BELOW;
            let beside: Vec<_> = here
                .iter()
                .filter(|near| {
                    let is_ground = near.piece.is_ground();
                    let area = if is_ground { &below } else { &around };
                    near.bounds.intersects(area)
                })
                .map(|near| {
                    let beside = Beside::of(near.piece, &near.face, at);
                    let beside = if near.is_own {
                        beside.holds_only()
                    } else {
                        beside
                    };
                    (beside, beside.gap(at, own.radius))
                })
                .collect();
            if !beside.is_empty() {
                all.push(NearBall {
                    part,
                    ball,
                    beside,
                    number: limbs.starts[part] + ball,
                    seen: at,
                    path: 0.0,
                    touched: Touched::default(),
                });
            }
        }
    }
    all
}

/// Puts a ball back out of what it is in, and notes on which planes it lies.
pub(super) fn touch(
    now: &mut [Now],
    limbs: &Limbs,
    balls: &[Vector],
    near: &mut NearBall<'_>,
    step: f32,
    taken: &mut Taken,
) {
    let limb = &limbs.parts[near.part];
    let radius = limb.balls[near.ball].radius;
    let own = balls[near.number];
    let now = &mut now[near.part];
    near.touched.many = 0;
    while near.touched.many < CORNER {
        let at = now.at + now.bends(own);
        near.path += length(at - near.seen);
        near.seen = at;
        let from = now.from + own - now.came.cross(own);
        let mut deepest: Option<Touch> = None;
        for (beside, free) in &mut near.beside {
            if *free > near.path {
                continue;
            }
            *free = near.path + beside.gap(at, radius);
            if let Some(touch) = beside.touch(at, from, radius)
                && deepest.is_none_or(|most| touch.deep > most.deep)
            {
                deepest = Some(touch);
            }
        }
        let Some(Touch { deep, out }) = deepest else {
            return;
        };
        let mut plane = Plane {
            out,
            far: at.dot(out) + deep,
            ..Plane::default()
        };
        lift(now, (own, radius), &mut plane, deep, step, taken);
        grip(now, limb, (own, radius), &mut plane, step, taken);
        near.touched.planes[near.touched.many] = plane;
        near.touched.many += 1;
        if near.beside.len() == 1 {
            return;
        }
    }
}

/// The same once more, after the joints: out of the planes that are known already.
pub(super) fn touch_again(
    now: &mut [Now],
    limbs: &Limbs,
    balls: &[Vector],
    near: &mut NearBall<'_>,
    step: f32,
    taken: &mut Taken,
) {
    let limb = &limbs.parts[near.part];
    let radius = limb.balls[near.ball].radius;
    let own = balls[near.number];
    let now = &mut now[near.part];
    for plane in &mut near.touched.planes[..near.touched.many] {
        let deep = plane.far - (now.at + now.bends(own)).dot(plane.out);
        if deep > 0.0 {
            lift(now, (own, radius), plane, deep, step, taken);
        }
        grip(now, limb, (own, radius), plane, step, taken);
    }
}

/// Moves a part so that one of its balls comes out of something.
fn lift(
    now: &mut Now,
    (own, radius): (Vector, f32),
    plane: &mut Plane,
    deep: f32,
    step: f32,
    taken: &mut Taken,
) {
    let out = plane.out;
    let spot = now.bends(own);
    // It comes back all of its way in this step, and slowly out of where it was before.
    let went = now.at + spot - now.from - own + now.came.cross(own);
    let deep = deep.min((-went.dot(out)).max(0.0) + COMES_OUT * step);
    let arm = now.at(spot - out * radius, out);
    let counts = taken.counts(-now.went(&arm), deep, arm.gives);
    now.push(&arm, deep / arm.gives, counts / arm.gives);
    taken.lifts((deep - counts) / arm.gives * out.z);
    plane.lifted += deep;
}

/// Holds a ball where it was when the step began. The friction is at most its part of what the ground pushed in this step, and
/// never more than it takes to stand.
fn grip(
    now: &mut Now,
    limb: &Limb,
    (own, radius): (Vector, f32),
    plane: &mut Plane,
    step: f32,
    taken: &mut Taken,
) {
    let out = plane.out;
    let spot = now.bends(own) - out * radius;
    let slid = now.at - now.from + (now.came + now.bent).cross(spot);
    let slid = slid - out * slid.dot(out);
    let length = length(slid);
    let (slow, sticks) = STICKS;
    let friction = limb.friction * if length < slow * step { sticks } else { 1.0 };
    let by = length.min(friction * plane.lifted - plane.held);
    if length > 1e-7 && by > 0.0 {
        let arm = now.at(spot, slid / length);
        let counts = taken.counts(now.went(&arm), by, arm.gives);
        now.push(&arm, -by / arm.gives, -counts / arm.gives);
        taken.lifts(-(by - counts) / arm.gives * arm.way.z);
        plane.held += by;
    }
}

/// The pairs of parts that can come into each other within a tick.
pub(super) fn pairs(now: &[Now], limbs: &Limbs, rules: &Rules, seconds: f32) -> Vec<[usize; 2]> {
    let can_meet = |[one, other]: &&[usize; 2]| {
        let reach = |at: usize| {
            limbs.parts[at].reach + way(&now[at], &limbs.parts[at], rules, seconds).min(12.0)
        };
        let reach = reach(*one) + reach(*other);
        now[*one].at.distance_squared(now[*other].at) < reach * reach
    };
    limbs.apart.iter().filter(can_meet).copied().collect()
}

/// Puts two parts beside each other that are in each other: where their balls are the deepest.
pub(super) fn keep_apart(
    now: &mut [Now],
    limbs: &Limbs,
    balls: &[Vector],
    pair: [usize; 2],
    taken: &mut Taken,
) {
    let [first, second] = pair.map(|part| &limbs.parts[part]);
    let Ok([one, other]) = now.get_disjoint_mut(pair) else {
        return;
    };
    let reach = first.reach + second.reach;
    if one.at.distance_squared(other.at) >= reach * reach {
        return;
    }
    let own = pair.map(|part| &balls[limbs.starts[part]..]);
    let mut deepest: Option<(f32, Vector, Vector, Vector)> = None;
    for (ball, &place) in first.balls.iter().zip(own[0]) {
        let at = one.at + place;
        // Most balls are far from all of the other part.
        let reach = ball.radius + second.reach;
        if at.distance_squared(other.at) >= reach * reach {
            continue;
        }
        for (to, &to_place) in second.balls.iter().zip(own[1]) {
            let way = at - other.at - to_place;
            let kept = ball.radius + to.radius;
            let square = way.length_squared();
            if square < kept * kept && square > 1e-6 {
                let length = square.sqrt();
                let deep = kept - length;
                if deepest.is_none_or(|(most, ..)| deep > most) {
                    let out = way / length;
                    let places = (place - out * ball.radius, to_place + out * to.radius);
                    deepest = Some((deep, out, places.0, places.1));
                }
            }
        }
    }
    if let Some((deep, out, first, second)) = deepest {
        // It is flesh: it gives way a little each step, and so two parts never fight with a wall over a place.
        const SOFT: f32 = 0.1;
        let (first, second) = (one.at(first, out), other.at(second, out));
        let gives = first.gives + second.gives;
        let own = other.went(&second) - one.went(&first);
        let counts = taken.counts(own, deep * SOFT, gives) / gives;
        let by = deep * SOFT / gives;
        one.push(&first, by, counts);
        other.push(&second, -by, -counts);
    }
}
