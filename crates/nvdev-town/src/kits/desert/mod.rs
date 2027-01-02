// SPDX-License-Identifier: GPL-3.0-only

//! The desert around the town: rock, cliffs, sand on the road, and what grows there.

#![allow(
    clippy::similar_names,
    clippy::too_many_lines,
    reason = "side, sine and size are the words of every round thing, and a plant grows in one go"
)]

mod bushes;
mod cactus;
mod cliff;
mod land;
mod place;
mod rock;
mod shape;
#[cfg(test)]
mod tests;
mod trees;

use crate::kit::{Budget, Kind, Kit, Map, Name, Piece, Plant, State, Town, With};
use shape::{Dice, Seen};

use State::{Kept, Ruined, Worn};

struct Desert;

/// The kit.
#[must_use]
pub fn kit() -> &'static dyn Kit {
    &Desert
}

/// Makes a thing of an age in a state.
type Grower = fn(u8, State, &mut Dice) -> Seen;
type Maker = fn(State, &mut Dice) -> Seen;

/// The plants, each young, grown and old, and one that died.
const PLANTS: [(&str, Grower, f32); 8] = [
    ("barrel", cactus::barrel, 0.0),
    ("cholla", cactus::cholla, 0.0),
    ("pear", cactus::pear, 0.0),
    ("beavertail", cactus::beavertail, 0.0),
    ("joshua", trees::joshua, 0.03),
    ("yucca", trees::yucca, 0.02),
    ("creosote", bushes::creosote, 0.12),
    ("burrobush", bushes::burrobush, 0.05),
];

/// The other things, each with the seed of its dice, so that taking one out changes nothing of the others.
const OTHERS: [(&str, u32, Maker, &[State]); 8] = [
    ("boulder_1", 0x400, rock::boulder, &[Kept, Worn]),
    ("boulder_2", 0x410, rock::boulder, &[Kept, Worn]),
    ("heap_1", 0x420, rock::heap, &[Kept]),
    ("heap_2", 0x430, rock::heap, &[Kept]),
    ("ledge", 0x450, rock::ledge, &[Kept, Worn]),
    ("log", 0x460, trees::log, &[Ruined]),
    ("tumbleweeds", 0x470, bushes::tumbleweeds, &[Worn]),
    ("drift", 0x480, land::drift, &[Worn]),
];

/// How a plant moves in the wind, and on what ground it grows by itself.
const fn grows(sown: bool, gives: f32, on_gravel: bool) -> Kind {
    Kind::Plant(Plant {
        sown,
        gives,
        on_gravel,
    })
}

fn piece(name: &str, state: State, kind: Kind, seen: Seen) -> Piece {
    Piece {
        kind,
        near: seen.near,
        far: seen.far,
        solid: seen.solid,
        ..Piece::new(Name::new("desert", name, state))
    }
}

impl Kit for Desert {
    fn name(&self) -> &'static str {
        "desert"
    }

    fn ids(&self) -> u32 {
        0x08_0000
    }

    fn pieces(&self, _with: &With) -> Vec<Piece> {
        let mut all = Vec::new();
        for ((name, grower, gives), number) in PLANTS.into_iter().zip(0_u32..) {
            for (age, state) in [(1, Kept), (2, Kept), (3, Kept), (2, Ruined)] {
                let seed = 0x100 + number * 16 + u32::from(age) + 8 * u32::from(state == Ruined);
                let seen = grower(age, state, &mut Dice::new(seed));
                let name = format!("{name}_{age}");
                all.push(piece(&name, state, grows(false, gives, false), seen));
            }
        }
        for (name, seed, maker, states) in OTHERS {
            for (state, n) in states.iter().zip(0_u32..) {
                let seen = maker(*state, &mut Dice::new(seed + n));
                all.push(piece(name, *state, Kind::Static, seen));
            }
        }
        let map = Map::tamarisk();
        for (name, _, seen) in (0..Map::TABLES).flat_map(|table| cliff::cliffs(&map, table)) {
            all.push(piece(&name, Kept, Kind::Static, seen));
        }
        all.push(piece(
            "crests",
            Kept,
            Kind::Static,
            land::crests(&map, place::CRESTS),
        ));
        all.push(piece(
            "beyond",
            Kept,
            Kind::Static,
            land::beyond(&map, place::BEYOND),
        ));
        // What grows by itself.
        let dice = &mut Dice::new(0x700);
        for (name, gives, on_gravel, seen) in [
            (
                "sown_creosote",
                0.12,
                false,
                bushes::sown_bush(1.25, 0.8, [0.66, 0.78, 0.42], dice),
            ),
            (
                "sown_burrobush",
                0.05,
                false,
                bushes::sown_bush(0.34, 0.34, [0.94, 1.0, 0.98], dice),
            ),
            ("sown_grass", 0.10, false, bushes::sown_grass(dice)),
            // Stones do not move in the wind, and they lie on the rubble below the cliffs as well.
            ("sown_stones", 0.0, true, rock::sown_stones(dice)),
        ] {
            all.push(piece(name, Kept, grows(true, gives, on_gravel), seen));
        }
        all
    }

    fn place(&self, map: &Map, town: &mut Town) {
        place::everything(map, town);
    }

    fn budget(&self) -> Budget {
        Budget {
            triangles: 170_000,
            drawn: 360,
            texture_mib: 20,
        }
    }
}
