// SPDX-License-Identifier: GPL-3.0-only

//! What is left out changes nothing.

use nvdata_testkit::rng::Rng;
use nvsim_testkit::{UPRIGHT, limbs};

use parry3d::math::Matrix;

use super::super::now::turned;
use super::*;
use crate::limp::Limbs;
use crate::limp::fallen::Part;
use crate::rules::Rules;

fn number(rng: &mut Rng, most: f32) -> f32 {
    let step = u16::try_from(rng.below(2001)).unwrap();
    (f32::from(step) / 1000.0 - 1.0) * most
}

fn angle(rng: &mut Rng, most: f32) -> Vector {
    Vector::from_array([(); 3].map(|()| number(rng, most)))
}

fn turn(rng: &mut Rng, most: f32) -> Rotation {
    let Vector { x, y, z } = angle(rng, most);
    Rotation::from_xyzw(x, y, z, 1.0).normalize()
}

/// How far the joint is out of its limits.
fn beyond(one: &Now, other: &Now, joint: &Joint) -> f32 {
    let [first, second] = [one.seen(&joint.ends[0]), other.seen(&joint.ends[1])];
    let Limits::Ragdoll { cone, plane, twist } = &joint.limits else {
        return 0.0;
    };
    let all = [
        cone.beyond(cone_of(&first, &second)),
        plane.beyond(plane_of(&first, &second)),
        twist.beyond(twist_of(&first, &second)),
    ];
    all.map(f32::abs).into_iter().fold(0.0, f32::max)
}

/// Begins a step in which the part is turned by so much.
fn next(now: &mut Now, by: Vector) {
    now.turn = turned(turned(now.turn, now.bent), by);
    now.bent = Vector::ZERO;
    now.axes = Matrix::from_quat(now.turn);
}

/// A joint that was looked at is left alone only while it is within its limits.
#[test]
fn a_joint_that_is_left_alone_is_within_its_limits() {
    let mut rng = Rng::new(733);
    let limbs = Limbs::of(&limbs(&UPRIGHT), 1.0).unwrap();
    let part = Part {
        at: [0.0; 3],
        turn: [0.0, 0.0, 0.0, 1.0],
        speed: [0.0; 3],
        spin: [0.0; 3],
    };
    let mut left_alone = 0;
    for _ in 0..400 {
        for joint in &limbs.joints {
            let all = turn(&mut rng, 1.0);
            let [mut one, mut other] = joint.ends.map(|end| {
                let limb = &limbs.parts[end.part];
                let mut now = Now::of(&part, limb, &Rules::default());
                now.turn = all * turn(&mut rng, 0.3) * limb.rest.rotation;
                now.turns = limb.turns;
                next(&mut now, Vector::ZERO);
                now
            });
            let mut held = Held::default();
            let mut taken = Taken::default();
            limit(
                &mut one,
                &mut other,
                joint,
                &mut held,
                &mut taken,
                Way::There,
            );
            for _ in 0..12 {
                next(&mut one, angle(&mut rng, 0.04));
                next(&mut other, angle(&mut rng, 0.04));
                held.free.next(&one, &other);
                for _ in 0..3 {
                    if held.free.holds(&one, &other) {
                        left_alone += 1;
                        let beyond = beyond(&one, &other, joint);
                        assert!(beyond < 1e-3, "{beyond}: {joint:?}");
                    }
                    other.bent += angle(&mut rng, 0.02);
                }
            }
        }
    }
    assert!(left_alone > 1000, "{left_alone}");
}
