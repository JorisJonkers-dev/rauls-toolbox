// SPDX-License-Identifier: GPL-3.0-only
//! The bodies of the bones of a skeleton and what holds them together, as plain data: with it a person or a creature falls
//! down limp.
//!
//! What is known of these blocks is in `specs/nif/joints.md`, and the claims C1 to C11 here are its claims. Their shapes and
//! the blocks of the joints are those of [`solid`](crate::solid), whose claims are in `specs/nif/solid-shapes.md`. What a
//! body does with all this is not decided here.

mod stiff;
mod write;

use crate::file::NifFile;
use crate::links::{Links, Result, Wrong, wrong};
use crate::model::{LeftOut, Transform, Why};
use crate::motion::LARGEST;
use crate::solid::joints::{Joints, Raw, cross};
use crate::solid::read::{Found, lengths, number};
use crate::solid::{Filter, JointKind, SolidShape, UNITS, Whose, each_body};

/// The most joints of one skeleton. The number is a choice of this reader: `[hypothesis]` no file of the game or of a mod comes
/// near it. The observation `skeleton-joints` finds 43 at most.
pub const MAX_JOINTS: usize = 1024;

/// The bodies of a skeleton.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct JointedBones {
    /// The bones that have a body, in the order of the tree.
    pub bones: Vec<BoneBody>,
    /// What holds two of them together, in the order of the bones that name it.
    pub joints: Vec<BoneJoint>,
    /// What the reader met on its way and did not take, each block once.
    pub left_out: Vec<LeftOut>,
}

/// The body of a bone, where the file has it at rest. All places are in the space of the model.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BoneBody {
    /// The name of the bone, which is the node that it hangs from.
    pub bone: String,
    /// From the space of the body to that of the model. That space is the one of its bone, but for a body with a place of its
    /// own (claim C4 of `solid-shapes`).
    pub place: Transform,
    /// Which kind of thing it is. Its flags have the part of the body (claim C7 of `solid-shapes`).
    pub filter: Filter,
    /// What it weighs, in kilograms. 0 stands for what nothing can move.
    pub mass: f32,
    /// The middle of its weight.
    pub middle: [f32; 3],
    /// How much of its speed, and how much of its turning, it loses in a second (claim C2). 0.05 is a twentieth.
    pub slows: [f32; 2],
    /// How hard it slides over something (claim C2).
    pub friction: f32,
    /// How much of its speed is left when it bumps into something (claim C2).
    pub bounce: f32,
    /// Its shapes. There is one at least.
    pub shapes: Vec<SolidShape>,
}

/// What holds the bodies of two bones together, where they are at rest.
#[derive(Debug, Clone, PartialEq)]
pub struct BoneJoint {
    /// How they can still move.
    pub kind: JointKind,
    /// The two bones. In nearly every joint of the game the first one is the lower one of the tree, which names the joint, and
    /// the second one is the bone that it hangs on (claim C3).
    pub ends: [BoneEnd; 2],
    /// How far they can turn.
    pub turns: Turns,
    /// How hard the joint itself is to move, in the unit of the file, of which no page says what it is (claim C6).
    pub friction: f32,
}

/// One of the bones that a joint holds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneEnd {
    /// Its number in [`JointedBones::bones`].
    pub bone: usize,
    /// Where the joint holds it.
    pub point: [f32; 3],
    /// The line about which a hinge turns, or the one along a limb about which it twists. Its length is 1. It says nothing for a
    /// joint that turns every way.
    pub along: [f32; 3],
    /// A direction square to it, from which angles count. Its length is 1.
    pub across: [f32; 3],
}

/// How far two bones can turn against each other. All angles are in radians, and the first of two is not above the second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Turns {
    /// Every way.
    Free,
    /// About one line, all the way round.
    Round,
    /// About one line, from one angle to another. The angle is the one from the `across` of the second bone to that of the first,
    /// and it grows from there to `along` × `across` (claim C5).
    Hinge([f32; 2]),
    /// About a point (claim C4).
    Ragdoll {
        /// How far the `along` of the first bone can lean from that of the second one, to all sides.
        cone: f32,
        /// How far it can lean towards the `across` of the second bone and, below 0, away from it.
        plane: [f32; 2],
        /// How far the bones can be turned about their `along` when both lie on one line: the angle from the `across` of the
        /// first bone to that of the second one (claim C11).
        twist: [f32; 2],
    },
}

impl JointedBones {
    /// Reads the bodies of the bones of a skeleton. Bytes behind the footer are ignored, as
    /// [`NifFile::read_ignoring_trailing_bytes`] does it.
    ///
    /// A file without any is no error.
    ///
    /// # Errors
    /// See [`JointedBones::of`], and those of the container.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        Self::of(&NifFile::read_ignoring_trailing_bytes(bytes)?)
    }

    /// The bodies of the bones of a file that was read.
    ///
    /// A joint that is damaged costs only itself, and so does one that names a body which is not read: half a joint would hold
    /// its bone to the world. Both are in [`left_out`](Self::left_out).
    ///
    /// # Errors
    /// Those of [`SolidModel::of`](crate::solid::SolidModel::of).
    /// [`ModelError::Block`](crate::model::ModelError::Block) also when a body has a number that is none or is too large, and
    /// when there are more than [`MAX_JOINTS`] joints.
    pub fn of(file: &NifFile) -> Result<Self> {
        let mut bones = Vec::new();
        let (mut links, joints) = each_body(file, Whose::Bones, |_, found| {
            let block = found.block;
            bones.push(bone(found).map_err(|what| what.at(block))?);
            Ok(())
        })?;
        let joints = all(&mut links, &joints)?;
        Ok(Self {
            bones,
            joints,
            left_out: links.left_out,
        })
    }
}

type Read<T> = std::result::Result<T, Wrong>;

fn bone(found: Found) -> Read<BoneBody> {
    let Found {
        body,
        place,
        numbers,
        ..
    } = found;
    let share = |n: f32| {
        let is_one = (0.0..=LARGEST).contains(&n);
        is_one.then_some(n).ok_or(Wrong(
            "has a body that slows down by something that is no number",
        ))
    };
    let [slows, slows_turning] = numbers.slows;
    Ok(BoneBody {
        bone: body.node,
        place,
        filter: body.filter,
        mass: body.mass,
        middle: near(place.point(lengths(numbers.middle, UNITS)?))?,
        slows: [share(slows)?, share(slows_turning)?],
        friction: share(numbers.friction)?,
        bounce: share(numbers.bounce)?,
        shapes: body.shapes,
    })
}

fn near(point: [f32; 3]) -> Read<[f32; 3]> {
    for n in point {
        number(n)?;
    }
    Ok(point)
}

/// The joints between the bodies that were read.
fn all(links: &mut Links<'_>, joints: &Joints) -> Result<Vec<BoneJoint>> {
    let mut all = Vec::new();
    for (block, _, raw) in &joints.raw {
        if all.len() == MAX_JOINTS {
            return Err(wrong(*block, "is one joint more than are read"));
        }
        let mut ends = [None; 2];
        for (end, link) in ends.iter_mut().zip(raw.bodies) {
            // One that is not there is damaged, and one that was left out is only not here.
            let Ok(body) = links.link(*block, link) else {
                links.leave_out(*block, Why::Damaged);
                break;
            };
            *end = body.and_then(|body| joints.bodies.get(&body));
        }
        let [Some(first), Some(second)] = ends else {
            links.leave_out(*block, Why::Joint);
            continue;
        };
        match joint(raw, [first, second]) {
            Ok(joint) => all.push(joint),
            Err(_) => links.leave_out(*block, Why::Damaged),
        }
    }
    Ok(all)
}

fn joint(raw: &Raw, places: [&(usize, Transform); 2]) -> Read<BoneJoint> {
    let end = |at: usize| -> Read<BoneEnd> {
        let (bone, place) = places[at];
        // The directions are made square in the space of the model, after the place rather than before it, so that
        // they are of length 1 and square there whatever the place is; one that folds them too far costs the joint.
        let ways = match raw.turns {
            Some(turns) => turns[at],
            None => [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
        };
        let (along, across) = square(ways.map(|way| place.direction(way)))?;
        Ok(BoneEnd {
            bone: *bone,
            point: near(place.point(raw.points[at]))?,
            along,
            across,
        })
    };
    let numbers = raw.numbers;
    let range = |low: f32, high: f32| -> Read<[f32; 2]> {
        let is_one = low <= high && low >= -LARGEST && high <= LARGEST;
        is_one
            .then_some([low, high])
            .ok_or(Wrong("has angles in the wrong order"))
    };
    let (turns, friction) = match raw.kind {
        // The distance of a spring and the way of a slide are not taken (claim C8): no skeleton of the game has a spring, and
        // only a few devices have a slide.
        JointKind::Ball | JointKind::Spring | JointKind::Slide => (Turns::Free, 0.0),
        JointKind::Hinge => (Turns::Round, 0.0),
        JointKind::LimitedHinge => (Turns::Hinge(range(numbers[0], numbers[1])?), numbers[2]),
        JointKind::Ragdoll => {
            let [cone, plane_low, plane_high, twist_low, twist_high, friction] = numbers;
            let [_, cone] = range(0.0, cone)?;
            let turns = Turns::Ragdoll {
                cone,
                plane: range(plane_low, plane_high)?,
                twist: range(twist_low, twist_high)?,
            };
            (turns, friction)
        }
    };
    Ok(BoneJoint {
        kind: raw.kind,
        ends: [end(0)?, end(1)?],
        turns,
        friction: number(friction)?,
    })
}

/// How far the two directions of a joint may be from square, as a sine. It is a choice of this reader, for what is lost in the
/// digits of a file.
const SQUARE: f32 = 0.05;

/// The two directions of a joint, with the length 1 and exactly square to each other. The first one counts when they are not.
fn square([along, across]: [[f32; 3]; 2]) -> Read<([f32; 3], [f32; 3])> {
    let (along, across) = (unit(along)?, unit(across)?);
    let off: f32 = along.iter().zip(across).map(|(a, b)| a * b).sum();
    if off.abs() > SQUARE {
        return Err(Wrong(
            "has two directions that are not square to each other",
        ));
    }
    let side = unit(cross(along, across))?;
    Ok((along, cross(side, along)))
}

fn unit(v: [f32; 3]) -> Read<[f32; 3]> {
    let length = lengths(v, 1.0)?.iter().map(|n| n * n).sum::<f32>().sqrt();
    if length < 1e-3 || length > 1e3 {
        return Err(Wrong("has a direction without a length"));
    }
    Ok(v.map(|n| n / length))
}

#[cfg(test)]
mod tests;
