// SPDX-License-Identifier: GPL-3.0-only

//! What the kit `retro` gives to the streets of the city: the stops of a bus that no longer comes, telephones, machines that
//! wanted a coin, cars that nobody drove for long, and signs. What stands still becomes a part of the blocks of the streets, and
//! what one can use or what gives light is a thing of its own.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use super::plan::{Plan, place};
use super::streets::half;
use crate::kit::State::{Broken, Kept, Ruined, Worn};
use crate::kit::{Frame, State};

/// A piece with its state, its place in modules and its turn.
type Stands = (&'static str, State, [f32; 2], f32);

/// Along both sides of the avenue: what waits has its back to the houses.
#[rustfmt::skip]
const STILL: &[Stands] = &[
    ("stop_4", Worn, [-50.5, 5.30], 0.0), ("stop_post", Worn, [-47.6, 4.95], 0.15),
    ("stop_4", Kept, [-6.0, -5.30], PI), ("stop_post", Kept, [-8.9, -4.95], PI - 0.1),
    ("stop_4", Broken, [43.0, -5.30], PI), ("stop_post", Broken, [40.2, -4.95], PI + 0.4),
    ("stop_4", Ruined, [60.6, 5.30], 0.0), ("stop_post", Ruined, [57.4, 5.0], -0.5),
    ("stop_2", Worn, [8.8, 6.3], 0.0), ("stop_2", Broken, [-27.4, -18.0], 0.6),
    // Telephones at the corners.
    ("booth_1", Worn, [-28.5, 5.9], -FRAC_PI_4), ("booth_1_leans", Broken, [29.4, 6.3], 0.5), ("booth_1", Ruined, [-28.4, -5.9], PI + FRAC_PI_4),
    ("videophone_1", Worn, [-13.3, -6.3], PI), ("videophone_1", Broken, [35.6, 6.5], 0.0),
    // Along the kerbs one paid for an hour.
    ("parking_meter", Worn, [-65.0, 4.85], 0.0), ("parking_meter", Worn, [-61.0, 4.85], 0.06), ("parking_meter", Broken, [-43.4, 4.85], 0.0),
    ("parking_meter", Worn, [-39.4, 4.85], 0.0), ("parking_meter", Ruined, [-35.4, 4.85], 0.4), ("parking_meter", Worn, [-56.4, -4.85], PI),
    ("parking_meter", Broken, [-52.4, -4.85], PI), ("parking_meter", Worn, [-42.4, -4.85], PI), ("parking_meter", Worn, [-38.4, -4.85], PI),
    ("parking_meter", Ruined, [33.6, -4.85], PI), ("parking_meter", Worn, [48.6, -4.85], PI), ("parking_meter", Worn, [39.0, 4.85], 0.0),
    ("parking_meter", Broken, [45.6, 4.85], 0.1), ("parking_meter", Worn, [14.8, -4.85], PI),
    // What kept the time, the order and the street.
    ("street_clock", Worn, [3.2, 9.8], 0.0), ("police_box_1", Worn, [-17.4, 5.8], FRAC_PI_4), ("police_box_1", Ruined, [17.2, -5.9], PI - 0.6),
    ("sweeper_1", Worn, [-31.6, -2.4], 1.9), ("sweeper_1", Broken, [48.4, -1.4], 0.7),
    ("ring_lamp", Worn, [-10.4, 9.2], 0.0), ("ring_lamp", Broken, [10.4, 9.2], 0.6), ("ring_lamp", Broken, [-10.4, 30.4], 1.2), ("ring_lamp", Ruined, [10.4, 30.4], 2.0),
    // Cars.
    ("car_comet_5", Worn, [-13.8, -3.35], -FRAC_PI_2), ("car_glider_5", Broken, [20.6, -1.6], 0.75), ("car_comet_5", Ruined, [59.6, 2.6], 1.7),
    ("car_arrow_5", Broken, [13.2, -3.35], FRAC_PI_2),
    // What was to come, on boards along the walks.
    ("poster_stand_2", Worn, [-41.2, 5.3], 0.0), ("poster_stand_2", Broken, [32.4, 5.4], 0.05), ("poster_stand_2", Broken, [11.6, -5.5], PI),
];

/// What one can sit on, open or light the way with, and how high it is.
#[rustfmt::skip]
const USED: &[(Stands, f32)] = &[
    (("stop_bench_2", Worn, [-50.3, 6.10], 0.0), 0.12), (("stop_bench_2", Kept, [-6.2, -6.10], PI), 0.12),
    (("stop_bench_2", Broken, [42.8, -6.10], PI), 0.12), (("stop_bench_2", Broken, [59.4, 6.10], 0.1), 0.12),
    (("stop_light", Kept, [-6.0, -5.94], PI), 2.34), (("stop_light", Broken, [-50.5, 5.94], 0.0), 2.34),
    (("booth_light", Worn, [-28.5, 5.9], -FRAC_PI_4), 2.15),
    (("videophone_light", Worn, [-13.3, -6.84], PI), 1.44),
    // One machine still hums before the shops, and one was opened by somebody who was thirsty.
    (("drinks_1", Worn, [-43.0, 7.62], 0.0), 0.0), (("drinks_light", Worn, [-43.0, 7.29], 0.0), 1.02), (("drinks_1", Broken, [-37.2, 7.60], 0.08), 0.0), (("drinks_1", Broken, [31.8, 7.60], -0.1), 0.0),
    (("news_1", Worn, [-46.6, 6.2], 0.2), 0.0), (("news_1", Kept, [-27.0, 6.4], -0.7), 0.0), (("news_1", Broken, [-3.0, -6.4], PI), 0.0), (("news_1", Broken, [39.6, 6.6], 0.4), 0.0),
    // A rocket for those who wait while somebody buys bread.
    (("rocket_ride_2", Worn, [42.2, 6.9], FRAC_PI_2 + 0.12), 0.0),
    (("police_light", Worn, [-17.4, 5.8], FRAC_PI_4), 2.18),
    (("ring_light", Worn, [-10.4, 9.2], 0.0), 0.0),
    // Neon that half works.
    (("neon_comet_4", Worn, [-46.0, 7.98], 0.0), 4.9), (("neon_atom_2", Worn, [-55.0, 6.3], FRAC_PI_2), 0.0), (("neon_atom_2", Broken, [59.4, -6.2], -FRAC_PI_2), 0.0),
    // What people had with them.
    (("suitcase", Worn, [-49.3, 6.3], 0.3), 0.12), (("suitcase", Worn, [-7.3, -6.2], 2.9), 0.12), (("paper", Worn, [-46.2, 5.8], 0.4), 0.0),
    (("paper", Broken, [-28.0, 6.8], 1.4), 0.0), (("toy_wagon", Worn, [39.9, 7.0], 1.2), 0.0), (("suitcase", Broken, [30.2, 5.7], 0.8), 0.0),
];

pub(super) fn everything(p: &mut Plan) {
    for (piece, state, at, yaw) in STILL.iter().copied() {
        p.block(half(at[0]), |p| {
            p.other("retro", piece, state, place(at, 0.0, yaw));
        });
    }
    // Two posters on every board, each side by side.
    for (piece, state, at, yaw, along) in [
        ("poster_1_rocket", Worn, [-41.2, 5.3], 0.0, 0.53),
        ("poster_1_glass", Worn, [-41.2, 5.3], 0.0, -0.53),
        ("poster_1_atom", Broken, [32.4, 5.4], 0.05, 0.53),
        ("poster_1_rocket", Ruined, [32.4, 5.4], 0.05, -0.53),
        ("poster_1_glass", Broken, [11.6, -5.5], PI, 0.53),
        ("poster_1_atom", Worn, [11.6, -5.5], PI, -0.53),
    ] {
        p.block(half(at[0]), |p| {
            let here = place(at, 0.0, yaw).on(Frame::at(along, 0.62, -0.03));
            p.other("retro", piece, state, here);
        });
    }
    // The apparatus of a booth is a box that one can open, on the wall across from the door.
    for (piece, state, booth, yaw) in [
        ("telephone", Worn, [-28.5, 5.9], -FRAC_PI_4),
        ("telephone_hangs", Ruined, [-28.4, -5.9], PI + FRAC_PI_4),
    ] {
        let at = place(booth, 0.0, yaw).on(Frame::at(0.0, 1.10, 0.38));
        p.other("retro", piece, state, at);
    }
    let comet = place([-13.8, -3.35], 0.0, -FRAC_PI_2);
    let tail = comet.on(Frame::at(0.0, 0.63, 2.74));
    p.other("retro", "car_tail_light", Worn, tail);
    for ((piece, state, at, yaw), high) in USED.iter().copied() {
        let kit = if matches!(piece, "suitcase" | "paper" | "toy_wagon") {
            "things"
        } else {
            "retro"
        };
        p.other(kit, piece, state, place(at, high, yaw));
    }
}
