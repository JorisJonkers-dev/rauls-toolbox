// SPDX-License-Identifier: GPL-3.0-only

//! Where the pieces stand, a file for each part.

mod diner;
mod signs;
mod station;

use crate::kit::{Frame, Holds, Lot, Map, Name, Placed, Space, Spot, State, Town};

/// Things that are put on one frame in one space.
struct Set<'a> {
    town: &'a mut Town,
    on: Frame,
    space: Space,
}

impl Set<'_> {
    fn put(&mut self, piece: &str, state: State, at: Frame) -> Placed {
        let name = Name::new("roadstop", piece, state);
        self.town.put(&name, self.on.on(at), self.space)
    }
}

impl Set<'_> {
    /// A lamp of the kit `poles` below a ceiling, with its bulb here: it burns, it flickers, or it is dead. It stands only
    /// when that kit is one of the town.
    fn lamp(&mut self, state: State, at: Frame) {
        if !self.town.has_kit("poles") {
            return;
        }
        let word = match state {
            State::Kept => "lit",
            State::Worn => "flickers",
            State::Broken | State::Ruined => "dead",
        };
        let name = Name::new("poles", &format!("lamp_canopy_{word}"), state);
        self.town.put(&name, self.on.on(at), self.space);
    }
}

/// The middle of the front of the buildings on a lot: a drive of 25 feet lies before them.
fn front_of(lot: &Lot) -> Frame {
    lot.front.on(Frame::at(0.0, 0.0, 7.6))
}

pub(super) fn everything(map: &Map, town: &mut Town) {
    for lot in map.lots() {
        match lot.holds {
            Holds::Diner => diner::the_diner(town, front_of(lot).on(diner::CORNER)),
            Holds::Station => station::the_station(town, front_of(lot).on(station::CORNER)),
            Holds::Tower => {
                let [x, z] = [0, 1].map(|n| lot.corner[n] + lot.size[n] / 2.0);
                let name = Name::new("roadstop", "tower", State::Worn);
                town.put(&name, Frame::at(x, 0.0, z), Space::Open);
            }
            _ => {}
        }
    }
    signs::the_signs(map, town);
    // The first bench of the plan stands at the county road, and the bus stopped there.
    if let Some(spot) = map.spots(Spot::Bench).first() {
        let name = Name::new("roadstop", "shelter", State::Worn);
        town.put(&name, *spot, Space::Open);
    }
}
