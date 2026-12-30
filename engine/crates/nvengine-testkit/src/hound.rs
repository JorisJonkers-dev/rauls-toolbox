// SPDX-License-Identifier: GPL-3.0-only

//! SYNTHETIC. A made-up hound: 20 bones, a body of round pieces that go with them, and what holds them together when it falls.
//! Code makes all of it, and no number is measured on an animal of any game.
//!
//! The bones are those of [`HOUND`]. It has no animation, so it stands as its file has it.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::math::Vec3;
use nvdata_nif::figure::{Bone, Figure, FigurePart, Node, Skin};
use nvdata_nif::model::{ModelPart, Transform};
use nvsim_testkit::{HOUND, hound_limbs};

use crate::models::File;

/// Where the file of the bones is.
pub const SKELETON: &str = "meshes/made/hound/skeleton.nif";
/// Where the file of the body is.
pub const BODY: &str = "meshes/made/hound/body.nif";

/// The bone from which each other one hangs, in the order of [`HOUND`].
const ABOVE: [usize; HOUND.len()] = [
    0, 0, 1, 2, 3, 4, 1, 6, 3, 8, 9, 3, 11, 12, 1, 14, 15, 1, 17, 18,
];

/// A round piece from one place beside a bone to another one, in units of a file, with its radius at both ends.
struct Piece {
    bone: usize,
    from: [f32; 3],
    to: [f32; 3],
    thick: [f32; 2],
    colour: [f32; 3],
}

const COAT: [f32; 3] = [0.42, 0.30, 0.19];
const LIGHT: [f32; 3] = [0.62, 0.50, 0.36];
const DARK: [f32; 3] = [0.16, 0.11, 0.08];

fn pieces() -> Vec<Piece> {
    let piece = |bone, from, to, thick, colour| Piece {
        bone,
        from,
        to,
        thick,
        colour,
    };
    let mut all = vec![
        piece(1, [0.0, -4.0, 0.0], [0.0, 10.0, 0.5], [6.0, 6.2], COAT),
        piece(2, [0.0, -5.0, 0.0], [0.0, 11.0, -0.5], [6.2, 7.0], COAT),
        piece(3, [0.0, -3.0, -0.5], [0.0, 12.0, -1.0], [7.2, 7.4], COAT),
        piece(4, [0.0, -5.0, -2.0], [0.0, 9.0, 8.0], [6.0, 4.2], COAT),
        piece(5, [0.0, 1.0, 1.0], [0.0, 5.0, 1.0], [5.0, 4.6], COAT),
        piece(5, [0.0, 7.0, -0.5], [0.0, 14.0, -1.5], [3.2, 2.2], LIGHT),
        piece(5, [0.0, 14.5, -0.7], [0.0, 15.8, -0.7], [1.2, 0.9], DARK),
        piece(6, [0.0, 1.0, 0.0], [0.0, -10.0, -4.0], [2.0, 1.6], COAT),
        piece(7, [0.0, 0.0, 0.0], [0.0, -10.0, -4.0], [1.6, 0.9], LIGHT),
    ];
    for side in [-1.0, 1.0] {
        let ear = [side * 3.6, 1.0, 4.6];
        all.push(piece(5, ear, [side * 5.2, -0.5, -1.5], [1.5, 0.9], DARK));
        let eye = [side * 3.0, 7.6, 2.6];
        all.push(piece(5, eye, [side * 3.0, 7.9, 2.6], [0.8, 0.8], [0.03; 3]));
    }
    let next = |bone: usize| {
        let [own, below] = [HOUND[bone].1, HOUND[bone + 1].1];
        [0, 1, 2].map(|axis| below[axis] - own[axis])
    };
    for (upper, thick) in [(8, 3.6), (11, 3.6), (14, 4.6), (17, 4.6)] {
        all.push(piece(upper, [0.0; 3], next(upper), [thick, 2.6], COAT));
        let lower = upper + 1;
        all.push(piece(lower, [0.0; 3], next(lower), [2.5, 1.7], LIGHT));
        let paw = [[0.0, -0.5, -1.8], [0.0, 4.0, -2.0]];
        all.push(piece(upper + 2, paw[0], paw[1], [2.1, 1.9], DARK));
    }
    all
}

/// How many corners a piece has around it, and how many rings each of its round ends has.
const SIDES: u16 = 12;
const ROUND: u8 = 4;

/// Adds a piece, and gives the number of the corner after its last one.
fn add(piece: &Piece, part: &mut ModelPart) -> u16 {
    let own = Vec3::from_array(HOUND[piece.bone].1);
    let [from, to] = [piece.from, piece.to].map(|at| own + Vec3::from_array(at));
    let along = (to - from).normalize_or(Vec3::Z);
    let right = along.any_orthonormal_vector();
    let up = along.cross(right);
    let first = u16::try_from(part.positions.len()).expect("a hound has few corners");
    // From the tip at the beginning over both round ends to the other tip.
    let rings = (0..=ROUND).map(|ring| f32::from(ring) / f32::from(ROUND) - 1.0);
    let rings = rings.map(|angle| (from, piece.thick[0], angle));
    let ends = (0..=ROUND).map(|ring| f32::from(ring) / f32::from(ROUND));
    let rings = rings.chain(ends.map(|angle| (to, piece.thick[1], angle)));
    let mut count = 0;
    let [red, green, blue] = piece.colour;
    for (middle, radius, angle) in rings {
        let (ahead, out) = (angle * FRAC_PI_2).sin_cos();
        for side in 0..SIDES {
            let (sine, cosine) = (TAU * f32::from(side) / f32::from(SIDES)).sin_cos();
            let faces = along * ahead + (right * cosine + up * sine) * out;
            part.positions.push((middle + faces * radius).to_array());
            part.normals.get_or_insert_default().push(faces.to_array());
            let colours = part.colours.get_or_insert_default();
            colours.push([red, green, blue, 1.0]);
        }
        count += 1;
    }
    for ring in 1..count {
        for side in 0..SIDES {
            let at = |ring: u16, side: u16| first + ring * SIDES + side % SIDES;
            let [one, two] = [at(ring - 1, side), at(ring - 1, side + 1)];
            let [three, four] = [at(ring, side), at(ring, side + 1)];
            part.triangles
                .extend([[one, two, four], [one, four, three]]);
        }
    }
    first + count * SIDES
}

fn nodes() -> Vec<Node> {
    let node = |(number, (name, place)): (usize, (&str, [f32; 3]))| {
        let above = ABOVE[number];
        let from = if number == 0 {
            [0.0; 3]
        } else {
            HOUND[above].1
        };
        Node {
            name: name.to_owned(),
            parent: (number > 0).then_some(above),
            transform: Transform {
                translation: [0, 1, 2].map(|axis| place[axis] - from[axis]),
                ..Transform::default()
            },
            hidden: false,
        }
    };
    HOUND.into_iter().enumerate().map(node).collect()
}

/// The files of the hound: its bones with the bodies on them, and what is seen of it.
///
/// # Panics
///
/// Never: its numbers are always the same.
#[must_use]
pub fn files() -> [File; 2] {
    let bones = Figure {
        nodes: nodes(),
        ..Figure::default()
    };
    let skeleton = hound_limbs().to_file_with(&bones);
    let mut part = ModelPart::default();
    let mut weights = vec![Vec::new(); HOUND.len()];
    for piece in pieces() {
        let first = u16::try_from(part.positions.len()).expect("a hound has few corners");
        let end = add(&piece, &mut part);
        weights[piece.bone].extend((first..end).map(|corner| (corner, 1.0)));
    }
    let bones = weights
        .into_iter()
        .enumerate()
        .map(|(number, weights)| Bone {
            node: number,
            transform: Transform {
                translation: HOUND[number].1.map(|way| -way),
                ..Transform::default()
            },
            weights,
            ..Bone::default()
        });
    let skin = Skin {
        root: Some(0),
        bones: bones.collect(),
        ..Skin::default()
    };
    let body = Figure {
        nodes: nodes(),
        parts: vec![FigurePart {
            node: Some(0),
            part,
            skin: Some(skin),
            ..FigurePart::default()
        }],
        ..Figure::default()
    };
    [(SKELETON, skeleton), (BODY, body.to_file())].map(|(path, file)| {
        let bytes = file.and_then(|file| file.write());
        (path.to_owned(), bytes.expect("the hound is sound"))
    })
}

#[cfg(test)]
mod tests {
    use nvdata_nif::joints::JointedBones;

    use super::*;

    #[test]
    fn every_bone_of_the_body_is_in_the_skeleton_and_all_but_the_root_have_a_body() {
        let [(_, skeleton), (_, body)] = files();
        let [bones, body] = [&skeleton, &body].map(|bytes| Figure::read(bytes).unwrap());
        assert_eq!(bones.nodes, body.nodes);
        let bodies = JointedBones::read(&skeleton).unwrap();
        assert_eq!(bodies.bones.len(), HOUND.len() - 1);
        assert_eq!(bodies.joints.len(), HOUND.len() - 2);
        assert_eq!(bodies.left_out, []);
        // A surface that looks outwards holds more than nothing.
        let part = &body.parts[0].part;
        let corner = |corner: u16| Vec3::from_array(part.positions[usize::from(corner)]);
        let holds = |corners: &[u16; 3]| {
            let [a, b, c] = corners.map(corner);
            a.dot(b.cross(c)) / 6.0
        };
        assert!(part.triangles.iter().map(holds).sum::<f32>() > 1000.0);
    }
}
