// SPDX-License-Identifier: GPL-3.0-only

//! SYNTHETIC. A made-up arm for the tests: a shoulder a metre above the ground, an elbow a metre to the
//! right of it, and one triangle with a corner at the shoulder, one a metre beyond the elbow and one a
//! metre above it. All numbers here have the axes and the unit of a file, where a metre is 70.

use nvdata_nif::figure::{self, Figure, FigurePart, Skin};
use nvdata_nif::model::{ModelPart, Transform};

pub const ROOT: &str = "Made Root";
pub const SHOULDER: &str = "Made Shoulder";
pub const ELBOW: &str = "Made Elbow";

/// A move without a turn.
pub fn by(translation: [f32; 3]) -> Transform {
    Transform {
        translation,
        ..Transform::default()
    }
}

pub fn node(name: &str, parent: Option<usize>, transform: Transform) -> figure::Node {
    figure::Node {
        name: name.to_owned(),
        parent,
        transform,
        hidden: false,
    }
}

/// The bones of the arm.
pub fn nodes() -> Vec<figure::Node> {
    vec![
        node(ROOT, None, Transform::default()),
        node(SHOULDER, Some(0), by([0.0, 0.0, 70.0])),
        node(ELBOW, Some(1), by([70.0, 0.0, 0.0])),
    ]
}

/// The skin of the triangle: the first corner belongs to the shoulder, the second to the elbow, and the
/// third to both alike.
pub fn skin() -> Skin {
    let bone = |node, translation, weights: &[(u16, f32)]| figure::Bone {
        node,
        transform: by(translation),
        weights: weights.to_vec(),
        ..figure::Bone::default()
    };
    Skin {
        root: Some(0),
        bones: vec![
            bone(1, [0.0, 0.0, -70.0], &[(0, 1.0), (2, 0.5)]),
            bone(2, [-70.0, 0.0, -70.0], &[(1, 1.0), (2, 0.5)]),
        ],
        ..Skin::default()
    }
}

pub fn triangle() -> ModelPart {
    ModelPart {
        positions: vec![[0.0, 0.0, 70.0], [140.0, 0.0, 70.0], [70.0, 0.0, 140.0]],
        triangles: vec![[0, 1, 2]],
        ..ModelPart::default()
    }
}

/// The arm. Its part has a place of its own in the file, which means nothing for a skin.
pub fn arm() -> Figure {
    Figure {
        nodes: nodes(),
        parts: vec![FigurePart {
            node: Some(0),
            part: ModelPart {
                transform: by([0.0, 700.0, 0.0]),
                ..triangle()
            },
            skin: Some(skin()),
            ..FigurePart::default()
        }],
        ..Figure::default()
    }
}

/// The bytes of the file of a figure.
pub fn file(figure: &Figure) -> Vec<u8> {
    figure.to_file().unwrap().write().unwrap()
}
