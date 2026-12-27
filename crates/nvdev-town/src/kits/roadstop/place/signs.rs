// SPDX-License-Identifier: GPL-3.0-only

//! The signs at the road, on the roofs and beside the county road.

use super::{Set, front_of};
use crate::kit::{Frame, Holds, MODULE, Map, Space, Spot, State, Town};
use crate::kits::roadstop::forecourt;

pub(super) fn the_signs(map: &Map, town: &mut Town) {
    use State::{Broken, Kept, Worn};
    let boards = [("billboard_orrin", Broken), ("billboard_sunup", Worn)];
    for (on, (piece, state)) in map.spots(Spot::Billboard).into_iter().zip(boards) {
        let mut spot = Set {
            town,
            on,
            space: Space::Open,
        };
        spot.put(piece, state, Frame::default());
    }
    for lot in map.lots() {
        let on = lot.front;
        let mut road = Set {
            town,
            on,
            space: Space::Open,
        };
        let m = MODULE;
        match lot.holds {
            Holds::Diner => {
                road.put(
                    "sign_pylon_diner",
                    Worn,
                    Frame::at(13.2, 0.0, 2.0).yaw(-0.5),
                );
                road.on = front_of(lot).on(super::diner::CORNER);
                road.put("diner_tube_5", Kept, Frame::at(m, 0.0, 0.0));
                road.put("diner_tube_5", Worn, Frame::at(6.0 * m, 0.0, 0.0));
                road.put("sign_roof", Kept, Frame::at(6.0 * m, 3.35, 0.55));
            }
            Holds::Station => {
                road.put(
                    "sign_pylon_station",
                    Worn,
                    Frame::at(-14.6, 0.0, 1.8).yaw(0.35),
                );
                road.on = front_of(lot)
                    .on(super::station::CORNER)
                    .on(super::station::CANOPY);
                let edge = Frame::at(
                    forecourt::WIDE / 2.0,
                    forecourt::UNDER + 0.62,
                    0.35 - forecourt::LONG,
                );
                road.put("sign_canopy", Worn, edge);
            }
            _ => {}
        }
    }
}
