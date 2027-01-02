// SPDX-License-Identifier: GPL-3.0-only

//! The records of the land: a cell of 32 squares a side, with its heights, its colours and what lies on it.

use nvdata_land::heights::SIDE;
use nvdata_land::layers::{QUADRANT_SIDE, quadrant_origin};
use nvdata_land::write::{
    Heights, encode_atxt, encode_btxt, encode_vclr, encode_vhgt, encode_vnml, encode_vtxt,
};
use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_testkit::land_texture;

use super::pictures::Pictures;
use super::units::UNITS;
use crate::kit::{Map, Material, Surface};
use crate::map::{Ground, STEP};

/// The squares along a side of a cell.
pub(super) const SQUARES: i16 = 32;
/// The cells that have land, to the east and to the north: the first and the last of each way.
pub(super) const CELLS: [[i16; 2]; 2] = [[-7, 6], [-4, 9]];

/// The ids of the textures of the land. The first one covers everything.
const EARTH: u32 = 0x140;
const GRAVEL: u32 = 0x141;
const SAND: u32 = 0x142;
/// Paler earth, on which plants grow.
const SCRUB: u32 = 0x143;
const PAVEMENT: u32 = 0x144;
const MUD: u32 = 0x145;
/// A texture and how much of it a place has.
type Layer = (u32, fn(&Ground) -> f32);
/// Those that lie on the first one, each over those before it.
const LAYERS: [Layer; 5] = [
    (SCRUB, |ground| ground.scrub),
    (PAVEMENT, |ground| ground.pavement),
    (GRAVEL, |ground| ground.gravel),
    (SAND, |ground| ground.sand),
    (MUD, |ground| ground.mud),
];

/// The records of the textures, each with the set of its two pictures after it. `sown` has the ids of what grows on
/// [`SCRUB`], and `gravel` of what grows on [`GRAVEL`] as well, for the stones below the cliffs.
pub(super) fn textures(sown: &[u32], gravel: &[u32], pictures: &mut Pictures) -> Vec<RecordSpec> {
    let of = |kind: Material, wear: f32| Surface {
        wear,
        ..Surface::new(kind, crate::kit::State::Worn)
    };
    // The dark film of its age is on the stones that nothing moved for long.
    let old = of(Material::Gravel, 0.2).colour([104, 82, 66]).seed(2);
    // Nobody dug or watered the ground of the desert, so the sun has bleached it.
    let bleached = of(Material::DryEarth, 0.5).colour([182, 156, 124]);
    let kinds = [
        (EARTH, of(Material::DryEarth, 0.5), "TownDryEarth\0"),
        (GRAVEL, of(Material::Gravel, 0.5), "TownGravel\0"),
        (SAND, of(Material::Sand, 0.5), "TownSand\0"),
        (SCRUB, bleached, "TownScrub\0"),
        (PAVEMENT, old, "TownPavement\0"),
        (MUD, of(Material::CrackedMud, 0.5), "TownCrackedMud\0"),
    ];
    let records = kinds.into_iter().flat_map(|(id, surface, name)| {
        let [colour, bumps] = pictures.of(&surface);
        // These paths count from the folder of the textures.
        let [colour, bumps] = [colour, bumps].map(|path| path.replacen(r"textures\", "", 1) + "\0");
        let [mut texture, set] = land_texture(id, colour.trim_end_matches('\0'));
        if id == SCRUB {
            let grasses = sown.iter().map(|grass| grass.to_le_bytes());
            texture = grasses.fold(texture, |texture, grass| texture.sub(b"GNAM", &grass));
        }
        if id == GRAVEL {
            let grasses = gravel.iter().map(|grass| grass.to_le_bytes());
            texture = grasses.fold(texture, |texture, grass| texture.sub(b"GNAM", &grass));
        }
        [
            texture.sub(b"EDID", name.as_bytes()),
            set.sub(b"TX01", bumps.as_bytes()),
        ]
    });
    records.collect()
}

/// The land of a cell.
pub(super) fn land(id: u32, map: &Map, [cell_east, cell_north]: [i16; 2]) -> RecordSpec {
    let number = |n: usize| i16::try_from(n).expect("a cell has 33 points a side");
    let at = |x: usize, y: usize| {
        [
            cell_east * SQUARES + number(x),
            cell_north * SQUARES + number(y),
        ]
    };
    let points = || (0..SIDE * SIDE).map(|number| at(number % SIDE, number / SIDE));

    let heights = Heights::from_fn(|x, y| {
        let [east, north] = at(x, y);
        f32::from(map.drawn(east, north)) * 8.0
    });
    let normals = points().map(|[east, north]| {
        // A street and the ground beside it have the heights that are drawn. Everywhere else the steps of the heights would be
        // seen in the light, so the rule itself says where the land faces.
        let around = [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]];
        let street = around
            .iter()
            .any(|[e, n]| map.below_a_street(east + e, north + n));
        let high = |e: i16, n: i16| {
            if street {
                f32::from(map.drawn(east + e, north + n)) * 8.0
            } else {
                map.exact(east + e, north + n) * UNITS
            }
        };
        // 256 units lie between the two neighbours.
        let way = [high(-1, 0) - high(1, 0), high(0, -1) - high(0, 1), 256.0];
        let long = way.iter().map(|part| part * part).sum::<f32>().sqrt();
        #[allow(clippy::cast_possible_truncation, reason = "each part is from -1 to 1")]
        way.map(|part| ((part / long * 127.0).round() as i8).cast_unsigned())
    });
    let grounds =
        points().map(|[east, north]| map.ground(f32::from(east) * STEP, f32::from(-north) * STEP));
    let grounds: Vec<Ground> = grounds.collect();
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "each part is from 0 to 1"
    )]
    let tint = |ground: &Ground| ground.tint.map(|part| (part * 255.0).round() as u8);
    let tints: Vec<_> = grounds.iter().map(tint).collect();
    let mut record = RecordSpec::new(b"LAND", id)
        // It has normals, heights and colours, and it has textures.
        .sub(b"DATA", &0x07_u32.to_le_bytes())
        .sub(b"VNML", &encode_vnml(&normals.collect::<Vec<_>>()))
        .sub(b"VHGT", &encode_vhgt(&heights))
        .sub(b"VCLR", &encode_vclr(&tints));
    for quarter in 0..4 {
        record = record.sub(b"BTXT", &encode_btxt(EARTH, quarter, 0));
        let (west, south) = quadrant_origin(quarter);
        for (layer, (texture, covers)) in (0..).zip(LAYERS) {
            let grid = 0..QUADRANT_SIDE * QUADRANT_SIDE;
            let covered = grid.filter_map(|number| {
                let [x, y] = [number % QUADRANT_SIDE, number / QUADRANT_SIDE];
                let covers = covers(&grounds[(south + y) * SIDE + west + x]);
                let number = u16::try_from(number).expect("a quarter has 289 points");
                (covers > 0.004).then_some((number, covers))
            });
            let covered: Vec<_> = covered.collect();
            if !covered.is_empty() {
                record = record
                    .sub(b"ATXT", &encode_atxt(texture, quarter, layer))
                    .sub(b"VTXT", &encode_vtxt(&covered));
            }
        }
    }
    record
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ids that a texture names in its `GNAM`, in the order they were given.
    fn named(records: &[RecordSpec], id: u32) -> Vec<u32> {
        let record = records
            .iter()
            .find(|record| record.sig == *b"LTEX" && record.form_id == id)
            .expect("every texture has its record");
        record
            .subs
            .iter()
            .filter(|sub| sub.sig == *b"GNAM")
            .map(|sub| u32::from_le_bytes(sub.data[..4].try_into().expect("an id is 4 bytes")))
            .collect()
    }

    #[test]
    fn what_grows_on_a_texture_is_named_by_it() {
        let mut pictures = Pictures::default();
        let records = textures(&[0x501, 0x502], &[0x502], &mut pictures);
        // The scrub names every sown plant, and the gravel names the stones as well; the others name nothing.
        assert_eq!(named(&records, SCRUB), [0x501, 0x502]);
        assert_eq!(named(&records, GRAVEL), [0x502]);
        for id in [EARTH, SAND, PAVEMENT, MUD] {
            assert!(named(&records, id).is_empty(), "{id:x}");
        }
    }
}
