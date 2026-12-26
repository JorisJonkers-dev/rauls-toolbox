// SPDX-License-Identifier: GPL-3.0-only

//! [`Stand`]: where somebody wants something to stand, before it is checked.

use crate::{Position, Turn};

/// Where a reference shall stand, and how it shall be turned, as whoever moves it says it. The numbers come from outside
/// and can be anything: the function that gets them refuses what is no [`Position`] and no [`Turn`].
///
/// Three numbers alone are a `Stand` too, which says nothing of a turn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stand {
    /// X, Y and Z, with the numbers and the axes of the plugin file.
    pub xyz: [f32; 3],
    /// The angles about X, Y and Z. Nothing means that it keeps the turn that it has, and that something new is not turned.
    pub turn: Option<[f32; 3]>,
}

impl From<[f32; 3]> for Stand {
    fn from(xyz: [f32; 3]) -> Self {
        Self { xyz, turn: None }
    }
}

impl Stand {
    /// At X, Y and Z with these angles about X, Y and Z.
    #[must_use]
    pub const fn turned(xyz: [f32; 3], radians: [f32; 3]) -> Self {
        let turn = Some(radians);
        Self { xyz, turn }
    }

    /// Both, when they can be.
    pub(crate) fn checked(self) -> Result<(Position, Option<Turn>), String> {
        let position = Position::new(self.xyz).map_err(|error| error.to_string())?;
        let turn = self.turn.map(Turn::new).transpose();
        Ok((position, turn.map_err(|error| error.to_string())?))
    }
}
