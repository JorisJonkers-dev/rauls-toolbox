// SPDX-License-Identifier: GPL-3.0-only
//! Damaged files, and kinds of blocks that are left out.

use super::files::{packed, pieces, strips};
use super::*;

fn said(file: &NifFile) -> String {
    SolidModel::of(file).unwrap_err().to_string()
}

/// Makes a shape that is not taken: what of it is left out, and why.
type Case<'a> = (&'a dyn Fn(&mut Made) -> i32, &'a str, Why);

/// What is left out of a body with a box and one more shape.
fn beside_a_box(more: impl FnOnce(&mut Made) -> i32) -> Vec<(String, Why)> {
    let mut made = Made::default();
    let cuboid = made.cuboid();
    let more = more(&mut made);
    let list = made.list(&[more, cuboid]);
    let read = SolidModel::of(&made.with(list)).unwrap();
    // The rest of the model is always there.
    assert_eq!(read.bodies[0].shapes.len(), 1, "{read:?}");
    let left_out = left_out(&read).into_iter();
    left_out.map(|(kind, why)| (kind.to_owned(), why)).collect()
}

#[test]
fn a_shape_that_is_not_known_is_named_and_the_rest_is_there() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_HOSTILE_INPUT]);
    // The first two numbers of the first column, and the rest of the diagonal.
    let turned = |made: &mut Made, [xx, xy, yy, zz]: [f32; 4]| {
        let shape = made.cuboid();
        let mut matrix = [0.0; 16];
        (matrix[0], matrix[1], matrix[5], matrix[10]) = (xx, xy, yy, zz);
        let fields = [int(shape), vec![0; 16], floats(&matrix)];
        made.block(b"bhkTransformShape", &fields)
    };
    let cases: [Case<'_>; 16] = [
        (
            &|made| made.block(b"bhkCylinderShape", &[vec![0; 64]]),
            "bhkCylinderShape",
            Why::Unknown,
        ),
        (
            &|made| made.block(b"MadeUpShape", &[vec![1]]),
            "MadeUpShape",
            Why::Unknown,
        ),
        (
            &|made| made.block(b"bhkBoxShape", &[vec![0; 32]]),
            "bhkBoxShape",
            Why::Empty,
        ),
        (
            &|made| made.block(b"bhkSphereShape", &[vec![0; 8]]),
            "bhkSphereShape",
            Why::Empty,
        ),
        (
            &|made| made.block(b"bhkCapsuleShape", &[vec![0; 48]]),
            "bhkCapsuleShape",
            Why::Empty,
        ),
        (
            &|made| made.block(b"bhkMultiSphereShape", &[vec![0; 20]]),
            "bhkMultiSphereShape",
            Why::Empty,
        ),
        (
            &|made| made.block(b"bhkConvexVerticesShape", &[vec![0; 40]]),
            "bhkConvexVerticesShape",
            Why::Empty,
        ),
        (&|made| made.list(&[]), "bhkListShape", Why::Empty),
        (
            &|made| made.block(b"bhkTransformShape", &[int(-1), vec![0; 80]]),
            "bhkTransformShape",
            Why::Empty,
        ),
        (
            &|made| turned(made, [1.0, 0.1, 0.995, 1.0]),
            "bhkBoxShape",
            Why::Place,
        ),
        (
            &|made| turned(made, [1.0, 0.0, 1.0, -1.0]),
            "bhkBoxShape",
            Why::Place,
        ),
        (
            &|made| turned(made, [2.0, 0.0, 2.0, 2.0]),
            "bhkBoxShape",
            Why::Place,
        ),
        (&|made| turned(made, [0.0; 4]), "bhkBoxShape", Why::Place),
        (
            &|made| {
                let data = made.block(b"hkPackedNiTriStripsData", &pieces(1));
                packed(made, data, [1.0; 3])
            },
            "hkPackedNiTriStripsData",
            Why::Packed,
        ),
        (
            &|made| {
                let data = made.block(b"hkPackedNiTriStripsData", &pieces(0));
                packed(made, data, [1.0, 0.0, 1.0])
            },
            "bhkPackedNiTriStripsShape",
            Why::Place,
        ),
        (
            &|made| {
                let mesh = made.mesh(&[[0.0; 3]; 3], &[0, 1, 1]);
                strips(made, &[mesh], [1.0; 3])
            },
            "NiTriStripsData",
            Why::Empty,
        ),
    ];
    for (more, kind, why) in cases {
        assert_eq!(beside_a_box(more), [(kind.to_owned(), why)]);
    }
}

#[test]
fn a_tree_with_a_scale_is_named_and_what_is_in_it_is_there() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_HOSTILE_INPUT]);
    for scale in [2.0, 0.0, -1.0, f32::NAN] {
        let mut made = Made::default();
        let cuboid = made.cuboid();
        let tree = [int(cuboid), vec![0; 12], floats(&[scale]), vec![0; 20]];
        let tree = made.block(b"bhkMoppBvTreeShape", &tree);
        let read = SolidModel::of(&made.with(tree)).unwrap();
        assert_eq!(read.bodies[0].shapes.len(), 1);
        assert_eq!(left_out(&read), [("bhkMoppBvTreeShape", Why::Scale)]);
    }
}

#[test]
fn ragdolls_regions_and_joints_are_named() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_HOSTILE_INPUT]);
    let mut made = Made::default();
    let cuboid = made.cuboid();
    let hinge = made.block(b"bhkLimitedHingeConstraint", &[vec![1]]);
    let rope = made.block(b"MadeUpJoint", &[vec![1]]);
    let body = made.body(
        cuboid,
        Stand {
            joints: &[hinge, -1, rope],
            ..STILL
        },
    );
    let place = Transform::default();
    let mut nodes = vec![made.node("Made Door", place, body, Vec::new())];
    let ghost = made.block(b"bhkSimpleShapePhantom", &[vec![1]]);
    let made_up = made.block(b"MadeUpBody", &[vec![1]]);
    for fields in [int(ghost), int(made_up), int(-1)] {
        let object = made.block(b"bhkCollisionObject", &[int(-1), vec![0; 2], fields]);
        nodes.push(made.node("", place, object, Vec::new()));
    }
    let kinds: [&[u8]; 4] = [
        b"bhkBlendCollisionObject",
        b"bhkSPCollisionObject",
        b"bhkPCollisionObject",
        b"NiCollisionData",
    ];
    for kind in kinds {
        let object = made.block(kind, &[vec![1]]);
        nodes.push(made.node("", place, object, Vec::new()));
    }
    nodes.push(made.block(b"MadeUpEffect", &[vec![1]]));
    let root = made.node("", place, -1, nodes);
    let read = SolidModel::of(&made.0.file(vec![root])).unwrap();
    assert_eq!(read.bodies.len(), 1);
    let expected = [
        ("bhkLimitedHingeConstraint", Why::Damaged),
        ("MadeUpJoint", Why::Joint),
        ("bhkSimpleShapePhantom", Why::Region),
        ("MadeUpBody", Why::Unknown),
        ("bhkCollisionObject", Why::Empty),
        ("bhkBlendCollisionObject", Why::Ragdoll),
        ("bhkSPCollisionObject", Why::Region),
        ("bhkPCollisionObject", Why::Region),
        ("NiCollisionData", Why::Unknown),
        ("MadeUpEffect", Why::Unknown),
    ];
    assert_eq!(left_out(&read), expected);
}

#[test]
fn a_body_without_a_place_or_a_scale_is_named() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_HOSTILE_INPUT]);
    // Four numbers that are no turn. The last would do nothing if nobody looked at its length.
    for turn in [[0.0; 4], [0.0, 0.0, 0.0, 2.0], [1.0, 1.0, 0.0, 0.0]] {
        let mut made = Made::default();
        let cuboid = made.cuboid();
        let mut place = [0.0; 8];
        place[4..].copy_from_slice(&turn);
        let stand = Stand {
            kind: b"bhkRigidBodyT",
            place,
            ..STILL
        };
        let object = made.body(cuboid, stand);
        let root = made.node("", Transform::default(), object, Vec::new());
        let read = SolidModel::of(&made.0.file(vec![root])).unwrap();
        assert_eq!(
            (read.bodies.len(), left_out(&read)),
            (0, vec![("bhkRigidBodyT", Why::Place)])
        );
    }
    for scale in [0.0, -1.0] {
        let mut made = Made::default();
        let cuboid = made.cuboid();
        let object = made.body(cuboid, STILL);
        let place = Transform {
            scale,
            ..Transform::default()
        };
        let root = made.node("", place, object, Vec::new());
        let read = SolidModel::of(&made.0.file(vec![root])).unwrap();
        assert_eq!(
            (read.bodies.len(), left_out(&read)),
            (0, vec![("bhkBoxShape", Why::Place)])
        );
    }
}

/// A file with every kind of block that is read, none of which the writer made.
fn every_kind() -> NifFile {
    let mut made = Made::default();
    let cuboid = made.cuboid();
    let data = made.block(b"hkPackedNiTriStripsData", &pieces(0));
    let mesh = packed(&mut made, data, [1.0; 3]);
    let tree = [int(mesh), vec![0; 12], floats(&[1.0]), int(2), vec![0; 18]];
    let tree = made.block(b"bhkMoppBvTreeShape", &tree);
    let points = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let strip = made.mesh(&points, &[0, 1, 2]);
    let strip = strips(&mut made, &[strip], [1.0; 3]);
    let ball = made.block(b"bhkSphereShape", &[int(6), floats(&[3.0])]);
    let hull = [vec![0; 32], int(1), floats(&[1.0; 4]), int(0)];
    let hull = made.block(b"bhkConvexVerticesShape", &hull);
    let capsule = [int(5), floats(&[0.5]), vec![0; 40]];
    let capsule = made.block(b"bhkCapsuleShape", &capsule);
    let balls = [vec![0; 16], int(1), floats(&[1.0; 4])];
    let balls = made.block(b"bhkMultiSphereShape", &balls);
    let convex = [int(2), int(capsule), int(balls), vec![0; 33]];
    let convex = made.block(b"bhkConvexListShape", &convex);
    let mut matrix = [0.0; 16];
    (matrix[0], matrix[5], matrix[10]) = (1.0, -1.0, -1.0);
    let turned = [int(convex), vec![0; 16], floats(&matrix)];
    let turned = made.block(b"bhkConvexTransformShape", &turned);
    let list = made.list(&[cuboid, tree, strip, ball, hull, turned]);
    let hinge = made.block(b"bhkHingeConstraint", &[vec![1]]);
    let stand = Stand {
        kind: b"bhkRigidBodyT",
        joints: &[hinge],
        ..STILL
    };
    let object = made.body(list, stand);
    let root = made.node("Made Root", Transform::default(), object, Vec::new());
    made.0.file(vec![root])
}

/// What is said of that file when a block of a kind has these bytes at a place.
fn said_of(kind: &[u8], place: usize, new: &[u8]) -> String {
    let mut file = every_kind();
    assert_eq!(SolidModel::of(&file).unwrap().bodies[0].shapes.len(), 8);
    let types = &file.header.block_types;
    let index = types.iter().position(|one| one == kind).unwrap();
    let mut blocks = file.blocks.iter_mut();
    let block = blocks.find(|block| usize::from(block.type_index) == index);
    let Body::Opaque(bytes) = &mut block.unwrap().body else {
        panic!("a block without a type of its own")
    };
    if new.is_empty() {
        bytes.truncate(place);
    } else {
        bytes.resize(bytes.len().max(place + new.len()), 0);
        bytes[place..place + new.len()].copy_from_slice(new);
    }
    let said = said(&file);
    said.splitn(3, ' ').last().unwrap().to_owned()
}

#[test]
fn a_block_that_does_not_hold_together_is_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_HOSTILE_INPUT]);
    let nan = f32::NAN.to_le_bytes();
    let below = (-1.0_f32).to_le_bytes();
    let large = 1e10_f32.to_le_bytes();
    let short = |n: u16| n.to_le_bytes();
    let int = |n: i32| n.to_le_bytes();
    let (object, body) = (b"bhkCollisionObject", b"bhkRigidBodyT");
    let (list, tree) = (b"bhkListShape", b"bhkMoppBvTreeShape");
    let data = b"hkPackedNiTriStripsData";
    let fields = "does not have the fields of its type";
    let more = "has more bytes than the fields of its type";
    let no_number = "has something that is no number or is far too large";
    let kind = "is of another type than its place asks for";
    let outside = "has a triangle with a corner outside its piece";
    // A packed mesh: a count, three triangles of 8 bytes, a count, a byte, 7 points of 12 bytes, a count of 2 bytes, and
    // three pieces of 12 bytes from 119 on.
    let cases: [(&[u8], usize, &[u8], &str); 30] = [
        (object, 0, &int(900), "names a block that is not there"),
        (object, 6, &int(-2), "names a block that is not there"),
        (object, 9, &[], fields),
        (object, 10, &[0], more),
        (body, 0, &int(900), "names a block that is not there"),
        (body, 72, &nan, no_number),
        (body, 180, &nan, no_number),
        (body, 180, &below, "has a size below 0"),
        (body, 228, &int(-1), fields),
        (body, 235, &[], fields),
        (list, 0, &int(-1), fields),
        (list, 4, &int(900), "names a block that is not there"),
        (list, 56, &int(2), fields),
        (tree, 20, &int(-1), fields),
        (tree, 58, &[0], more),
        (b"bhkBoxShape", 4, &nan, no_number),
        (b"bhkBoxShape", 16, &large, no_number),
        (b"bhkBoxShape", 20, &below, "has a size below 0"),
        (b"bhkSphereShape", 4, &below, "has a size below 0"),
        (b"bhkConvexVerticesShape", 32, &int(3), fields),
        (b"bhkConvexVerticesShape", 40, &nan, no_number),
        (b"bhkPackedNiTriStripsShape", 16, &nan, no_number),
        (b"bhkPackedNiTriStripsShape", 52, &int(0), kind),
        (b"bhkNiTriStripsShape", 52, &int(0), kind),
        (data, 0, &int(i32::MAX), fields),
        (data, 28, &int(-1), fields),
        (data, 33, &nan, no_number),
        (data, 4, &short(3), outside),
        (data, 8, &short(7), outside),
        (
            data,
            147,
            &int(5),
            "has a piece with points that are not there",
        ),
    ];
    for (of, place, new, expected) in cases {
        let said = said_of(of, place, new);
        assert_eq!(said, expected, "{} {place}", String::from_utf8_lossy(of));
    }
    // One piece more, and one fewer: its triangles have no other.
    assert_eq!(said_of(data, 117, &short(4)), fields);
    assert_eq!(said_of(data, 117, &short(2)), outside);
    assert_eq!(said_of(data, 155, &[0]), more);
}

#[test]
fn a_triangle_without_a_piece_or_a_corner_is_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_HOSTILE_INPUT]);
    let mut made = Made::default();
    let fields = [int(1), vec![0; 8], int(1), vec![0], vec![0; 12], vec![0; 2]];
    let data = made.block(b"hkPackedNiTriStripsData", &fields);
    let mesh = packed(&mut made, data, [1.0; 3]);
    assert_eq!(
        said(&made.with(mesh)),
        "block 0 has a triangle and no piece"
    );

    let mut made = Made::default();
    let mesh = made.mesh(&[[0.0; 3]; 3], &[0, 1, 3]);
    let mesh = strips(&mut made, &[mesh], [1.0; 3]);
    let expected = "block 0 has a triangle with a corner that is not there";
    assert_eq!(said(&made.with(mesh)), expected);
}

#[test]
fn a_place_that_is_far_too_large_or_no_number_is_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_HOSTILE_INPUT]);
    let large = Transform {
        scale: 1e10,
        ..Transform::default()
    };
    let far = "has a place that is far too large";
    let none = "has a place that is no number";
    for (place, block, expected) in [
        (at(0.0, 1e10, 0.0), 0, far),
        (large, 0, far),
        (at(f32::NAN, 0.0, 0.0), 3, none),
        (at(0.0, 0.0, f32::INFINITY), 3, none),
    ] {
        let mut made = Made::default();
        let cuboid = made.cuboid();
        let object = made.body(cuboid, STILL);
        let root = made.node("", place, object, Vec::new());
        assert_eq!(
            said(&made.0.file(vec![root])),
            format!("block {block} {expected}")
        );
    }
}

#[test]
fn a_shape_that_contains_itself_or_stands_too_deep_is_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_HOSTILE_INPUT]);
    // Two lists that name each other.
    let mut made = Made::default();
    made.list(&[1]);
    let outer = made.list(&[0]);
    assert_eq!(
        said(&made.with(outer)),
        "block 1 is a shape that contains itself"
    );

    let deep = |lists: usize| {
        let mut made = Made::default();
        let mut shape = made.cuboid();
        for _ in 0..lists {
            shape = made.list(&[shape]);
        }
        SolidModel::of(&made.with(shape))
    };
    assert_eq!(deep(MAX_DEPTH - 1).unwrap().bodies[0].shapes.len(), 1);
    let error = deep(MAX_DEPTH).unwrap_err().to_string();
    assert_eq!(error, "block 0 stands in more shapes than are read");

    // A node that names itself.
    let mut made = Made::default();
    made.node("", Transform::default(), -1, vec![0]);
    let said = said(&made.0.file(vec![0]));
    assert_eq!(said, "block 0 is in the tree twice");
}

#[test]
fn a_small_file_cannot_ask_for_any_amount_of_memory() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_HOSTILE_INPUT]);
    let refused = |made: Made, shape| {
        let error = SolidModel::of(&made.with(shape)).unwrap_err();
        assert!(matches!(error, ModelError::Block { .. }));
        assert!(
            error
                .to_string()
                .ends_with("gives the file more than is read")
        );
    };
    // Lists of lists: 64 to the power 5 ways to nothing, or to one box.
    for empty in [true, false] {
        let mut made = Made::default();
        let mut shape = if empty { made.list(&[]) } else { made.cuboid() };
        for _ in 0..5 {
            shape = made.list(&[shape; 64]);
        }
        refused(made, shape);
    }
    // One mesh of strips that is named again and again. A long strip gives a triangle for each corner.
    let mut made = Made::default();
    let long: Vec<u16> = (0..60_000).map(|at| at % 3).collect();
    let mesh = made.mesh(&[[0.0; 3]; 3], &long);
    let times = MAX_BYTES / (long.len() * 6) + 1;
    let shape = strips(&mut made, &vec![mesh; times], [1.0; 3]);
    refused(made, shape);
    // One packed mesh with as many pieces as fit, most of them without a triangle.
    let mut made = Made::default();
    let piece = [int(1), int(0), int(0)]
        .concat()
        .repeat(usize::from(u16::MAX));
    let fields = [vec![0; 9], vec![255; 2], piece];
    let data = made.block(b"hkPackedNiTriStripsData", &fields);
    let mesh = packed(&mut made, data, [1.0; 3]);
    let shape = made.list(&[mesh; 64]);
    refused(made, shape);
}

#[test]
fn a_file_of_a_later_game_is_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_HOSTILE_INPUT]);
    let mut file = model().to_file().unwrap();
    file.header.bethesda.as_mut().unwrap().0 = 83;
    assert_eq!(SolidModel::of(&file), Err(ModelError::LaterGame(83)));
}

/// What the reader promises of everything that it gives.
fn holds(model: &SolidModel) {
    let size = |n: f32| assert!(n >= 0.0 && n.is_finite());
    for body in &model.bodies {
        assert_ne!(body.shapes.len(), 0);
        size(body.mass);
        for shape in &body.shapes {
            assert!(shape.place.is_finite() && shape.place.scale > 0.0);
            let finite = |points: &[[f32; 3]]| {
                assert!(points.iter().all(|at| {
                    let there = shape.place.point(*at);
                    at.iter().chain(&there).all(|n| n.is_finite())
                }));
            };
            match &shape.form {
                Form::Box { half, shell } => {
                    finite(&[*half]);
                    half.iter().chain([shell]).copied().for_each(size);
                }
                Form::Ball { radius } => size(*radius),
                Form::Capsule { ends, radius } => {
                    finite(ends);
                    size(*radius);
                }
                Form::Hull { points, shell } => {
                    finite(points);
                    size(*shell);
                    assert_ne!(points.len(), 0);
                }
                Form::Mesh {
                    points,
                    triangles,
                    shell,
                } => {
                    finite(points);
                    size(*shell);
                    assert_ne!(triangles.len(), 0);
                    let mut corners = triangles.as_flattened().iter();
                    assert!(corners.all(|corner| usize::from(*corner) < points.len()));
                }
            }
        }
    }
}

#[test]
fn a_file_with_any_bit_turned_over_is_read_or_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_HOSTILE_INPUT]);
    for file in [model().to_file().unwrap(), every_kind()] {
        let sound = file.write().unwrap();
        holds(&SolidModel::read(&sound).unwrap());
        let mut refused = 0;
        for place in 0..sound.len() * 8 {
            let mut bytes = sound.clone();
            bytes[place / 8] ^= 1 << (place % 8);
            match SolidModel::read(&bytes) {
                Ok(model) => holds(&model),
                Err(_) => refused += 1,
            }
        }
        assert!(refused > 1000, "{refused}");
    }
}
