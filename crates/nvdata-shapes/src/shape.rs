// SPDX-License-Identifier: GPL-3.0-only
//! A solid shape: corners, and triangles between them.

use crate::vector::{Solid, dot, minus, mix, short, unit};

/// A corner of a shape.
///
/// Lengths are in the unit of the size that was asked for. The middle of the lower edge of the card is `[0, 0, 0]`. The first
/// number goes to the right, the second up, and the third towards the one who looks at the picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corner {
    /// Where it is.
    pub place: [f32; 3],
    /// Which way the surface looks there. It is 1 long. A leaf has one surface, so the light on its back takes the opposite.
    pub normal: [f32; 3],
    /// Its place in the whole picture, not in the part: both numbers from 0 to 1, from the left and from the top.
    pub picture: [f32; 2],
    /// With what the colour of the picture is multiplied. It is 1 for all but the leaves of a tree.
    pub tint: [f32; 3],
    /// How long the way along the plant is from the ground to here. The wind bends a blade more the longer it is.
    pub from_root: f32,
    /// How loose this corner is, for the fast tremble in the wind: 0 for wood and for a root, 1 for the end of a leaf.
    pub loose: f32,
    /// A number from 0 to 1 that all corners of one blade or leaf share, so that each trembles for itself.
    pub own: f32,
}

/// Corners and triangles.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Shape {
    /// The corners.
    pub corners: Vec<Corner>,
    /// Three corners for each triangle, counted against the clock when one sees its front.
    pub triangles: Vec<[u32; 3]>,
}

impl Shape {
    /// Lets the light fall on it as on a ball around `middle`, which makes a crown soft and round.
    ///
    /// With a `share` of 1 it is that of the ball alone, and with 0 nothing changes.
    pub fn light_as_ball(&mut self, middle: [f32; 3], share: f32) {
        let share = f64::from(share).clamp(0.0, 1.0);
        for corner in &mut self.corners {
            let own = corner.normal.map(f64::from);
            let out = minus(corner.place.map(f64::from), middle.map(f64::from));
            corner.normal = unit(mix(own, unit(out, own), share), own).map(short);
        }
    }

    pub(crate) fn add(&mut self, corner: Corner) -> u32 {
        let number = u32::try_from(self.corners.len()).unwrap_or(u32::MAX);
        self.corners.push(corner);
        number
    }

    /// The four corners of a piece of surface: lower left, lower right, upper left, upper right.
    pub(crate) fn add_four(&mut self, [left, right, up_left, up_right]: [u32; 4]) {
        self.triangles.push([left, right, up_right]);
        self.triangles.push([left, up_right, up_left]);
    }
}

/// `normal` with the side to the front that `front` has.
#[must_use]
pub fn facing(normal: Solid, front: Solid) -> Solid {
    if dot(normal, front) < 0.0 {
        normal.map(|side| -side)
    } else {
        normal
    }
}
