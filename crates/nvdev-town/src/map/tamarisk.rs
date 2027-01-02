// SPDX-License-Identifier: GPL-3.0-only

//! Tamarisk Junction as data. The streets and the lots are in modules of 4 feet, and what stands beside them in metres.

use std::f32::consts::{FRAC_PI_2, PI};

use super::road::{ALDER_ENDS, COUNTY_ENDS, SECOND_ENDS};
use super::{Holds, Lot, Map, Spot, Street, View, Weather};
use crate::kit::{Frame, MODULE, State};

/// What looks to the north, the west, the south and the east.
const NORTH: f32 = 0.0;
const WEST: f32 = FRAC_PI_2;
const SOUTH: f32 = PI;
const EAST: f32 = -FRAC_PI_2;

/// From the middle of a street to the lots, in modules: half of 36 feet, a strip and a walk.
const SIDE: f32 = 7.0;
/// Where Second Street crosses Alder Street, in modules.
pub(super) const SECOND: f32 = -110.0;
/// From the middle of a street to its poles, lights and signs, in metres: the middle of the strip behind the kerb.
const STRIP: f32 = 6.25;
/// Where the poles of the county road are, in metres to the south.
const COUNTY_POLES: f32 = -10.0;

pub(super) fn map() -> Map {
    let second = SECOND * MODULE;
    Map {
        streets: vec![
            street(
                "County Road 7",
                [[-COUNTY_ENDS, 0.0], [COUNTY_ENDS, 0.0]],
                State::Worn,
            ),
            street("Alder Street", [[0.0, 0.0], [0.0, ALDER_ENDS]], State::Kept),
            street(
                "Second Street",
                [[-SECOND_ENDS, second], [SECOND_ENDS, second]],
                State::Broken,
            ),
        ],
        lots: lots(),
        poles: (-3_i8..=3)
            .map(|n| Frame::at(STRIP + 76.2 * f32::from(n), 0.0, COUNTY_POLES).yaw(WEST))
            .collect(),
        branch: (0_i8..6)
            .map(|n| {
                let yaw = if n == 0 { WEST } else { NORTH };
                Frame::at(STRIP, 0.0, COUNTY_POLES - 38.1 * f32::from(n)).yaw(yaw)
            })
            .collect(),
        spots: spots(second),
        views: views(),
    }
}

fn street(name: &'static str, line: [[f32; 2]; 2], state: State) -> Street {
    Street {
        name,
        county: name.starts_with("County"),
        line: line.to_vec(),
        state,
    }
}

/// What is on a lot, its state, its corner, its size and the middle of its front in modules, and where that looks.
type Raw = (Holds, State, [f32; 2], [f32; 2], [f32; 2], f32);

fn lots() -> Vec<Lot> {
    use State::{Broken, Kept, Ruined, Worn};
    let house = |plan| Holds::House { plan, open: false };
    let open = |plan| Holds::House { plan, open: true };
    // Four on the west side of Alder Street from the north to the south, and then four on its east side.
    let south = [
        (house('B'), Worn),
        (house('C'), Worn),
        (Holds::Playground, Worn),
        (house('A'), Kept),
        (open('A'), Worn),
        (house('B'), Worn),
        (house('C'), Kept),
        (house('A'), Kept),
    ];
    let north = [
        (house('C'), Ruined),
        (open('B'), Broken),
        (house('A'), Broken),
        (house('A'), Ruined),
        (house('B'), Ruined),
        (open('A'), Broken),
        (house('C'), Ruined),
        (Holds::Empty, Broken),
    ];
    let blocks = [(SECOND + SIDE, south), (SECOND - SIDE - 60.0, north)];
    let along = blocks.into_iter().flat_map(|(from, block)| {
        (0_u8..).zip(block).map(move |(n, (holds, state))| -> Raw {
            let z = from + 15.0 * f32::from(n % 4);
            let (corner, front, yaw) = if n >= 4 {
                (SIDE, SIDE, WEST)
            } else {
                (-SIDE - 25.0, -SIDE, EAST)
            };
            (
                holds,
                state,
                [corner, z],
                [25.0, 15.0],
                [front, z + 7.5],
                yaw,
            )
        })
    });
    // These look to the county road.
    let at_the_road: [Raw; 3] = [
        (
            Holds::Station,
            Worn,
            [-41.0, -40.0],
            [31.0, 33.0],
            [-25.0, -7.0],
            SOUTH,
        ),
        (
            Holds::Diner,
            Worn,
            [10.0, -40.0],
            [31.0, 33.0],
            [25.0, -7.0],
            SOUTH,
        ),
        (
            Holds::Tower,
            Worn,
            [52.0, -40.0],
            [16.0, 16.0],
            [60.0, -24.0],
            SOUTH,
        ),
    ];
    let lot = |(number, (holds, state, corner, size, front, yaw)): (u8, Raw)| Lot {
        number,
        holds,
        corner: corner.map(|n| n * MODULE),
        size: size.map(|n| n * MODULE),
        front: Frame::at(front[0] * MODULE, 0.0, front[1] * MODULE).yaw(yaw),
        state,
    };
    (1..).zip(along.chain(at_the_road)).map(lot).collect()
}

/// Places, each to the east and to the south, and where it looks.
type Places<'a> = &'a [([f32; 2], f32)];

fn spots(second: f32) -> Vec<(Spot, Frame)> {
    // Across the street from the wooden poles, half a span further, and on Second Street.
    let lights: Places = &[
        ([-STRIP, -29.0], EAST),
        ([-STRIP, -67.0], EAST),
        ([-STRIP, -105.0], EAST),
        ([-STRIP, -181.0], EAST),
        ([-45.0, second + STRIP], NORTH),
        ([-83.1, second + STRIP], NORTH),
        ([45.0, second - STRIP], SOUTH),
        ([83.1, second - STRIP], SOUTH),
    ];
    // Who comes down Alder Street stops at the county road, and who comes along Second Street stops at Alder.
    let signs: Places = &[
        ([-STRIP, -8.6], NORTH),
        ([-9.4, second + STRIP], WEST),
        ([9.4, second - STRIP], EAST),
        ([STRIP, -20.0], SOUTH),
        ([-110.0, 7.4], WEST),
        ([110.0, -7.4], EAST),
    ];
    let wrecks: Places = &[
        ([-24.5, -21.0], 0.3),
        ([4.1, -74.0], NORTH),
        ([-4.0, -118.0], SOUTH + 0.12),
        ([31.0, second - 3.6], WEST + 0.2),
        ([24.0, -153.0], 1.1),
        ([33.0, -70.0], 2.4),
        ([-2.6, -196.0], 0.5),
        ([-96.0, 9.5], 1.9),
    ];
    let benches: Places = &[
        ([12.5, -9.4], SOUTH),
        ([-24.0, -83.0], EAST),
        ([-7.6, -122.0], EAST),
    ];
    let people: Places = &[
        ([25.0, -12.5], SOUTH),
        ([-20.0, -16.0], EAST),
        ([7.8, -60.0], NORTH),
        ([14.0, -115.0], WEST),
        ([-22.0, -85.0], EAST),
        ([-7.8, -100.0], SOUTH),
    ];
    let boards: Places = &[([-130.0, 13.0], WEST + 0.25), ([142.0, -15.0], EAST + 0.25)];
    let trees: Places = &[
        ([-STRIP, -48.0], 0.4),
        ([STRIP, -70.0], 1.3),
        ([-STRIP, -86.0], 2.2),
        ([STRIP, -107.0], 3.0),
        ([34.0, -76.0], 0.9),
        ([-35.0, -60.0], 1.8),
        ([-STRIP, -155.0], 2.6),
        ([STRIP, -176.0], 0.2),
        ([-34.0, -190.0], 1.1),
        ([28.0, -148.0], 2.0),
    ];
    let all = [
        (Spot::Light, lights),
        (Spot::Sign, signs),
        (Spot::Wreck, wrecks),
        (Spot::Bench, benches),
        (Spot::Person, people),
        (Spot::Billboard, boards),
        (Spot::Tree, trees),
    ];
    let all = all.into_iter().flat_map(|(spot, places)| {
        let places = places.iter();
        places.map(move |([x, z], yaw)| (spot, Frame::at(*x, 0.0, *z).yaw(*yaw)))
    });
    all.collect()
}

/// A name, the eye, what it looks at, the hour, the weather, and what is to be seen.
type Seen = (&'static str, [f32; 3], [f32; 3], f32, Weather, &'static str);

/// The hours follow what the engine shows on 4 May, when a game in the town begins: the first light at about half past five,
/// long shadows at four in the afternoon, a red sky at half past five, and stars at six. The last view asks for midnight,
/// and its sky has a full moon over the desert.
const VIEWS: [Seen; 20] = [
    (
        "junction",
        [-46.0, 1.7, 7.0],
        [12.0, 2.6, -20.0],
        12.0,
        Weather::Clear,
        "the road stop, the county road, its lines and signs",
    ),
    (
        "alder-north",
        [0.6, 1.7, -38.0],
        [-0.4, 3.2, -200.0],
        16.0,
        Weather::Clear,
        "long shadows, poles and wires into the distance, kerbs",
    ),
    (
        "house-front",
        [12.6, 1.7, -113.0],
        [17.5, 1.9, -117.0],
        15.5,
        Weather::Haze,
        "paint that peels, boards and glass from near",
    ),
    (
        "house-inside",
        [1.0, 1.6, 4.4],
        [4.6, 1.2, 0.6],
        14.0,
        Weather::Clear,
        "light through boarded windows in dust, furniture",
    ),
    (
        "diner-dusk",
        [8.0, 1.7, 9.0],
        [30.0, 2.4, -18.0],
        17.6,
        Weather::Clear,
        "tubes that glow, street lights that come on",
    ),
    (
        "station-night",
        [-20.0, 1.7, -12.5],
        [-32.0, 2.0, -24.0],
        23.0,
        Weather::Clear,
        "a lamp that flickers, a wreck at the pump, shadows of lamps",
    ),
    (
        "ruins-dust",
        [0.0, 1.7, -130.0],
        [-3.0, 2.2, -175.0],
        15.0,
        Weather::Dust,
        "wind in wires, signs, cloth and dry grass",
    ),
    (
        "sinkhole-dawn",
        [13.0, 1.7, -270.0],
        [-3.0, 0.0, -230.0],
        5.8,
        Weather::Clear,
        "houses and poles mirrored in water",
    ),
    (
        "people",
        [4.0, 1.6, 3.6],
        [5.4, 1.4, 1.8],
        12.5,
        Weather::Overcast,
        "faces, hair, clothes and hands",
    ),
    (
        "tower",
        [73.0, 27.0, -39.0],
        [-10.0, 0.0, -130.0],
        16.2,
        Weather::Clear,
        "far models, the line of poles to the horizon: the worst case for the cost",
    ),
    (
        "rain-night",
        [7.6, 1.7, -124.0],
        [-6.0, 2.4, -142.0],
        21.0,
        Weather::Rain,
        "wet asphalt, lit windows, a street light that flickers",
    ),
    (
        "back-yard",
        [37.5, 1.7, -64.0],
        [26.0, 1.4, -78.0],
        10.0,
        Weather::Clear,
        "a fence, washing in the wind, a wreck below a dead tree",
    ),
    (
        "dunes-evening",
        [236.0, 10.0, 186.0],
        [240.0, 8.9, 140.0],
        16.0,
        Weather::Clear,
        "sharp crests in a low sun, ripples, mountains at the horizon",
    ),
    (
        "wash-noon",
        [-58.0, 1.25, 66.0],
        [-10.0, -0.7, 98.0],
        12.0,
        Weather::Clear,
        "a dry bed with banks, gravel and bushes along it",
    ),
    (
        "grove-night",
        [-165.0, 2.2, -300.0],
        [-205.0, 9.4, -335.0],
        21.0,
        Weather::Clear,
        "Joshua trees and cliffs before the stars",
    ),
    (
        "avenue",
        [-90.2, 1.7, -324.3],
        [0.0, 7.0, -328.0],
        15.0,
        Weather::Clear,
        "the whole city from its west end: the worst case for the cost of a street",
    ),
    (
        "square",
        [4.9, 1.7, -290.2],
        [-3.7, 14.0, -341.4],
        14.0,
        Weather::Clear,
        "the tower, the hotel, and a fountain without water",
    ),
    (
        "cinema-night",
        [-24.4, 1.7, -307.2],
        [-43.9, 9.0, -324.3],
        22.5,
        Weather::Clear,
        "a sign that flickers, windows that are lit, street lamps",
    ),
    (
        "hotel-lobby",
        [11.0, 1.7, 14.5],
        [8.0, 1.6, 3.0],
        14.0,
        Weather::Clear,
        "a chandelier, columns, two lifts",
    ),
    (
        "desert-midnight",
        [13.0, 1.7, -270.0],
        [-20.3, 86.2, -91.8],
        0.0,
        Weather::Clear,
        "the full moon over the desert, and the lamps of the town far off",
    ),
];

fn views() -> Vec<View> {
    let view = |(name, eye, looks_at, hour, weather, shows)| View {
        name,
        eye,
        looks_at,
        hour,
        weather,
        room: match name {
            "house-inside" => Some("house-5"),
            "hotel-lobby" => Some("hotel"),
            "people" => Some("diner"),
            _ => None,
        },
        shows,
    };
    VIEWS.map(view).to_vec()
}
