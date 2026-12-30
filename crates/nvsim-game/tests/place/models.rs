// SPDX-License-Identifier: GPL-3.0-only

//! Files of models that code makes, with what is drawn and what is solid. The unit tests of the crate use them too.

#![allow(dead_code, reason = "every test uses a part of it")]

use nvdata_nif::furniture::Furniture;
use nvdata_nif::model::{Model, ModelPart, Transform};
use nvdata_nif::solid::{Filter, Form, SolidBody, SolidModel, SolidShape};
use nvdata_nif::{Block, Body, NiTriShape, NifFile};

/// Two corners of a box: the smallest numbers, and the greatest.
pub type Corners = ([f32; 3], [f32; 3]);

/// The layer of what never moves.
pub const STATIC: u8 = 1;

/// A fixed body of these boxes, on this layer.
pub fn blocks(boxes: &[Corners], layer: u8) -> SolidModel {
    let filter = Filter {
        layer,
        ..Filter::default()
    };
    let shapes = boxes.iter().map(|(low, high)| SolidShape {
        place: Transform {
            translation: [0, 1, 2].map(|axis| f32::midpoint(low[axis], high[axis])),
            ..Transform::default()
        },
        material: nvdata_nif::solid::Material::default(),
        filter: None,
        form: Form::Box {
            half: [0, 1, 2].map(|axis| (high[axis] - low[axis]) / 2.0),
            shell: 0.0,
        },
    });
    let body = SolidBody {
        node: "made".to_owned(),
        filter,
        motion: 7,
        quality: 1,
        shapes: shapes.collect(),
        ..SolidBody::default()
    };
    SolidModel {
        bodies: vec![body],
        left_out: Vec::new(),
    }
}

/// What is drawn: one triangle that reaches from one corner of a box to the other.
pub fn drawn((low, high): Corners) -> Model {
    let part = ModelPart {
        positions: vec![low, [high[0], low[1], low[2]], high],
        triangles: vec![[0, 1, 2]],
        ..ModelPart::default()
    };
    Model {
        parts: vec![part],
        left_out: Vec::new(),
    }
}

/// The bytes of a file with both.
pub fn file(solid: &SolidModel, drawn: Option<&Model>) -> Vec<u8> {
    with(solid.to_file().unwrap(), drawn).write().unwrap()
}

/// The bytes of a file of something solid with places for people.
pub fn seats(solid: &SolidModel, marks: &Furniture) -> Vec<u8> {
    let mut file = solid.to_file().unwrap();
    let link = i32::try_from(file.blocks.len()).unwrap();
    let marks = marks.to_file().unwrap().blocks.remove(1);
    add(&mut file, b"BSFurnitureMarker", marks.body);
    let Body::Node(root) = &mut file.blocks[0].body else {
        panic!("the root is a node");
    };
    root.av.net.extra_data.push(link);
    file.write().unwrap()
}

/// The bytes of a file whose solid shapes no reader knows.
pub fn unknown(solid: &SolidModel, drawn: Option<&Model>) -> Vec<u8> {
    let mut file = with(solid.to_file().unwrap(), drawn);
    let kinds = file.header.block_types.iter_mut();
    for kind in kinds.filter(|kind| **kind == b"bhkBoxShape") {
        *kind = b"bhkCylinderShape".to_vec();
    }
    file.write().unwrap()
}

/// The file with one more shape that is drawn, under its root. It has no texture.
fn with(mut file: NifFile, drawn: Option<&Model>) -> NifFile {
    let Some(drawn) = drawn else {
        return file;
    };
    let count = |file: &NifFile| i32::try_from(file.blocks.len()).unwrap();
    for block in drawn.to_file().unwrap().blocks {
        match block.body {
            Body::TriShapeData(_) => {
                add(&mut file, b"NiTriShapeData", block.body);
            }
            Body::TriShape(shape) => {
                let mut av = shape.av;
                av.properties = Vec::new();
                let shape = NiTriShape {
                    av,
                    data: count(&file) - 1,
                    ..shape
                };
                let link = count(&file);
                add(&mut file, b"NiTriShape", Body::TriShape(shape));
                let Body::Node(root) = &mut file.blocks[0].body else {
                    panic!("the root is a node");
                };
                root.children.push(link);
            }
            _ => {}
        }
    }
    file
}

fn add(file: &mut NifFile, kind: &[u8], body: Body) {
    let types = &mut file.header.block_types;
    let known = types.iter().position(|one| one == kind);
    let index = known.unwrap_or_else(|| {
        types.push(kind.to_vec());
        types.len() - 1
    });
    let type_index = u16::try_from(index).unwrap();
    file.blocks.push(Block { type_index, body });
}
