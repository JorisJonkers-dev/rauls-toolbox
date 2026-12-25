// SPDX-License-Identifier: GPL-3.0-only

//! What is seen of the made-up person: a body and clothes of tubes that go round, with the bones that move each corner,
//! and the plain figure of who has none.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::{Arc, LazyLock};

use bevy::math::{Quat, Vec3};
use nvdata_nif::figure::{Bone, Figure, FigurePart, Skin};
use nvdata_nif::model::{ModelPart, Transform};
use nvengine_render::{PlainPart, Shape};
use nvengine_world::axes::{direction_to_bevy, to_plugin};

use super::{ARMS, CHEST, HEAD, HIP, LEGS, NECK, SPINE, file, nodes, rest};
use crate::models::File;

/// The colours of somebody, each with red, green and blue from 0 to 1 as a picture has them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clothes {
    /// The hair.
    pub hair: [f32; 3],
    /// The head and the hands.
    pub skin: [f32; 3],
    /// The body and the upper arms.
    pub shirt: [f32; 3],
    /// The lower arms.
    pub sleeves: [f32; 3],
    /// The legs.
    pub trousers: [f32; 3],
    /// The shoes.
    pub shoes: [f32; 3],
}

/// How many corners a tube has around it.
const SIDES: u16 = 14;
/// How many rings there are from one ring that is given to the next.
const STEPS: u8 = 4;
/// So far above and below a joint both bones move the skin.
const SOFT: f32 = 0.05;

/// A ring: how high it is, how far behind its axis, and half of its width and of its depth.
type Ring = [f32; 4];

/// A tube from the top to the bottom.
struct Tube {
    colour: [f32; 3],
    /// How far to the right its axis is.
    right: f32,
    rings: &'static [Ring],
    /// The bones that move it from the top to the bottom, each with the height at which it begins.
    bones: Vec<(usize, f32)>,
}

/// The corners of a body, and what moves them.
#[derive(Default)]
struct Drawn {
    shape: Shape,
    colours: Vec<[f32; 4]>,
    /// The bones of each corner with their weights.
    moved: Vec<[(usize, f32); 2]>,
}

/// The way through four numbers, from the second to the third one.
fn through([a, b, c, d]: [f32; 4], part: f32) -> f32 {
    let (two, three) = (part * part, part * part * part);
    0.5 * (2.0 * b
        + (c - a) * part
        + (2.0 * a - 5.0 * b + 4.0 * c - d) * two
        + (3.0 * b - a - 3.0 * c + d) * three)
}

/// The rings with others between them, so that the tube is round from the top to the bottom too.
fn soft(rings: &[Ring]) -> Vec<Ring> {
    let at = |number: usize| rings[number.min(rings.len() - 1)];
    let mut all = Vec::new();
    for number in 0..rings.len() - 1 {
        let four = [
            at(number.saturating_sub(1)),
            at(number),
            at(number + 1),
            at(number + 2),
        ];
        all.extend((0..STEPS).map(|step| {
            let part = f32::from(step) / f32::from(STEPS);
            let mut ring: Ring =
                std::array::from_fn(|one| through(four.map(|ring| ring[one]), part));
            ring[2] = ring[2].max(0.0);
            ring[3] = ring[3].max(0.0);
            ring
        }));
    }
    all.push(at(rings.len() - 1));
    all
}

/// Adds the skin of a tube through these rings, from the top to the bottom, to a shape.
fn wrap(shape: &mut Shape, right: f32, rings: &[Ring]) {
    let first = shape.points.len();
    for [high, behind, wide, deep] in rings {
        shape.points.extend((0..SIDES).map(|side| {
            let (sine, cosine) = (TAU * f32::from(side) / f32::from(SIDES)).sin_cos();
            Vec3::new(right + cosine * wide, *high, behind - sine * deep)
        }));
    }
    let sides = usize::from(SIDES);
    let number = |ring: usize, side: usize| {
        u16::try_from(first + ring * sides + side % sides).expect("a person has few corners")
    };
    let mut normals = vec![Vec3::ZERO; rings.len() * sides];
    for ring in 1..rings.len() {
        for side in 0..sides {
            let [top, next_top] = [number(ring - 1, side), number(ring - 1, side + 1)];
            let [low, next_low] = [number(ring, side), number(ring, side + 1)];
            for corners in [[top, low, next_low], [top, next_low, next_top]] {
                let [a, b, c] = corners.map(|corner| shape.points[usize::from(corner)]);
                let faces = (b - a).cross(c - a);
                // At its ends a tube has triangles without a width.
                if faces.length() > 1e-9 {
                    shape.triangles.push(corners);
                    for corner in corners {
                        normals[usize::from(corner) - first] += faces;
                    }
                }
            }
        }
    }
    shape.normals.extend(
        normals
            .into_iter()
            .map(|normal| normal.normalize_or(Vec3::Y)),
    );
}

impl Drawn {
    fn add(&mut self, tube: &Tube) {
        let rings = soft(tube.rings);
        wrap(&mut self.shape, tube.right, &rings);
        let [red, green, blue] = tube.colour;
        for [high, ..] in rings {
            let moved = moved(&tube.bones, high);
            self.moved.extend([moved; SIDES as usize]);
            self.colours
                .extend([[red, green, blue, 1.0]; SIDES as usize]);
        }
    }
}

/// What moves a corner at this height.
fn moved(bones: &[(usize, f32)], high: f32) -> [(usize, f32); 2] {
    let mut moved = [(bones[0].0, 1.0), (bones[0].0, 0.0)];
    for pair in bones.windows(2) {
        let [(above, _), (below, joint)] = [pair[0], pair[1]];
        let part = ((joint + SOFT - high) / (2.0 * SOFT)).clamp(0.0, 1.0);
        let part = part * part * (3.0 - 2.0 * part);
        if part > 0.0 {
            moved = [(above, 1.0 - part), (below, part)];
        }
    }
    moved
}

/// A body in these clothes, as the file `meshes/made/<name>.nif` with a skin on the bones of
/// [`skeleton`](super::skeleton).
#[must_use]
pub fn body(name: &str, clothes: &Clothes) -> File {
    body_with(name, clothes, |_| {})
}

/// The same, changed before the file is written, for a test of a file with something wrong in it. The writer refuses what no
/// file can say, such as a corner that is not there, and then this stops the test.
#[must_use]
pub fn body_with(name: &str, clothes: &Clothes, change: impl FnOnce(&mut Figure)) -> File {
    let mut drawn = Drawn::default();
    for tube in &tubes(clothes) {
        drawn.add(tube);
    }
    let Drawn {
        shape,
        colours,
        moved,
    } = drawn;
    let part = ModelPart {
        positions: shape.points.iter().map(|point| to_plugin(*point)).collect(),
        normals: Some(
            shape
                .normals
                .iter()
                .map(|normal| to_file(*normal))
                .collect(),
        ),
        colours: Some(colours),
        triangles: shape.triangles,
        ..ModelPart::default()
    };
    // In the pose of the file no bone is turned, so its place is all that there is to undo.
    let bones = rest().into_iter().enumerate().map(|(number, rest)| Bone {
        node: number,
        transform: Transform {
            translation: to_plugin(-rest),
            ..Transform::default()
        },
        weights: (0..)
            .zip(&moved)
            .flat_map(|(corner, moved)| moved.map(|(bone, weight)| (corner, bone, weight)))
            .filter(|(_, bone, weight)| *bone == number && *weight > 0.0)
            .map(|(corner, _, weight)| (corner, weight))
            .collect(),
        ..Bone::default()
    });
    let skin = Skin {
        root: Some(0),
        bones: bones.collect(),
        ..Skin::default()
    };
    let mut figure = Figure {
        nodes: nodes(),
        parts: vec![FigurePart {
            node: Some(0),
            part,
            skin: Some(skin),
            ..FigurePart::default()
        }],
        ..Figure::default()
    };
    change(&mut figure);
    file(&format!("meshes/made/{name}.nif"), &figure)
}

/// A direction with the axes of a file.
fn to_file(direction: Vec3) -> [f32; 3] {
    [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| direction_to_bevy(axis.to_array()).dot(direction))
}

const TORSO: &[(usize, f32)] = &[(NECK, 2.0), (CHEST, 1.51), (SPINE, 1.27), (HIP, 1.07)];
const ON_HEAD: &[(usize, f32)] = &[(HEAD, 2.0)];

/// The head, from the top to the chin.
const SKULL: &[Ring] = &[
    [1.795, 0.0, 0.0, 0.0],
    [1.78, 0.0, 0.043, 0.056],
    [1.74, 0.0, 0.068, 0.088],
    [1.69, 0.0, 0.074, 0.096],
    [1.63, -0.01, 0.068, 0.088],
    [1.585, -0.022, 0.05, 0.068],
    [1.56, -0.032, 0.028, 0.038],
    [1.553, -0.034, 0.0, 0.0],
];
const NOSE: &[Ring] = &[
    [1.7, -0.092, 0.0, 0.0],
    [1.68, -0.096, 0.009, 0.01],
    [1.655, -0.102, 0.014, 0.017],
    [1.645, -0.098, 0.0, 0.0],
];
/// The hair lies on the head and goes down behind it.
const HAIR: &[Ring] = &[
    [1.825, 0.012, 0.0, 0.0],
    [1.81, 0.012, 0.05, 0.06],
    [1.765, 0.014, 0.08, 0.092],
    [1.71, 0.026, 0.085, 0.086],
    [1.65, 0.044, 0.077, 0.066],
    [1.6, 0.05, 0.06, 0.045],
    [1.585, 0.05, 0.0, 0.0],
];
const THROAT: &[Ring] = &[
    [1.6, 0.008, 0.05, 0.052],
    [1.54, 0.008, 0.05, 0.053],
    [1.49, 0.006, 0.058, 0.058],
];
const SHIRT: &[Ring] = &[
    [1.52, 0.006, 0.0, 0.0],
    [1.518, 0.006, 0.062, 0.06],
    [1.49, 0.008, 0.105, 0.075],
    [1.45, 0.01, 0.165, 0.095],
    [1.39, 0.005, 0.178, 0.112],
    [1.28, 0.0, 0.168, 0.115],
    [1.13, 0.0, 0.146, 0.1],
    [1.02, 0.0, 0.158, 0.11],
    [0.96, 0.0, 0.166, 0.118],
    [0.95, 0.0, 0.0, 0.0],
];
/// The upper end of the trousers.
const WAIST: &[Ring] = &[
    [1.0, 0.0, 0.0, 0.0],
    [0.995, 0.0, 0.15, 0.102],
    [0.94, 0.0, 0.162, 0.114],
    [0.88, 0.0, 0.158, 0.112],
    [0.84, 0.0, 0.11, 0.08],
    [0.825, 0.0, 0.0, 0.0],
];
const EYE: &[Ring] = &[
    [1.7, -0.088, 0.0, 0.0],
    [1.694, -0.09, 0.009, 0.007],
    [1.686, -0.09, 0.009, 0.007],
    [1.68, -0.088, 0.0, 0.0],
];
const UPPER_ARM: &[Ring] = &[
    [1.495, 0.0, 0.0, 0.0],
    [1.48, 0.0, 0.034, 0.04],
    [1.44, 0.0, 0.054, 0.062],
    [1.36, 0.0, 0.052, 0.058],
    [1.26, 0.0, 0.046, 0.051],
    [1.14, 0.0, 0.045, 0.049],
    [1.138, 0.0, 0.0, 0.0],
];
const LOWER_ARM: &[Ring] = &[
    [1.18, 0.0, 0.0, 0.0],
    [1.175, 0.0, 0.041, 0.045],
    [1.08, 0.0, 0.039, 0.044],
    [0.93, 0.0, 0.03, 0.035],
    [0.928, 0.0, 0.0, 0.0],
];
const HAND: &[Ring] = &[
    [0.945, 0.0, 0.024, 0.028],
    [0.89, 0.0, 0.026, 0.042],
    [0.83, -0.004, 0.024, 0.042],
    [0.77, -0.008, 0.018, 0.03],
    [0.745, -0.008, 0.0, 0.0],
];
const LEG: &[Ring] = &[
    [0.97, 0.0, 0.0, 0.0],
    [0.95, 0.0, 0.05, 0.07],
    [0.88, 0.0, 0.082, 0.1],
    [0.74, 0.0, 0.074, 0.084],
    [0.5, 0.0, 0.056, 0.062],
    [0.38, 0.008, 0.057, 0.066],
    [0.22, 0.004, 0.05, 0.055],
    [0.1, 0.0, 0.053, 0.06],
    [0.098, 0.0, 0.0, 0.0],
];
const SHOE: &[Ring] = &[
    [0.14, 0.0, 0.034, 0.038],
    [0.1, -0.008, 0.042, 0.062],
    [0.06, -0.045, 0.045, 0.108],
    [0.025, -0.055, 0.047, 0.128],
    [0.0, -0.055, 0.045, 0.125],
    [0.0, -0.055, 0.0, 0.0],
];

/// The body from the head to the feet.
fn tubes(clothes: &Clothes) -> Vec<Tube> {
    let Clothes {
        hair,
        skin,
        shirt,
        sleeves,
        trousers,
        shoes,
    } = *clothes;
    let tube = |colour, right, rings, bones: &[(usize, f32)]| Tube {
        colour,
        right,
        rings,
        bones: bones.to_vec(),
    };
    let on_neck = [(HEAD, 2.0), (NECK, 1.6), (CHEST, 1.51)];
    let mut tubes = vec![
        tube(skin, 0.0, SKULL, ON_HEAD),
        tube(skin, 0.0, NOSE, ON_HEAD),
        tube(hair, 0.0, HAIR, ON_HEAD),
        tube(skin, 0.0, THROAT, &on_neck),
        tube(shirt, 0.0, SHIRT, TORSO),
        tube(trousers, 0.0, WAIST, TORSO),
    ];
    for (side, (arm, leg)) in [-1.0, 1.0].into_iter().zip(ARMS.into_iter().zip(LEGS)) {
        let [eye_at, arm_at, leg_at] = [0.029, 0.205, 0.095].map(|right| side * right);
        let on_arm = [(arm, 2.0), (arm + 1, 1.16), (arm + 2, 0.91)];
        let on_leg = [(leg, 2.0), (leg + 1, 0.5), (leg + 2, 0.08)];
        tubes.extend([
            tube([0.05; 3], eye_at, EYE, ON_HEAD),
            tube(shirt, arm_at, UPPER_ARM, &on_arm),
            tube(sleeves, arm_at, LOWER_ARM, &on_arm),
            tube(skin, arm_at, HAND, &on_arm),
            tube(trousers, leg_at, LEG, &on_leg),
            tube(shoes, leg_at, SHOE, &[(leg + 2, 2.0)]),
        ]);
    }
    tubes
}

/// The plain figure: a body and a head with a nose. Everybody shares it.
#[must_use]
pub fn plain() -> Arc<[PlainPart]> {
    static PARTS: LazyLock<Arc<[PlainPart]>> = LazyLock::new(|| {
        let part = |shape, high| PlainPart {
            shape: Arc::new(shape),
            place: Vec3::Y * high,
            rotation: Quat::IDENTITY,
        };
        let (mut body, mut head) = (Shape::default(), Shape::default());
        wrap(&mut body, 0.0, &round(0.25, 1.2, 0.25));
        wrap(&mut head, 0.0, &round(0.13, 0.0, 0.0));
        let nose = round(0.03, 0.02, -0.02).map(|[high, _, wide, deep]| [high, -0.13, wide, deep]);
        wrap(&mut head, 0.0, &nose);
        [part(body, 0.0), part(head, 1.65)].into()
    });
    Arc::clone(&PARTS)
}

/// The rings of a tube of this radius from `high` to `low` with round ends.
fn round(radius: f32, high: f32, low: f32) -> [Ring; 12] {
    std::array::from_fn(|ring| {
        #[allow(clippy::cast_precision_loss, reason = "there are twelve")]
        let end = (ring % 6) as f32 / 5.0;
        // The first half is the upper end, from the top down.
        let (at, angle) = if ring < 6 {
            (high, 1.0 - end)
        } else {
            (low, -end)
        };
        let (up, out) = (angle * FRAC_PI_2).sin_cos();
        let out = if angle.abs() < 1.0 { out * radius } else { 0.0 };
        [at + up * radius, 0.0, out, out]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_stands_on_the_ground_and_looks_outwards() {
        let grey = [0.5; 3];
        let clothes = Clothes {
            hair: grey,
            skin: grey,
            shirt: grey,
            sleeves: grey,
            trousers: grey,
            shoes: grey,
        };
        let (_, bytes) = body("grey", &clothes);
        let figure = Figure::read(&bytes).unwrap();
        let part = &figure.parts[0].part;
        let normals = part.normals.as_ref().unwrap();
        let body = Shape {
            points: (part.positions.iter())
                .map(|point| direction_to_bevy(*point) / 70.0)
                .collect(),
            normals: (normals.iter())
                .map(|normal| direction_to_bevy(*normal))
                .collect(),
            triangles: part.triangles.clone(),
        };
        let plain = plain();
        for shape in plain.iter().map(|part| &*part.shape).chain([&body]) {
            let mut holds = 0.0;
            for corners in &shape.triangles {
                let [a, b, c] = corners.map(|corner| shape.points[usize::from(corner)]);
                let normals = corners.map(|corner| shape.normals[usize::from(corner)]);
                // The side that is seen is the one to which its corners look.
                let faces = (b - a).cross(c - a);
                assert!(faces.dot(normals.into_iter().sum()) > 0.0, "{corners:?}");
                holds += a.dot(b.cross(c)) / 6.0;
            }
            // What a closed surface holds is above zero when it looks outwards.
            assert!(holds > 0.005);
        }
        let high = body.points.iter().map(|point| point.y);
        let [low, high] = [high.clone().fold(9.0, f32::min), high.fold(0.0, f32::max)];
        assert!(
            low.abs() < 5e-3 && (1.8..1.85).contains(&high),
            "{low} {high}"
        );
        // Every corner goes with its bones as a whole.
        let skin = figure.parts[0].skin.as_ref().unwrap();
        for corner in skin.influences(part.positions.len()) {
            let whole: f32 = corner.iter().map(|(_, weight)| weight).sum();
            assert!((whole - 1.0).abs() < 1e-5);
        }
    }
}
