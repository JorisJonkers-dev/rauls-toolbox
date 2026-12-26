// SPDX-License-Identifier: GPL-3.0-only
//! Solid shapes that are made here, with made-up names. Numbers of a file are chosen so that seven times them is exact.

use nvdata_testkit::{covers, ids};

use super::*;
use crate::MAX_BYTES;
use crate::block::{Body, NiNode, NiTriStripsData, names};
use crate::model::write::{Blocks, av, data};
use crate::model::{Model, ModelError, ModelPart};

mod files;
mod hostile;
mod joints;

/// A quarter turn about Z: X goes to Y.
const QUARTER: [[f32; 3]; 3] = [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];

fn at(x: f32, y: f32, z: f32) -> Transform {
    Transform {
        translation: [x, y, z],
        ..Transform::default()
    }
}

fn filter(layer: u8, flags: u8, group: u16) -> Filter {
    Filter {
        layer,
        flags,
        group,
    }
}

fn shape(place: Transform, material: u32, form: Form) -> SolidShape {
    SolidShape {
        place,
        material: Material(material),
        filter: None,
        form,
    }
}

fn cuboid() -> Form {
    Form::Box {
        half: [7.0, 14.0, 3.5],
        shell: 0.875,
    }
}

/// One of every kind that the writer has.
fn model() -> SolidModel {
    let turned = Transform {
        rotation: QUARTER,
        scale: 2.0,
        translation: [28.0, 0.0, -14.0],
    };
    let twice = Transform {
        scale: 2.0,
        ..Transform::default()
    };
    let wall = vec![
        [0.0; 3],
        [70.0, 0.0, 0.0],
        [70.0, 0.0, 35.0],
        [0.0, 0.0, 35.0],
    ];
    let wall = Form::Mesh {
        points: wall,
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        shell: 0.875,
    };
    let ends = [[0.0, 0.0, 7.0], [0.0, 0.0, -7.0]];
    let points = vec![[0.0; 3], [7.0, 0.0, 0.0], [0.0, 7.0, 0.0], [0.0, 0.0, 7.0]];
    SolidModel {
        bodies: vec![
            SolidBody {
                node: "Made Post".to_owned(),
                filter: filter(1, 0, 0),
                flags: 1,
                motion: 7,
                quality: 1,
                shapes: vec![shape(Transform::default(), 9, cuboid())],
                ..SolidBody::default()
            },
            SolidBody {
                node: "Made Toy".to_owned(),
                hidden: true,
                filter: filter(4, 0x40, 513),
                flags: 9,
                motion: 2,
                quality: 4,
                mass: 12.5,
                shapes: vec![
                    shape(turned, 31, Form::Ball { radius: 21.0 }),
                    shape(twice, 5, Form::Capsule { ends, radius: 1.75 }),
                    shape(turned, 64, Form::Hull { points, shell: 0.0 }),
                    SolidShape {
                        filter: Some(filter(13, 32, 7)),
                        ..shape(turned, 98, wall.clone())
                    },
                    shape(turned, 0, wall),
                ],
                ..SolidBody::default()
            },
        ],
        left_out: Vec::new(),
    }
}

/// The names of what was left out, with the reason.
fn left_out(model: &SolidModel) -> Vec<(&str, Why)> {
    let all = model.left_out.iter();
    all.map(|one| (one.kind.as_str(), one.why)).collect()
}

/// A file that is made block by block from the fields in the spec, not by the writer.
#[derive(Default)]
struct Made(Blocks);

fn int(n: i32) -> Vec<u8> {
    n.to_le_bytes().to_vec()
}

fn floats(all: &[f32]) -> Vec<u8> {
    all.iter().flat_map(|n| n.to_le_bytes()).collect()
}

/// What a body stands at, and what holds it.
#[derive(Clone, Copy)]
struct Stand<'a> {
    kind: &'static [u8],
    place: [f32; 8],
    joints: &'a [i32],
}

const STILL: Stand<'static> = Stand {
    kind: b"bhkRigidBody",
    // A move of four numbers and a turn that a plain body ignores.
    place: [100.0, 200.0, 300.0, 9.0, 0.6, 0.0, 0.0, 0.8],
    joints: &[],
};

impl Made {
    fn block(&mut self, kind: &'static [u8], fields: &[Vec<u8>]) -> i32 {
        self.0.add(kind, Body::Opaque(fields.concat())).unwrap()
    }

    fn cuboid(&mut self) -> i32 {
        let numbers = floats(&[0.125, 0.0, 0.0, 1.0, 2.0, 0.5, 9.0]);
        self.block(b"bhkBoxShape", &[int(9), numbers])
    }

    /// A list of shapes.
    fn list(&mut self, shapes: &[i32]) -> i32 {
        let count = i32::try_from(shapes.len()).unwrap();
        let links = shapes.iter().flat_map(|link| int(*link)).collect();
        let fields = [int(count), links, int(2), vec![7; 24], int(1), int(0)];
        self.block(b"bhkListShape", &fields)
    }

    /// The 236 bytes of a body and what joins it to a node.
    fn body(&mut self, shape: i32, stand: Stand<'_>) -> i32 {
        let joints = i32::try_from(stand.joints.len()).unwrap();
        let fields = [
            int(shape),
            vec![1, 0, 2, 1], // layer 1, no flags, group 258
            vec![5; 28],
            vec![3; 16], // the filter once more, and more of the kind
            floats(&stand.place),
            vec![6; 96],
            floats(&[2.5]),
            vec![8; 28],
            vec![7, 2, 3, 1], // fixed, two that are not taken, for what is fixed
            vec![4; 12],
            int(joints),
            stand.joints.iter().flat_map(|link| int(*link)).collect(),
            int(0),
        ];
        let body = self.block(stand.kind, &fields);
        let last = self.0.list.last().unwrap();
        assert!(matches!(&last.body, Body::Opaque(b) if b.len() == 236 + 4 * stand.joints.len()));
        self.block(b"bhkCollisionObject", &[int(-1), vec![1, 0], int(body)])
    }

    fn node(&mut self, name: &str, place: Transform, object: i32, children: Vec<i32>) -> i32 {
        let mut av = av(self.0.text(name).unwrap(), false, &place);
        av.collision_object = object;
        let effects = Vec::new();
        let node = NiNode {
            av,
            children,
            effects,
        };
        self.0.add(names::NODE, Body::Node(node)).unwrap()
    }

    /// A mesh of strips, in the block that drawn meshes use.
    fn mesh(&mut self, points: &[[f32; 3]], strip: &[u16]) -> i32 {
        let part = ModelPart {
            positions: points.to_vec(),
            ..ModelPart::default()
        };
        let mesh = NiTriStripsData {
            geometry: data(&part).unwrap().geometry,
            num_triangles: 0,
            strips: Some(vec![strip.to_vec()]),
        };
        self.0
            .add(names::TRI_STRIPS_DATA, Body::TriStripsData(mesh))
            .unwrap()
    }

    /// One plain body with a shape, on a node at the origin.
    fn with(mut self, shape: i32) -> NifFile {
        let object = self.body(shape, STILL);
        let root = self.node("", Transform::default(), object, Vec::new());
        self.0.file(vec![root])
    }
}
