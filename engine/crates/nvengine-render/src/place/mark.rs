// SPDX-License-Identifier: GPL-3.0-only

//! Marks on surfaces: those that a plugin places, and those that shots leave.

use std::sync::Arc;

use bevy::math::{Quat, Vec3};

use crate::digest::{Digest, Digester, LIGHT, PLACE, digest};
use crate::frame::InstanceId;

/// Which mark it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MarkId {
    /// One that a plugin places.
    Placed(InstanceId),
    /// One that something left while the game went on. They are counted, so the oldest has the smallest number.
    Left(u64),
}

/// A picture that is thrown on every surface inside a box.
#[derive(Debug, Clone, PartialEq)]
pub struct MarkState {
    /// The middle of the box.
    pub place: Vec3,
    /// How the box is turned. Without a turn the picture is thrown along -Z, and its upper edge is at +Y.
    pub rotation: Quat,
    /// How wide, high and deep the box is, in metres.
    pub size: Vec3,
    /// The file with the picture, by its path in the game.
    pub picture: Arc<str>,
    /// The file that says where the mark faces.
    pub normals: Option<Arc<str>>,
    /// By what the picture is multiplied. It is linear.
    pub colour: Vec3,
    /// How much it shines.
    pub shine: f32,
    /// What the alpha of the picture does.
    pub alpha: MarkAlpha,
}

/// What the alpha of a mark does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkAlpha {
    /// It says how much of the mark is mixed with what is below.
    Mixed,
    /// It says whether there is something of the mark or nothing.
    Tested,
}

digest!(MarkState {
    place in PLACE,
    rotation,
    size in PLACE,
    picture,
    normals,
    colour in LIGHT,
    shine in LIGHT,
    alpha,
});
impl Digest for MarkId {
    fn digest(&self, _: f32, to: &mut dyn Digester) {
        let (case, number) = match self {
            Self::Placed(id) => (0, id.0.as_u64()),
            Self::Left(number) => (1, *number),
        };
        to.whole(case);
        to.whole(number);
    }
}
impl Digest for MarkAlpha {
    fn digest(&self, _: f32, to: &mut dyn Digester) {
        to.whole(match self {
            Self::Mixed => 0,
            Self::Tested => 1,
        });
    }
}
