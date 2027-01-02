// SPDX-License-Identifier: GPL-3.0-only
//! Skeletons that are made here, with made-up names and numbers.

use nvdata_testkit::{covers, ids};

use super::*;
use crate::block::Body;
use crate::figure::{Figure, Node};
use crate::solid::{Form, Material, SolidModel};

const X: [f32; 3] = [1.0, 0.0, 0.0];
const Y: [f32; 3] = [0.0, 1.0, 0.0];
const Z: [f32; 3] = [0.0, 0.0, 1.0];

fn bone(name: &str, translation: [f32; 3], form: Form) -> BoneBody {
    let place = Transform {
        // A quarter turn about Z: X goes to Y.
        rotation: [[0.0, -1.0, 0.0], X, Z],
        translation,
        ..Transform::default()
    };
    BoneBody {
        bone: name.to_owned(),
        place,
        filter: Filter {
            layer: 8,
            flags: 5,
            group: 3,
        },
        mass: 3.5,
        middle: translation,
        slows: [0.125, 0.0625],
        friction: 0.5,
        bounce: 0.25,
        shapes: vec![SolidShape {
            place,
            material: Material(7),
            filter: None,
            form,
        }],
    }
}

fn joint(kind: JointKind, bones: [usize; 2], turns: Turns, friction: f32) -> BoneJoint {
    let end = |bone| BoneEnd {
        bone,
        point: [7.0, 14.0, 21.0],
        along: Y,
        across: Z,
    };
    BoneJoint {
        kind,
        ends: bones.map(end),
        turns,
        friction,
    }
}

/// A made-up tail of five bones, with every kind of joint that a skeleton has.
fn tail() -> JointedBones {
    let ragdoll = Turns::Ragdoll {
        cone: 0.75,
        plane: [-0.5, 0.25],
        twist: [-0.125, 1.5],
    };
    let ends = [[0.0, 0.0, 7.0], [0.0, 0.0, -7.0]];
    JointedBones {
        bones: vec![
            bone("Made Tail 1", [7.0, 0.0, 14.0], Form::Ball { radius: 7.0 }),
            bone(
                "Made Tail 2",
                [14.0, 0.0, 14.0],
                Form::Capsule { ends, radius: 3.5 },
            ),
            bone("Made Tail 3", [21.0, 0.0, 14.0], Form::Ball { radius: 7.0 }),
            bone("Made Tail 4", [28.0, 0.0, 14.0], Form::Ball { radius: 7.0 }),
            bone("Made Tail 5", [35.0, 0.0, 14.0], Form::Ball { radius: 7.0 }),
        ],
        joints: vec![
            joint(JointKind::Ragdoll, [0, 1], ragdoll, 100.0),
            joint(
                JointKind::LimitedHinge,
                [1, 2],
                Turns::Hinge([-1.5, 0.0]),
                10.0,
            ),
            joint(JointKind::Hinge, [2, 3], Turns::Round, 0.0),
            joint(JointKind::Ball, [3, 4], Turns::Free, 0.0),
        ],
        left_out: Vec::new(),
    }
}

fn is_near(one: [f32; 3], other: [f32; 3]) -> bool {
    one.iter().zip(other).all(|(a, b)| (a - b).abs() < 1e-4)
}

/// The directions of a joint that turns every way say nothing.
fn assert_same(read: &JointedBones, made: &JointedBones) {
    assert_eq!(read.left_out, made.left_out);
    assert_eq!(read.bones, made.bones);
    assert_eq!(read.joints.len(), made.joints.len());
    for (one, made) in read.joints.iter().zip(&made.joints) {
        let other = made;
        assert_eq!((one.kind, one.turns), (other.kind, other.turns));
        assert_eq!(one.friction.to_bits(), other.friction.to_bits());
        for (one, other) in one.ends.iter().zip(&other.ends) {
            assert_eq!(one.bone, other.bone);
            assert!(is_near(one.point, other.point), "{one:?} {other:?}");
            if made.turns != Turns::Free {
                assert!(is_near(one.along, other.along), "{one:?} {other:?}");
                assert!(is_near(one.across, other.across), "{one:?} {other:?}");
            }
        }
    }
}

#[test]
fn every_kind_of_joint_comes_back_from_the_file_with_its_limits() {
    covers(&[ids::formats::meshes_and_images::NIF_JOINTED_BONES]);
    let made = tail();
    let bytes = made.to_file().unwrap().write().unwrap();
    assert_same(&JointedBones::read(&bytes).unwrap(), &made);
    // For whoever bumps into it, a skeleton has no body.
    let solid = SolidModel::read(&bytes).unwrap();
    assert_eq!(solid.bodies, []);
}

/// The bodies are on bones that hang from each other, under names that the file gives in another order.
#[test]
fn the_bodies_go_onto_the_bones_of_a_figure() {
    covers(&[ids::formats::meshes_and_images::NIF_JOINTED_BONES]);
    let made = tail();
    let own = |number: usize| made.bones[number].place;
    let mut nodes = vec![Node {
        name: "Made Root".to_owned(),
        ..Node::default()
    }];
    for (number, bone) in made.bones.iter().enumerate() {
        // The way from the bone above: a turn like it, and 7 units to the side that both call -Y.
        let transform = if number == 0 {
            own(0)
        } else {
            Transform {
                translation: [0.0, -7.0, 0.0],
                ..Transform::default()
            }
        };
        nodes.push(Node {
            name: bone.bone.clone(),
            parent: Some(number),
            transform,
            ..Node::default()
        });
    }
    let figure = Figure {
        nodes,
        ..Figure::default()
    };
    let file = made.to_file_with(&figure).unwrap();
    assert_same(&JointedBones::of(&file).unwrap(), &made);
    assert_eq!(Figure::of(&file).unwrap().nodes, figure.nodes);

    let mut beside = figure.clone();
    beside.nodes[3].transform.translation[0] += 1.0;
    assert!(made.to_file_with(&beside).is_err());
    beside.nodes[3].name = "Made Else".to_owned();
    assert!(made.to_file_with(&beside).is_err());
}

#[test]
fn what_cannot_be_written_is_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_JOINTED_BONES]);
    let is_refused = |change: &dyn Fn(&mut JointedBones)| {
        let mut made = tail();
        change(&mut made);
        made.to_file().is_err()
    };
    assert!(!is_refused(&|_| ()));
    assert!(is_refused(&|made| made.joints[0].ends[0].bone = 5));
    assert!(is_refused(&|made| made.joints[0].ends[1].bone = 5));
    assert!(is_refused(&|made| made.joints[0].turns = Turns::Round));
    assert!(is_refused(&|made| made.joints[0].kind = JointKind::Spring));
    assert!(is_refused(&|made| made.bones[0].shapes.clear()));
}

/// The bytes of a joint of the tail, which has one of each kind.
fn bytes_of(file: &mut NifFile, joint: usize) -> &mut Vec<u8> {
    let kind = tail().joints[joint].kind.block().as_bytes();
    let types = &file.header.block_types;
    let number = types.iter().position(|name| name == kind).unwrap();
    let mut blocks = file.blocks.iter_mut();
    let block = blocks.find(|block| usize::from(block.type_index) == number);
    let Body::Opaque(bytes) = &mut block.unwrap().body else {
        panic!("a joint is not known to the container");
    };
    bytes
}

/// Reads the tail with one changed joint.
fn with_joint(joint: usize, change: impl FnOnce(&mut Vec<u8>)) -> JointedBones {
    let mut file = tail().to_file().unwrap();
    change(bytes_of(&mut file, joint));
    JointedBones::of(&file).unwrap()
}

/// The number at a place behind the vectors of a joint: two bodies with 16 bytes, and eight vectors of 16.
fn number_at(place: usize, value: f32) -> impl FnOnce(&mut Vec<u8>) {
    let at = 16 + 8 * 16 + 4 * place;
    move |bytes| bytes[at..at + 4].copy_from_slice(&value.to_le_bytes())
}

#[test]
fn a_damaged_joint_costs_only_itself() {
    covers(&[ids::formats::meshes_and_images::NIF_JOINTED_BONES_HOSTILE_INPUT]);
    let bodies =
        |link: i32| move |bytes: &mut Vec<u8>| bytes[4..8].copy_from_slice(&link.to_le_bytes());
    let damaged = [
        // The cone below zero, the plane and the twist in the wrong order, and one that is no number.
        with_joint(0, number_at(0, -0.5)),
        with_joint(0, number_at(1, 0.5)),
        with_joint(0, number_at(4, -0.5)),
        with_joint(0, number_at(5, f32::NAN)),
        with_joint(1, number_at(0, 0.5)),
        with_joint(1, number_at(2, f32::INFINITY)),
        with_joint(0, |bytes| bytes[16..28].fill(0)), // a line without a length
        with_joint(0, |bytes| bytes.truncate(100)),
        with_joint(0, |bytes| bytes.push(0)),
        with_joint(0, bodies(900)),
    ];
    for (case, read) in damaged.iter().enumerate() {
        assert_eq!(read.bones.len(), 5, "case {case}");
        assert_eq!(read.joints.len(), 3, "case {case}");
        let why: Vec<_> = read.left_out.iter().map(|one| one.why).collect();
        assert_eq!(why[0], Why::Damaged, "case {case}");
    }
    // Two lines that are not square to each other.
    let askew = with_joint(0, |bytes| {
        let along: Vec<u8> = bytes[16..32].to_vec();
        bytes[32..48].copy_from_slice(&along);
    });
    assert_eq!(askew.joints.len(), 3);
    // A joint to nothing holds nobody, and that is no damage.
    let loose = with_joint(0, bodies(-1));
    assert_eq!(loose.joints.len(), 3);
    assert_eq!(loose.left_out[0].why, Why::Joint);
}

#[test]
fn a_body_with_a_number_that_is_none_is_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_JOINTED_BONES_HOSTILE_INPUT]);
    let said = |change: &dyn Fn(&mut BoneBody)| {
        let mut made = tail();
        change(&mut made.bones[2]);
        let file = made.to_file().unwrap();
        JointedBones::of(&file).map_err(|error| error.to_string())
    };
    assert!(said(&|_| ()).is_ok());
    for error in [
        said(&|bone| bone.slows[0] = f32::NAN),
        said(&|bone| bone.slows[1] = -1.0),
        said(&|bone| bone.friction = f32::INFINITY),
        said(&|bone| bone.bounce = -0.5),
    ] {
        let error = error.unwrap_err();
        assert!(error.contains("no number"), "{error}");
    }
    assert!(said(&|bone| bone.middle[1] = f32::NAN).is_err());
}

/// The older order of the fields (claim C7 of the spec): the same joint, by the vectors of that order.
#[test]
fn an_older_file_gives_the_same_joints() {
    covers(&[ids::formats::meshes_and_images::NIF_JOINTED_BONES]);
    // Which vectors of the newer order stand where in the older one.
    let orders: [(usize, &[usize]); 2] = [(0, &[3, 1, 0, 7, 5, 4]), (1, &[3, 0, 1, 2, 7, 4, 6])];
    let made = tail();
    let mut file = made.to_file().unwrap();
    for (joint, order) in orders {
        let bytes = bytes_of(&mut file, joint);
        let vector = |number: usize| bytes[16 + 16 * number..][..16].to_vec();
        let vectors: Vec<u8> = order.iter().flat_map(|number| vector(*number)).collect();
        // Without what says that nothing drives it.
        let rest = &bytes[16 + 8 * 16..bytes.len() - 1];
        *bytes = [&bytes[..16], &vectors, rest].concat();
    }
    let stream = file.header.bethesda.as_mut().unwrap();
    stream.0 = 16;
    let read = JointedBones::of(&file).unwrap();
    assert_same(&read, &made);
}

/// A skeleton without bodies gets one box around its bones, and one that has some keeps them.
#[test]
fn a_skeleton_without_bodies_has_one_for_all() {
    let node = |name: &str, translation| Node {
        name: name.to_owned(),
        parent: None,
        transform: Transform {
            translation,
            ..Transform::default()
        },
        hidden: false,
    };
    let figure = Figure {
        nodes: vec![
            node("Made Foot", [0.0, 0.0, 2.0]),
            node("Made Head", [0.0, 20.0, 82.0]),
        ],
        ..Figure::default()
    };
    let one = JointedBones::default().or_one_for_all(&figure);
    assert_eq!(one.bones.len(), 1);
    let body = &one.bones[0];
    assert_eq!(
        (body.bone.as_str(), body.middle),
        ("Made Foot", [0.0, 10.0, 42.0])
    );
    // It is never thinner than ten units.
    let half = [5.0, 10.0, 40.0];
    assert_eq!(body.shapes[0].form, Form::Box { half, shell: 0.0 });
    assert_eq!(body.shapes[0].place.translation, body.middle);
    assert_eq!(tail().or_one_for_all(&figure), tail());
    assert_eq!(
        JointedBones::default().or_one_for_all(&Figure::default()),
        JointedBones::default()
    );
    let far = Figure {
        nodes: vec![node("Made Foot", [f32::NAN; 3])],
        ..Figure::default()
    };
    let still = JointedBones::default().or_one_for_all(&far);
    assert_eq!(still.bones, []);
}

/// The turn of the node that a bone hangs from, set to a matrix that is not quite a turn. The nodes are the first
/// blocks of the file, in the order of the bones.
fn sheared_node(file: &mut NifFile, bone: usize, turn: [[f32; 3]; 3]) {
    let mut nodes = file
        .blocks
        .iter_mut()
        .filter_map(|block| match &mut block.body {
            Body::Node(node) => Some(node),
            _ => None,
        });
    let node = nodes.nth(bone).expect("a node for each bone of the tail");
    node.av.rotation = std::array::from_fn(|at| turn[at / 3][at % 3]);
}

/// The length of a direction.
fn length(of: [f32; 3]) -> f32 {
    of.iter().map(|n| n * n).sum::<f32>().sqrt()
}

/// A body on a node whose turn is sheared a little comes back the same when it is written and read again. The way
/// back of a place must be its true inverse: taken as a transpose, it would triple the shear in what is written, and
/// the body would be left out of what is read back.
#[test]
fn a_body_on_a_sheared_node_comes_back_the_same() {
    covers(&[ids::formats::meshes_and_images::NIF_JOINTED_BONES_HOSTILE_INPUT]);
    let mut file = tail().to_file().unwrap();
    // One number sheared by six thousandths: within the hundredth that the place of a shape may be from a turn, so
    // the body is read.
    sheared_node(
        &mut file,
        1,
        [[1.0, 0.006, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    );
    let read = JointedBones::of(&file).unwrap();
    assert_eq!(read.bones.len(), 5);
    assert_eq!(read.joints.len(), 4);
    let written = read.to_file().unwrap();
    let again = JointedBones::of(&written).unwrap();
    assert_eq!(again.bones.len(), read.bones.len());
    assert_eq!(again.joints.len(), read.joints.len());
}

/// The directions of a joint are of length 1 and square to each other in the space of the model, whatever the place
/// of the body they hang from is: they are made square there, after the place, and not before it.
#[test]
fn the_directions_of_a_joint_are_square_whatever_the_place() {
    covers(&[ids::formats::meshes_and_images::NIF_JOINTED_BONES_HOSTILE_INPUT]);
    let mut file = tail().to_file().unwrap();
    // The first number a four thousandth above one: the place is still near enough to a turn for the body to be read,
    // and a direction along the first axis comes out a four thousandth too long if it is only made square before the
    // place.
    sheared_node(
        &mut file,
        1,
        [[1.004, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
    );
    let read = JointedBones::of(&file).unwrap();
    assert_eq!(read.bones.len(), 5);
    assert_eq!(read.joints.len(), 4);
    for joint in &read.joints {
        for end in &joint.ends {
            assert!((length(end.along) - 1.0).abs() < 1e-4, "{end:?}");
            assert!((length(end.across) - 1.0).abs() < 1e-4, "{end:?}");
            let askew: f32 = end.along.iter().zip(end.across).map(|(a, b)| a * b).sum();
            assert!(askew.abs() < 1e-4, "{end:?}");
        }
    }
}
