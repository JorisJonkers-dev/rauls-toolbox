// SPDX-License-Identifier: GPL-3.0-only
//! What a model is made of for a body that bumps into it, as plain data: its bodies with their solid shapes, each with
//! its place in the space of the model, in units of the plugin files.
//!
//! What is known of these blocks is in `specs/nif/solid-shapes.md`, and the claims C1 to C44 here are its claims. The
//! shapes are given as they are: nothing is united, a hull stays a set of points, and what a body does with them is not
//! decided here.

pub(crate) mod joints;
pub(crate) mod read;
pub(crate) mod write;

use crate::block::AvObject;
use crate::file::NifFile;
use crate::links::{Links, Result, wrong};
use crate::model::{HIDDEN, LeftOut, Transform, Walk, Why};
use crate::motion::LARGEST;
use joints::Joints;
pub use joints::{Joint, JointEnd, JointKind};
use read::Found;

/// How many units of a plugin file one unit of the physics is (claim C11, `[hypothesis]`).
pub const UNITS: f32 = 7.0;

/// How many shapes may stand in each other. The number is a choice of this reader: `[hypothesis]` a file of the game or
/// of a mod has some four.
pub const MAX_DEPTH: usize = 32;

/// The solid shapes of a model.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SolidModel {
    /// The bodies that have a shape, in the order of the tree.
    pub bodies: Vec<SolidBody>,
    /// What the reader met on its way and did not take, each block once. A shape that is drawn is not among them.
    pub left_out: Vec<LeftOut>,
}

/// Shapes that belong together: they stand still or move as one.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SolidBody {
    /// The name of the node or the drawn shape that it hangs from (claim C1). It can be empty.
    pub node: String,
    /// Whether the file says not to show that node, or one above it. Whether it is solid then is open (claim C38).
    pub hidden: bool,
    /// Which kind of thing it is.
    pub filter: Filter,
    /// The flags of the block that joins it to its node (claim C1). Bit 0 says that it is active.
    pub flags: u16,
    /// How it may move (claim C8): 7 is fixed, 6 goes only where an animation puts it, and most others move freely.
    pub motion: u8,
    /// How much care its bumps take (claim C8). 1 is for what is fixed.
    pub quality: u8,
    /// What it weighs, in kilograms. 0 stands for what nothing can move (claim C8).
    pub mass: f32,
    /// Whether the wind moves it.
    pub wind: WindFlags,
    /// Its shapes, in the order of the file. There is one at least.
    pub shapes: Vec<SolidShape>,
    /// What holds it and another body together, when its own block names that. The other body does not have it.
    pub joints: Vec<Joint>,
}

/// Whether the wind moves a body, as the number of the file (claims C3 and C44).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct WindFlags(pub u32);

impl WindFlags {
    /// The wind moves it.
    pub const MOVES: Self = Self(1);

    /// Whether the wind moves it, or nothing for a number of which no documentation says what it means.
    #[must_use]
    pub const fn moves(self) -> Option<bool> {
        match self.0 {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
}

/// Which kind of thing something is, for whoever decides what meets what (claim C7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Filter {
    /// The number of its layer: 1 is for what never moves, 4 for clutter, 15 for what nothing bumps into.
    pub layer: u8,
    /// Bits 0 to 4 are a part of the body when the layer is 8. Bit 6 says that nothing bumps into it.
    pub flags: u8,
    /// The number of its group.
    pub group: u16,
}

/// One solid shape.
#[derive(Debug, Clone, PartialEq)]
pub struct SolidShape {
    /// From the space of the shape to that of the model. Its three rows are a turn to within a hundredth, and its scale
    /// is above 0. All lengths of [`form`](Self::form) still have to go through that scale.
    pub place: Transform,
    /// What it is made of.
    pub material: Material,
    /// The filter of a piece of a mesh, when the file has one for it (claim C31). Whether it or that of the body counts
    /// is open.
    pub filter: Option<Filter>,
    /// What it is.
    pub form: Form,
}

/// What a solid shape is. All lengths are in units of the plugin files and finite, and none is below 0.
///
/// A `shell` is the thickness of a skin around the shape (claim C13). By claim C14 it lies outside, `[hypothesis]`.
#[derive(Debug, Clone, PartialEq)]
pub enum Form {
    /// A box around the origin of its place.
    Box {
        /// Half of its length along each axis. One or two of them can be 0, as in a flat wall.
        half: [f32; 3],
        /// See [`Form`].
        shell: f32,
    },
    /// A ball around the origin of its place.
    Ball {
        /// Above 0.
        radius: f32,
    },
    /// Everything that is as near as `radius` to the line between two points.
    Capsule {
        /// The two points.
        ends: [[f32; 3]; 2],
        /// Above 0.
        radius: f32,
    },
    /// The smallest shape without a hollow that has all these points in it.
    Hull {
        /// The points, as the file has them. There is one at least.
        points: Vec<[f32; 3]>,
        /// See [`Form`].
        shell: f32,
    },
    /// A surface of triangles.
    Mesh {
        /// The points.
        points: Vec<[f32; 3]>,
        /// Every number is that of a point. There is one triangle at least. Which side is the front is open (claim C37).
        triangles: Vec<[u16; 3]>,
        /// See [`Form`].
        shell: f32,
    },
}

/// What a solid shape is made of, as the number of the file (claim C12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct Material(pub u32);

/// The names of the materials, by their number (claim C12).
const MATERIALS: [&str; 32] = [
    "stone",
    "cloth",
    "dirt",
    "glass",
    "grass",
    "metal",
    "organic",
    "skin",
    "water",
    "wood",
    "heavy stone",
    "heavy metal",
    "heavy wood",
    "chain",
    "bottle cap",
    "elevator",
    "hollow metal",
    "sheet metal",
    "sand",
    "broken concrete",
    "vehicle body",
    "solid vehicle part",
    "hollow vehicle part",
    "barrel",
    "bottle",
    "soda can",
    "pistol",
    "rifle",
    "shopping cart",
    "lunch box",
    "baby rattle",
    "rubber ball",
];

impl Material {
    /// The one name for it, or nothing for a number that the documentation does not have.
    #[must_use]
    pub fn name(self) -> Option<&'static str> {
        let known = self.0 < 128;
        MATERIALS
            .get(self.0 as usize % 32)
            .copied()
            .filter(|_| known)
    }

    /// Whether it is that of a platform.
    #[must_use]
    pub const fn platform(self) -> bool {
        self.0 < 128 && self.0 & 32 != 0
    }

    /// Whether it is that of stairs.
    #[must_use]
    pub const fn stairs(self) -> bool {
        self.0 < 128 && self.0 & 64 != 0
    }
}

impl SolidModel {
    /// Reads the solid shapes of a file. Bytes behind the footer are ignored, as
    /// [`NifFile::read_ignoring_trailing_bytes`] does it.
    ///
    /// A model without any is no error.
    ///
    /// # Errors
    /// See [`SolidModel::of`], and those of the container.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        Self::of(&NifFile::read_ignoring_trailing_bytes(bytes)?)
    }

    /// The solid shapes of a file that was read.
    ///
    /// # Errors
    /// [`ModelError::LaterGame`](crate::model::ModelError::LaterGame) for a file of a later game.
    /// [`ModelError::Block`](crate::model::ModelError::Block) when a node is in the tree twice, a shape contains itself
    /// or stands in more than [`MAX_DEPTH`] others, a block names one that is not there or is of another type, or does
    /// not have the fields of its type, a triangle has a corner that is not there or that belongs to another piece, a
    /// number is none or is above [`LARGEST`], a size is below 0, and when the shapes of the file are larger than
    /// [`MAX_BYTES`](crate::MAX_BYTES).
    pub fn of(file: &NifFile) -> Result<Self> {
        let mut bodies: Vec<SolidBody> = Vec::new();
        let (mut links, joints) = each_body(file, Whose::Things, |_, found| {
            bodies.push(found.body);
            Ok(())
        })?;
        joints.finish(&mut links, &mut bodies);
        Ok(Self {
            bodies,
            left_out: links.left_out,
        })
    }
}

/// Which bodies somebody reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Whose {
    /// Those of things. The bodies of bones are named and left out.
    Things,
    /// Those of bones as well.
    Bones,
}

/// Goes through the nodes of a file and hands over each body that is read, in the order of the tree. Its number is how many
/// came before it. The joints wait for the places of all of them.
pub(crate) fn each_body(
    file: &NifFile,
    whose: Whose,
    mut take: impl FnMut(&mut Links<'_>, Found) -> Result<()>,
) -> Result<(Links<'_>, Joints)> {
    let mut walk = Walk::new(file)?;
    let mut joints = Joints::default();
    let mut number = 0;
    // The next one is at the end.
    let mut waiting = Vec::new();
    for root in file.roots.iter().rev() {
        if let Some(block) = walk.links.link(0, *root)? {
            waiting.push(Next {
                block,
                outer: Transform::default(),
                hidden: false,
            });
        }
    }
    while let Some(next) = waiting.pop() {
        if let Some(found) = visit(&mut walk, &next, &mut waiting, whose)? {
            joints.of_body(&mut walk.links, number, &found)?;
            take(&mut walk.links, found)?;
            number += 1;
        }
    }
    Ok((walk.links, joints))
}

/// A block that waits for its turn.
struct Next {
    block: usize,
    outer: Transform,
    hidden: bool,
}

/// The body of a node or a drawn shape. What hangs from it waits.
fn visit(
    walk: &mut Walk<'_>,
    next: &Next,
    waiting: &mut Vec<Next>,
    whose: Whose,
) -> Result<Option<Found>> {
    let block = next.block;
    walk.enter(block)?;
    if let Some(node) = walk.node(block)? {
        let (outer, hidden) = place(walk, next, &node.av)?;
        for child in node.children.iter().rev() {
            if let Some(block) = walk.links.link(block, *child)? {
                waiting.push(Next {
                    block,
                    outer,
                    hidden,
                });
            }
        }
        read::body(&mut walk.links, whose, block, &node.av, &outer, hidden)
    } else if let Some(shape) = walk.shape(block)? {
        let (outer, hidden) = place(walk, next, &shape.av)?;
        read::body(&mut walk.links, whose, block, &shape.av, &outer, hidden)
    } else {
        walk.links.leave_out(block, Why::Unknown);
        Ok(None)
    }
}

/// Where a node is in the model, and whether it is hidden.
fn place(walk: &mut Walk<'_>, next: &Next, av: &AvObject) -> Result<(Transform, bool)> {
    walk.links
        .leave_out_link(next.block, av.net.controller, Why::Movement)?;
    let place = next.outer.after(&Transform::of(av));
    if place.is_finite() {
        Ok((place, next.hidden || av.flags & HIDDEN != 0))
    } else {
        Err(wrong(next.block, "has a place that is no number"))
    }
}

#[cfg(test)]
mod tests;
