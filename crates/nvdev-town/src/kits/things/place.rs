// SPDX-License-Identifier: GPL-3.0-only

//! Where the things are: the wrecks, the yard of every lot, the road stop, the streets and the desert beside them, and the
//! rooms. A place in a yard is counted from the middle of the front of its lot: to the right of who looks out of it, and to
//! the back.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::yard::{LINES, SEATS, SWING, line_height};
use crate::kit::{Frame, Holds, Lot, MODULE, Map, Name, Space, Spot, State, Town, sine_and_cosine};
use crate::kits::houses::plans::porch_of;
use crate::map::noise::noise;
use crate::tools::{Dice, real};
use crate::write::Put;

use State::{Broken, Kept, Ruined, Worn};

/// A thing in its place: its piece and its state, how far to the right and to the back it is, and where it looks.
type Thing = (&'static str, State, [f32; 2], f32);
/// What can lie somewhere.
type Kinds = &'static [(&'static str, State)];

/// Half the width of a lot, and its depth.
const HALF: f32 = 7.5 * MODULE;
const DEEP: f32 = 25.0 * MODULE;
/// Two modules, as long as a piece of a fence.
const PANEL: f32 = 2.0 * MODULE;
/// Where the front wall of a house is.
pub(super) const FRONT: f32 = 5.0 * MODULE;

const LEFT: f32 = FRAC_PI_2;
const RIGHT: f32 = -FRAC_PI_2;
const BACK: f32 = PI;

/// Somewhere with things on it.
struct Place<'a> {
    map: &'a Map,
    town: &'a mut Town,
    on: Frame,
    space: Space,
    dice: Dice,
    /// Where nothing may lie: from left to right and from the front to the back.
    taken: Vec<[f32; 4]>,
}

/// Whether something lies as it fell. A fence stands in a row, what hangs on a line or on a swing goes by it, and some things
/// lie along a wall.
pub(super) fn is_loose(piece: &str) -> bool {
    let rows = ["fence_", "wash_", "line_", "swing", "drift_2", "path_"];
    !rows.iter().any(|row| piece.starts_with(row))
}

/// How far two turns are from each other, in radians.
pub(super) fn turned_by(one: f32, other: f32) -> f32 {
    let by = (one - other).rem_euclid(TAU);
    by.min(TAU - by)
}

impl<'a> Place<'a> {
    fn new(map: &'a Map, town: &'a mut Town, on: Frame, space: Space, seed: u32) -> Self {
        Self {
            map,
            town,
            on,
            space,
            dice: Dice::new(seed),
            taken: Vec::new(),
        }
    }

    fn put(&mut self, piece: &str, state: State, [x, z]: [f32; 2], mut yaw: f32) {
        if is_loose(piece) {
            // No two alike within 10 metres lie in the same way.
            let name = Name::new("things", piece, state);
            let on = self.on.on(Frame::at(x, 0.0, z));
            let near = |put: &&Put| {
                let away = [0, 2].map(|n| put.at[n] - on.at[n]);
                put.piece == name
                    && put.space == self.space
                    && away[0] * away[0] + away[1] * away[1] < 100.0
            };
            let near = self.town.puts().iter().filter(near);
            let near: Vec<f32> = near.map(|put| put.turn[1]).collect();
            while near
                .iter()
                .any(|turn| turned_by(*turn, on.yaw + yaw) < 0.02)
            {
                yaw += 0.05;
            }
        }
        // The ground is not level: what is wide sinks in until its lowest corner is on it. A film lies as it is.
        let wide = match piece {
            _ if piece.starts_with("car_") => 0.9,
            _ if [
                "heap_", "wash", "shed", "swing", "sandbox", "line_", "bench", "seesaw",
            ]
            .iter()
            .any(|start| piece.starts_with(start)) =>
            {
                0.8
            }
            "mattress" | "sofa" | "bed" | "ladder" | "boards" | "bath" | "table" | "shelves" => 0.7,
            "stove" | "sink" | "fridge" | "doghouse" | "chest" | "armchair" | "crate"
            | "suitcase" | "toy_wagon" | "tricycle" | "barrel" | "tyre" | "bin" => 0.3,
            _ => 0.0,
        };
        let under = |x: f32, z: f32| {
            let [x, _, z] = self.on.on(Frame::at(x, 0.0, z)).at;
            self.map.height(x, z)
        };
        let lowest = [[-wide, 0.0], [wide, 0.0], [0.0, -wide], [0.0, wide]]
            .map(|by| under(x + by[0], z + by[1]) - under(x, z))
            .into_iter()
            .fold(0.0, f32::min);
        self.put_up(piece, state, [x, lowest.max(-0.09), z], yaw);
    }

    /// The same, so high above the ground.
    fn put_up(&mut self, piece: &str, state: State, [x, y, z]: [f32; 3], yaw: f32) {
        let name = Name::new("things", piece, state);
        let at = self.on.on(Frame::at(x, y, z).yaw(yaw));
        self.town.put(&name, at, self.space);
    }

    /// The way to the west in this place, where the wind of the weather comes from.
    fn west(&self) -> [f32; 2] {
        let [sine, cosine] = sine_and_cosine(self.on.yaw);
        [-cosine, -sine]
    }

    /// The turn of a thing here that looks to the west, where the wind comes from.
    fn wind(&self) -> f32 {
        FRAC_PI_2 - self.on.yaw
    }

    /// Puts things into their places, and lets nothing else lie there.
    fn all(&mut self, things: &[Thing]) {
        for (piece, state, [x, z], yaw) in things {
            // Nobody sets a thing down exactly along his fence.
            let off = if is_loose(piece) {
                0.3 * (noise([x * 3.1, z * 2.7], 5) - 0.5)
            } else {
                0.0
            };
            self.put(piece, *state, [*x, *z], yaw + off);
            if *piece == "swing" {
                // Of two seats one still hangs as it should.
                for (seat, state) in SEATS.into_iter().zip([Worn, Broken]) {
                    let on = Frame::at(*x, 0.0, *z)
                        .yaw(*yaw)
                        .on(Frame::at(seat, SWING, 0.0));
                    self.put_up("swing_seat", state, on.at, on.yaw);
                }
            }
            let around = if piece.starts_with("car_") {
                2.3
            } else if piece.starts_with("heap_") || *piece == "shed" {
                1.2
            } else {
                0.5
            };
            self.taken
                .push([x - around, x + around, z - around, z + around]);
        }
    }

    /// Clothes on the lines of the washing line that stands here, some of the pegs without any.
    fn washing(&mut self, [x, z]: [f32; 2], yaw: f32, clothes: &[(&str, State, usize, f32)]) {
        for (piece, state, line, along) in clothes {
            let on = Frame::at(x, 0.0, z).yaw(yaw).on(Frame::at(
                *along,
                line_height(*along),
                LINES[*line],
            ));
            self.put_up(piece, *state, on.at, on.yaw);
        }
    }

    fn is_free(&self, [x, z]: [f32; 2], around: f32) -> bool {
        !self.taken.iter().any(|[left, right, front, back]| {
            x > left - around && x < right + around && z > front - around && z < back + around
        })
    }

    /// Lets so many things lie by chance in a field, each a little apart from what is there.
    fn strew(
        &mut self,
        kinds: Kinds,
        count: usize,
        [left, right, front, back]: [f32; 4],
        around: f32,
    ) {
        for _ in 0..count {
            let (piece, state) = kinds[self.dice.one_of(kinds.len())];
            for _ in 0..8_u8 {
                let at = [
                    self.dice.between(left, right),
                    self.dice.between(front, back),
                ];
                if self.is_free(at, around) {
                    let yaw = self.dice.between(0.0, TAU);
                    self.put(piece, state, at, yaw);
                    self.taken.push([at[0], at[0], at[1], at[1]]);
                    break;
                }
            }
        }
    }

    /// Lets things grow or lie along a line, as they do at the foot of a wall and of a fence.
    fn along(&mut self, kinds: Kinds, count: usize, [from, to]: [[f32; 2]; 2]) {
        for n in 0..count {
            let part = (real(n) + self.dice.part()) / real(count);
            let at = [0, 1].map(|k| from[k] + (to[k] - from[k]) * part);
            let at = at.map(|k| k + self.dice.about(0.07));
            let (piece, state) = kinds[self.dice.one_of(kinds.len())];
            let yaw = self.dice.between(0.0, TAU);
            self.put(piece, state, at, yaw);
        }
    }

    /// A fence of so many pieces from here on, which goes to the right of who stands outside. How much of it is left follows
    /// from the state of the lot.
    fn fence(&mut self, piece: &str, lot: State, from: [f32; 2], yaw: f32, count: usize) {
        for n in 0..count {
            let on = self.on.on(Frame::at(from[0], 0.0, from[1]).yaw(yaw));
            let middle = Frame::at(from[0], 0.0, from[1])
                .yaw(yaw)
                .on(Frame::at(PANEL * (real(n) + 0.5), 0.0, 0.0))
                .at;
            if !self.is_free([middle[0], middle[2]], 0.4) {
                // Something went through it.
                continue;
            }
            let chance = self.dice.part();
            let state = match lot {
                Kept => {
                    if chance < 0.85 {
                        Some(Worn)
                    } else {
                        Some(Broken)
                    }
                }
                Worn => {
                    if chance < 0.55 {
                        Some(Worn)
                    } else if chance < 0.92 {
                        Some(Broken)
                    } else {
                        None
                    }
                }
                Broken => {
                    if chance < 0.45 {
                        Some(Broken)
                    } else if chance < 0.65 {
                        Some(Ruined)
                    } else {
                        None
                    }
                }
                Ruined => {
                    if chance < 0.18 {
                        Some(Broken)
                    } else if chance < 0.42 {
                        Some(Ruined)
                    } else {
                        None
                    }
                }
            };
            if state.is_none() && self.dice.is(0.6) {
                // The post outlasts what was between it and the next one.
                let at = on.on(Frame::at(PANEL * real(n), 0.0, 0.0));
                self.town
                    .put(&Name::new("things", "fence_post", Worn), at, self.space);
            }
            // A fence of wire has no state in which it lies.
            let state = state.filter(|state| piece != "fence_link_2" || *state != Ruined);
            if let Some(state) = state {
                let at = on.on(Frame::at(PANEL * real(n), 0.0, 0.0));
                self.town
                    .put(&Name::new("things", piece, state), at, self.space);
            }
        }
    }
}

/// What the wind brings and the rain lets grow, more of the first in a yard that somebody keeps.
const GROWS: Kinds = &[
    ("weed_1", Worn),
    ("weed_2", Worn),
    ("weed_1", Broken),
    ("weed_2", Broken),
    ("grass_dry", Worn),
    ("grass_dry", Broken),
];
const LIES: Kinds = &[
    ("paper", Worn),
    ("paper", Broken),
    ("tin", Broken),
    ("stones", Worn),
    ("stones", Broken),
    ("bottle", Broken),
    ("tin", Worn),
    ("paper", Worn),
];
const BUSHES: Kinds = &[
    ("bush_dry_1", Worn),
    ("bush_dry_2", Worn),
    ("bush_dry_1", Broken),
    ("bush_dry_2", Broken),
];
const GATHERS: Kinds = &[
    ("litter_1", Worn),
    ("litter_2", Worn),
    ("litter_1", Broken),
    ("litter_2", Broken),
    ("leaves", Broken),
];
const FELL: Kinds = &[
    ("boards", Worn),
    ("boards", Broken),
    ("boards", Ruined),
    ("bricks", Worn),
    ("bricks", Broken),
    ("shards", Broken),
];

pub(super) fn everything(map: &Map, town: &mut Town) {
    wrecks(map, town);
    for lot in map.lots() {
        yard(lot, map, town);
    }
    trees(map, town);
    streets(map, town);
    desert(map, town);
    rooms(map, town);
}

/// The cars at the places of the plan, in its order: at the pumps, along Alder and Second Street, on the empty lot, behind a
/// house, at the end of the street, and beside the county road.
const WRECKS: [(&str, State); 8] = [
    ("car_sedan", Worn),
    ("car_van", Worn),
    ("car_pickup", Broken),
    ("car_finned", Broken),
    ("car_van", Ruined),
    ("car_sedan", Broken),
    ("car_finned", Ruined),
    ("car_pickup", Ruined),
];

fn wrecks(map: &Map, town: &mut Town) {
    for ((n, at), (piece, state)) in (0..).zip(map.spots(Spot::Wreck)).zip(WRECKS) {
        let mut place = Place::new(map, town, at, Space::Open, 100 + n);
        place.put(piece, state, [0.0, 0.0], 0.0);
        let below = if state == Ruined {
            ("mark_ash", Ruined)
        } else {
            ("mark_oil", Worn)
        };
        place.put(below.0, below.1, [0.1, -0.9], 0.4);
        // Sand gathers around what stands in the wind, with a tail behind it to the east, and weeds
        // grow where nobody drives.
        place.put("drift_round", Worn, [0.0, 0.0], place.wind() - FRAC_PI_2);
        place.along(GROWS, 3, [[-1.05, -1.8], [-1.05, 1.9]]);
        place.along(GROWS, 2, [[1.05, 1.6], [1.05, -1.7]]);
        if state != Worn {
            place.put("shards", Broken, [-1.3, 0.2], 0.7);
        }
    }
}

/// Half the width of a house by its plan, and where its back wall is.
pub(super) const fn house(plan: char) -> [f32; 2] {
    if plan == 'B' {
        [3.5 * MODULE, FRONT + 10.0 * MODULE]
    } else {
        [3.0 * MODULE, FRONT + 8.0 * MODULE]
    }
}

fn yard(lot: &Lot, map: &Map, town: &mut Town) {
    let mut place = Place::new(
        map,
        town,
        lot.front,
        Space::Open,
        200 + u32::from(lot.number),
    );
    // No fence and no weed goes through a wreck or a tree.
    for spot in map.spots(Spot::Wreck) {
        let way = [spot.at[0] - lot.front.at[0], spot.at[2] - lot.front.at[2]];
        let [x, _, z] = crate::kit::turned([way[0], 0.0, way[1]], -lot.front.yaw);
        place.taken.push([x - 2.2, x + 2.2, z - 2.2, z + 2.2]);
    }
    match lot.holds {
        Holds::House { plan, .. } => {
            let [half, back] = house(plan);
            // The house with its porch and its steps, and the path to it.
            if lot.number != 12 {
                place.taken.push([-half - 0.2, half + 0.2, 3.3, back + 0.9]);
            }
            place.taken.push([-1.3, 0.7, -0.5, 4.0]);
            around_the_house(&mut place, lot, plan);
            washing(&mut place, lot.number);
            fences(&mut place, lot);
        }
        Holds::Playground => playground(&mut place),
        Holds::Empty => camp(&mut place),
        Holds::Station => station(&mut place),
        Holds::Diner => diner(&mut place),
        Holds::Tower => {
            place.taken.push([-1.2, 1.2, 8.5, 11.0]);
            place.strew(BUSHES, 4, [-9.0, 9.0, 0.0, 19.0], 1.0);
            place.strew(GROWS, 12, [-9.0, 9.0, 0.0, 19.0], 0.4);
            place.strew(LIES, 6, [-8.0, 8.0, 0.0, 19.0], 0.4);
            place.all(&[
                ("barrel", Broken, [2.6, 5.2], 1.1),
                ("boards", Broken, [-2.2, 12.8], 0.3),
            ]);
        }
    }
}

/// What lies and stands around one house, as its people left it.
fn around_the_house(place: &mut Place, lot: &Lot, plan: char) {
    let [half, back] = house(plan);
    place.put(
        "path_3",
        if lot.state < Broken { Worn } else { Broken },
        [if plan == 'B' { 0.0 } else { -0.5 * MODULE }, 0.0],
        0.0,
    );
    place.all(things_of(lot.number));
    // Sand lies against the wall the wind comes to. The wind is from the west, so it is the back
    // wall of a house that looks east, and the front wall of one that looks west.
    let [wx, wz] = place.west();
    let psi = place.wind();
    let [sine, cosine] = sine_and_cosine(psi);
    // The way the sand runs along the wall, the middle of that wall, and half its length.
    let along = [cosine, -sine];
    // The wind comes to the front wall, where a porch may stand before it.
    let to_the_front = wx.abs() <= wz.abs() && wz < 0.0;
    let (middle, span) = if wx.abs() > wz.abs() {
        (
            [wx.signum() * half, FRONT.midpoint(back)],
            0.5 * (back - FRONT),
        )
    } else {
        ([0.0, if to_the_front { FRONT } else { back }], half)
    };
    // The porch of the plan, where it stands before the front wall in this frame. The sand lies against its outer
    // edge where it stands, and against the wall where it does not.
    let (porch_from, porch_to, porch_deep) = porch_of(plan);
    let porch = [
        -half + f32::from(porch_from) * MODULE,
        -half + f32::from(porch_to) * MODULE,
    ];
    for d in [0.3, 3.3] {
        let state = match lot.state {
            Kept => None,
            Worn => place.dice.is(0.6).then_some(Worn),
            Broken | Ruined => place.dice.is(0.85).then_some(Broken),
        };
        if let Some(state) = state.filter(|_| lot.number != 12) {
            let mut from = [
                middle[0] + along[0] * (d - span),
                middle[1] + along[1] * (d - span),
            ];
            if to_the_front && from[0] > porch[0] && from[0] < porch[1] {
                from[1] -= porch_deep;
            }
            place.put("drift_2", state, from, psi);
        }
    }
    let more = usize::from(lot.state >= Broken);
    for x in [-half - 0.12, half + 0.12] {
        place.along(GROWS, 3, [[x, FRONT + 0.3], [x, back]]);
    }
    if lot.state >= Broken {
        place.strew(FELL, 4, [-half - 2.5, half + 2.5, 3.0, back + 3.0], 0.3);
    } else if lot.state == Worn {
        place.strew(FELL, 2, [-half - 1.6, half + 1.6, 4.0, back + 2.0], 0.3);
    }
    let yard = [0.4 - HALF, HALF - 0.4, 0.4, DEEP - 0.4];
    place.strew(BUSHES, 3 + more, yard, 0.8);
    place.strew(GROWS, 12 + 2 * more, yard, 0.35);
    place.strew(LIES, 6 + 2 * more, yard, 0.3);
    place.strew(GATHERS, 2, yard, 0.7);
}

/// What lies around one house whose lot looks this way, for a test that puts a house in each direction.
#[cfg(test)]
pub(super) fn around_a_house(map: &Map, town: &mut Town, on: Frame, lot: &Lot, plan: char) {
    let mut place = Place::new(map, town, on, Space::Open, 200 + u32::from(lot.number));
    around_the_house(&mut place, lot, plan);
}

/// What was washed when the people left. It still hangs there.
fn washing(place: &mut Place, lot: u8) {
    match lot {
        5 => place.washing(
            [-6.4, 21.0],
            -0.12,
            &[
                ("wash_sheet", Broken, 0, 2.1),
                ("wash_trousers", Worn, 1, 4.2),
                ("wash_towel", Broken, 3, 1.3),
            ],
        ),
        7 => place.washing(
            [-4.3, 19.4],
            -0.10,
            &[
                ("wash_sheet", Worn, 0, 1.35),
                ("wash_sheet", Broken, 0, 4.4),
                ("wash_shirt", Worn, 1, 1.0),
                ("wash_shirt", Broken, 1, 1.75),
                ("wash_trousers", Worn, 1, 3.5),
                ("wash_towel", Worn, 2, 4.9),
                ("wash_towel", Broken, 2, 2.5),
                ("wash_trousers", Worn, 3, 1.2),
                ("wash_shirt", Worn, 3, 3.9),
            ],
        ),
        14 => place.washing(
            [0.6, 22.4],
            0.1,
            &[
                ("wash_shirt", Broken, 0, 1.6),
                ("wash_towel", Broken, 1, 3.7),
            ],
        ),
        2 => place.washing([-1.0, 22.6], 0.25, &[("wash_towel", Broken, 0, 3.6)]),
        _ => {}
    }
}

fn fences(place: &mut Place, lot: &Lot) {
    // The left side of a yard belongs to its house, and the last house of a row closes its right side too.
    let piece = if matches!(lot.number % 4, 0 | 3) || lot.state == Ruined {
        "fence_picket_2"
    } else {
        "fence_link_2"
    };
    let count = if lot.state >= Broken { 7 } else { 10 };
    place.fence(piece, lot.state, [-HALF, DEEP], LEFT, count);
    place.along(GROWS, 4, [[0.1 - HALF, 7.0], [0.1 - HALF, DEEP]]);
    // The wind leaves sand at a fence too, on the side it comes from. Every yard looks east or
    // west, so the fence that crosses the wind is the back one, or the pickets along the walk.
    let [_, wz] = place.west();
    let psi = place.wind();
    let [sine, cosine] = sine_and_cosine(psi);
    let along = [cosine, -sine];
    let (z, has) = if wz > 0.0 {
        (DEEP, lot.number != 12)
    } else {
        (0.25, matches!(lot.number, 4 | 6 | 7 | 8 | 10))
    };
    if has {
        for d in [0.8, 3.8] {
            if lot.state > Kept && place.dice.is(0.6) {
                let s = d + place.dice.about(0.5);
                let at = [along[0] * (s - HALF), z + along[1] * (s - HALF)];
                place.put("drift_2", Worn, at, psi);
            }
        }
    }
    if matches!(lot.number, 4 | 5 | 12 | 13) {
        place.fence(
            piece,
            lot.state,
            [HALF, DEEP - PANEL * real(count)],
            RIGHT,
            count,
        );
        place.along(GROWS, 3, [[HALF - 0.1, 7.0], [HALF - 0.1, DEEP]]);
    }
    if lot.number != 12 {
        place.fence(piece, lot.state, [HALF, DEEP], BACK, 7);
        place.along(
            GATHERS,
            2,
            [[HALF - 1.0, DEEP - 0.35], [1.0 - HALF, DEEP - 0.35]],
        );
        place.along(GROWS, 4, [[HALF, DEEP - 0.1], [-HALF, DEEP - 0.1]]);
    }
    // A fence of pickets along the walk, where somebody cared for how it looks.
    if matches!(lot.number, 4 | 6 | 7 | 8 | 10) {
        for from in [-HALF, HALF - 3.0 * PANEL] {
            place.fence("fence_picket_2", lot.state, [from, 0.25], 0.0, 3);
        }
        place.along(GROWS, 5, [[-HALF, 0.42], [HALF, 0.42]]);
    }
}

/// What the people of each lot had, and what became of it.
#[rustfmt::skip]
const fn things_of(lot: u8) -> &'static [Thing] {
    match lot {
        1 => &[
            ("mailbox", Worn, [2.4, -2.3], 0.0), ("bin", Worn, [4.9, 13.6], 1.2), ("shed", Worn, [-6.6, 26.2], 0.1),
            ("barrel", Worn, [-4.6, 25.2], 0.4), ("ladder", Worn, [-3.4, 27.6], 1.4), ("tyre", Broken, [-8.1, 24.0], 0.2),
            ("crate", Worn, [-4.4, 27.0], 0.5), ("lawn_chair", Broken, [3.0, 22.0], 2.2), ("bucket", Broken, [-3.4, 24.6], 2.0),
            ("sofa", Broken, [6.6, 24.6], 0.6),
        ],
        2 => &[
            ("bin", Broken, [-4.6, 12.8], 0.9), ("line_washing", Broken, [-1.0, 22.6], 0.25), ("car_pickup", Worn, [6.6, 10.0], 0.06),
            ("mark_oil", Broken, [6.5, 8.6], 0.2), ("tyre", Worn, [5.2, 14.4], 0.0), ("can_fuel", Worn, [4.8, 13.0], 0.8),
            ("lawn_chair", Worn, [-5.0, 21.0], 5.5), ("toy_wagon", Worn, [-5.6, 3.6], 1.1), ("ball", Worn, [-6.7, 2.7], 0.0),
            ("suitcase", Broken, [2.3, 2.2], 0.6),
        ],
        4 => &[
            ("mailbox", Worn, [2.4, -2.3], 0.0), ("doghouse", Worn, [6.8, 25.4], 0.5), ("bin", Worn, [4.5, 14.8], 0.4),
            ("bucket", Worn, [5.0, 25.0], 0.4), ("lawn_chair", Worn, [-5.7, 3.4], 0.35), ("lawn_chair", Worn, [-7.3, 3.9], -0.3),
            ("tricycle", Broken, [4.6, 2.6], 0.9), ("ball", Worn, [5.8, 1.7], 0.0), ("sandbox", Worn, [-5.8, 22.6], 0.1),
        ],
        5 => &[
            ("bin", Worn, [-4.5, 14.2], 0.7), ("crate", Worn, [-5.0, 12.8], 0.3), ("shed", Broken, [6.4, 26.8], -0.1),
            ("barrel", Broken, [4.0, 26.4], 1.9), ("line_washing", Worn, [-6.4, 21.0], -0.12), ("bucket", Broken, [-3.0, 18.6], 1.0),
            ("toy_wagon", Worn, [4.8, 3.2], 2.3), ("boards", Worn, [-5.6, 9.4], 1.5), ("tyre", Worn, [5.3, 16.4], 0.0),
        ],
        6 => &[
            ("mailbox", Broken, [2.4, -2.3], 0.2), ("bin", Broken, [5.0, 15.0], 0.3), ("armchair", Broken, [-6.2, 3.0], 0.5),
            ("television", Broken, [-6.0, 1.3], 2.8), ("barrel", Worn, [-6.4, 21.4], 0.0), ("barrel", Broken, [-5.0, 22.6], 0.7),
            ("swing", Worn, [4.0, 24.6], 0.2), ("crate", Broken, [-7.7, 22.2], 1.0), ("fridge", Broken, [5.6, 20.0], 2.2),
        ],
        7 => &[
            ("line_washing", Worn, [-4.3, 19.4], -0.10), ("bin", Worn, [4.6, 15.0], 0.4), ("crate", Worn, [-2.9, 21.7], 0.6),
            ("bucket", Worn, [0.4, 21.6], 0.9), ("doghouse", Worn, [7.4, 27.0], 0.6), ("tyre", Worn, [-4.0, 27.4], 0.0),
            ("ladder", Worn, [6.6, 20.6], 1.5), ("lawn_chair", Worn, [2.8, 25.0], 2.5), ("barrel", Worn, [4.6, 28.8], 0.3),
        ],
        8 => &[
            ("swing", Worn, [-4.4, 23.6], 0.3), ("ball", Worn, [-1.6, 21.2], 0.0), ("bin", Worn, [-4.6, 14.4], 0.6),
            ("lawn_chair", Worn, [5.0, 20.0], 2.7), ("table", Worn, [6.5, 21.6], 0.4), ("chair", Broken, [7.6, 20.2], 1.7),
            ("seesaw", Worn, [2.8, 26.8], 1.0), ("suitcase", Worn, [1.6, 2.6], 0.3),
        ],
        9 => &[
            ("heap_house", Ruined, [6.0, 11.0], 0.4), ("heap_boards", Ruined, [-6.2, 12.0], 1.2), ("sofa", Broken, [-5.4, 3.0], 0.5),
            ("mattress", Broken, [5.0, 3.0], 0.8), ("heap_house", Broken, [1.6, 19.0], 2.1), ("stove", Broken, [-3.0, 19.4], 1.8),
            ("barrel", Ruined, [7.6, 21.0], 0.0), ("bath", Broken, [-7.0, 20.0], 0.5),
        ],
        10 => &[
            ("fridge", Broken, [5.4, 9.0], 0.9), ("line_washing", Broken, [-5.0, 22.6], 0.3), ("mattress", Broken, [-6.4, 4.0], 0.2),
            ("heap_boards", Broken, [6.6, 14.0], 0.9), ("bed", Broken, [-6.6, 12.6], 1.4), ("chest", Broken, [-6.4, 9.6], 1.7),
            ("tyre", Broken, [6.8, 24.0], 0.5), ("barrel", Ruined, [5.4, 23.0], 0.0), ("crate", Broken, [4.0, 24.2], 2.0), ("bin", Broken, [5.0, 17.2], 2.4),
        ],
        11 => &[
            ("bath", Broken, [6.2, 9.0], 1.5), ("sink", Broken, [5.2, 11.6], 0.7), ("heap_boards", Ruined, [6.2, 14.6], 0.2),
            ("heap_house", Broken, [-6.0, 9.6], 1.5), ("car_finned", Worn, [-6.2, 22.6], 2.7), ("mark_oil", Worn, [-6.0, 21.0], 0.0),
            ("chair", Broken, [4.6, 3.0], 1.9), ("table", Broken, [6.0, 2.6], 0.5), ("shelves", Broken, [4.4, 19.2], 1.3),
        ],
        12 => &[
            // Somebody takes the house apart and sorts what is left of it.
            ("heap_brick", Ruined, [5.6, 8.6], 0.6), ("heap_brick", Broken, [6.7, 11.4], 2.0), ("heap_boards", Ruined, [-6.0, 9.0], 1.4),
            ("heap_boards", Broken, [-6.4, 12.6], 1.7), ("heap_house", Broken, [0.4, 13.0], 0.8), ("bath", Broken, [-1.9, 9.2], 0.4),
            ("stove", Broken, [1.7, 9.0], 2.6), ("toy_wagon", Worn, [-4.0, 5.2], 1.8), ("bricks", Broken, [-3.6, 6.6], 0.3),
            ("ladder", Worn, [3.4, 18.4], 0.4), ("crate", Worn, [4.7, 5.6], 0.4), ("bed", Broken, [-1.6, 19.2], 1.0),
        ],
        13 => &[
            ("heap_house", Ruined, [6.4, 10.6], 1.3), ("heap_house", Broken, [-6.4, 14.6], 0.3), ("heap_boards", Ruined, [2.4, 21.2], 0.5),
            ("fridge", Broken, [-5.8, 7.6], 1.9), ("shelves", Broken, [-3.0, 20.6], 0.4), ("bin", Broken, [5.4, 4.4], 1.1),
            ("television", Broken, [-5.8, 3.2], 0.6), ("mailbox", Broken, [2.4, -2.3], -0.3),
        ],
        14 => &[
            // The people packed, and left most of it.
            ("suitcase", Worn, [2.4, 3.0], 0.3), ("suitcase", Broken, [3.6, 2.3], 1.6), ("suitcase", Worn, [2.9, 1.8], 2.2),
            ("radio", Worn, [1.7, 2.1], 0.5), ("chair", Worn, [4.8, 3.2], 2.6), ("mattress", Broken, [-5.6, 9.0], 1.3),
            ("heap_boards", Broken, [6.0, 13.0], 1.0), ("shed", Broken, [-6.2, 26.0], 0.15), ("barrel", Ruined, [-3.6, 25.6], 0.0),
            ("lamp_floor", Broken, [5.7, 1.7], 0.9), ("line_washing", Broken, [0.6, 22.4], 0.1),
        ],
        15 => &[
            ("mark_ash", Ruined, [-1.5, 17.4], 0.2), ("mark_ash", Ruined, [5.2, 10.0], 1.4), ("mark_ash", Ruined, [-5.0, 12.4], 2.0),
            ("heap_house", Ruined, [6.0, 8.0], 2.4), ("heap_brick", Ruined, [-5.8, 13.0], 0.3), ("heap_house", Broken, [1.6, 18.6], 0.9),
            ("bath", Broken, [-5.8, 7.4], 0.9), ("bed", Broken, [5.0, 15.4], 0.7), ("barrel", Ruined, [-7.4, 18.0], 0.0),
        ],
        _ => &[],
    }
}

/// The playground of lot 3: what children left, and a bench from which one looked after them.
#[rustfmt::skip]
fn playground(place: &mut Place) {
    place.all(&[
        ("swing", Worn, [-4.4, 9.0], 0.12), ("swing", Worn, [-4.0, 14.2], 0.1), ("seesaw", Worn, [3.6, 8.4], 0.5), ("seesaw", Worn, [5.6, 9.8], 0.75),
        ("sandbox", Worn, [3.6, 14.6], 0.05), ("tricycle", Broken, [1.0, 12.6], 2.0), ("ball", Worn, [6.8, 15.2], 0.0), ("bucket", Worn, [3.2, 13.0], 0.4),
        ("bench", Worn, [0.6, 15.4], PI), ("bench", Broken, [7.4, 6.4], 1.3), ("bin", Broken, [2.2, 17.0], 0.8), ("toy_wagon", Worn, [-1.4, 7.4], 0.7),
        ("tyre", Worn, [-7.4, 12.2], 0.0), ("drift_flat", Broken, [2.6, 11.4], 0.3), ("drift_round", Broken, [4.9, 14.8], 0.4),
    ]);
    place.fence("fence_link_2", Worn, [-HALF, 22.0], LEFT, 8);
    place.fence("fence_link_2", Worn, [HALF, 22.0], BACK, 7);
    place.fence("fence_link_2", Worn, [-HALF, 0.3], 0.0, 3);
    place.fence("fence_link_2", Worn, [HALF - 3.0 * PANEL, 0.3], 0.0, 3);
    let yard = [0.5 - HALF, HALF - 0.5, 0.8, 21.4];
    place.along(GROWS, 8, [[HALF, 21.85], [-HALF, 21.85]]);
    place.along(GATHERS, 3, [[HALF, 21.6], [-HALF, 21.6]]);
    place.along(GROWS, 7, [[-HALF, 0.5], [HALF, 0.5]]);
    place.strew(GROWS, 12, yard, 0.4);
    place.strew(LIES, 7, yard, 0.4);
    place.strew(BUSHES, 5, [0.5 - HALF, HALF - 0.5, 22.6, DEEP], 0.8);
}

/// The empty lot: somebody slept here beside a burnt van, with a fire between crates.
#[rustfmt::skip]
fn camp(place: &mut Place) {
    place.all(&[
        ("mark_ash", Ruined, [-3.4, 9.2], 0.4), ("barrel", Ruined, [-3.3, 9.0], 0.0), ("crate", Worn, [-4.7, 8.2], 0.5), ("tyre", Broken, [-2.0, 10.3], 0.0),
        ("chair", Worn, [-4.6, 10.4], 3.9), ("mattress", Broken, [-6.7, 9.4], 0.2), ("tin", Worn, [-3.9, 8.0], 0.0), ("bottle", Worn, [-4.5, 9.4], 0.0),
        ("pot", Worn, [-2.7, 8.1], 0.6), ("heap_boards", Broken, [5.6, 6.0], 0.7), ("can_fuel", Worn, [-1.2, 8.7], 0.4), ("barrel", Broken, [2.0, 21.0], 0.9),
        ("tyre", Worn, [3.0, 19.6], 0.0), ("tyre", Broken, [1.2, 19.0], 0.8), ("fridge", Broken, [6.6, 23.0], 1.4), ("heap_brick", Broken, [-6.6, 20.6], 1.1),
        ("bath", Broken, [4.4, 24.2], 2.5),
    ]);
    let yard = [0.4 - HALF, HALF - 0.4, 0.4, DEEP - 0.4];
    place.strew(BUSHES, 7, yard, 0.9);
    place.strew(GROWS, 14, yard, 0.4);
    place.strew(LIES, 10, yard, 0.4);
    place.strew(FELL, 4, yard, 0.6);
    place.strew(&[("tumbleweed", Worn)], 3, yard, 0.6);
    place.strew(GATHERS, 3, [-6.0, -1.0, 6.5, 12.0], 0.3);
}

/// Behind and beside the filling station: what its people repaired, and what they gave up.
#[rustfmt::skip]
fn station(place: &mut Place) {
    // The building with its canopy.
    place.taken.push([-6.6, 9.4, 9.0, 26.4]);
    place.all(&[
        ("car_finned", Worn, [13.4, 21.6], 0.3), ("car_sedan", Ruined, [14.6, 28.6], 1.9), ("tyre", Broken, [10.4, 19.2], 0.1), ("tyre", Broken, [10.6, 20.4], 0.9),
        ("tyre", Worn, [11.4, 18.6], 0.0), ("barrel", Worn, [10.3, 22.4], 0.2), ("barrel", Broken, [10.9, 23.7], 0.5), ("barrel", Worn, [10.1, 24.6], 0.9),
        ("barrel", Ruined, [-8.0, 24.4], 0.0), ("crate", Worn, [-7.6, 21.6], 0.4), ("crate", Broken, [-7.8, 22.8], 1.2), ("bin", Broken, [-7.4, 18.8], 0.7),
        ("can_fuel", Worn, [-6.9, 20.2], 0.3), ("heap_boards", Broken, [-4.0, 28.6], 0.4), ("ladder", Worn, [2.4, 27.2], 1.5), ("fridge", Broken, [-10.0, 27.6], 0.4),
    ]);
    // What dripped out of the cars at the pumps, and sand on the concrete.
    for (piece, state, at, yaw) in [
        ("mark_oil", Worn, [-5.6, 12.6], 0.2), ("mark_oil", Broken, [1.9, 11.4], 1.1), ("mark_oil", Worn, [4.0, 13.8], 2.2), ("mark_oil", Broken, [12.4, 19.4], 0.4),
        ("drift_flat", Worn, [-8.4, 9.6], 0.2), ("drift_flat", Broken, [5.8, 8.8], 0.1), ("drift_flat", Worn, [9.8, 13.6], 1.4),
        ("bucket", Worn, [-2.7, 16.9], 0.3), ("litter_1", Broken, [3.1, 17.0], 0.1), ("leaves", Broken, [7.0, 17.1], 0.1), ("paper", Worn, [-0.4, 12.0], 0.8),
        ("tin", Broken, [-1.4, 15.4], 0.3), ("weed_2", Broken, [-4.7, 13.1], 0.0), ("grass_dry", Broken, [0.3, 7.8], 0.0),
    ] {
        place.put(piece, state, at, yaw);
    }
    // Sand against the wall the wind comes to: the end of the building that faces the west.
    for (z, state) in [(17.8, Worn), (20.8, Broken)] {
        place.put("drift_2", state, [8.63, z], place.wind());
    }
    place.along(GROWS, 7, [[9.0, 26.2], [-6.0, 26.2]]);
    place.along(GROWS, 4, [[-6.2, 25.0], [-6.2, 18.0]]);
    let yard = [-14.0, 18.0, 1.0, 38.0];
    place.strew(BUSHES, 7, [-14.0, 18.0, 27.0, 38.0], 1.0);
    place.strew(GROWS, 18, yard, 0.5);
    place.strew(LIES, 10, yard, 0.5);
    place.strew(GATHERS, 3, [9.6, 16.0, 17.5, 30.0], 0.6);
    place.strew(&[("tumbleweed", Worn)], 2, yard, 0.8);
}

/// Behind the diner: bins, crates and what was thrown out of the kitchen.
#[rustfmt::skip]
fn diner(place: &mut Place) {
    let [left, right, back] = [-8.2, 6.4, 12.5];
    place.taken.push([left - 0.4, right + 0.4, 5.6, back + 0.4]);
    place.all(&[
        ("bin", Worn, [-4.6, 14.2], 0.2), ("bin", Broken, [-3.4, 14.6], 0.9), ("bin", Worn, [-5.6, 14.0], 1.4), ("crate", Worn, [-1.8, 14.0], 0.2),
        ("crate", Broken, [-0.6, 14.9], 0.8), ("barrel", Worn, [2.2, 14.0], 0.0), ("stool", Worn, [3.6, 15.4], 0.5), ("fridge", Broken, [6.2, 15.6], 0.6),
        ("stove", Worn, [4.8, 14.3], 3.3), ("mattress", Broken, [-8.6, 15.0], 0.4), ("car_van", Broken, [12.4, 16.4], 0.5), ("mark_oil", Worn, [12.2, 14.8], 0.0),
        ("heap_boards", Broken, [-11.6, 14.6], 0.9), ("bucket", Broken, [0.8, 14.3], 0.7),
    ]);
    for (piece, state, at, yaw) in [
        ("drift_flat", Worn, [-5.4, 4.2], 0.1), ("drift_flat", Broken, [3.2, 3.4], 0.3), ("drift_flat", Worn, [8.0, 5.0], 1.2), ("litter_2", Worn, [-3.9, 6.6], 0.1),
        ("paper", Worn, [1.8, 5.2], 0.4), ("paper", Broken, [-1.7, 3.0], 0.4), ("mark_oil", Worn, [4.4, 2.4], 0.9), ("litter_1", Broken, [-4.4, 15.4], 0.2),
        ("litter_2", Broken, [-1.4, 16.0], 1.2), ("shards", Broken, [2.8, 6.5], 0.0), ("bottle", Worn, [-6.4, 6.4], 0.0), ("tin", Worn, [-2.4, 13.6], 0.0),
    ] {
        place.put(piece, state, at, yaw);
    }
    // Sand against the wall the wind comes to.
    place.put("drift_2", Worn, [right, 8.8], place.wind());
    place.along(GROWS, 6, [[right, back + 0.15], [left, back + 0.15]]);
    let yard = [-15.0, 17.0, 1.0, 38.0];
    place.strew(BUSHES, 8, [-15.0, 17.0, 18.0, 38.0], 1.0);
    place.strew(GROWS, 18, yard, 0.5);
    place.strew(LIES, 10, yard, 0.5);
    place.strew(&[("tumbleweed", Worn)], 2, yard, 0.8);
}

/// Dead trees, with their leaves around them.
fn trees(map: &Map, town: &mut Town) {
    let kinds = [
        ("tree_dead_1", Worn),
        ("tree_dead_2", Worn),
        ("tree_dead_1", Broken),
        ("tree_dead_2", Broken),
        ("tree_dead_1", Ruined),
    ];
    // The state of the town goes from its south to its north.
    for (n, at) in map.spots(Spot::Tree).into_iter().enumerate() {
        let north = at.at[2] < -120.0;
        let (piece, state) = kinds[if north { 2 + n % 3 } else { n % 3 }];
        let mut place = Place::new(
            map,
            town,
            at,
            Space::Open,
            500 + u32::try_from(n).unwrap_or(0),
        );
        let name = Name::new("things", piece, state);
        let ground = map.height(at.at[0], at.at[2]);
        let scale = place.dice.between(0.88, 1.25);
        let turn = [0.0, at.yaw, 0.0];
        place.town.put_free(
            &name,
            [at.at[0], ground - 0.02, at.at[2]],
            turn,
            scale,
            Space::Open,
        );
        place.taken.push([-0.4, 0.4, -0.4, 0.4]);
        place.put("leaves", Worn, [0.5, 0.4], 0.8);
        place.strew(GROWS, 3, [-0.9, 0.9, -0.9, 0.9], 0.1);
        place.strew(
            &[("leaves", Worn), ("leaves", Broken)],
            1,
            [-1.6, 1.6, -1.6, 1.6],
            0.4,
        );
    }
}

/// What lies in the gutters of Alder Street and Second Street, and on the county road.
fn streets(map: &Map, town: &mut Town) {
    const GUTTER: Kinds = &[
        ("litter_1", Worn),
        ("leaves", Broken),
        ("litter_2", Broken),
        ("paper", Worn),
        ("leaves", Broken),
        ("tin", Broken),
        ("weed_2", Broken),
        ("litter_2", Worn),
        ("paper", Broken),
        ("leaves", Worn),
        ("stones", Worn),
        ("bottle", Worn),
    ];
    const VERGE: Kinds = &[
        ("weed_1", Worn),
        ("weed_2", Worn),
        ("weed_1", Broken),
        ("weed_2", Broken),
        ("grass_dry", Broken),
        ("weed_2", Broken),
        ("leaves", Worn),
        ("stones", Broken),
    ];
    let crosses = |at: [f32; 2]| {
        at[0].abs() < 9.0 && (at[1].abs() < 8.0 || (at[1] - super::SECOND).abs() < 9.0)
    };
    for street in map.streets() {
        let [from, to] = [street.line[0], street.line[1]];
        let long = ((to[0] - from[0]).powi(2) + (to[1] - from[1]).powi(2)).sqrt();
        let way = [0, 1].map(|n| (to[n] - from[n]) / long);
        let mut place = Place::new(
            map,
            town,
            Frame::default(),
            Space::Open,
            600 + u32::from(street.county)
                + if street.name.starts_with("Second") {
                    7
                } else {
                    0
                },
        );
        // From the middle of the road to the gutter, or to the gravel beside the county road.
        let (side, apart, kinds) = if street.county {
            (5.6, 17.0, LIES)
        } else {
            (5.05, 12.0, GUTTER)
        };
        let mut along = 6.0;
        let mut sign = 1.0;
        while along < long - 6.0 {
            let out = sign * (side + place.dice.about(0.25));
            let at = [
                from[0] + way[0] * along - way[1] * out,
                from[1] + way[1] * along + way[0] * out,
            ];
            if !crosses(at) {
                let (piece, state) = kinds[place.dice.one_of(kinds.len())];
                let yaw = if way[0].abs() > 0.5 { 0.0 } else { FRAC_PI_2 };
                let yaw = yaw + place.dice.about(0.2);
                place.put(piece, state, at, yaw);
            }
            along += apart * place.dice.between(0.35, 0.75);
            sign = -sign;
        }
        if street.county {
            continue;
        }
        // The strip between the kerb and the walk is where most of it grows.
        let mut along = 3.0;
        while along < long - 3.0 {
            let side = if place.dice.is(0.5) { 1.0 } else { -1.0 };
            let out = side * place.dice.between(5.75, 6.9);
            let at = [
                from[0] + way[0] * along - way[1] * out,
                from[1] + way[1] * along + way[0] * out,
            ];
            if !crosses(at) {
                let (piece, state) = VERGE[place.dice.one_of(VERGE.len())];
                let yaw = place.dice.between(0.0, TAU);
                place.put(piece, state, at, yaw);
            }
            along += place.dice.between(0.5, 1.7);
        }
    }
    // The wind leaves it at the corners of the crossing, more in the north, where nobody sweeps.
    let mut place = Place::new(map, town, Frame::default(), Space::Open, 660);
    for (count, x, z) in [
        (16, -1.0, -1.0),
        (8, 1.0, -1.0),
        (5, -1.0, 1.0),
        (5, 1.0, 1.0),
    ] {
        let field = |near: f32, far: f32, sign: f32, middle: f32| {
            let [a, b] = [middle + sign * near, middle + sign * far];
            [a.min(b), a.max(b)]
        };
        let [left, right] = field(9.0, 14.0, x, 0.0);
        let [front, back] = field(9.0, 22.0, z, super::SECOND);
        place.strew(LIES, count, [left, right, front, back], 0.3);
    }
}

/// Bushes, grass and what the wind rolls, beside the county road and around the town.
fn desert(map: &Map, town: &mut Town) {
    let mut place = Place::new(map, town, Frame::default(), Space::Open, 700);
    // The road, and what stands at it.
    place.taken.push([-250.0, 250.0, -6.0, 6.0]);
    place.taken.push([-54.0, 74.0, -52.0, -6.0]);
    place.taken.push([-9.0, 9.0, -230.0, 0.0]);
    let south = [-90.0, 110.0, 7.5, 34.0];
    place.strew(BUSHES, 34, south, 2.2);
    place.strew(GROWS, 26, [-60.0, 70.0, 7.0, 20.0], 0.8);
    place.strew(
        &[("stones", Worn), ("stones", Broken)],
        10,
        [-60.0, 70.0, 7.0, 22.0],
        0.8,
    );
    place.strew(&[("tumbleweed", Worn)], 5, [-70.0, 80.0, 7.0, 24.0], 1.5);
    for field in [
        [-120.0, -56.0, -50.0, -8.0],
        [76.0, 140.0, -50.0, -8.0],
        [-60.0, -40.0, -210.0, -56.0],
        [41.0, 62.0, -210.0, -56.0],
    ] {
        place.strew(BUSHES, 14, field, 2.0);
        place.strew(GROWS, 7, field, 1.0);
    }
    place.strew(BUSHES, 12, [-28.0, 28.0, -262.0, -224.0], 1.6);
    place.strew(GROWS, 14, [-28.0, 28.0, -262.0, -224.0], 0.8);
}

/// Furniture in the rooms that the houses have, and what somebody left on the counter of the diner.
fn rooms(map: &Map, town: &mut Town) {
    for (name, lot, things) in [
        ("house-5", 5, FIVE),
        ("house-10", 10, TEN),
        ("house-14", 14, FOURTEEN),
    ] {
        if !town.has_room(name) || map.lot(lot).is_none() {
            continue;
        }
        let space = town.in_room(name);
        let mut place = Place::new(map, town, Frame::default(), space, 800 + u32::from(lot));
        for (piece, state, [x, y, z], yaw) in things {
            place.put_up(piece, *state, [*x, *y, *z], *yaw);
        }
    }
    if town.has_room("diner") {
        let space = town.in_room("diner");
        let mut place = Place::new(map, town, Frame::default(), space, 820);
        for (piece, state, [x, y, z], yaw) in COUNTER {
            place.put_up(piece, *state, [*x, *y, *z], *yaw);
        }
    }
}

/// A thing in a room: how far to the right, how high and how far to the back.
type Inside = (&'static str, State, [f32; 3], f32);

/// Against the wall to the street, whose inside looks to the back.
const STREET: f32 = PI;

/// The house of plan A at the corner: the front room, the kitchen at the left behind it, and the bedroom.
#[rustfmt::skip]
const FIVE: &[Inside] = &[
    ("sofa", Worn, [6.05, 0.0, 0.62], STREET), ("rug", Worn, [4.6, 0.004, 2.5], 0.12), ("armchair", Broken, [6.3, 0.0, 2.35], 1.1), ("lamp_floor", Worn, [6.98, 0.0, 1.55], 0.4),
    ("table", Worn, [4.35, 0.0, 2.3], 0.15), ("television", Worn, [0.5, 0.0, 2.6], RIGHT), ("shelves", Worn, [0.32, 0.0, 1.25], RIGHT), ("radio", Worn, [4.65, 0.758, 2.28], 0.5),
    ("cup", Worn, [4.05, 0.758, 2.15], 0.0), ("plate", Worn, [3.95, 0.758, 2.42], 0.0), ("books", Broken, [3.1, 0.0, 3.5], 0.7), ("frame_picture", Worn, [2.95, 1.5, 4.795], 0.0),
    ("chair", Broken, [3.0, 0.0, 1.9], 2.3), ("suitcase", Worn, [1.9, 0.0, 0.75], 0.4), ("paper", Worn, [2.4, 0.0, 2.6], 0.4), ("paper", Broken, [5.4, 0.0, 3.6], 0.4), ("bottle", Worn, [5.2, 0.0, 1.5], 0.7),
    ("leaves", Broken, [6.2, 0.0, 4.4], 0.1), ("boards", Worn, [2.6, 0.0, 4.2], 0.2), ("tin", Broken, [3.6, 0.0, 0.9], 0.5),
    ("stove", Worn, [0.42, 0.0, 6.2], RIGHT), ("sink", Worn, [0.42, 0.0, 7.55], RIGHT), ("fridge", Worn, [0.45, 0.0, 8.9], RIGHT), ("table", Worn, [2.3, 0.0, 7.6], FRAC_PI_2),
    ("chair", Worn, [2.35, 0.0, 6.6], 2.9), ("chair", Worn, [2.95, 0.0, 8.1], 1.2), ("kettle", Worn, [0.35, 0.93, 6.05], 0.8), ("pot", Worn, [0.5, 0.93, 6.4], 0.2), ("plate", Broken, [1.6, 0.0, 6.9], 0.0),
    ("cup", Worn, [2.3, 0.758, 7.3], 0.6), ("plate", Worn, [2.4, 0.758, 7.8], 0.0), ("litter_2", Worn, [1.8, 0.0, 9.2], 0.1),
    ("bed", Worn, [5.4, 0.0, 8.55], 0.0), ("chest", Worn, [6.95, 0.0, 6.4], LEFT), ("rug", Worn, [4.9, 0.004, 6.6], 0.3), ("lamp_floor", Broken, [4.1, 0.0, 9.2], 0.4),
    ("suitcase", Broken, [4.6, 0.0, 6.4], 1.9), ("books", Worn, [6.9, 0.86, 6.3], LEFT), ("paper", Worn, [5.9, 0.0, 6.3], 0.9),
];

/// The house of plan B in the north. Somebody has searched it.
#[rustfmt::skip]
const TEN: &[Inside] = &[
    ("sofa", Broken, [2.4, 0.0, 0.62], STREET), ("armchair", Broken, [6.6, 0.0, 1.2], 2.2), ("television", Broken, [7.6, 0.0, 3.2], LEFT), ("shelves", Broken, [4.7, 0.0, 4.62], 0.0),
    ("table", Broken, [5.4, 0.0, 2.7], 0.7), ("chair", Broken, [3.4, 0.0, 3.2], 1.5), ("lamp_floor", Broken, [1.0, 0.0, 2.6], 2.0), ("heap_house", Broken, [1.7, 0.0, 3.6], 0.4),
    ("boards", Broken, [6.3, 0.0, 3.9], 0.3), ("litter_1", Broken, [4.2, 0.0, 1.3], 0.2), ("leaves", Worn, [3.7, 0.0, 2.2], 0.2), ("books", Broken, [5.4, 0.0, 4.1], 0.8), ("drift_round", Broken, [4.1, 0.0, 0.9], 1.4),
    ("stove", Broken, [8.1, 0.0, 6.6], LEFT), ("sink", Broken, [8.1, 0.0, 8.0], LEFT), ("fridge", Broken, [7.0, 0.0, 10.6], 0.7), ("table", Worn, [6.3, 0.0, 9.0], 0.3), ("chair", Broken, [6.2, 0.0, 7.6], 2.5),
    ("plate", Broken, [7.0, 0.0, 7.6], 0.0), ("pot", Worn, [6.6, 0.0, 6.4], 0.0), ("tin", Broken, [7.4, 0.0, 9.0], 0.4), ("tin", Worn, [7.2, 0.0, 8.6], 0.0),
    ("bed", Broken, [1.3, 0.0, 10.6], 0.0), ("mattress", Broken, [3.2, 0.0, 9.4], 1.3), ("chest", Broken, [0.45, 0.0, 7.4], RIGHT), ("suitcase", Broken, [2.6, 0.0, 6.6], 3.6), ("shards", Broken, [1.4, 0.0, 8.6], 0.0),
];

/// The house whose people packed.
#[rustfmt::skip]
const FOURTEEN: &[Inside] = &[
    ("sofa", Broken, [3.8, 0.0, 4.2], 0.0), ("television", Broken, [6.4, 0.0, 0.8], 2.6), ("chair", Broken, [5.0, 0.0, 2.2], 0.4), ("rug", Worn, [4.2, 0.004, 2.4], 0.3), ("heap_house", Broken, [1.5, 0.0, 1.9], 1.2),
    ("shelves", Broken, [0.35, 0.0, 3.6], RIGHT), ("books", Broken, [1.2, 0.0, 3.6], 0.4), ("suitcase", Worn, [2.9, 0.0, 1.2], 0.9), ("litter_2", Broken, [5.6, 0.0, 3.2], 0.3), ("frame_picture", Broken, [1.1, 0.0, 4.71], 0.0),
    ("stove", Broken, [0.45, 0.0, 6.4], RIGHT), ("sink", Broken, [0.45, 0.0, 7.8], RIGHT), ("table", Broken, [2.2, 0.0, 7.4], 0.4), ("chair", Broken, [2.6, 0.0, 6.2], 1.9), ("plate", Broken, [1.7, 0.0, 8.6], 0.0), ("bucket", Broken, [1.4, 0.0, 9.0], 1.0),
    ("bed", Broken, [5.5, 0.0, 8.5], 0.0), ("chest", Broken, [6.9, 0.0, 6.2], LEFT), ("mattress", Broken, [4.7, 0.0, 6.6], 0.5), ("boards", Ruined, [6.1, 0.0, 7.2], 0.8), ("leaves", Broken, [4.4, 0.0, 9.3], 0.0),
];

/// What stands on the counter of the diner, 42 inches high, and lies on its floor.
#[rustfmt::skip]
const COUNTER: &[Inside] = &[
    ("cup", Worn, [3.4, 1.07, 2.78], 0.5), ("plate", Worn, [3.7, 1.07, 2.8], 0.0), ("cup", Worn, [6.3, 1.07, 2.75], 2.0), ("plate", Broken, [8.9, 0.0, 1.9], 0.0), ("tin", Broken, [9.6, 0.0, 1.7], 0.4), ("bottle", Worn, [7.6, 0.0, 1.8], 1.2),
    ("litter_1", Worn, [10.6, 0.0, 1.9], 0.1), ("paper", Worn, [4.9, 0.0, 1.8], 0.4), ("kettle", Worn, [9.0, 1.07, 2.82], 0.5),
];
