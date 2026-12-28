// SPDX-License-Identifier: GPL-3.0-only

//! Where the kit puts its pieces in the town and between the town and the city. What stands in the streets of the city is put
//! there by its own kit, which joins it with the cars and the lamps.

use std::f32::consts::{FRAC_PI_2, PI};

use super::{booths, coach, sand};

use crate::kit::{Frame, Holds, Map, Name, Space, State, Town, turned};

const NORTH: f32 = 0.0;
const WEST: f32 = FRAC_PI_2;
const SOUTH: f32 = PI;

/// Where the last coach stopped: on its way from the diner to the road, with its door to the evening sun.
const COACH: Frame = Frame {
    at: [36.5, 0.0, -8.5],
    yaw: WEST + 0.9,
};
/// Where a bus fell over: beside the end of a street of the city. Its height, its turn, and then the one onto its side.
pub(super) const FALLEN: ([f32; 2], f32) = ([-39.5, -258.0], 1.9);

struct Set<'a> {
    town: &'a mut Town,
    on: Frame,
}

impl Set<'_> {
    fn put(&mut self, piece: &str, state: State, at: Frame) {
        self.town.put(
            &Name::new("retro", piece, state),
            self.on.on(at),
            Space::Open,
        );
    }

    /// Something in what stands here: its height counts from the ground below the middle of that, not from the ground below itself.
    fn within(&mut self, name: &Name, at: Frame) {
        let ground = self.town.map().height(self.on.at[0], self.on.at[2]);
        let at = self.on.on(at);
        let place = [at.at[0], ground + at.at[1], at.at[2]];
        self.town
            .put_free(name, place, [0.0, at.yaw, 0.0], 1.0, Space::Open);
    }

    /// A thing of the kit `things`, when that kit is one of the town.
    fn thing(&mut self, piece: &str, state: State, at: Frame) {
        if there("things") {
            self.town.put(
                &Name::new("things", piece, state),
                self.on.on(at),
                Space::Open,
            );
        }
    }
}

pub(super) fn everything(map: &Map, town: &mut Town) {
    the_coach(town);
    the_call(town);
    the_fallen_bus(town);
    stops(town);
    the_station(map, town);
    the_way_north(town);
}

/// The coach. Who waited put the bags in a row, and one of them was opened in a hurry. In it lies what somebody meant to come
/// back for. It had no current for years; but someone lives on its last bench, who brought two cells and a wire to one lamp, a
/// kettle, and a chair for the evenings before the door.
fn the_coach(town: &mut Town) {
    use State::{Broken, Worn};
    let mut set = Set { town, on: COACH };
    set.put("coach_9", Worn, Frame::default());
    let retro = |piece: &str, state| Name::new("retro", piece, state);
    for z in coach::SEATS {
        let at = Frame::at(0.74, coach::FLOOR, z);
        set.within(&retro("coach_seat_1", Worn), at);
    }
    set.within(&retro("coach_light", Broken), Frame::at(0.0, 2.88, -0.9));
    set.within(&retro("coach_light", Worn), Frame::at(0.0, 2.88, 3.8));
    let cushion = coach::FLOOR + 0.475;
    set.within(
        &retro("coach_cells_1", Worn),
        Frame::at(-0.44, cushion, 4.52),
    );
    set.put("stop_post", Worn, Frame::at(3.1, 0.0, -5.4).yaw(-WEST));
    for (piece, state, x, z, yaw) in [
        ("suitcase", Worn, 2.35, -3.3, 1.5),
        ("suitcase", Worn, 2.40, -2.7, 1.7),
        ("suitcase", Broken, 2.9, -1.7, 0.6),
        ("paper", Worn, 2.3, -4.6, 0.3),
        ("paper", Broken, 3.4, -0.9, 2.0),
        ("lawn_chair", Worn, 2.7, 1.5, -WEST - 0.3),
    ] {
        set.thing(piece, state, Frame::at(x, 0.0, z).yaw(yaw));
    }
    if !there("things") {
        return;
    }
    for (piece, state, at, yaw) in [
        ("books", Worn, [-0.56, cushion, -1.36], 0.4),
        ("suitcase", Broken, [0.72, cushion, 0.30], 0.1),
        ("suitcase", Worn, [-0.72, cushion, 1.14], 1.6),
        ("ball", Worn, [0.10, coach::FLOOR, 0.72], 0.0),
        ("cup", Worn, [0.62, cushion, -2.20], 1.0),
        ("paper", Worn, [-0.06, coach::FLOOR, -2.3], 0.9),
        ("paper", Broken, [0.10, coach::FLOOR, 2.1], 2.4),
        ("bottle", Worn, [-0.14, coach::FLOOR, 3.2], 0.0),
        ("kettle", Worn, [0.28, cushion + 0.01, 4.46], 0.7),
        ("plate", Worn, [0.62, cushion, 4.44], 0.0),
        ("cup", Worn, [0.86, cushion, 4.50], 2.2),
    ] {
        let name = Name::new("things", piece, state);
        set.within(&name, Frame::at(at[0], at[1], at[2]).yaw(yaw));
    }
}

/// Whether this kit is one of the town.
fn there(kit: &str) -> bool {
    crate::kits::all().iter().any(|(name, _)| *name == kit)
}

/// A telephone beside the coach, which leans as the ground let go of it. Somebody was still speaking when the line went dead.
fn the_call(town: &mut Town) {
    let at = Frame::at(27.4, 0.0, -9.3).yaw(WEST + 0.35);
    let mut set = Set { town, on: at };
    set.put("booth_1_leans", State::Worn, Frame::default());
    let lean = booths::LEANS;
    let hang = crate::tools::turn(lean[0], lean[1], lean[2]).of(booths::APPARATUS.at);
    let to = at.on(Frame::at(hang[0], hang[1], hang[2]));
    let name = Name::new("retro", "telephone_hangs", State::Worn);
    let ground = town.map().height(to.at[0], to.at[2]);
    let place = [to.at[0], ground + to.at[1], to.at[2]];
    town.put_free(&name, place, [lean[0], at.yaw, lean[2]], 1.0, Space::Open);
}

/// Before the station: a machine that still hums, and a car of tomorrow that somebody pushed to the bay. The hood is open, and
/// whoever looked under it went away.
fn the_station(map: &Map, town: &mut Town) {
    use State::{Broken, Worn};
    let Some(lot) = map.lots().iter().find(|lot| lot.holds == Holds::Station) else {
        return;
    };
    // The corner of the office, as the road stop counts it: the office goes on to the east of that, and then two bays.
    let corner = lot.front.on(Frame::at(-6.0, 0.0, 17.5));
    let mut set = Set { town, on: corner };
    let machine = Frame::at(-0.52, 0.0, 0.44);
    set.put("drinks_1", Worn, machine);
    set.put(
        "drinks_light",
        Worn,
        machine.on(Frame::at(0.0, 1.02, -0.41)),
    );
    let car = Frame::at(12.4, 0.0, -5.4).yaw(SOUTH + 0.13);
    set.put("car_arrow_5", Worn, car);
    let engine = car.on(Frame::at(0.0, 0.62, -1.58));
    set.put("car_engine_light", Worn, engine);
    let tools = car.on(Frame::at(-1.75, 0.0, -1.5).yaw(0.9));
    set.thing("suitcase", Broken, tools);
}

/// Along the street to the city: a policeman at the crossing, one who swept until his cells were empty, and the city as it was
/// to be, on a board before the city as it is.
fn the_way_north(town: &mut Town) {
    use State::{Broken, Worn};
    let mut set = Set {
        town,
        on: Frame::default(),
    };
    let post = Frame::at(-9.6, 0.0, -7.4).yaw(-0.75 * PI);
    set.put("police_box_1", Worn, post);
    set.put("police_light", Worn, post.on(Frame::at(0.0, 2.18, 0.0)));
    set.put("news_1", Worn, Frame::at(34.4, 0.0, -13.4).yaw(SOUTH));
    set.put("sweeper_1", Worn, Frame::at(-2.6, 0.0, -53.0).yaw(0.35));
    set.put(
        "board_6_tomorrow",
        Broken,
        Frame::at(9.8, 0.0, -223.0).yaw(PI - 0.17),
    );
}

/// The bus that did not get out of the city: it lies on its left side, and those who were in it climbed out of the doors.
fn the_fallen_bus(town: &mut Town) {
    use State::{Broken, Worn};
    let ([x, z], yaw) = FALLEN;
    let ground = town.map().height(x, z);
    let name = Name::new("retro", "bus_8", Broken);
    town.put_free(
        &name,
        [x, ground + 1.08, z],
        [0.0, yaw, FRAC_PI_2],
        1.0,
        Space::Open,
    );
    let beside = |out: f32, along: f32, turn: f32| {
        let [a, _, c] = turned([out, 0.0, along], yaw);
        Frame::at(x + a, 0.0, z + c).yaw(yaw + turn)
    };
    let mut set = Set {
        town,
        on: Frame::default(),
    };
    set.put("drift_9", Worn, beside(0.0, 0.0, 0.0));
    for (piece, state, out, along, turn) in [
        ("suitcase", Broken, -4.5, -2.6, 0.4),
        ("suitcase", Worn, -5.2, -1.3, 1.9),
        ("suitcase", Worn, 1.6, 0.8, 0.9),
        ("toy_wagon", Worn, -4.8, 1.9, 2.2),
    ] {
        let mut at = beside(out, along, turn);
        // A little of it is in the sand.
        at.at[1] = (sand::over([out, along]) - 0.02).max(0.0);
        set.thing(piece, state, at);
    }
}

/// Stops outside the city: one like a plate at the county road, and the posts along the way of the bus.
fn stops(town: &mut Town) {
    use State::{Broken, Ruined, Worn};
    let mut set = Set {
        town,
        on: Frame::default(),
    };
    set.put("stop_2", Broken, Frame::at(-13.5, 0.0, 9.4).yaw(NORTH));
    set.put("stop_post", Broken, Frame::at(-10.6, 0.0, 7.3).yaw(0.3));
    set.put("stop_post", Ruined, Frame::at(6.2, 0.0, -92.0).yaw(SOUTH));
    set.put("stop_post", Worn, Frame::at(-6.2, 0.0, -36.0));
}
