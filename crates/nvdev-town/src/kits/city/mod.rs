// SPDX-License-Identifier: GPL-3.0-only

//! The kit of the city behind the sinkhole: three blocks along Meridian Avenue as people of about 1950 dreamt of the time to
//! come, long after it did not come.

#![allow(
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::too_many_lines,
    reason = "a wall is counted in u, y and d, and a piece is one list of its parts"
)]

mod crown;
mod future;
mod ground;
mod hang;
mod house;
mod inside;
mod layout;
mod look;
mod parking;
mod paving;
mod plan;
mod ruin;
mod sign;
mod street;
mod streets;
#[cfg(test)]
mod tests;
mod top;
mod upper;
mod wall;
mod window;

use crate::kit::{Budget, Kit, Map, Piece, Town, With};

/// The kit.
#[must_use]
pub fn kit() -> &'static dyn Kit {
    &City
}

struct City;

impl Kit for City {
    fn name(&self) -> &'static str {
        "city"
    }

    fn ids(&self) -> u32 {
        0x09_0000
    }

    fn pieces(&self, with: &With) -> Vec<Piece> {
        layout::city().pieces(with)
    }

    fn place(&self, _map: &Map, town: &mut Town) {
        layout::city().build(town);
    }

    fn budget(&self) -> Budget {
        Budget {
            triangles: 1_000_000,
            drawn: 400,
            texture_mib: 153,
        }
    }
}
