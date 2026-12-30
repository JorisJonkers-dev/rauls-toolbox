// SPDX-License-Identifier: GPL-3.0-only

//! The solid shapes of a model, in the same file as what is seen of it. That is how a game has them: a model without them
//! holds nobody.

use bevy::math::Vec3;
use nvdata_nif::model::{Model, ModelPart, Transform};
use nvdata_nif::solid::{Filter, Form, Material, SolidBody, SolidModel, SolidShape};
use nvdata_nif::{Body, NifFile};
use nvengine_world::axes::to_plugin;

use crate::models::File;

/// The number of wood in a file.
const WOOD: Material = Material(9);

/// The file of a model that a body bumps into: `parts` are what is seen, and each of `bumps` is a solid block between two
/// corners.
///
/// # Panics
///
/// Panics when a part or a block has a number that no file takes.
#[must_use]
pub fn model(name: &str, parts: Vec<ModelPart>, bumps: &[[Vec3; 2]]) -> File {
    let seen = Model {
        parts,
        left_out: Vec::new(),
    };
    let mut file = seen.to_file().expect("the model is sound");
    if !bumps.is_empty() {
        add(
            &mut file,
            solid(bumps).to_file().expect("the shapes are sound"),
        );
    }
    let bytes = file.write().expect("the file is sound");
    (format!("meshes/made/{name}.nif"), bytes)
}

/// One body that stands still, with a box for each block.
fn solid(bumps: &[[Vec3; 2]]) -> SolidModel {
    let shapes = bumps.iter().map(|[from, to]| SolidShape {
        place: Transform {
            translation: to_plugin(from.midpoint(*to)),
            ..Transform::default()
        },
        material: WOOD,
        filter: None,
        form: Form::Box {
            half: to_plugin((*to - *from) / 2.0).map(f32::abs),
            shell: 0.0,
        },
    });
    let body = SolidBody {
        node: "Made".to_owned(),
        // What never moves.
        filter: Filter {
            layer: 1,
            ..Filter::default()
        },
        flags: 1,
        motion: 7,
        quality: 1,
        shapes: shapes.collect(),
        ..SolidBody::default()
    };
    SolidModel {
        bodies: vec![body],
        ..SolidModel::default()
    }
}

/// Puts the blocks of another file behind those of the first, as another root. A block names others by their number in the
/// file, so those numbers move with them.
fn add(file: &mut NifFile, other: NifFile) {
    let count = |len: usize| i32::try_from(len).expect("a small file");
    let blocks = count(file.blocks.len());
    let strings = count(file.header.strings.len());
    let types = u16::try_from(file.header.block_types.len()).expect("few types");
    for mut block in other.blocks {
        let name = &other.header.block_types[usize::from(block.type_index)];
        match &mut block.body {
            Body::Node(node) => {
                let links = node
                    .children
                    .iter_mut()
                    .chain([&mut node.av.collision_object]);
                links
                    .filter(|link| **link >= 0)
                    .for_each(|link| *link += blocks);
                if node.av.net.name >= 0 {
                    node.av.net.name += strings;
                }
            }
            Body::Opaque(bytes) => {
                for at in links_in(name, bytes) {
                    let link = bytes[at..at + 4].try_into().expect("four bytes");
                    let link = i32::from_le_bytes(link) + blocks;
                    bytes[at..at + 4].copy_from_slice(&link.to_le_bytes());
                }
            }
            _ => panic!("no solid shape has this block"),
        }
        block.type_index += types;
        file.blocks.push(block);
    }
    file.header.block_types.extend(other.header.block_types);
    file.header.strings.extend(other.header.strings);
    file.roots
        .extend(other.roots.iter().map(|root| root + blocks));
}

/// Where the numbers of other blocks stand in a block of [`solid`].
fn links_in(name: &[u8], bytes: &[u8]) -> Vec<usize> {
    match name {
        // The node, then two bytes of flags, and the body.
        b"bhkCollisionObject" => vec![0, 6],
        b"bhkRigidBody" | b"bhkConvexTransformShape" => vec![0],
        b"bhkListShape" => {
            let count = bytes[..4].try_into().expect("four bytes");
            let count = usize::try_from(u32::from_le_bytes(count)).expect("few shapes");
            (1..=count).map(|place| place * 4).collect()
        }
        b"bhkBoxShape" => Vec::new(),
        _ => panic!(
            "no solid block has the type {}",
            String::from_utf8_lossy(name)
        ),
    }
}

#[cfg(test)]
mod tests {
    use nvdata_nif::model::Why;

    use super::*;
    use crate::models::block;

    #[test]
    fn a_file_has_what_is_seen_and_what_holds() {
        let seen = vec![block([1.0, 2.0, 3.0], 1.0), block([1.0; 3], 1.0)];
        let blocks = [
            [Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0)],
            [Vec3::new(-4.0, 0.0, 0.0), Vec3::new(-3.0, 1.0, 1.0)],
        ];
        for bumps in [&blocks[..1], &blocks] {
            let (path, bytes) = model("both", seen.clone(), bumps);
            assert_eq!(path, "meshes/made/both.nif");
            let model = Model::read(&bytes).unwrap();
            assert_eq!(model.parts.len(), 2);
            assert!(model.left_out.iter().all(|out| out.why == Why::Physics));
            assert_eq!(model.parts[0].positions, seen[0].positions);
            let holds = SolidModel::read(&bytes).unwrap();
            assert_eq!(holds.left_out, []);
            let [body] = &holds.bodies[..] else {
                panic!("{} bodies", holds.bodies.len());
            };
            assert_eq!(body.node, "Made");
            assert_eq!(body.shapes.len(), bumps.len());
            for (shape, [from, to]) in body.shapes.iter().zip(bumps) {
                let Form::Box { half, .. } = shape.form else {
                    panic!("{:?}", shape.form);
                };
                let expected = to_plugin((*to - *from) / 2.0).map(f32::abs);
                assert!(Vec3::from(half).distance(expected.into()) < 0.01);
                let middle = to_plugin(from.midpoint(*to));
                assert!(Vec3::from(shape.place.translation).distance(middle.into()) < 0.01);
            }
        }
    }
}
