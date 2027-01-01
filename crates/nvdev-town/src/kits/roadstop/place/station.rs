// SPDX-License-Identifier: GPL-3.0-only

//! The filling station on its lot.

use std::f32::consts::{FRAC_PI_2, PI};

use super::Set;
use crate::form::count;
use crate::kit::{Frame, MODULE, Space, State, Town};
use crate::kits::roadstop::{forecourt, station};

/// The corner of the office, from the middle of the front of the lot. The canopy covers the island beside which a car has
/// come to stand.
pub(super) const CORNER: Frame = Frame {
    at: [-6.0, 0.0, 9.9],
    yaw: 0.0,
};
/// The canopy, from that corner: its middle is that of the office.
pub(super) const CANOPY: Frame = Frame {
    at: [2.0 * MODULE - forecourt::WIDE / 2.0, 0.0, 0.0],
    yaw: 0.0,
};

pub(super) fn the_station(town: &mut Town, corner: Frame) {
    use State::{Broken, Kept, Worn};
    let mut set = Set {
        town,
        on: corner,
        space: Space::Open,
    };
    let m = MODULE;
    set.put("station_office_4", Worn, Frame::default());
    set.put("station_bay_4_pit", Worn, Frame::at(4.0 * m, 0.0, 0.0));
    set.put("station_bay_4", Broken, Frame::at(8.0 * m, 0.0, 0.0));
    set.put(
        "station_bay_door",
        Worn,
        Frame::at(4.0 * m + 0.914, 0.12, 0.12),
    );
    set.put(
        "station_bay_door",
        Broken,
        Frame::at(8.0 * m + 0.914, 0.12, 0.12),
    );
    // The end closes the other side: its outside looks to the east of the piece.
    set.put(
        "station_end_7",
        Worn,
        Frame::at(12.0 * m, 0.0, station::DEEP).yaw(PI),
    );
    let canopy = CANOPY;
    set.put("station_canopy", Worn, canopy);
    for (n, state) in [Worn, Worn, Broken, Worn, Kept, Worn, Broken, Worn]
        .into_iter()
        .enumerate()
    {
        let [across, out] = [count(n % 4), count(n / 4)];
        set.put(
            "apron_4",
            state,
            Frame::at((4.0 * across - 2.0) * m, 0.0, -4.0 * m * (out + 1.0) - 0.07),
        );
    }
    for ([x, z], state) in forecourt::LAMPS.into_iter().zip([Worn, Kept, Broken, Worn]) {
        // The canopy rises towards the road, but its lower side is level.
        set.lamp(state, canopy.on(Frame::at(x, forecourt::UNDER - 0.35, z)));
    }
    let island = canopy.on(Frame::at(3.0 * m, 0.0, -8.4 * m));
    set.put("station_island", Worn, island);
    let high = forecourt::ISLAND[1];
    for (piece, state, z, yaw) in [
        ("station_post", Worn, 1.05, 0.0),
        ("pump", Kept, 2.15, FRAC_PI_2),
        ("pump", Broken, 4.6, FRAC_PI_2),
        ("station_post", Worn, 6.27, 0.0),
        ("oil_rack", Worn, 3.4, FRAC_PI_2),
    ] {
        set.put(
            piece,
            state,
            island.on(Frame::at(m / 2.0, high, z).yaw(yaw)),
        );
    }
    set.put("air_post", Worn, Frame::at(4.0 * m + 0.45, 0.0, -0.6));
}
