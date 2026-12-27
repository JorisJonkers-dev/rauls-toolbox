// SPDX-License-Identifier: GPL-3.0-only

//! The kit of poles: wooden poles with their arms and wires, street lights, a beacon and lamps.

#![allow(
    clippy::too_many_lines,
    clippy::similar_names,
    clippy::many_single_char_names,
    reason = "a shape is one list of places, and x, y, z, a and b are its words"
)]

mod arm;
mod digits;
mod light;
mod mast;
mod plan;
mod pole;
mod shape;
#[cfg(test)]
mod tests;
mod wire;

use plan::Plan;

use crate::kit::{Budget, Kit, Map, Piece, State, Town, With};

/// The folder of the kit.
const NAME: &str = "poles";
const STATES: [State; 4] = State::ALL;
/// The seed of the places. [`Kit::place`] is not given the one of the town.
const SEED: u32 = 1;

/// The kit.
#[must_use]
pub fn kit() -> &'static dyn Kit {
    &Poles
}

struct Poles;

impl Kit for Poles {
    fn name(&self) -> &'static str {
        NAME
    }

    fn ids(&self) -> u32 {
        0x03_0000
    }

    fn pieces(&self, with: &With) -> Vec<Piece> {
        let mut all = pole::pieces(with.seed);
        all.extend(arm::pieces());
        all.extend(light::pieces());
        all.extend(mast::pieces());
        // The wires are made for the places of their ends.
        all.extend(Plan::new(&Map::tamarisk(), SEED).into_pieces());
        all
    }

    fn place(&self, map: &Map, town: &mut Town) {
        Plan::new(map, SEED).put(SEED, town);
    }

    fn budget(&self) -> Budget {
        Budget {
            triangles: 60_000,
            drawn: 150,
            texture_mib: 45,
        }
    }
}
