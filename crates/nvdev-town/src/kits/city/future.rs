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
    // Cars.
    ("car_comet_5", Worn, [-13.8, -3.35], -FRAC_PI_2), ("car_glider_5", Broken, [20.6, -1.6], 0.75), ("car_comet_5", Ruined, [59.6, 2.6], 1.7),
    ("car_arrow_5", Broken, [13.2, -3.35], FRAC_PI_2),
];

/// What one can sit on, open or light the way with, and how high it is.
#[rustfmt::skip]
const USED: &[(Stands, f32)] = &[
    (("stop_bench_2", Worn, [-50.3, 6.10], 0.0), 0.12), (("stop_bench_2", Kept, [-6.2, -6.10], PI), 0.12),
    (("stop_bench_2", Broken, [42.8, -6.10], PI), 0.12), (("stop_bench_2", Broken, [59.4, 6.10], 0.1), 0.12),
    (("stop_light", Kept, [-6.0, -5.94], PI), 2.34), (("stop_light", Broken, [-50.5, 5.94], 0.0), 2.34),
    (("booth_light", Worn, [-28.5, 5.9], -FRAC_PI_4), 2.15),
    (("videophone_light", Worn, [-13.3, -6.84], PI), 1.44),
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
