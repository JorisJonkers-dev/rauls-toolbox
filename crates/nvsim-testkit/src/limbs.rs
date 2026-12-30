// SPDX-License-Identifier: GPL-3.0-only

//! The bodies on the bones of a made-up person and of a made-up hound, with the joints between them. No number is one of a
//! file of any game.

mod hound;

use nvdata_nif::joints::{BoneBody, BoneEnd, BoneJoint, JointedBones, Turns};
use nvdata_nif::model::Transform;
use nvdata_nif::solid::{Filter, Form, JointKind, Material, SolidShape};

pub use hound::{HOUND, hound_limbs};

/// How many bones [`limbs`] wants.
pub const BONES: usize = 18;

/// The bones of a person of 1.8 metres: the name, and where the bone is when the person stands upright with the arms down, in
/// units of a plugin file. The person looks along Y and stands at zero.
///
/// The order is the one that [`limbs`] wants: the place where they stand, the hip, the spine, the chest, the neck, the head,
/// then the upper part, the lower part and the end of the left arm, the right arm, the left leg and the right leg.
pub const UPRIGHT: [(&str, [f32; 3]); BONES] = [
    ("Made Root", [0.0; 3]),
    ("Made Hip", [0.0, 0.0, 66.5]),
    ("Made Spine", [0.0, 0.0, 75.0]),
    ("Made Chest", [0.0, 0.0, 89.0]),
    ("Made Neck", [0.0, 0.0, 105.75]),
    ("Made Head", [0.0, 0.0, 112.0]),
    ("Made Left Arm", [-14.375, 0.0, 101.0]),
    ("Made Left Elbow", [-14.375, 0.0, 81.5]),
    ("Made Left Hand", [-14.375, 0.0, 64.0]),
    ("Made Right Arm", [14.375, 0.0, 101.0]),
    ("Made Right Elbow", [14.375, 0.0, 81.5]),
    ("Made Right Hand", [14.375, 0.0, 64.0]),
    ("Made Left Leg", [-6.625, 0.0, 64.5]),
    ("Made Left Knee", [-6.625, 0.0, 35.0]),
    ("Made Left Foot", [-6.625, 0.0, 6.25]),
    ("Made Right Leg", [6.625, 0.0, 64.5]),
    ("Made Right Knee", [6.625, 0.0, 35.0]),
    ("Made Right Foot", [6.625, 0.0, 6.25]),
];

const HIP: usize = 1;
const SPINE: usize = 2;
const CHEST: usize = 3;
const HEAD: usize = 5;
const ARMS: [[usize; 3]; 2] = [[6, 7, 8], [9, 10, 11]];
const LEGS: [[usize; 3]; 2] = [[12, 13, 14], [15, 16, 17]];

const AHEAD: [f32; 3] = [0.0, 1.0, 0.0];
const RIGHT: [f32; 3] = [1.0, 0.0, 0.0];
const UP: [f32; 3] = [0.0, 0.0, 1.0];
const DOWN: [f32; 3] = [0.0, 0.0, -1.0];

/// The bodies of these bones, in the order of [`UPRIGHT`]. The bones have no turn at rest, and the neck has no body.
#[must_use]
pub fn limbs(bones: &[(&str, [f32; 3]); BONES]) -> JointedBones {
    let mut made = Made::on(bones);
    made.trunk();
    for arm in ARMS {
        made.arm(arm);
    }
    for leg in LEGS {
        made.leg(leg);
    }
    made.all
}

/// The bodies that are made up to now, on these bones.
struct Made<'a> {
    bones: &'a [(&'a str, [f32; 3])],
    /// The number of the body of each bone.
    numbers: Vec<Option<usize>>,
    all: JointedBones,
}

impl Made<'_> {
    fn trunk(&mut self) {
        let round = Turns::Ragdoll {
            cone: 0.35,
            plane: [-0.2, 0.35],
            twist: [-0.3, 0.3],
        };
        self.block(HIP, 11.0, [9.0, 5.5, 5.5], [0.0, 0.0, 1.0]);
        self.block(SPINE, 9.0, [8.0, 5.0, 5.5], [0.0, 0.0, 6.0]);
        self.joint([HIP, SPINE], JointKind::Ragdoll, round, [UP, AHEAD]);
        self.block(CHEST, 18.0, [9.5, 6.0, 7.5], [0.0, 0.0, 7.5]);
        self.joint([SPINE, CHEST], JointKind::Ragdoll, round, [UP, AHEAD]);
        let middle = self.beside(HEAD, [0.0, 0.0, 6.0]);
        self.body(HEAD, 5.0, middle, Form::Ball { radius: 6.5 });
        let neck = Turns::Ragdoll {
            cone: 0.8,
            plane: [-0.7, 0.7],
            twist: [-0.9, 0.9],
        };
        self.joint([CHEST, HEAD], JointKind::Ragdoll, neck, [UP, AHEAD]);
    }

    fn arm(&mut self, [upper, lower, hand]: [usize; 3]) {
        let shoulder = Turns::Ragdoll {
            cone: 1.5,
            plane: [-0.8, 1.5],
            twist: [-0.7, 0.7],
        };
        self.limb([upper, lower], 2.2, 3.5);
        self.joint([CHEST, upper], JointKind::Ragdoll, shoulder, [DOWN, AHEAD]);
        self.limb([lower, hand], 1.5, 3.0);
        let elbow = Turns::Hinge([0.0, 2.4]);
        self.joint([upper, lower], JointKind::LimitedHinge, elbow, [RIGHT, UP]);
        self.block(hand, 0.6, [1.5, 3.0, 4.0], [0.0, 0.0, -4.0]);
        let wrist = Turns::Ragdoll {
            cone: 0.8,
            plane: [-0.6, 0.6],
            twist: [-0.5, 0.5],
        };
        self.joint([lower, hand], JointKind::Ragdoll, wrist, [DOWN, AHEAD]);
    }

    fn leg(&mut self, [upper, lower, foot]: [usize; 3]) {
        let hip = Turns::Ragdoll {
            cone: 1.6,
            plane: [-0.4, 1.5],
            twist: [-0.4, 0.4],
        };
        self.limb([upper, lower], 8.5, 5.0);
        self.joint([HIP, upper], JointKind::Ragdoll, hip, [DOWN, AHEAD]);
        self.limb([lower, foot], 4.0, 4.0);
        let knee = Turns::Hinge([-2.4, 0.0]);
        self.joint([upper, lower], JointKind::LimitedHinge, knee, [RIGHT, UP]);
        self.block(foot, 1.2, [3.0, 8.0, 2.5], [0.0, 4.0, -3.5]);
        let ankle = Turns::Hinge([-0.6, 0.5]);
        self.joint([lower, foot], JointKind::LimitedHinge, ankle, [RIGHT, UP]);
    }
}

impl<'a> Made<'a> {
    fn on(bones: &'a [(&'a str, [f32; 3])]) -> Self {
        Self {
            bones,
            numbers: vec![None; bones.len()],
            all: JointedBones::default(),
        }
    }

    fn place(&self, bone: usize) -> [f32; 3] {
        self.bones[bone].1
    }

    fn beside(&self, bone: usize, way: [f32; 3]) -> [f32; 3] {
        let place = self.place(bone);
        [0, 1, 2].map(|axis| place[axis] + way[axis])
    }

    /// A box around a place beside a bone.
    fn block(&mut self, bone: usize, mass: f32, half: [f32; 3], way: [f32; 3]) {
        let middle = self.beside(bone, way);
        self.body(bone, mass, middle, Form::Box { half, shell: 0.0 });
    }

    /// A capsule from one bone to the next one, which touches both.
    fn limb(&mut self, [bone, next]: [usize; 2], mass: f32, radius: f32) {
        let [from, to] = [bone, next].map(|bone| self.place(bone));
        let middle = [0, 1, 2].map(|axis| f32::midpoint(from[axis], to[axis]));
        let half = [0, 1, 2].map(|axis| (from[axis] - to[axis]) / 2.0);
        let long = half.iter().map(|way| way * way).sum::<f32>().sqrt();
        let share = ((long - radius).max(1.0) / long.max(1.0)).min(1.0);
        let ends = [half.map(|way| way * share), half.map(|way| -way * share)];
        self.body(bone, mass, middle, Form::Capsule { ends, radius });
    }

    /// A body whose shape is around the middle.
    fn body(&mut self, bone: usize, mass: f32, middle: [f32; 3], form: Form) {
        let at = |translation| Transform {
            translation,
            ..Transform::default()
        };
        self.numbers[bone] = Some(self.all.bones.len());
        self.all.bones.push(BoneBody {
            bone: self.bones[bone].0.to_owned(),
            place: at(self.place(bone)),
            filter: Filter {
                layer: 8,
                ..Filter::default()
            },
            mass,
            middle,
            slows: [0.1, 0.05],
            friction: 0.6,
            bounce: 0.2,
            shapes: vec![SolidShape {
                place: at(middle),
                material: Material::default(),
                filter: None,
                form,
            }],
        });
    }

    /// Holds the second bone to the first one, where the second one is. The joint names the second one first, like those of the
    /// game (claim C3 of `specs/nif/joints.md`).
    fn joint(
        &mut self,
        bones: [usize; 2],
        kind: JointKind,
        turns: Turns,
        [along, across]: [[f32; 3]; 2],
    ) {
        let point = self.place(bones[1]);
        let end = |bone: usize| {
            self.numbers[bone].map(|bone| BoneEnd {
                bone,
                point,
                along,
                across,
            })
        };
        if let [Some(second), Some(first)] = bones.map(end) {
            self.all.joints.push(BoneJoint {
                kind,
                ends: [first, second],
                turns,
                friction: 10.0,
            });
        }
    }
}
