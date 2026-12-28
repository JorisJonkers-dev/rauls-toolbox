// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the reader of the bodies of bones and the joints between them.
//!
//! The first byte picks the mode. Even: the rest is a list of changes of 6 bytes to a sound file, each the place as a
//! little-endian `u16` and the four bytes to put there. Odd: the rest is a file.

#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use nvdata_nif::joints::{BoneBody, BoneEnd, BoneJoint, JointedBones, Turns};
use nvdata_nif::model::Transform;
use nvdata_nif::solid::{Filter, Form, JointKind, Material, SolidShape};

static SOUND: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let bone = |name: &str, up: f32| {
        let place = Transform {
            translation: [0.0, 0.0, up],
            ..Transform::default()
        };
        BoneBody {
            bone: name.to_owned(),
            place: place.clone(),
            filter: Filter::default(),
            mass: 2.0,
            middle: [0.0, 0.0, up],
            slows: [0.125, 0.0625],
            friction: 0.5,
            bounce: 0.25,
            shapes: vec![SolidShape {
                place,
                material: Material(7),
                filter: None,
                form: Form::Capsule {
                    ends: [[0.0; 3], [0.0, 0.0, 7.0]],
                    radius: 3.5,
                },
            }],
        }
    };
    let joint = |kind, first, turns| BoneJoint {
        kind,
        ends: [first, first + 1].map(|bone| BoneEnd {
            bone,
            point: [0.0, 0.0, 7.0],
            along: [0.0, 0.0, 1.0],
            across: [0.0, 1.0, 0.0],
        }),
        turns,
        friction: 1.0,
    };
    let ragdoll = Turns::Ragdoll {
        cone: 0.75,
        plane: [-0.5, 0.25],
        twist: [-0.125, 1.5],
    };
    let bones = JointedBones {
        bones: vec![
            bone("Made Tail 1", 14.0),
            bone("Made Tail 2", 28.0),
            bone("Made Tail 3", 42.0),
            bone("Made Tail 4", 56.0),
        ],
        joints: vec![
            joint(JointKind::Ragdoll, 0, ragdoll),
            joint(JointKind::LimitedHinge, 1, Turns::Hinge([-1.5, 0.25])),
            joint(JointKind::Ball, 2, Turns::Free),
        ],
        left_out: Vec::new(),
    };
    let file = bones.to_file().and_then(|file| file.write());
    file.expect("sound bodies")
});

fn long(v: [f32; 3]) -> f32 {
    v.iter().map(|n| n * n).sum::<f32>().sqrt()
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else {
        return;
    };
    let mut bytes = rest.to_vec();
    if pick % 2 == 0 {
        bytes.clone_from(&SOUND);
        for change in rest.chunks_exact(6) {
            let at = usize::from(u16::from_le_bytes([change[0], change[1]]));
            if let Some(word) = bytes.get_mut(at..at + 4) {
                word.copy_from_slice(&change[2..]);
            }
        }
    }
    let Ok(read) = JointedBones::read(&bytes) else {
        return;
    };
    for bone in &read.bones {
        assert!(!bone.shapes.is_empty() && bone.mass >= 0.0 && bone.mass.is_finite());
        assert!(bone.middle.iter().chain(&bone.slows).all(|n| n.is_finite()));
        assert!(bone.friction >= 0.0 && bone.bounce >= 0.0);
    }
    for joint in &read.joints {
        for end in &joint.ends {
            assert!(end.bone < read.bones.len());
            assert!(end.point.iter().all(|n| n.is_finite()));
            assert!((long(end.along) - 1.0).abs() < 0.01);
            assert!((long(end.across) - 1.0).abs() < 0.01);
            let square: f32 = end.along.iter().zip(end.across).map(|(a, b)| a * b).sum();
            assert!(square.abs() < 0.01);
        }
        match joint.turns {
            Turns::Free | Turns::Round => {}
            Turns::Hinge([low, high]) => assert!(low <= high),
            Turns::Ragdoll { cone, plane, twist } => {
                assert!(cone >= 0.0 && plane[0] <= plane[1] && twist[0] <= twist[1]);
            }
        }
        assert!(joint.friction.is_finite());
    }
    // Two bodies on one bone, a scale of a bone and a spring are in no file of ours.
    let mut names: Vec<_> = read.bones.iter().map(|bone| &bone.bone).collect();
    names.sort();
    names.dedup();
    let is_plain = names.len() == read.bones.len()
        && read.bones.iter().all(|bone| bone.place.scale == 1.0)
        && read
            .joints
            .iter()
            .all(|joint| !matches!(joint.kind, JointKind::Spring | JointKind::Slide));
    if let Some(file) = is_plain.then(|| read.to_file().ok()).flatten() {
        let again = JointedBones::of(&file).expect("what was read is written as something to read");
        assert_eq!(again.bones.len(), read.bones.len());
        assert_eq!(again.joints.len(), read.joints.len());
    }
});
