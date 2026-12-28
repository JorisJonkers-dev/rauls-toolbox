// SPDX-License-Identifier: GPL-3.0-only

//! A made-up robot: eight heavy legs around one light body. A solver that goes over the joints in one direction only shakes it
//! until it flies.

use std::f32::consts::FRAC_PI_4;

use nvdata_nif::joints::{BoneBody, BoneEnd, BoneJoint, JointedBones, Turns};
use nvdata_nif::model::Transform;
use nvdata_nif::solid::{Filter, Form, JointKind, Material, SolidShape};

use super::*;

const LEGS: usize = 8;

fn body(mass: f32, middle: Vector, form: Form) -> BoneBody {
    let at = |translation: Vector| Transform {
        translation: translation.to_array(),
        ..Transform::default()
    };
    BoneBody {
        bone: format!("Made Part {middle}"),
        place: at(middle),
        filter: Filter::default(),
        mass,
        middle: middle.to_array(),
        slows: [0.0; 2],
        friction: 0.6,
        bounce: 0.0,
        shapes: vec![SolidShape {
            place: at(middle),
            material: Material::default(),
            filter: None,
            form,
        }],
    }
}

/// A bone of a leg, from one place to another one.
fn leg(from: Vector, to: Vector) -> BoneBody {
    let half = (from - to) * 0.45;
    let ends = [half, -half].map(|end| end.to_array());
    let capsule = Form::Capsule { ends, radius: 2.5 };
    body(6.0, (from + to) / 2.0, capsule)
}

/// Two parts that hang together at a point.
fn joint(parts: [usize; 2], at: Vector, turns: Turns, lines: [Vector; 2]) -> BoneJoint {
    let kind = match turns {
        Turns::Hinge(_) => JointKind::LimitedHinge,
        _ => JointKind::Ragdoll,
    };
    BoneJoint {
        kind,
        ends: parts.map(|bone| BoneEnd {
            bone,
            point: at.to_array(),
            along: lines[0].to_array(),
            across: lines[1].to_array(),
        }),
        turns,
        friction: 0.0,
    }
}

pub(super) fn robot() -> Limbs {
    let middle = Vector::Z * 40.0;
    let mut all = JointedBones::default();
    all.bones
        .push(body(2.0, middle, Form::Ball { radius: 5.0 }));
    for number in 0..LEGS {
        let around = f32::from(u8::try_from(number).unwrap()) * FRAC_PI_4;
        let out = Vector::new(around.cos(), around.sin(), 0.0);
        let (hip, knee) = (middle + out * 4.0, middle + out * 30.0);
        let first = all.bones.len();
        all.bones.push(leg(hip, knee));
        all.bones.push(leg(knee, knee - Vector::Z * 38.0));
        let tight = Turns::Ragdoll {
            cone: 0.4,
            plane: [-0.3, 0.3],
            twist: [-0.2, 0.2],
        };
        let side = out.cross(Vector::Z);
        all.joints
            .push(joint([first, 0], hip, tight, [out, Vector::Z]));
        let bends = Turns::Hinge([-0.4, 0.4]);
        all.joints
            .push(joint([first + 1, first], knee, bends, [side, out]));
    }
    Limbs::of(&all, 1.0).unwrap()
}

/// Nothing pulls at it, and it touches nothing: so nothing makes it faster after the kick, and the flesh around the joints takes
/// most of what they turn.
#[test]
fn a_robot_with_many_legs_does_not_shake_itself_up() {
    let limbs = robot();
    let mut world = World::flat(&[]);
    world.rules.pull = 0.0;
    // With hardly any pull its energy is nearly all movement.
    let light = Rules {
        pull: 1e-3,
        ..world.rules
    };
    for (push, at) in [
        ([0.0, 9000.0, 4000.0], [1030.0, 1000.0, 510.0]),
        ([-6000.0, 0.0, 12_000.0], [1000.0, 1030.0, 502.0]),
        ([3000.0, 3000.0, -9000.0], [1003.0, 1000.0, 540.0]),
    ] {
        let hit = Hit {
            push,
            place: Some(at),
        };
        let mut fallen = begun(&limbs, [1000.0, 1000.0, 500.0], [0.0; 3], hit);
        fall(&world, &limbs, &mut fallen, 1);
        let kicked = fallen.energy(&limbs, &light);
        assert!(kicked > 1e6, "{kicked}");
        for second in 1..=8 {
            fall(&world, &limbs, &mut fallen, 60);
            let now = fallen.energy(&limbs, &light);
            assert!(now < kicked * 0.75, "{second}: {kicked} {now}");
        }
    }
}

/// On the ground it comes to rest like everybody else, and near to where it stood.
#[test]
fn a_robot_with_many_legs_comes_to_rest() {
    let (limbs, world) = (robot(), World::flat(&[]));
    let at = [1000.0, 1000.0, 0.0];
    let mut fallen = begun(&limbs, at, [0.0; 3], Hit::default());
    let (ticks, worst) = fall(&world, &limbs, &mut fallen, LONG);
    assert!(fallen.rests && worst.off < 2.0, "{ticks} {worst:?}");
    let far = places(&fallen)[0].distance(Vector::from_array(at));
    assert!(far < 60.0, "{far}");
}
