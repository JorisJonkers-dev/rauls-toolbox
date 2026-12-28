// SPDX-License-Identifier: GPL-3.0-only

//! A made-up hound: 20 bones, with a body on each but the root.

use nvdata_nif::joints::{JointedBones, Turns};
use nvdata_nif::solid::JointKind;

use super::{AHEAD, DOWN, Made, RIGHT, UP};

/// The bones of a hound whose back is 60 centimetres high: the name, and where the bone is when it stands, in units of a plugin
/// file. It looks along Y and stands at zero.
///
/// First the place where it stands, the hip, the spine, the chest, the neck and the head, then two parts of the tail, then the
/// upper part, the lower part and the paw of the left and the right leg in front, and of the left and the right one behind.
pub const HOUND: [(&str, [f32; 3]); 20] = [
    ("Made Root", [0.0; 3]),
    ("Made Hip", [0.0, -20.0, 36.0]),
    ("Made Spine", [0.0, -8.0, 38.0]),
    ("Made Chest", [0.0, 6.0, 37.0]),
    ("Made Neck", [0.0, 22.0, 41.0]),
    ("Made Head", [0.0, 31.0, 50.0]),
    ("Made Tail", [0.0, -27.0, 38.0]),
    ("Made Tail End", [0.0, -37.0, 34.0]),
    ("Made Left Shoulder", [-6.0, 16.0, 33.0]),
    ("Made Left Elbow", [-6.0, 13.0, 20.0]),
    ("Made Left Paw", [-6.0, 14.0, 4.0]),
    ("Made Right Shoulder", [6.0, 16.0, 33.0]),
    ("Made Right Elbow", [6.0, 13.0, 20.0]),
    ("Made Right Paw", [6.0, 14.0, 4.0]),
    ("Made Left Thigh", [-6.0, -21.0, 34.0]),
    ("Made Left Knee", [-6.0, -17.0, 20.0]),
    ("Made Left Hock", [-6.0, -24.0, 5.0]),
    ("Made Right Thigh", [6.0, -21.0, 34.0]),
    ("Made Right Knee", [6.0, -17.0, 20.0]),
    ("Made Right Hock", [6.0, -24.0, 5.0]),
];

const HIP: usize = 1;
const SPINE: usize = 2;
const CHEST: usize = 3;
const NECK: usize = 4;
const HEAD: usize = 5;
const TAIL: [usize; 2] = [6, 7];
const FRONT: [[usize; 3]; 2] = [[8, 9, 10], [11, 12, 13]];
const BEHIND: [[usize; 3]; 2] = [[14, 15, 16], [17, 18, 19]];

/// The bodies of [`HOUND`]. The bones have no turn at rest.
#[must_use]
pub fn hound_limbs() -> JointedBones {
    let mut made = Made::on(&HOUND);
    made.block(HIP, 7.0, [5.5, 6.0, 5.5], [0.0, 0.0, 0.0]);
    made.block(SPINE, 6.0, [5.0, 7.0, 5.0], [0.0, 0.0, 0.0]);
    let back = Turns::Ragdoll {
        cone: 0.4,
        plane: [-0.35, 0.35],
        twist: [-0.25, 0.25],
    };
    made.joint([HIP, SPINE], JointKind::Ragdoll, back, [AHEAD, UP]);
    made.block(CHEST, 10.0, [6.0, 9.0, 7.5], [0.0, 4.0, -2.0]);
    made.joint([SPINE, CHEST], JointKind::Ragdoll, back, [AHEAD, UP]);
    made.limb([NECK, HEAD], 2.5, 4.0);
    let neck = Turns::Ragdoll {
        cone: 0.8,
        plane: [-0.7, 0.5],
        twist: [-0.4, 0.4],
    };
    made.joint([CHEST, NECK], JointKind::Ragdoll, neck, [AHEAD, UP]);
    made.block(HEAD, 3.0, [3.5, 7.5, 4.0], [0.0, 5.0, 0.0]);
    made.joint([NECK, HEAD], JointKind::Ragdoll, neck, [AHEAD, UP]);
    let wags = Turns::Ragdoll {
        cone: 1.0,
        plane: [-0.9, 0.9],
        twist: [-0.3, 0.3],
    };
    let back_ahead = [[0.0, -1.0, 0.0], UP];
    made.limb(TAIL, 0.6, 2.0);
    made.joint([HIP, TAIL[0]], JointKind::Ragdoll, wags, back_ahead);
    made.block(TAIL[1], 0.4, [1.8, 6.0, 1.8], [0.0, -6.0, -2.0]);
    made.joint(TAIL, JointKind::Ragdoll, wags, back_ahead);
    let hip = Turns::Ragdoll {
        cone: 1.0,
        plane: [-0.9, 0.9],
        twist: [-0.25, 0.25],
    };
    for (from, legs, bends) in [
        (CHEST, FRONT, Turns::Hinge([-0.3, 1.8])),
        (HIP, BEHIND, Turns::Hinge([-1.6, 0.4])),
    ] {
        for [upper, lower, paw] in legs {
            made.limb([upper, lower], 1.6, 3.2);
            made.joint([from, upper], JointKind::Ragdoll, hip, [DOWN, AHEAD]);
            made.limb([lower, paw], 0.8, 2.4);
            made.joint([upper, lower], JointKind::LimitedHinge, bends, [RIGHT, UP]);
            made.block(paw, 0.4, [2.2, 4.0, 2.0], [0.0, 1.5, -2.0]);
            let turns = Turns::Hinge([-0.9, 0.9]);
            made.joint([lower, paw], JointKind::LimitedHinge, turns, [RIGHT, UP]);
        }
    }
    made.all
}
