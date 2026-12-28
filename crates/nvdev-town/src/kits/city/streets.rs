// SPDX-License-Identifier: GPL-3.0-only

//! The streets of the city and what stands and lies in them. The roads are those of the kit `streets`; the walks go to the walls.

use std::f32::consts::{FRAC_PI_2, PI};

use super::house::{Block, Side};
use super::plan::{Plan, place};
use super::{hang, look, paving, street};
use crate::form::{Dice, count};
use crate::kit::State::{Broken, Kept, Ruined, Worn};
use crate::kit::{Frame, MODULE, State};
use crate::map::city::{BLOCKS, FLOOR, HALF, LAID, SIDE, WALK};
use Side::{East, North, South, West};

/// How far a crossing of the kit `streets` reaches from its middle, and how long its roads are, in modules.
const REACH: f32 = 8.5;
const LONG: f32 = 4.0;

/// The blocks of the arms, of the walks round the houses, of the litter along the arms, and of what stands in the streets.
const ROADS: [&str; 7] = [
    "road_1", "road_2", "road_3", "road_4", "road_5", "road_6", "road_7",
];
const WALKS: [&str; 6] = [
    "walks_1", "walks_2", "walks_3", "walks_4", "walks_5", "walks_6",
];
const LITTERS: [&str; 7] = [
    "litter_1", "litter_2", "litter_3", "litter_4", "litter_5", "litter_6", "litter_7",
];

pub(super) const WEST_HALF: &str = "street_west";
pub(super) const EAST_HALF: &str = "street_east";

/// The block of the half of the city in which this is.
pub(super) const fn half(x: f32) -> &'static str {
    if x < 0.0 { WEST_HALF } else { EAST_HALF }
}

/// Where a thing is that lies so many modules along a road that leaves a place to this side, and so many to its right.
fn along(from: [f32; 2], way: Side, [on, right]: [f32; 2], y: f32) -> Frame {
    let [x, z] = from;
    let (at, yaw) = match way {
        East => ([x + on, z + right], 0.0),
        South => ([x - right, z + on], -FRAC_PI_2),
        West => ([x - on, z - right], PI),
        North => ([x + right, z - on], FRAC_PI_2),
    };
    place(at, y, yaw)
}

/// The arms of the two crossings: where each begins, its way, how many roads it has, and whether it ends in the sand.
fn arms() -> impl Iterator<Item = ([f32; 2], Side, usize, bool)> {
    [
        ([-SIDE, 0.0], West, 11, true),
        ([-SIDE, 0.0], East, 7, false),
        ([-SIDE, 0.0], North, 11, true),
        ([-SIDE, 0.0], South, 8, true),
        ([SIDE, 0.0], East, 11, true),
        ([SIDE, 0.0], North, 11, true),
        ([SIDE, 0.0], South, 8, true),
    ]
    .into_iter()
}

pub(super) fn streets(p: &mut Plan) {
    let mut dice = Dice::new("avenue", Worn);
    let on_road = |p: &mut Plan, piece: &str, state: State, at: Frame, up: f32| {
        let at = p.level(Frame {
            at: [at.at[0], LAID + up, at.at[2]],
            ..at
        });
        p.other("streets", piece, state, at);
    };
    for (side, road, state) in [(-SIDE, ROADS[0], Worn), (SIDE, ROADS[4], Broken)] {
        p.block(road, |p| {
            on_road(
                p,
                "cross_4",
                state,
                place([side - REACH, -REACH], 0.0, 0.0),
                0.0,
            );
        });
    }
    for (number, (from, way, roads, ends)) in arms().enumerate() {
        p.block(ROADS[number], |p| {
            for n in 0..roads {
                let last = ends && n + 1 == roads;
                let state = if last {
                    Ruined
                } else {
                    [Worn, Broken, Worn, Kept, Broken][(n / 2 + number) % 5]
                };
                let variant = ["a", "b", "c", "d", "e", "f"][n % 3 + 3 * dice.below(2)];
                let name = if last {
                    format!("road_4_into_{}", ["a", "b", "c"][n % 3])
                } else {
                    format!("road_4_{variant}")
                };
                on_road(
                    p,
                    &name,
                    state,
                    along(from, way, [REACH + LONG * count(n), -HALF], 0.0),
                    0.0,
                );
                // The lines: a double one before the crossing, and dashes after that.
                if n < 2 {
                    on_road(
                        p,
                        "line_double_town",
                        state,
                        along(from, way, [REACH + 1.2 + LONG * count(n), 0.0], 0.0),
                        0.0,
                    );
                } else if n % 2 == 0 && !last {
                    on_road(
                        p,
                        &format!("line_centre_town_{}", ["a", "b", "c"][n % 3]),
                        state,
                        along(from, way, [REACH + LONG * count(n) + 1.0, 0.0], 0.0),
                        0.0,
                    );
                }
            }
            if ends {
                on_road(
                    p,
                    "dead_end",
                    Ruined,
                    along(from, way, [REACH + LONG * count(roads), -HALF], 0.0),
                    0.0,
                );
            }
            // Beside the last road is no walk any more, but in the north.
            if ends && way != North {
                let last = REACH + LONG * count(roads - 1) - 1.0;
                for (what, on, turn) in [("a", [last, HALF], 0.0), ("b", [last + 7.0, -HALF], PI)] {
                    let at = along(from, way, on, 0.0);
                    let at = p.level(at.yaw(at.yaw + turn));
                    p.add(&format!("sand_along_7_{what}"), Worn, at, move |name| {
                        paving::sand_along(name, turn > 0.0, if turn > 0.0 { 5 } else { 3 })
                    });
                }
            }
            // In metres from the middle: the lines of the crossing, and the line before which one stops.
            on_road(
                p,
                "line_cross",
                if number % 3 == 0 { Broken } else { Worn },
                along(from, way, [6.5 / MODULE, 0.0], 0.0),
                0.0,
            );
            let back = along(from, way, [(6.5 + 3.81 + 0.61) / MODULE, 0.0], 0.0);
            on_road(p, "line_stop", Broken, back.yaw(back.yaw + PI), 0.0);
            on_road(
                p,
                "manhole",
                Worn,
                along(from, way, [REACH + 5.3 + count(number), 0.9], 0.0),
                -0.035,
            );
        });
    }
    let gap = p.level(place([SIDE - REACH - 1.0, -HALF], 0.0, 0.0));
    p.block(ROADS[1], |p| p.add("trench_1", Broken, gap, paving::trench));
    walks(p);
    // What lies between the houses.
    let ground = |p: &mut Plan,
                  what: &'static str,
                  state: State,
                  at: [f32; 2],
                  size: [usize; 2],
                  slabs: bool,
                  tint: [u8; 3]| {
        let of = (
            if slabs {
                look::slabs(Broken)
            } else {
                look::tar()
            },
            tint,
        );
        p.block("yards", |p| {
            p.add(what, state, place(at, -FLOOR, 0.0), move |name| {
                paving::yard(name, size, of, 9)
            });
        });
    };
    ground(
        p,
        "lane_36x8",
        Ruined,
        [-67.0, -40.0],
        [36, 8],
        false,
        [206, 198, 186],
    );
    ground(
        p,
        "lane_30x8",
        Ruined,
        [-15.0, -40.0],
        [30, 8],
        false,
        [206, 198, 186],
    );
    ground(
        p,
        "lane_36x8",
        Ruined,
        [31.0, -40.0],
        [36, 8],
        false,
        [206, 198, 186],
    );
    ground(
        p,
        "alley_4x24",
        Broken,
        [-53.0, -32.0],
        [4, 24],
        false,
        [176, 168, 158],
    );
    ground(
        p,
        "lot_14x24",
        Ruined,
        [-67.0, -32.0],
        [14, 24],
        true,
        [190, 180, 168],
    );
    ground(
        p,
        "square_30x24",
        Broken,
        [-15.0, 8.0],
        [30, 24],
        true,
        [226, 216, 200],
    );
}

/// The walks round each block. A kerb is always at the south of its piece.
fn walks(p: &mut Plan) {
    for (which, [x, z, w, d]) in BLOCKS.into_iter().enumerate() {
        let block = Block {
            at: [x, z],
            size: [w, d],
            foot: 0.0,
        };
        p.block(WALKS[which], |p| {
            for side in [North, South, East, West] {
                for (n, on) in block.sixes(side).enumerate() {
                    let six = block.on(side, on + 6.0, -FLOOR);
                    let state = [Worn, Broken, Worn, Broken, Ruined][(n + which * 2) % 5];
                    let letter = ["a", "b", "c"][(n + which) % 3];
                    let seed = 11 + 5 * u32::try_from((n + which) % 3).unwrap_or(0);
                    p.add(
                        &format!("walk_6_{letter}"),
                        state,
                        six.yaw(six.yaw + PI),
                        move |name| paving::walk(name, 6, seed),
                    );
                }
            }
            for (n, (at, yaw)) in [
                ([x + w, z + d], 0.0),
                ([x, z + d], -FRAC_PI_2),
                ([x, z], PI),
                ([x + w, z], FRAC_PI_2),
            ]
            .into_iter()
            .enumerate()
            {
                p.add(
                    "walk_corner",
                    [Worn, Broken][(n + which) % 2],
                    place(at, -FLOOR, yaw),
                    |name| paving::walk_corner(name, 3),
                );
            }
        });
    }
}

/// What the wind brings, by how often it does.
const LITTER: [(&str, State); 12] = [
    ("litter_1", Worn),
    ("paper", Worn),
    ("leaves", Worn),
    ("weed_1", Worn),
    ("litter_2", Broken),
    ("weed_2", Broken),
    ("grass_dry", Worn),
    ("bricks", Worn),
    ("paper", Broken),
    ("boards", Broken),
    ("weed_1", Broken),
    ("shards", Broken),
];

/// Lamps, cars and what else stands and lies in the streets.
pub(super) fn things(p: &mut Plan) {
    p.block(EAST_HALF, |p| {
        p.add("bus", Broken, place([12.6, 2.7], 0.0, 0.06), street::bus);
        p.add("booth", Worn, place([28.6, -6.6], 0.0, PI), street::booth);
    });
    p.block(WEST_HALF, |p| {
        p.add(
            "bus_shelter",
            Worn,
            place([-6.0, HALF + 2.0], 0.0, 0.0),
            street::shelter,
        );
        p.add(
            "booth",
            Broken,
            place([-13.4, 9.6], 0.0, 0.4),
            street::booth,
        );
        p.add(
            "kiosk",
            Worn,
            place([-12.6, 19.6], 0.0, FRAC_PI_2),
            street::kiosk,
        );
        p.add(
            "skybridge_8",
            Broken,
            place([-46.0, -8.0], 12.4, -FRAC_PI_2),
            |name| street::bridge(name, 9.5),
        );
        p.add(
            "skybridge_4",
            Broken,
            place([-46.0, 8.0], 12.0, FRAC_PI_2),
            |name| street::bridge(name, 4.0),
        );
    });
    for (n, x) in [-62.0, -36.0, -11.0, 11.0, 36.0, 62.0]
        .into_iter()
        .enumerate()
    {
        for (side, z) in [-HALF - 0.7, HALF + 0.7].into_iter().enumerate() {
            let state = [Worn, Broken, Kept, Broken, Worn, Ruined, Broken][(n * 2 + side) % 7];
            let shift = if side == 0 { 0.0 } else { 4.0 };
            // Three of them have light again, and nobody knows from where. No broken one is among them.
            if matches!((n, side), (0 | 1, 0) | (4, 1)) {
                let burns = if n == 0 { Worn } else { Kept };
                let at = place([x + shift, z], 6.62, FRAC_PI_2);
                p.add("standard_light", burns, at, hang::standard_light);
            }
            let at = place([x + shift, z], 0.0, FRAC_PI_2);
            p.block(half(x), |p| p.add("standard", state, at, hang::standard));
        }
    }
    for (x, y, state) in [
        (-59.0, 8.2, Broken),
        (-36.5, 8.6, Worn),
        (38.5, 8.8, Broken),
        (57.0, 9.0, Worn),
    ] {
        let at = place([x, -8.0], y, -FRAC_PI_2);
        p.block(half(x), |p| p.add("wires_16", state, at, hang::wires));
    }
    #[rustfmt::skip]
    let all = [
        ("car_sedan", Broken, [-39.0, -3.3], 1.62), ("car_finned", Worn, [-7.0, 3.2], -1.55), ("car_van", Broken, [6.4, -3.2], 1.55),
        ("car_sedan", Ruined, [-19.5, 1.4], 0.5), ("car_finned", Ruined, [38.0, 1.2], -1.1), ("car_pickup", Broken, [-52.0, 2.9], -1.6),
        ("car_sedan", Worn, [26.2, 14.0], 0.05), ("car_finned", Broken, [-26.3, 18.0], 3.1), ("car_van", Broken, [55.0, -2.6], 1.4),
        ("heap_brick", Broken, [-60.0, -5.4], 0.8), ("heap_brick", Ruined, [44.0, 6.4], 0.3), ("heap_house", Broken, [-51.0, -14.0], 0.6),
        ("heap_house", Ruined, [58.0, 5.8], 1.6), ("heap_brick", Broken, [-33.0, -6.9], 2.2), ("heap_brick", Ruined, [16.4, -11.0], 1.0),
        ("heap_boards", Broken, [-55.4, 6.8], 0.4), ("heap_brick", Broken, [-62.4, 6.9], 1.9), ("bin", Broken, [-34.2, 5.4], 0.3),
        ("bin", Worn, [-9.0, 5.3], 1.3), ("bin", Broken, [33.4, -5.5], 2.0), ("barrel", Ruined, [-50.2, -9.4], 0.0), ("tyre", Broken, [-41.4, -4.9], 0.6),
        ("suitcase", Broken, [-3.4, 6.2], 0.7), ("suitcase", Worn, [-2.8, 6.0], 2.0), ("bush_dry_1", Worn, [-14.6, 31.0], 0.0), ("bush_dry_2", Broken, [14.0, 30.4], 1.0),
        ("tumbleweed", Worn, [-24.6, 5.2], 0.4), ("tumbleweed", Worn, [2.4, -1.0], 1.4), ("tumbleweed", Worn, [30.0, 2.2], 2.4), ("mark_oil", Worn, [-7.4, -2.7], 0.3), ("mark_oil", Broken, [36.0, 2.6], 1.3),
        ("mark_ash", Ruined, [13.0, -9.4], 0.0),
    ];
    for (piece, state, at, yaw) in all {
        // One can open these, or the wind moves them.
        let own = ["bin", "suitcase", "bush_", "tumbleweed"];
        let here = place(at, 0.0, yaw);
        if own.iter().any(|start| piece.starts_with(start)) {
            p.other("things", piece, state, here);
        } else {
            p.block(half(at[0]), |p| p.other("things", piece, state, here));
        }
    }
    super::future::everything(p);
    strewn(p);
}

/// Litter, weeds and small drifts of sand along the kerbs and at the feet of the walls. The middle of the road stays free, because the
/// wind goes through there.
fn strewn(p: &mut Plan) {
    let mut dice = Dice::new("strewn", Broken);
    let mut put = |p: &mut Plan, from: [f32; 2], way: Side, long: f32| {
        let mut on = 0.6;
        while on < long {
            for right in [-1.0, 1.0] {
                // In the gutter, in the cracks of the walk, and at the wall.
                for (away, part) in [
                    (HALF - 0.45, 0.5),
                    (HALF + 1.6, 0.34),
                    (HALF + WALK - 0.4, 0.5),
                ] {
                    if !dice.chance(part) {
                        continue;
                    }
                    let (piece, state) = LITTER[dice.below(LITTER.len())];
                    let at = [
                        on + dice.from(-0.9, 0.9),
                        right * (away + dice.from(-0.25, 0.25)),
                    ];
                    let frame = along(from, way, at, 0.0);
                    p.other("things", piece, state, frame.yaw(dice.from(0.0, 6.2)));
                }
                if dice.chance(0.3) {
                    let frame = along(from, way, [on, right * (HALF - dice.from(0.3, 0.8))], 0.0);
                    let piece = if dice.chance(0.35) {
                        "drift_round"
                    } else {
                        "drift_flat"
                    };
                    p.other("things", piece, Worn, frame.yaw(dice.from(0.0, 6.2)));
                }
            }
            on += 2.2;
        }
    };
    for (number, (from, way, roads, ends)) in arms().enumerate() {
        let from = match way {
            East => [from[0] + REACH, from[1]],
            West => [from[0] - REACH, from[1]],
            South => [from[0], from[1] + REACH],
            North => [from[0], from[1] - REACH],
        };
        // Behind the houses in the north nobody looks.
        let long = if way == North {
            24.0
        } else {
            LONG * count(roads) - if ends { 8.0 } else { 0.0 }
        };
        p.block(LITTERS[number], |p| put(p, from, way, long));
    }
}
