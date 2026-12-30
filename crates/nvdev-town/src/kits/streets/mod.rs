// SPDX-License-Identifier: GPL-3.0-only

//! The kit of streets: asphalt with a crown, kerbs, walks of slabs, worn lines, drains and signs, in four states.

#![allow(
    clippy::too_many_lines,
    clippy::similar_names,
    clippy::many_single_char_names,
    reason = "a shape is one list of places, and x, y, z, a and b are its words"
)]

mod cross;
mod iron;
mod lay;
mod letters;
mod lines;
mod net;
mod rail;
mod road;
mod section;
mod side;
mod signs;
mod verge;

use crate::kit::{Budget, Kit, Map, Name, Piece, State, Town, With};
use cross::Arm;
use lines::{Kind, line};
use rail::End;
use road::{Begins, COUNTY, STOPS, TOWN, VARIANTS, road, trench};
use section::LONG;
use side::{Side, side};
use verge::Ditch;

/// The kit.
#[must_use]
pub fn kit() -> &'static dyn Kit {
    &Streets
}

struct Streets;

/// The name of the folder.
const KIT: &str = "streets";

/// The letter of a variant in the name of a piece.
fn letter(variant: u8) -> char {
    char::from(b'a' + variant)
}

impl Kit for Streets {
    fn name(&self) -> &'static str {
        KIT
    }

    fn ids(&self) -> u32 {
        0x02_0000
    }

    fn pieces(&self, with: &With) -> Vec<Piece> {
        State::ALL
            .into_iter()
            .flat_map(|state| all(state, with.seed))
            .collect()
    }

    fn place(&self, map: &Map, town: &mut Town) {
        lay::lay(map, town);
    }

    fn budget(&self) -> Budget {
        Budget {
            triangles: 60_000,
            drawn: 250,
            texture_mib: 85,
        }
    }
}

/// Every piece in one state.
fn all(state: State, seed: u32) -> Vec<Piece> {
    let name = |what: &str| Name::new(KIT, what, state);
    let each = |what: &str, variant: u8| name(&format!("{what}_{}", letter(variant)));
    let seed = |variant: u8, by: u32| seed * 1000 + 100 * u32::from(variant) + by;
    let mut all = Vec::new();
    for (what, bed, by) in [("road_4", &TOWN, 17), ("highway_4", &COUNTY, 22)] {
        for variant in 0..VARIANTS {
            all.push(road(
                each(what, variant),
                bed,
                variant,
                Begins::Within,
                seed(variant, by),
            ));
        }
        if state == State::Ruined {
            for variant in 0..3 {
                let name = each(&format!("{what}_into"), variant);
                all.push(road(
                    name,
                    bed,
                    variant,
                    Begins::Here,
                    seed(variant, by + 7),
                ));
            }
        }
    }
    for variant in 0..2 {
        // Both begin the tile of the asphalt anew, as they are the first ones behind a crossing.
        let begins = Begins::Within;
        all.push(road(
            each("road_4_stop", variant),
            &STOPS,
            3 * variant,
            begins,
            seed(variant, 31),
        ));
        all.push(trench(each("road_1", variant), &TOWN, seed(variant, 32)));
        all.push(trench(
            each("highway_1", variant),
            &COUNTY,
            seed(variant, 33),
        ));
        all.push(cross::corner(
            each("kerb_corner", variant),
            Arm::Neither,
            seed(variant, 65),
        ));
        all.push(line(
            each("line_edge", variant),
            Kind::Edge,
            seed(variant, 91),
        ));
    }
    for variant in 0..side::VARIANTS {
        all.push(side(
            each("walk_4", variant),
            &Side::Walk(4),
            seed(variant, 41),
        ));
        all.push(side(
            each("walk_1", variant),
            &Side::Walk(1),
            seed(variant, 341),
        ));
        all.push(side(
            each("drive_3", variant),
            &Side::Drive,
            seed(variant, 641),
        ));
    }
    for variant in 0..verge::VARIANTS {
        all.push(verge::shoulder(
            each("shoulder_4", variant),
            LONG,
            seed(variant, 51),
        ));
        all.push(verge::bank(
            each("verge_4", variant),
            LONG,
            Ditch::NONE,
            seed(variant, 52),
        ));
        all.push(verge::bank(
            each("ditch_4", variant),
            LONG,
            Ditch::WHOLE,
            seed(variant, 54),
        ));
        for (county, what) in [(true, "line_centre_county"), (false, "line_centre_town")] {
            all.push(line(
                each(what, variant),
                Kind::Centre { county },
                seed(variant, 92),
            ));
        }
    }
    all.push(verge::shoulder(
        name("shoulder_3_a"),
        0.75 * LONG,
        seed(0, 58),
    ));
    all.push(verge::bank(
        name("verge_3_a"),
        0.75 * LONG,
        Ditch::NONE,
        seed(0, 55),
    ));
    // The ditch begins and ends where the land of the map has it.
    let [begins, ends] = [3.656, 3.62];
    for (what, ditch) in [
        ("ditch_in", Ditch::between(begins, 99.0)),
        ("ditch_on", Ditch::between(begins - LONG, 99.0)),
        ("ditch_out", Ditch::between(-99.0, ends)),
    ] {
        all.push(verge::bank(name(what), LONG, ditch, seed(0, 56)));
        all.push(verge::bank(
            name(&format!("{what}_left")),
            LONG,
            ditch.left(),
            seed(0, 57),
        ));
    }
    let pieces = [
        cross::cross_4(name("cross_4"), seed(0, 61)),
        cross::cross_3(name("cross_3"), seed(0, 62)),
        cross::dead_end(name("dead_end"), true, seed(0, 63)),
        cross::dead_end(name("highway_end"), false, seed(0, 64)),
        cross::corner(name("kerb_corner_x"), Arm::AlongX, seed(0, 66)),
        cross::corner(name("kerb_corner_z"), Arm::AlongZ, seed(0, 67)),
        line(
            name("line_double_county"),
            Kind::Double { county: true },
            seed(0, 93),
        ),
        line(
            name("line_double_town"),
            Kind::Double { county: false },
            seed(0, 94),
        ),
        line(name("line_stop"), Kind::Stop, seed(0, 95)),
        line(name("line_cross"), Kind::Cross, seed(0, 96)),
        iron::drain(name("drain"), seed(0, 71)),
        iron::manhole(name("manhole"), seed(0, 72)),
        iron::hydrant(name("hydrant"), seed(0, 73)),
        rail::inlet(name("inlet"), seed(0, 74)),
        rail::culvert(name("culvert"), seed(0, 75)),
        rail::rail(name("rail_3"), End::Neither, seed(0, 76)),
        rail::rail(name("rail_end"), End::First, seed(0, 77)),
        rail::rail(name("rail_last"), End::Last, seed(0, 78)),
        signs::sign(name("sign_post"), signs::Sign::Bare, seed(0, 81)),
        signs::sign(name("sign_stop"), signs::Sign::Stop, seed(0, 82)),
        signs::sign(name("sign_speed"), signs::Sign::Speed, seed(0, 83)),
        signs::names(
            name("sign_name_county"),
            signs::NAMES[2],
            signs::NAMES[0],
            seed(0, 84),
        ),
        signs::names(
            name("sign_name_second"),
            signs::NAMES[1],
            signs::NAMES[0],
            seed(0, 85),
        ),
    ];
    all.extend(pieces);
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::problems;

    #[test]
    fn the_kit_has_no_problem() {
        assert_eq!(problems(&[kit()], &With::plain()), Vec::<String>::new());
    }
}
