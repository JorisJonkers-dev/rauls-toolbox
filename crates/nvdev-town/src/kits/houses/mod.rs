// SPDX-License-Identifier: GPL-3.0-only

//! The kit of houses: walls, roofs, porches and floors on the grid of four feet, from which three plans are built.

use crate::kit::{Budget, Kit, Map, Piece, Town, With};

/// The kit.
#[must_use]
pub fn kit() -> &'static dyn Kit {
    &Houses
}

struct Houses;

impl Kit for Houses {
    fn name(&self) -> &'static str {
        "houses"
    }

    fn ids(&self) -> u32 {
        0x01_0000
    }

    fn pieces(&self, _with: &With) -> Vec<Piece> {
        Vec::new()
    }

    fn place(&self, _map: &Map, _town: &mut Town) {}

    fn budget(&self) -> Budget {
        Budget {
            triangles: 110_000,
            drawn: 450,
            texture_mib: 130,
        }
    }
}
