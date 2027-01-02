// SPDX-License-Identifier: GPL-3.0-only
//! A file from the bodies of bones that were made in code, for tests and examples.

use super::{BoneBody, BoneEnd, BoneJoint, JointedBones, Turns};
use crate::block::Body;
use crate::error::{NifError, Result};
use crate::figure::{Figure, Node};
use crate::file::NifFile;
use crate::io::{put_f32s, put_i32, put_u16, put_u32};
use crate::model::Transform;
use crate::model::write::Blocks;
use crate::solid::joints::cross;
use crate::solid::read::Numbers;
use crate::solid::write::{fields, small};
use crate::solid::{JointKind, SolidBody, SolidShape};

/// How far a body may stand from its bone, for what is lost in the digits.
const NEAR: f32 = 1e-3;

/// The flags of a block that joins a body to a bone, by the description of the format: it is active, and its animation goes on
/// with it.
const FLAGS: u16 = 9;
/// How the bodies of bones move and what care their bumps take: freely, and like anything that moves.
const MOTION: u8 = 2;
const QUALITY: u8 = 4;

impl JointedBones {
    /// A file with these bodies on a node for each bone, all beside each other. [`JointedBones::of`] gives the same for it, but
    /// for the last digits of a length and of a direction, when the joints are in the order of their second bones. What is
    /// [left out](JointedBones::left_out) is not in it.
    ///
    /// The file is for tests, and nobody has tried such a file in the game.
    ///
    /// # Errors
    /// See [`JointedBones::to_file_with`].
    pub fn to_file(&self) -> Result<NifFile> {
        let node = |bone: &BoneBody| Node {
            name: bone.bone.clone(),
            transform: bone.place,
            ..Node::default()
        };
        let figure = Figure {
            nodes: self.bones.iter().map(node).collect(),
            ..Figure::default()
        };
        self.to_file_with(&figure)
    }

    /// A file with a figure on whose bones these bodies are. Each body is on the first node with the name of its bone.
    ///
    /// # Errors
    /// Those of [`Figure::to_file`]. [`NifError::Inconsistent`] also when a body has no shape, stands beside its bone,
    /// has a bone that is not in the figure or a place that cannot be undone, when a joint names a body that is not
    /// there, and when it turns in a way that its kind cannot have.
    pub fn to_file_with(&self, figure: &Figure) -> Result<NifFile> {
        let (mut out, roots) = figure.to_blocks()?;
        let places = figure.places(|_, node| node.transform);
        let mut made = Vec::with_capacity(self.bones.len());
        for bone in &self.bones {
            let node = figure.nodes.iter().position(|node| node.name == bone.bone);
            let node = node.ok_or(NifError::Inconsistent("a body of a bone that is not there"))?;
            if !is_near(&places[node], &bone.place) {
                return Err(NifError::Inconsistent("a body beside its bone"));
            }
            let target = i32::try_from(node).map_err(|_| NifError::Inconsistent("nodes"))?;
            let back = back(&bone.place)?;
            let shapes: Vec<_> = bone
                .shapes
                .iter()
                .map(|shape| moved(shape, &back))
                .collect();
            let shape = out.shapes(&shapes, 1.0)?;
            let body = out.add(b"bhkRigidBody", Body::Opaque(Vec::new()))?;
            let mut object = Vec::new();
            put_i32(&mut object, target);
            put_u16(&mut object, FLAGS);
            put_i32(&mut object, body);
            put_f32s(&mut object, &[1.0, 1.0]);
            let object = out.add(b"bhkBlendCollisionObject", Body::Opaque(object))?;
            let Some(Body::Node(node)) = out.list.get_mut(node).map(|block| &mut block.body) else {
                return Err(NifError::Inconsistent("a bone that is no node"));
            };
            node.av.collision_object = object;
            made.push(Made { body, shape, back });
        }
        for (number, bone) in self.bones.iter().enumerate() {
            let own = self
                .joints
                .iter()
                .filter(|joint| joint.ends[1].bone == number);
            let own: Result<Vec<i32>> = own
                .map(|joint| joint_block(&mut out, joint, &made))
                .collect();
            let solid = SolidBody {
                filter: bone.filter,
                motion: MOTION,
                quality: QUALITY,
                mass: bone.mass,
                ..SolidBody::default()
            };
            let numbers = Numbers {
                middle: small(made[number].back.point(bone.middle)),
                slows: bone.slows,
                friction: bone.friction,
                bounce: bone.bounce,
            };
            let block = fields(&solid, &numbers, made[number].shape, &own?)?;
            out.fill(made[number].body, Body::Opaque(block));
        }
        let is_there = |joint: &BoneJoint| joint.ends.iter().all(|end| end.bone < made.len());
        if self.joints.iter().all(is_there) {
            Ok(out.file(roots))
        } else {
            Err(NO_BODY)
        }
    }
}

const NO_BODY: NifError = NifError::Inconsistent("a joint of a body that is not there");

/// A body that waits for its joints.
struct Made {
    body: i32,
    shape: i32,
    /// From the space of the model to that of the bone.
    back: Transform,
}

/// The way back of a place: what undoes it. The columns of the inverse turn are the crosses of the rows of the
/// place, divided by its determinant; the transpose is only the inverse of a turn that is exactly square, and a
/// place that is a little sheared would come back three times as sheared. A place that cannot be undone, a scale
/// of nothing or a turn that is folded, has no way back.
fn back(place: &Transform) -> Result<Transform> {
    let [x, y, z] = place.rotation;
    let (yz, zx, xy) = (cross(y, z), cross(z, x), cross(x, y));
    let determinant = x[0] * yz[0] + x[1] * yz[1] + x[2] * yz[2];
    if determinant == 0.0
        || !determinant.is_finite()
        || place.scale == 0.0
        || !place.scale.is_finite()
    {
        return Err(NifError::Inconsistent(
            "a body with a place that cannot be undone",
        ));
    }
    let turned = Transform {
        rotation: [0, 1, 2].map(|at| [yz[at], zx[at], xy[at]].map(|n| n / determinant)),
        scale: 1.0 / place.scale,
        translation: [0.0; 3],
    };
    let translation = turned.point(place.translation).map(|n| 0.0 - n);
    let back = Transform {
        translation,
        ..turned
    };
    if !back.is_finite() {
        return Err(NifError::Inconsistent(
            "a body with a place that cannot be undone",
        ));
    }
    Ok(back)
}

fn is_near(one: &Transform, other: &Transform) -> bool {
    let numbers = |of: &Transform| {
        let mut all = [of.scale; 13];
        all[..9].copy_from_slice(of.rotation.as_flattened());
        all[9..12].copy_from_slice(&of.translation);
        all
    };
    let (one, other) = (numbers(one), numbers(other));
    one.iter().zip(other).all(|(a, b)| (a - b).abs() <= NEAR)
}

/// A shape as its bone has it. A turn with the last digits lost is none any more for a file without a turn.
fn moved(shape: &SolidShape, back: &Transform) -> SolidShape {
    let mut place = back.after(&shape.place);
    place.scale = 1.0;
    let plain = Transform::default();
    SolidShape {
        place: if is_near(&place, &plain) {
            plain
        } else {
            place
        },
        ..shape.clone()
    }
}

/// A joint in the newer order of its fields.
fn joint_block(out: &mut Blocks, joint: &BoneJoint, made: &[Made]) -> Result<i32> {
    let layout = joint.kind.layout(false);
    let mut vectors = vec![[0.0; 3]; layout.vectors];
    let mut block = Vec::new();
    put_u32(&mut block, 2);
    for (at, end) in joint.ends.iter().enumerate() {
        let BoneEnd {
            bone,
            point,
            along,
            across,
        } = *end;
        let made = made.get(bone).ok_or(NO_BODY)?;
        put_i32(&mut block, made.body);
        vectors[layout.points[at]] = small(made.back.point(point));
        if let Some(turns) = joint.kind.turns(false) {
            let [along, across] = [along, across].map(|way| made.back.direction(way));
            vectors[turns.along[at]] = along;
            vectors[turns.across[at]] = across;
            // The third one of the three is the point for a joint with two only, and none has two.
            vectors[turns.across[at] + 1] = cross(along, across);
        }
    }
    put_u32(&mut block, 1); // when it is worked out
    for vector in vectors {
        put_f32s(&mut block, &vector);
        put_f32s(&mut block, &[0.0]);
    }
    let friction = joint.friction;
    match (joint.kind, joint.turns) {
        (JointKind::Ball, Turns::Free) | (JointKind::Hinge, Turns::Round) => {}
        (JointKind::LimitedHinge, Turns::Hinge([low, high])) => {
            put_f32s(&mut block, &[low, high, friction]);
        }
        (JointKind::Ragdoll, Turns::Ragdoll { cone, plane, twist }) => {
            put_f32s(&mut block, &[cone, plane[0], plane[1]]);
            put_f32s(&mut block, &[twist[0], twist[1], friction]);
        }
        _ => {
            return Err(NifError::Inconsistent(
                "a joint that turns in a way that its kind cannot have",
            ));
        }
    }
    if layout.motor {
        block.push(0);
    }
    out.add(joint.kind.block().as_bytes(), Body::Opaque(block))
}
