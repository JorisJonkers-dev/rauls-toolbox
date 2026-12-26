// SPDX-License-Identifier: GPL-3.0-only
//! What holds two bodies together, and whether the wind moves a body.

use super::JointKind::{Ball, Hinge, LimitedHinge, Ragdoll, Slide, Spring};
use super::*;

/// Makes the fields of a joint from the blocks of its two bodies.
type Fields<'a> = &'a dyn Fn([i32; 2]) -> Vec<u8>;

/// A sign that hangs from a post: two bodies, and joints of these kinds between them.
fn sign(kinds: &[JointKind]) -> SolidModel {
    let joint = |kind: &JointKind| Joint {
        kind: *kind,
        ends: [(0, [7.0, 14.0, 70.0]), (1, [7.0, 14.0, 63.0])]
            .map(|(body, point)| Some(JointEnd { body, point })),
        axis: matches!(kind, JointKind::Hinge | JointKind::LimitedHinge).then_some([0.0, 1.0, 0.0]),
    };
    let twice = Transform {
        scale: 2.0,
        ..Transform::default()
    };
    SolidModel {
        bodies: vec![
            SolidBody {
                node: "Made Post".to_owned(),
                motion: 7,
                wind: WindFlags(9),
                shapes: vec![shape(Transform::default(), 9, cuboid())],
                ..SolidBody::default()
            },
            SolidBody {
                node: "Made Sign".to_owned(),
                motion: 3,
                mass: 2.0,
                wind: WindFlags::MOVES,
                shapes: vec![shape(twice, 9, cuboid())],
                joints: kinds.iter().map(joint).collect(),
                ..SolidBody::default()
            },
        ],
        left_out: Vec::new(),
    }
}

#[test]
fn every_kind_of_joint_and_the_wind_come_back_from_the_file() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_SHAPES]);
    let mut made = sign(&JointKind::ALL);
    // One that holds the sign to nothing that is there.
    let mut loose = made.bodies[1].joints[1].clone();
    loose.ends[0] = None;
    made.bodies[1].joints.push(loose);
    let file = made.to_file().unwrap();
    assert_eq!(SolidModel::read(&file.write().unwrap()).unwrap(), made);
    let wind = made.bodies.iter().map(|body| body.wind.moves());
    assert_eq!(wind.collect::<Vec<_>>(), [None, Some(true)]);
    assert_eq!(WindFlags::default().moves(), Some(false));
}

#[test]
fn a_joint_that_cannot_be_written_is_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_SHAPES]);
    let said = |change: &dyn Fn(&mut Joint)| {
        let mut made = sign(&[JointKind::Hinge]);
        change(&mut made.bodies[1].joints[0]);
        made.to_file().is_err()
    };
    assert!(!said(&|_| ()));
    assert!(said(&|joint| joint.ends[0].as_mut().unwrap().body = 2));
    assert!(said(&|joint| joint.kind = JointKind::Ball));
    assert!(said(&|joint| joint.ends = [None; 2]));
}

/// The vectors of a joint: at each place the number of the place, but for the points and the lines.
fn vectors(count: usize, points: [usize; 2], axes: Option<[usize; 2]>) -> Vec<u8> {
    let mut all: Vec<[f32; 4]> = (0..count).map(|_| [99.0, 99.0, 99.0, f32::NAN]).collect();
    // One unit along X from the first body, and one along Z from the second.
    all[points[0]][..3].copy_from_slice(&[1.0, 0.0, 0.0]);
    all[points[1]][..3].copy_from_slice(&[0.0, 0.0, 1.0]);
    for at in axes.into_iter().flatten() {
        all[at][..3].copy_from_slice(&[0.0, 0.5, 0.0]);
    }
    floats(all.as_flattened())
}

/// What begins every joint: the blocks of its bodies.
fn begin(bodies: [i32; 2]) -> Vec<u8> {
    [int(2), int(bodies[0]), int(bodies[1]), int(1)].concat()
}

/// Two bodies that stand 10 and 20 units up, of which the second one names this joint, in a file of a stream.
fn held(stream: u32, joint: impl Fn(&mut Made, [i32; 2]) -> i32) -> SolidModel {
    let mut made = Made::default();
    let cuboid = made.cuboid();
    let first = made.body(cuboid, STILL);
    // The body is right behind the joint, and the joint names it before it is there.
    let next = i32::try_from(made.0.list.len()).unwrap() + 1;
    let joint = joint(&mut made, [first - 1, next]);
    let joints = [joint, joint];
    let stand = Stand {
        joints: &joints,
        ..STILL
    };
    let second = made.body(cuboid, stand);
    assert_eq!(second - 1, next, "the body is where the joint expects it");
    let nodes = vec![
        made.node("Made Post", at(0.0, 0.0, 10.0), first, Vec::new()),
        made.node("Made Sign", at(0.0, 0.0, 20.0), second, Vec::new()),
    ];
    let root = made.node("", Transform::default(), -1, nodes);
    let mut file = made.0.file(vec![root]);
    file.header.bethesda.as_mut().unwrap().0 = stream;
    SolidModel::of(&file).unwrap()
}

/// Claims C39 to C41, for the order of the fields in newer and in older files.
#[test]
fn the_points_of_a_joint_are_in_the_space_of_the_model() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_SHAPES]);
    let line = Some([0, 4]);
    // The kind, how many vectors, where the points and the lines are, and the bytes behind them.
    let new = [
        (Ball, 2, [0, 1], None, 0),
        (Spring, 2, [0, 1], None, 4),
        (Hinge, 8, [3, 7], line, 0),
        (LimitedHinge, 8, [3, 7], line, 12 + 1),
        (Slide, 8, [3, 7], None, 12 + 1),
        (Ragdoll, 8, [3, 7], None, 24 + 1),
    ];
    let old = [
        (LimitedHinge, 7, [0, 4], Some([1, 5]), 12),
        (Ragdoll, 6, [0, 3], None, 24),
        (Slide, 8, [3, 7], None, 12),
    ];
    let cases = new.map(|case| (34, case)).into_iter();
    for (stream, (kind, count, points, axes, more)) in cases.chain(old.map(|case| (16, case))) {
        let name = kind.block().as_bytes();
        let fields = [vectors(count, points, axes), vec![0; more]].concat();
        let read = held(stream, |made, bodies| {
            made.block(name, &[begin(bodies), fields.clone()])
        });
        let ends = [(0, [7.0, 0.0, 10.0]), (1, [0.0, 0.0, 27.0])];
        let expected = Joint {
            kind,
            ends: ends.map(|(body, point)| Some(JointEnd { body, point })),
            axis: axes.map(|_| [0.0, 0.5, 0.0]),
        };
        assert_eq!(read.left_out, [], "{kind:?} in {stream}");
        assert_eq!(read.bodies[1].joints, [expected], "{kind:?} in {stream}");
        assert_eq!(read.bodies[0].joints, []);
    }
}

#[test]
fn a_joint_in_another_one_and_a_chain_are_read() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_SHAPES]);
    let ball = |bodies| [begin(bodies), vectors(2, [0, 1], None)].concat();
    // Its own bodies are others than those of the outer one, which count.
    let gives_way = |bodies| [begin(bodies), int(0), ball([-1, -1]), floats(&[0.5])].concat();
    let breaks = |bodies, inner: Vec<u8>| [begin(bodies), inner, floats(&[9.0]), vec![1]].concat();
    let in_two = |bodies| breaks(bodies, [int(13), gives_way(bodies)].concat());
    let in_one = |bodies| breaks(bodies, [int(0), ball([-1, -1])].concat());
    let driven = |motor: u8, bytes| {
        move |bodies| {
            let hinge = vectors(8, [3, 7], Some([0, 4]));
            [
                begin(bodies),
                hinge,
                vec![0; 12],
                vec![motor],
                vec![0; bytes],
            ]
            .concat()
        }
    };
    let cases: [(&'static [u8], Fields<'_>); 6] = [
        (b"bhkMalleableConstraint", &gives_way),
        (b"bhkBreakableConstraint", &in_one),
        (b"bhkBreakableConstraint", &in_two),
        (b"bhkLimitedHingeConstraint", &driven(1, 25)),
        (b"bhkLimitedHingeConstraint", &driven(2, 18)),
        (b"bhkLimitedHingeConstraint", &driven(3, 17)),
    ];
    for (kind, fields) in cases {
        let read = held(34, |made, bodies| made.block(kind, &[fields(bodies)]));
        assert_eq!(read.left_out, []);
        let points = read.bodies[1].joints[0].ends.map(|end| end.unwrap().point);
        assert_eq!(points, [[7.0, 0.0, 10.0], [0.0, 0.0, 27.0]]);
    }
    // The first body, the second one, and the first once more.
    let chain = |[first, second]: [i32; 2]| {
        [
            int(4),
            vectors(2, [0, 1], None),
            vectors(2, [1, 0], None),
            floats(&[1.0; 4]),
            int(3),
            [int(first), int(second), int(first)].concat(),
            begin([-1, -1]),
        ]
        .concat()
    };
    let read = held(34, |made, bodies| {
        made.block(b"bhkBallSocketConstraintChain", &[chain(bodies)])
    });
    let ends = |joint: &Joint| joint.ends.map(|end| end.map(|end| (end.body, end.point)));
    let links: Vec<_> = read.bodies[1].joints.iter().map(ends).collect();
    let expected = [
        [(0, [7.0, 0.0, 10.0]), (1, [0.0, 0.0, 27.0])],
        [(1, [0.0, 0.0, 27.0]), (0, [7.0, 0.0, 10.0])],
    ];
    assert_eq!(links, expected.map(|link| link.map(Some)));
}

#[test]
fn a_damaged_joint_costs_only_itself() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_HOSTILE_INPUT]);
    let hinge = vectors(8, [3, 7], Some([0, 4]));
    let nan = floats(&[f32::NAN; 32]);
    let far = floats(&[1e9; 32]);
    let limited = |motor| [hinge.clone(), vec![0; 12], vec![motor]].concat();
    let one = |bodies: [i32; 2], rest: &[u8]| [begin(bodies), rest.to_vec()].concat();
    let cases: [(&'static [u8], Fields<'_>); 9] = [
        (b"bhkHingeConstraint", &|_| Vec::new()),
        (b"bhkHingeConstraint", &|bodies| one(bodies, &hinge[1..])),
        (b"bhkHingeConstraint", &|bodies| {
            one(bodies, &[&hinge[..], &[0]].concat())
        }),
        (b"bhkHingeConstraint", &|bodies| one(bodies, &nan)),
        (b"bhkHingeConstraint", &|bodies| {
            [int(3), one(bodies, &hinge)[4..].to_vec()].concat()
        }),
        // What drives it is of an unknown kind, or not all there.
        (b"bhkLimitedHingeConstraint", &|bodies| {
            one(bodies, &limited(4))
        }),
        (b"bhkLimitedHingeConstraint", &|bodies| {
            one(bodies, &limited(1))
        }),
        // A joint of an unknown kind in it, and more bodies than points.
        (b"bhkMalleableConstraint", &|bodies| {
            one(bodies, &[int(5), begin(bodies), vec![0; 36]].concat())
        }),
        (b"bhkBallSocketConstraintChain", &|bodies| {
            let ends = [int(3), vec![0; 12], begin(bodies)].concat();
            [int(2), vec![0; 32], vec![0; 16], ends].concat()
        }),
    ];
    for (at, (kind, fields)) in cases.into_iter().enumerate() {
        let read = held(34, |made, bodies| made.block(kind, &[fields(bodies)]));
        let kind = std::str::from_utf8(kind).unwrap();
        assert_eq!(left_out(&read), [(kind, Why::Damaged)], "case {at}");
        assert_eq!(read.bodies.len(), 2);
        assert_eq!(read.bodies[1].joints, [], "case {at}");
    }
    // One that is at the end of the world, and one of a body that is not there: the rest of it stays.
    let cases: [Fields<'_>; 2] = [&|bodies| one(bodies, &far), &|bodies| {
        one([bodies[0], 900], &hinge)
    }];
    for (fields, there) in cases.into_iter().zip([0, 1]) {
        let read = held(34, |made, bodies| {
            made.block(b"bhkHingeConstraint", &[fields(bodies)])
        });
        assert_eq!(left_out(&read), [("bhkHingeConstraint", Why::Damaged)]);
        let ends = &read.bodies[1].joints[0].ends;
        assert_eq!(ends.iter().flatten().count(), there);
    }
}
