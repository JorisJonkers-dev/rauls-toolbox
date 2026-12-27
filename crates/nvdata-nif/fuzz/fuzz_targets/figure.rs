// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the reader of the nodes and the skins of a model.
//!
//! The first byte picks the mode. Even: the rest is a list of changes of 6 bytes to a sound file, each the place as a
//! little-endian `u16` and the four bytes to put there. Odd: the rest is a file.

#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use nvdata_nif::figure::{BodyPart, Bone, Figure, FigurePart, Node, Partition, Skin};
use nvdata_nif::model::ModelPart;

static SOUND: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let node = |name: &str, parent| Node {
        name: name.to_owned(),
        parent,
        ..Node::default()
    };
    let bone = |node, weights: &[(u16, f32)]| Bone {
        node,
        radius: 1.0,
        weights: weights.to_vec(),
        ..Bone::default()
    };
    let skin = Skin {
        root: Some(0),
        bones: vec![
            bone(1, &[(0, 1.0), (1, 0.5)]),
            bone(2, &[(1, 0.5), (2, 1.0)]),
        ],
        partitions: vec![Partition {
            body_part: Some(BodyPart {
                flags: 257,
                number: 3,
            }),
            bones: vec![0, 1],
            vertices: vec![0, 1, 2],
            weights_per_vertex: 2,
            weights: vec![1.0, 0.0, 0.5, 0.5, 0.0, 1.0],
            weight_bones: vec![0, 1, 0, 1, 0, 1],
            triangles: vec![[0, 1, 2]],
        }],
        ..Skin::default()
    };
    let part = |skin| FigurePart {
        name: "Made Shape".to_owned(),
        node: Some(0),
        part: ModelPart {
            positions: vec![[0.0; 3], [8.0, 0.0, 0.0], [0.0, 8.0, 0.5]],
            triangles: vec![[0, 1, 2]],
            ..ModelPart::default()
        },
        skin,
        ..FigurePart::default()
    };
    let figure = Figure {
        nodes: vec![
            node("Made Root", None),
            node("Made Arm", Some(0)),
            node("Made Hand", Some(1)),
        ],
        parts: vec![part(Some(skin)), part(None)],
        left_out: Vec::new(),
        hangs_from: None,
    };
    let file = figure.to_file().and_then(|file| file.write());
    file.expect("a sound figure")
});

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
    let Ok(mut figure) = Figure::read(&bytes) else {
        return;
    };
    for (number, node) in figure.nodes.iter().enumerate() {
        assert!(node.parent.is_none_or(|parent| parent < number));
    }
    let places = figure.places(|_, node| node.transform);
    assert!(places.len() == figure.nodes.len());
    for part in &figure.parts {
        let vertices = part.part.positions.len();
        assert!(part.node.is_none_or(|node| node < figure.nodes.len()));
        let Some(skin) = &part.skin else {
            continue;
        };
        for bone in &skin.bones {
            assert!(bone.node < figure.nodes.len());
            let mut weights = bone.weights.iter();
            assert!(
                weights.all(|(vertex, weight)| {
                    usize::from(*vertex) < vertices && weight.is_finite()
                })
            );
        }
        for piece in &skin.partitions {
            let own = piece.vertices.len();
            let bones = piece.bones.len();
            assert!(
                piece
                    .bones
                    .iter()
                    .all(|bone| usize::from(*bone) < skin.bones.len())
            );
            assert!(
                piece
                    .vertices
                    .iter()
                    .all(|one| usize::from(*one) < vertices)
            );
            assert!(
                piece
                    .weight_bones
                    .iter()
                    .all(|bone| usize::from(*bone) < bones)
            );
            let mut corners = piece.triangles.as_flattened().iter();
            assert!(corners.all(|corner| usize::from(*corner) < own));
        }
        for (bone, _) in skin.influences(vertices).iter().flatten() {
            assert!(*bone < skin.bones.len());
        }
    }
    figure.left_out.clear();
    // A text that is no UTF-8 becomes longer when it is read, and strips give more triangles than one list holds.
    if let Ok(file) = figure.to_file()
        && let Ok(again) = Figure::of(&file)
    {
        assert!(again == figure);
    }
});
