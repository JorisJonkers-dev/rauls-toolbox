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
use crate::kit::{Map, Material, Surface};
use crate::map::STEP;

/// The squares along a side of a cell.
pub(super) const SQUARES: i16 = 32;
/// The cells that have land, to the east and to the north: the first and the last of each way.
pub(super) const CELLS: [[i16; 2]; 2] = [[-7, 6], [-4, 9]];

/// The ids of the textures of the land. The first one covers everything.
const EARTH: u32 = 0x140;
const GRAVEL: u32 = 0x141;
const SAND: u32 = 0x142;

/// The records of the textures, each with the set of its two pictures after it.
pub(super) fn textures(pictures: &mut Pictures) -> Vec<RecordSpec> {
    let kinds = [
        (EARTH, Material::DryEarth, "TownDryEarth\0"),
        (GRAVEL, Material::Gravel, "TownGravel\0"),
        (SAND, Material::Sand, "TownSand\0"),
    ];
    let records = kinds.into_iter().flat_map(|(id, kind, name)| {
        let surface = Surface {
            wear: 0.5,
            ..Surface::new(kind, crate::kit::State::Worn)
        };
        let [colour, bumps] = pictures.of(&surface);
        // These paths count from the folder of the textures.
        let [colour, bumps] = [colour, bumps].map(|path| path.replacen(r"textures\", "", 1) + "\0");
        let [texture, set] = land_texture(id, colour.trim_end_matches('\0'));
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
    let place = |[east, north]: [i16; 2]| [f32::from(east) * STEP, f32::from(-north) * STEP];

    let heights = Heights::from_fn(|x, y| {
        let [east, north] = at(x, y);
        f32::from(map.drawn(east, north)) * 8.0
    });
    let normals = points().map(|[east, north]| {
        let high = |e: i16, n: i16| f32::from(map.drawn(east + e, north + n)) * 8.0;
        // 256 units lie between the two neighbours.
        let way = [high(-1, 0) - high(1, 0), high(0, -1) - high(0, 1), 256.0];
        let long = way.iter().map(|part| part * part).sum::<f32>().sqrt();
        #[allow(clippy::cast_possible_truncation, reason = "each part is from -1 to 1")]
        way.map(|part| ((part / long * 127.0).round() as i8).cast_unsigned())
    });
    let tints = points().map(|point| {
        let [x, z] = place(point);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "each part is from 0 to 1"
        )]
        map.ground(x, z)
            .tint
            .map(|part| (part * 255.0).round() as u8)
    });
    let mut record = RecordSpec::new(b"LAND", id)
        // It has normals, heights and colours, and it has textures.
        .sub(b"DATA", &0x07_u32.to_le_bytes())
        .sub(b"VNML", &encode_vnml(&normals.collect::<Vec<_>>()))
        .sub(b"VHGT", &encode_vhgt(&heights))
        .sub(b"VCLR", &encode_vclr(&tints.collect::<Vec<_>>()));
    for quarter in 0..4 {
        record = record.sub(b"BTXT", &encode_btxt(EARTH, quarter, 0));
        let (west, south) = quadrant_origin(quarter);
        for (layer, texture) in (0..).zip([GRAVEL, SAND]) {
            let grid = 0..QUADRANT_SIDE * QUADRANT_SIDE;
            let covered = grid.filter_map(|number| {
                let [x, z] = place(at(
                    west + number % QUADRANT_SIDE,
                    south + number / QUADRANT_SIDE,
                ));
                let ground = map.ground(x, z);
                let covers = if texture == GRAVEL {
                    ground.gravel
                } else {
                    ground.sand
                };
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
