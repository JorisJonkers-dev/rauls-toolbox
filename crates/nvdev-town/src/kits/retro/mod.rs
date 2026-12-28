// SPDX-License-Identifier: GPL-3.0-only

//! The kit of the future that did not come: buses, stops, booths, cars, machines and signs as the 1950s dreamt them, long broken.
//!
//! Every shape and every name is our own. The style and what a thing has comes from patents and from photographs that the
//! government of the United States took, which are in the public domain; `docs/design/demo-town.md` names them.

#![allow(
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::too_many_lines,
    reason = "corners are a, b and c at x, y and z, and a piece is one list of its parts"
)]

mod booths;
mod bus;
mod cars;
mod coach;
mod gear;
mod hull;
mod look;
mod machines;
mod place;
mod robots;
mod sand;
mod signs;
mod stops;
#[cfg(test)]
mod tests;

use crate::kit::{Budget, Kit, Map, Piece, State, Town, With};

/// The kit.
#[must_use]
pub fn kit() -> &'static dyn Kit {
    &Retro
}

struct Retro;

impl Kit for Retro {
    fn name(&self) -> &'static str {
        "retro"
    }

    fn ids(&self) -> u32 {
        0x0a_0000
    }

    fn pieces(&self, _with: &With) -> Vec<Piece> {
        let all = |state| {
            [
                vec![coach::coach("coach_9", state), bus::bus("bus_8", state)],
                gear::pieces(state),
                vec![sand::drift(state)],
                stops::pieces(state),
                booths::pieces(state),
                cars::pieces(state),
                machines::pieces(state),
                signs::pieces(state),
            ]
            .concat()
        };
        State::ALL.into_iter().flat_map(all).collect()
    }

    fn place(&self, map: &Map, town: &mut Town) {
        place::everything(map, town);
    }

    fn budget(&self) -> Budget {
        Budget {
            triangles: 60_000,
            drawn: 64,
            texture_mib: 40,
        }
    }
}
