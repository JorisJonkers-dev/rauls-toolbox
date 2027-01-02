// SPDX-License-Identifier: GPL-3.0-only

//! The kit of things: wrecked cars, what stands in a yard and in a room, rubble, dry plants, and the many small things that
//! make a place look lived in and long left.

#![allow(
    clippy::similar_names,
    clippy::too_many_lines,
    reason = "side, sine and size are the words of every round thing, and what is in the yards is one table"
)]

mod car;
mod home;
mod looks;
mod place;
mod plants;
mod rubble;
#[cfg(test)]
mod tests;
mod yard;

use crate::kit::{Budget, Kind, Kit, MODULE, Map, Piece, Plant, State, Sway, Town, With};
use yard::Maker;

/// The kit.
#[must_use]
pub fn kit() -> &'static dyn Kit {
    &Everything
}

/// Where Second Street crosses Alder Street.
const SECOND: f32 = -110.0 * MODULE;

struct Everything;

impl Kit for Everything {
    fn name(&self) -> &'static str {
        "things"
    }

    fn ids(&self) -> u32 {
        0x05_0000
    }

    fn pieces(&self, _with: &With) -> Vec<Piece> {
        let mut all = car::pieces();
        all.extend(made(yard::YARD, 0x1000, true));
        all.extend(made(home::HOME, 0x2000, true));
        // What lies on the ground goes a little into it.
        all.extend(made(rubble::RUBBLE, 0x3000, false));
        all.extend(made(plants::PLANTS, 0x4000, false));
        all.iter_mut().for_each(looks::share);
        all
    }

    fn place(&self, map: &Map, town: &mut Town) {
        place::everything(map, town);
    }

    fn budget(&self) -> Budget {
        Budget {
            triangles: 250_000,
            drawn: 600,
            texture_mib: 105,
        }
    }
}

/// The pieces of a list, each in its states.
fn made(list: &[(&str, Maker, &[State])], seed: u32, stands: bool) -> Vec<Piece> {
    let one = |(number, (name, maker, states)): (u32, &(&str, Maker, &[State]))| {
        let states = states.iter().zip(0..);
        let pieces = states.map(|(state, n)| {
            let seed = seed + number * 8 + n;
            let mut all = maker(*state, &mut crate::tools::Dice::new(seed));
            let hangs = name.starts_with("wash_") || *name == "swing_seat";
            if stands && !hangs && *name != "path_3" {
                all.settle();
            }
            let mut piece = looks::piece(name, *state, all, seed);
            if hangs {
                piece.solid.clear();
            }
            piece.kind = kind(name);
            piece.sways = match *name {
                "swing_seat" => Some(Sway::Hangs { from: [0.0; 3] }),
                _ if hangs => Some(Sway::Cloth { fastened: [0.0; 3] }),
                _ => None,
            };
            piece
        });
        pieces.collect::<Vec<_>>()
    };
    (0..).zip(list).flat_map(one).collect()
}

/// What a thing is in the plugin.
fn kind(name: &str) -> Kind {
    match name {
        "chair" | "stool" | "sofa" | "armchair" | "bed" | "lawn_chair" | "bench" => Kind::Seat,
        "fridge" | "chest" | "bin" | "mailbox" | "suitcase" => Kind::Holds,
        "tin" | "bottle" | "plate" | "cup" | "pot" | "kettle" | "radio" | "books" | "can_fuel" => {
            Kind::Taken
        }
        "ball" => Kind::Pushed,
        _ if name.starts_with("tree_") => Kind::Plant(Plant {
            sown: false,
            gives: 0.05,
            on_gravel: false,
        }),
        _ if ["bush_", "weed_", "grass_", "tumbleweed"]
            .iter()
            .any(|start| name.starts_with(start)) =>
        {
            Kind::Plant(Plant {
                sown: false,
                gives: 0.12,
                on_gravel: false,
            })
        }
        _ => Kind::Static,
    }
}
