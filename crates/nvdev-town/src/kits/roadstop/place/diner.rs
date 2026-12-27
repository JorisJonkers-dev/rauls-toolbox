// SPDX-License-Identifier: GPL-3.0-only

//! The diner on its lot, and the same shell around its inner room.

use std::f32::consts::{FRAC_PI_2, PI};

use super::Set;
use crate::kit::{Frame, MODULE, Placed, Space, State, Town};
use crate::kits::roadstop::diner::{self, DEEP, LONG};
use crate::kits::roadstop::form::count;
use crate::kits::roadstop::room;

/// Its corner, from the middle of its front.
pub(super) const CORNER: Frame = Frame {
    at: [-6.0 * MODULE - 0.9, 0.0, 0.0],
    yaw: 0.0,
};

/// The shell of the diner with its corner at a frame: the same pieces outside and, lower by its steps, around the inner room.
fn shell(set: &mut Set) -> Placed {
    use State::{Broken, Kept, Worn};
    let [long, deep, m] = [LONG * MODULE, DEEP * MODULE, MODULE];
    set.put("diner_round", Worn, Frame::at(0.0, 0.0, 0.0));
    set.put(
        "diner_round",
        Kept,
        Frame::at(long, 0.0, 0.0).yaw(-FRAC_PI_2),
    );
    set.put("diner_round", Broken, Frame::at(long, 0.0, deep).yaw(PI));
    set.put(
        "diner_round",
        Worn,
        Frame::at(0.0, 0.0, deep).yaw(FRAC_PI_2),
    );
    let front = [
        ("diner_band_2", Worn),
        ("diner_band_2_b", Worn),
        ("diner_band_2_door", Worn),
        ("diner_band_2", Kept),
        ("diner_band_2_b", Broken),
    ];
    for (n, (piece, state)) in front.into_iter().enumerate() {
        set.put(piece, state, Frame::at(m + 2.0 * m * count(n), 0.0, 0.0));
    }
    set.put(
        "diner_band_2_b",
        Kept,
        Frame::at(0.0, 0.0, 3.0 * m).yaw(FRAC_PI_2),
    );
    set.put(
        "diner_band_2",
        Worn,
        Frame::at(long, 0.0, m).yaw(-FRAC_PI_2),
    );
    let back = [
        ("diner_back_2", Worn),
        ("diner_back_2_fan", Worn),
        ("diner_back_2_pass", Worn),
        ("diner_back_2", Kept),
        ("diner_back_2", Broken),
    ];
    for (n, (piece, state)) in back.into_iter().enumerate() {
        set.put(
            piece,
            state,
            Frame::at(m + 2.0 * m * count(n + 1), 0.0, deep).yaw(PI),
        );
    }
    let door = Frame::at(diner::DOOR[0] + 5.0 * m, diner::DOOR[1], diner::DOOR[2]);
    set.put("diner_door_leaf", Worn, door)
}

pub(super) fn the_diner(town: &mut Town, corner: Frame) {
    use State::{Broken, Kept, Worn};
    let [long, deep, m] = [LONG * MODULE, DEEP * MODULE, MODULE];
    let mut outside = Set {
        town,
        on: corner,
        space: Space::Open,
    };
    let outer = shell(&mut outside);
    outside.put("diner_roof_2_round", Worn, Frame::at(0.0, 0.0, 0.0));
    let roofs = [
        ("diner_roof_2", Worn),
        ("diner_roof_2_vents", Worn),
        ("diner_roof_2", Broken),
        ("diner_roof_2", Worn),
    ];
    for (n, (piece, state)) in roofs.into_iter().enumerate() {
        outside.put(piece, state, Frame::at(2.0 * m * count(n + 1), 0.0, 0.0));
    }
    outside.put(
        "diner_roof_2_round",
        Kept,
        Frame::at(long, 0.0, deep).yaw(PI),
    );
    outside.put("diner_furniture", Worn, Frame::default());
    outside.put("diner_kitchen", Worn, Frame::at(3.0 * m, 0.0, deep));
    for (n, state) in [Worn, Broken, Worn, Kept].into_iter().enumerate() {
        let at = Frame::at((4.0 * count(n) - 2.0) * m, 0.0, -4.0 * m - 0.02);
        outside.put("apron_4", state, at);
    }
    for (x, state) in [(2.6, Kept), (7.3, Worn), (12.0, Kept)] {
        outside.lamp(state, Frame::at(x, diner::TOP - 0.36, 2.4));
    }

    let space = outside.town.room("diner");
    let mut inside = Set {
        town: outside.town,
        on: Frame::at(0.0, -diner::FLOOR, 0.0),
        space,
    };
    let inner = shell(&mut inside);
    inside.town.leads(outer, inner);
    inside.on = Frame::default();
    for n in 0..6 {
        let x = 2.0 * m * count(n);
        let state = if n == 4 { Broken } else { Worn };
        inside.put("diner_floor_2", state, Frame::at(x, 0.0, 0.0));
        inside.put("diner_ceiling_2", state, Frame::at(x, 0.0, 0.0));
    }
    for n in 0..5 {
        inside.put(
            "diner_daylight_2",
            Kept,
            Frame::at(m + 2.0 * m * count(n), 0.0, 0.0),
        );
    }
    inside.put(
        "diner_daylight_2",
        Kept,
        Frame::at(0.0, 0.0, 3.0 * m).yaw(FRAC_PI_2),
    );
    inside.put(
        "diner_daylight_2",
        Kept,
        Frame::at(long, 0.0, m).yaw(-FRAC_PI_2),
    );
    for (n, x) in room::booths().enumerate() {
        let state = [Worn, Kept, Worn, Worn, Broken, Worn][n];
        inside.put("booth", state, Frame::at(x, 0.0, 0.17));
    }
    for n in 0..4 {
        inside.put(
            "counter_2",
            if n == 3 { Broken } else { Worn },
            Frame::at(2.0 * m * count(n + 1), 0.0, 2.55),
        );
    }
    inside.put("counter_end", Worn, Frame::at(10.0 * m, 0.0, 2.55));
    inside.put("counter_end", Worn, Frame::at(2.0 * m, 0.0, 3.15).yaw(PI));
    for (n, x) in room::stools().enumerate() {
        let state = [Worn, Kept, Worn, Broken, Worn, Worn, Broken][n % 7];
        inside.put("stool", state, Frame::at(x, 0.0, 2.2));
    }
    let bars = [
        ("back_bar_2", Broken),
        ("back_bar_2_grill", Worn),
        ("back_bar_2_urn", Worn),
        ("back_bar_2", Worn),
    ];
    for (n, (piece, state)) in bars.into_iter().enumerate() {
        inside.put(
            piece,
            state,
            Frame::at(2.0 * m * count(n + 1), 0.0, deep - diner::THICK),
        );
    }
    for (x, state) in [(2.6, Kept), (7.3, Worn), (12.0, Kept)] {
        inside.lamp(state, Frame::at(x, diner::TOP - diner::FLOOR - 0.36, 2.4));
    }
    inside.put(
        "jukebox",
        Worn,
        Frame::at(long - 0.72, 0.0, deep - 1.3).yaw(FRAC_PI_2),
    );
}
