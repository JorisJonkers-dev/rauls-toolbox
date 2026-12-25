// SPDX-License-Identifier: GPL-3.0-only
//! What comes out of sound files.

use super::*;

#[test]
fn every_kind_of_shape_comes_back_from_its_file() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_SHAPES]);
    let made = model();
    let file = made.to_file().unwrap();
    let read = SolidModel::read(&file.write().unwrap()).unwrap();
    assert_eq!(read, made);
    // And once more, to the byte.
    assert_eq!(read.to_file().unwrap(), file);
    // Nothing of it is drawn, and the reader of what is drawn says why.
    let drawn = Model::of(&file).unwrap();
    assert_eq!(drawn.parts, []);
    assert!(
        drawn
            .left_out
            .iter()
            .all(|one| one.why == Why::Physics || (one.why == Why::Hidden && one.kind == "NiNode"))
    );
    let none = SolidModel::default();
    assert_eq!(SolidModel::of(&none.to_file().unwrap()).unwrap(), none);
}

#[test]
fn lengths_are_seven_times_those_of_the_file() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_SHAPES]);
    let mut made = Made::default();
    let cuboid = made.cuboid();
    let read = SolidModel::of(&made.with(cuboid)).unwrap();
    // The box stands at the origin: a plain body ignores the place that is written in it.
    let expected = SolidBody {
        filter: filter(1, 0, 258),
        flags: 1,
        motion: 7,
        quality: 1,
        mass: 2.5,
        shapes: vec![shape(Transform::default(), 9, super::cuboid())],
        ..SolidBody::default()
    };
    assert_eq!(read.bodies, [expected]);
    assert_eq!(read.left_out, []);
}

/// Claims C4 to C6, C10, C20 and C21, with the numbers worked out by hand.
#[test]
fn a_shape_goes_through_every_turn_that_it_stands_in() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_SHAPES]);
    let half = std::f32::consts::FRAC_1_SQRT_2;
    let mut made = Made::default();
    let cuboid = made.cuboid();
    // 1 along X from its middle, with X turned to Y. The numbers go column by column.
    let matrix = [
        [0.0, 1.0, 0.0, 5.0],
        [-1.0, 0.0, 0.0, 5.0],
        [0.0, 0.0, 1.0, 5.0],
        [1.0, 0.0, 0.0, 5.0],
    ];
    let fields = [
        int(cuboid),
        int(3),
        vec![9; 12],
        floats(matrix.as_flattened()),
    ];
    let turned = made.block(b"bhkConvexTransformShape", &fields);
    let again = [
        int(turned),
        int(3),
        vec![9; 12],
        floats(matrix.as_flattened()),
    ];
    let again = made.block(b"bhkTransformShape", &again);
    let list = made.list(&[cuboid, -1, turned, again]);
    // 2 along Z, and Y turned to Z about X.
    let stand = Stand {
        kind: b"bhkRigidBodyT",
        place: [0.0, 0.0, 2.0, 9.0, half, 0.0, 0.0, half],
        ..STILL
    };
    let object = made.body(list, stand);
    let twice = Transform {
        scale: 2.0,
        ..at(0.0, 100.0, 0.0)
    };
    let node = made.node("Made Arm", twice, object, Vec::new());
    let root = made.node("Made Root", at(1000.0, 0.0, 0.0), -1, vec![node]);
    let read = SolidModel::of(&made.0.file(vec![root])).unwrap();

    let [body] = &read.bodies[..] else {
        panic!("one body")
    };
    assert_eq!(body.node, "Made Arm");
    assert!(
        body.shapes
            .iter()
            .all(|shape| shape.form == super::cuboid())
    );
    // The material is that of the shape itself, not of what it stands in (claim C23).
    assert!(
        body.shapes
            .iter()
            .all(|shape| shape.material == Material(9))
    );
    // Where the point 1, 2, 3 of each box is in the model.
    let places = [
        // Turned to 1, -3, 2, up by 14, doubled, and moved with the nodes.
        [1002.0, 94.0, 32.0],
        // First to -2, 1, 3 and 7 along X: 5, 1, 3. Then 5, -3, 1 and so on.
        [1010.0, 94.0, 30.0],
        // First to 5, 1, 3, then to -1, 5, 3 and 7 along X: 6, 5, 3. Then 6, -3, 5 and so on.
        [1012.0, 94.0, 38.0],
    ];
    assert_eq!(body.shapes.len(), 3);
    for (shape, expected) in body.shapes.iter().zip(places) {
        let place = shape.place.point([1.0, 2.0, 3.0]);
        let near = |(a, b): (f32, f32)| (a - b).abs() < 1e-3;
        assert!(
            place.into_iter().zip(expected).all(near),
            "{place:?} {expected:?}"
        );
        assert_eq!(shape.place.scale.to_bits(), 2.0_f32.to_bits());
    }
}

/// Claims C15, C17, C19, C22 and C24.
#[test]
fn balls_capsules_and_hulls_are_read_from_the_fields_that_the_spec_gives() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_SHAPES]);
    let mut made = Made::default();
    let ball = made.block(b"bhkSphereShape", &[int(6), floats(&[3.0])]);
    let numbers = floats(&[0.5, 0.0, 0.0, 1.0, 2.0, 3.0, 0.5, 4.0, 5.0, 6.0, 0.5]);
    let capsule = made.block(b"bhkCapsuleShape", &[int(5), numbers]);
    let two = floats(&[1.0, 0.0, 0.0, 2.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 4.0]);
    let balls = made.block(b"bhkMultiSphereShape", &[int(37), vec![1; 12], int(3), two]);
    let hull = [
        int(10),
        floats(&[0.125]),
        vec![2; 24],
        int(2),
        floats(&[1.0, 2.0, 3.0, 8.0, -1.0, -2.0, -3.0, 8.0]),
        int(1),
        floats(&[1.0, 0.0, 0.0, -1.0]),
    ];
    let hull = made.block(b"bhkConvexVerticesShape", &hull);
    let links = [int(2), int(ball), int(capsule)].concat();
    let convex = made.block(b"bhkConvexListShape", &[links, int(1), vec![3; 29]]);
    let list = made.list(&[convex, balls, hull]);
    let tree = [int(list), vec![1; 12], floats(&[1.0]), int(3), vec![2; 19]];
    let tree = made.block(b"bhkMoppBvTreeShape", &tree);
    let object = made.body(tree, STILL);
    // The node turns X to Y, doubles, and lifts by 100.
    let stand = |x, y, z| Transform {
        rotation: QUARTER,
        scale: 2.0,
        translation: [x, y, z],
    };
    let root = made.node("", stand(0.0, 0.0, 100.0), object, Vec::new());
    let read = SolidModel::of(&made.0.file(vec![root])).unwrap();
    assert_eq!(read.left_out, []);

    let ends = [[7.0, 14.0, 21.0], [28.0, 35.0, 42.0]];
    let points = vec![[7.0, 14.0, 21.0], [-7.0, -14.0, -21.0]];
    let there = stand(0.0, 0.0, 100.0);
    let expected = [
        shape(there, 6, Form::Ball { radius: 21.0 }),
        shape(there, 5, Form::Capsule { ends, radius: 3.5 }),
        shape(stand(0.0, 14.0, 100.0), 37, Form::Ball { radius: 14.0 }),
        // The second of the three has no size.
        shape(stand(0.0, 0.0, 114.0), 37, Form::Ball { radius: 28.0 }),
        shape(
            there,
            10,
            Form::Hull {
                points,
                shell: 0.875,
            },
        ),
    ];
    assert_eq!(read.bodies[0].shapes, expected);
}

/// The fields of a packed mesh: three pieces, of which the second is empty.
pub(super) fn pieces(packed: u8) -> [Vec<u8>; 8] {
    let shorts = |all: &[u16]| all.iter().flat_map(|n| n.to_le_bytes()).collect::<Vec<_>>();
    let places: Vec<f32> = (0_i16..21).map(f32::from).collect();
    [
        int(3),
        shorts(&[0, 1, 2, 9, 4, 5, 6, 9, 3, 4, 5, 9]),
        int(7),
        vec![packed],
        if packed == 0 {
            floats(&places)
        } else {
            shorts(&[0; 21])
        },
        shorts(&[3]),
        [
            vec![1, 0, 0, 0],
            int(3),
            int(0),
            vec![2, 0, 0, 0],
            int(0),
            int(1),
        ]
        .concat(),
        [vec![13, 32, 1, 0], int(4), int(69)].concat(),
    ]
}

/// The block that names a packed mesh, with these scales.
pub(super) fn packed(made: &mut Made, data: i32, scale: [f32; 3]) -> i32 {
    let fields = [
        vec![9; 8],
        floats(&[0.125, 9.0]),
        floats(&scale),
        floats(&[0.0, 0.125, 1.0, 1.0, 1.0, 0.0]),
        int(data),
    ];
    made.block(b"bhkPackedNiTriStripsShape", &fields)
}

/// Claims C26 to C31.
#[test]
fn each_piece_of_a_packed_mesh_is_a_shape_with_its_own_material() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_SHAPES]);
    let mut made = Made::default();
    let data = made.block(b"hkPackedNiTriStripsData", &pieces(0));
    let mesh = packed(&mut made, data, [1.0, 2.0, 1.0]);
    let read = SolidModel::of(&made.with(mesh)).unwrap();
    assert_eq!(read.left_out, []);
    let mesh = |points: &[[f32; 3]], triangles: &[[u16; 3]]| Form::Mesh {
        points: points.to_vec(),
        triangles: triangles.to_vec(),
        shell: 0.875,
    };
    let first = mesh(
        &[[0.0, 14.0, 14.0], [21.0, 56.0, 35.0], [42.0, 98.0, 56.0]],
        &[[0, 1, 2]],
    );
    let last = mesh(
        &[
            [63.0, 140.0, 77.0],
            [84.0, 182.0, 98.0],
            [105.0, 224.0, 119.0],
            [126.0, 266.0, 140.0],
        ],
        &[[1, 2, 3], [0, 1, 2]],
    );
    let expected = [
        SolidShape {
            filter: Some(filter(1, 0, 0)),
            ..shape(Transform::default(), 0, first)
        },
        SolidShape {
            filter: Some(filter(13, 32, 1)),
            ..shape(Transform::default(), 69, last)
        },
    ];
    assert_eq!(read.bodies[0].shapes, expected);
}

/// The fields of a mesh of strips (claims C33 to C36).
pub(super) fn strips(made: &mut Made, meshes: &[i32], scale: [f32; 3]) -> i32 {
    let fields = [
        int(2),
        floats(&[0.125]),
        vec![1; 24],
        floats(&scale),
        floats(&[0.0]),
        int(i32::try_from(meshes.len()).unwrap()),
        meshes.iter().flat_map(|link| int(*link)).collect(),
        int(1),
        vec![11, 0, 3, 0],
    ];
    made.block(b"bhkNiTriStripsShape", &fields)
}

#[test]
fn a_mesh_of_strips_has_its_points_in_the_unit_of_what_is_drawn() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_SHAPES]);
    let points = [
        [1.0, 2.0, 3.0],
        [4.0, 0.0, 0.0],
        [0.0, 5.0, 0.0],
        [0.0, 0.0, 6.0],
    ];
    let mut made = Made::default();
    let one = made.mesh(&points, &[0, 1, 2, 3, 3]);
    let two = made.mesh(&points, &[3, 2, 1]);
    let mesh = strips(&mut made, &[one, -1, two], [1.0, 1.0, 2.0]);
    let read = SolidModel::of(&made.with(mesh)).unwrap();
    assert_eq!(read.left_out, []);
    let mesh = |triangles: &[[u16; 3]]| Form::Mesh {
        points: vec![
            [1.0, 2.0, 6.0],
            [4.0, 0.0, 0.0],
            [0.0, 5.0, 0.0],
            [0.0, 0.0, 12.0],
        ],
        triangles: triangles.to_vec(),
        shell: 0.875,
    };
    let expected = [
        SolidShape {
            filter: Some(filter(11, 0, 3)),
            ..shape(Transform::default(), 2, mesh(&[[0, 1, 2], [2, 1, 3]]))
        },
        // There was one filter only.
        shape(Transform::default(), 2, mesh(&[[3, 2, 1]])),
    ];
    assert_eq!(read.bodies[0].shapes, expected);
}

#[test]
fn a_material_has_one_name_and_says_whether_it_is_a_platform_or_stairs() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_SHAPES]);
    let said = |number| {
        let material = Material(number);
        (material.name(), material.platform(), material.stairs())
    };
    assert_eq!(said(0), (Some("stone"), false, false));
    assert_eq!(said(31), (Some("rubber ball"), false, false));
    assert_eq!(said(37), (Some("metal"), true, false));
    assert_eq!(said(73), (Some("wood"), false, true));
    assert_eq!(said(127), (Some("rubber ball"), true, true));
    for unknown in [128, 160, 0xf00d_0000, u32::MAX] {
        assert_eq!(said(unknown), (None, false, false));
    }
}

#[test]
fn a_drawn_shape_can_have_a_body_and_is_hidden_with_the_node_above_it() {
    covers(&[ids::formats::meshes_and_images::NIF_SOLID_SHAPES]);
    let mut made = Made::default();
    let cuboid = made.cuboid();
    let object = made.body(cuboid, STILL);
    let part = ModelPart {
        positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        triangles: vec![[0, 1, 2]],
        ..ModelPart::default()
    };
    let name = made.0.text("Made Shape").unwrap();
    let mut own = av(name, false, &at(0.0, 0.0, 5.0));
    own.collision_object = object;
    let drawn = made.0.shape(&part, own, -1).unwrap();
    let above = made.node("", Transform::default(), -1, vec![drawn]);
    let mut file = made.0.file(vec![-1, above]);
    for hidden in [false, true] {
        let read = SolidModel::of(&file).unwrap();
        let body = &read.bodies[0];
        assert_eq!((body.node.as_str(), body.hidden), ("Made Shape", hidden));
        assert_eq!(body.shapes[0].place, at(0.0, 0.0, 5.0));
        let Body::Node(node) = &mut file.blocks.last_mut().unwrap().body else {
            panic!("a node")
        };
        node.av.flags |= HIDDEN;
    }
}

/// What is done to a body, and what the writer says of it then.
type Change<'a> = (&'a dyn Fn(&mut SolidBody), &'a str);

#[test]
fn the_writer_refuses_what_a_file_cannot_say() {
    let said = |change: &dyn Fn(&mut SolidBody)| {
        let mut model = model();
        change(&mut model.bodies[1]);
        model.to_file().unwrap_err().to_string()
    };
    let cases: [Change<'_>; 4] = [
        (&|body| body.shapes.clear(), "a body without a shape"),
        (&|body| body.shapes[1].place.scale = 3.0, "several scales"),
        (
            &|body| body.shapes[0].filter = Some(Filter::default()),
            "a filter for a shape that is no mesh",
        ),
        (
            &|body| {
                if let Form::Mesh { points, .. } = &mut body.shapes[4].form {
                    points.pop();
                }
            },
            "a corner that is not there",
        ),
    ];
    for (change, expected) in cases {
        let said = said(change);
        assert!(said.contains(expected), "{said} / {expected}");
    }
}
