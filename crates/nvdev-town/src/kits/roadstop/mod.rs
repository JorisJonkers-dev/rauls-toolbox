// SPDX-License-Identifier: GPL-3.0-only

//! The kit of the road stop: a diner, a filling station, signs with glass tubes, billboards, a water tower and a shelter.

#![allow(
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::too_many_lines,
    reason = "corners are a, b and c at x, y and z, and a piece is one list of its parts"
)]

mod boards;
mod diner;
mod dirt;
mod forecourt;
mod form;
mod letters;
mod look;
mod panes;
mod place;
mod posters;
mod room;
mod shelter;
mod signs;
mod station;
#[cfg(test)]
mod tests;
mod tower;
mod tubes;
mod yard;

use crate::kit::{Budget, Kit, Map, Piece, State, Town, With};

/// The kit.
#[must_use]
pub fn kit() -> &'static dyn Kit {
    &RoadStop
}

/// Whether the kit that makes the lamps below a ceiling is there. Each kit is a folder of its own, and one may be absent.
fn has_poles() -> bool {
    crate::kits::all().iter().any(|(name, _)| *name == "poles")
}

struct RoadStop;

impl Kit for RoadStop {
    fn name(&self) -> &'static str {
        "roadstop"
    }

    fn ids(&self) -> u32 {
        0x04_0000
    }

    fn pieces(&self, _with: &With) -> Vec<Piece> {
        let all = |state| {
            [
                diner::pieces(state),
                room::pieces(state),
                signs::pieces(state),
                yard::pieces(state),
                vec![tower::tower(state), shelter::shelter(state)],
                boards::pieces(state),
                station::pieces(state),
                forecourt::pieces(state),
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
            triangles: 70_000,
            drawn: 200,
            texture_mib: 85,
        }
    }
}
