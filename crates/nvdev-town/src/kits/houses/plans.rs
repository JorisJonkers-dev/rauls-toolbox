// SPDX-License-Identifier: GPL-3.0-only

//! The three plans and the houses of the lots. A house is a list of pieces in places. Its origin is the corner of its front
//! on the ground where X is smallest, when the front looks to the north: X goes along the front and Z to the back.
//!
//! - Plan A: 6 by 8 modules, one storey, a gable to the street and a porch over four modules of the front.
//! - Plan B: 7 by 10 modules, one storey, a low roof and a porch along the whole front.
//! - Plan C: 6 by 8 modules, two storeys, and a small porch before the door.

use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_2, PI};

use super::openings::{Glass, HINGE};
use super::timber::Dice;
use super::{FLOOR, Pitch, Spec, What, porch, roof};
use crate::kit::{Frame, Holds, Lot, MODULE, Map, STOREY, Space, State, Town, turned};

use Glass::{Boarded, Cracked, Out, Whole};
use State::{Broken, Kept, Ruined, Worn};

/// A house in its place.
#[derive(Debug, Clone)]
pub(super) struct House {
    /// The number of its lot.
    pub(super) lot: u8,
    /// Where its origin is, and where its front looks.
    pub(super) at: Frame,
    /// Its pieces, each measured from its origin.
    pub(super) parts: Vec<(Spec, Frame)>,
    /// How many modules it is wide and deep, and its storeys.
    #[cfg(test)]
    pub(super) size: [u8; 2],
    #[cfg(test)]
    pub(super) storeys: u8,
    /// The pieces of its inside in a room of their own, for a house that can be entered. The last one is the door out.
    pub(super) room: Vec<(Spec, Frame)>,
}

impl House {
    /// Puts its pieces into the town. The lots are level, so its height counts from 0.
    pub(super) fn put(&self, town: &mut Town) {
        let mut way_in = None;
        for (spec, at) in &self.parts {
            let at = self.at.on(*at);
            let turn = [0.0, at.yaw, 0.0];
            let placed = town.put_free(&spec.name(), at.at, turn, 1.0, Space::Open);
            if spec.what == (What::Leaf { opens: true }) {
                way_in = Some(placed);
            }
        }
        let name = match self.lot {
            5 => "house-5",
            10 => "house-10",
            _ => "house-14",
        };
        if self.room.is_empty() {
            return;
        }
        let room = town.room(name);
        let mut way_out = None;
        for (spec, at) in &self.room {
            way_out = Some(town.put(&spec.name(), *at, room));
        }
        if let (Some(way_in), Some(way_out)) = (way_in, way_out) {
            town.leads(way_in, way_out);
        }
    }
}

/// How far the front of a house stands behind that of its lot.
const BACK: f32 = 5.0 * MODULE;

/// The porch of a plan: the modules of the front it covers, from the corner where X is smallest, and how deep it
/// stands before the wall. Every plan has a porch.
pub fn porch_of(plan: char) -> (u8, u8, f32) {
    let (from, to) = match plan {
        'A' => (2, 6),
        'B' => (0, 7),
        _ => (2, 4),
    };
    (from, to, porch::DEEP)
}

/// What fills one or two modules of a wall, in the direction of X on the front.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Bay {
    Wall(u8),
    /// A window, and what hangs on it.
    Window(Glass, Option<What>),
    Door,
}

use Bay::{Door, Wall, Window};

impl Bay {
    pub(super) const fn modules(self) -> u8 {
        match self {
            Wall(modules) => modules,
            Window(..) => 2,
            Door => 1,
        }
    }
}

/// The bays of a side, storey by storey.
pub(super) type Bays = &'static [&'static [Bay]];

/// How a house differs from the others with its plan.
#[derive(Debug, Clone, Copy)]
pub(super) struct Look {
    paint: u8,
    pub(super) state: State,
    /// The states of the front, the right side, the back and the left side.
    sides: [State; 4],
    /// Their bays, in the same order.
    pub(super) bays: [Bays; 4],
}

/// A house while it is built.
pub(super) struct Builder {
    pub(super) look: Look,
    pub(super) width: u8,
    pub(super) depth: u8,
    pitch: Pitch,
    /// The side with the chimney, and how many modules along it that is.
    pub(super) chimney: Option<(usize, f32)>,
    dice: Dice,
    pub(super) parts: Vec<(Spec, Frame)>,
    /// How many of each piece there are already.
    count: BTreeMap<(What, State), u8>,
}

/// How many pieces of one kind differ.
const VARIANTS: u8 = 3;

impl Builder {
    /// The same house without a piece yet, for its inside.
    pub(super) fn empty(&self) -> Self {
        Self {
            dice: self.dice.clone(),
            parts: Vec::new(),
            count: BTreeMap::new(),
            ..*self
        }
    }

    fn storeys(&self) -> u8 {
        u8::try_from(self.look.bays[0].len()).unwrap_or(1)
    }

    pub(super) const fn state(&self, side: usize) -> State {
        self.look.sides[side]
    }

    /// Adds a piece. The next one of its kind is another one, so that nobody sees the same boards twice in a row.
    pub(super) fn add(&mut self, what: What, state: State, at: Frame) {
        let count = self.count.entry((what, state)).or_insert(0);
        let variant = 1 + *count % VARIANTS;
        *count += 1;
        let paint = self.look.paint;
        let spec = Spec {
            what,
            paint,
            state,
            variant,
            above: what.is_wall() && at.at[1] > FLOOR + 1.0,
        };
        self.parts.push((spec, at));
    }

    /// The frame of the front, the right side, the back or the left side, so many modules along it.
    pub(super) fn side(&self, side: usize, along: f32, high: f32) -> Frame {
        let [w, d] = [self.width, self.depth].map(|n| f32::from(n) * MODULE);
        let (corner, yaw) = [
            ([0.0, 0.0], 0.0),
            ([w, 0.0], -FRAC_PI_2),
            ([w, d], PI),
            ([0.0, d], FRAC_PI_2),
        ][side];
        let [x, _, z] = turned([along * MODULE, 0.0, 0.0], yaw);
        Frame::at(corner[0] + x, high, corner[1] + z).yaw(yaw)
    }

    /// How many modules a side is long.
    const fn long(&self, side: usize) -> u8 {
        if side.is_multiple_of(2) {
            self.width
        } else {
            self.depth
        }
    }

    /// The walls of every storey with what hangs on them, the corners and the footing.
    fn walls(&mut self) {
        for side in 0..4 {
            let state = self.state(side);
            for (storey, bays) in (0_u8..).zip(self.look.bays[side]) {
                let high = FLOOR + STOREY * f32::from(storey);
                let mut along = 0_u8;
                for bay in *bays {
                    let at = self.side(side, f32::from(along), high);
                    match *bay {
                        Wall(modules) => self.add(What::Wall(modules), state, at),
                        Window(glass, extra) => {
                            self.add(What::Window(glass), state, at);
                            if let Some(extra) = extra {
                                self.add(extra, state, at);
                            }
                        }
                        Door => self.add(What::Doorway, state, at),
                    }
                    along += bay.modules();
                }
                if storey > 0 {
                    for n in (0..self.long(side)).step_by(2) {
                        let at = self.side(side, f32::from(n), high);
                        self.add(What::Belt, state, at);
                    }
                }
            }
            let high = self.storeys();
            let at = self.side(side, 0.0, FLOOR);
            self.add(What::Corner(high), state, at);
        }
        self.footing();
    }

    fn footing(&mut self) {
        for side in 0..4 {
            let state = self.state(side);
            let mut along = 0;
            while along < self.long(side) {
                let modules = (self.long(side) - along).min(2);
                let vent = modules == 2 && (along / 2) % 2 == u8::from(side % 2 == 0);
                let at = self.side(side, f32::from(along), 0.0);
                self.add(What::Foundation { modules, vent }, state, at);
                along += modules;
            }
            let at = self.side(side, 0.0, 0.0);
            self.add(What::FoundationCorner, state, at);
        }
    }

    /// The top of the walls.
    fn top(&self) -> f32 {
        FLOOR + STOREY * f32::from(self.storeys())
    }

    /// The roof, whose gables look to the street and to the yard. `open` says which modules of it have come down.
    fn roof(&mut self, open: impl Fn(usize, u8) -> bool) {
        let (pitch, top) = (self.pitch, self.top());
        let state = self.look.state;
        for side in [1, 3] {
            for n in (0..self.depth).step_by(2) {
                let at = self.side(side, f32::from(n), top);
                if open(side, n) {
                    self.add(What::Rafters(pitch), Ruined, at);
                    continue;
                }
                self.add(What::Roof(pitch), state, at);
                if state < Ruined && !(state == Broken && n % 4 == 0) {
                    self.add(What::Gutter(pitch), state, at);
                }
            }
            let long = f32::from(self.depth);
            for (along, right) in [(0.0, false), (long, true)] {
                let at = self.side(side, along, top);
                self.add(What::RoofEnd(pitch, right), state, at);
            }
        }
        let slope = pitch.slope();
        for n in (0..=self.depth).step_by(2) {
            let last = n == self.depth;
            if open(1, n) || open(3, self.depth.saturating_sub(n + 2)) {
                continue;
            }
            let z = f32::from(n) * MODULE - roof::RAKE;
            let at = Frame::at(slope.run, top + slope.ridge(), z).yaw(-FRAC_PI_2);
            self.add(What::Ridge(pitch, last), state, at);
        }
        for side in [0, 2] {
            let at = self.side(side, 0.0, top);
            self.add(What::Gable(pitch), self.state(side), at);
        }
    }

    /// The porch over some modules of the front, with steps before one of them and a post at every place in `posts`.
    fn porch(&mut self, from: u8, to: u8, steps: f32, posts: &[f32]) {
        let state = self.state(0);
        let front = |along: f32| Frame::at(along * MODULE, 0.0, -porch::DEEP);
        let mut along = from;
        while along < to {
            let modules = (to - along).min(2);
            let ends = [along == from, along + modules == to];
            self.add(
                What::PorchFloor(modules, ends),
                state,
                front(f32::from(along)),
            );
            self.add(What::PorchRoof(modules), state, front(f32::from(along)));
            along += modules;
        }
        self.add(
            What::PorchSide { right: false },
            state,
            front(f32::from(from)),
        );
        self.add(What::PorchSide { right: true }, state, front(f32::from(to)));
        self.add(What::Steps { porch: true }, state, front(steps));
        // The posts at the ends stand on the floor, not beside it.
        let inside = |along: f32| {
            let mut at = front(along);
            let [low, high] = [from, to].map(|n| f32::from(n) * MODULE);
            at.at[0] = at.at[0].clamp(low + 0.075, high - 0.075);
            at
        };
        for post in posts {
            self.add(What::PorchPost, state, inside(*post));
        }
        for pair in posts.windows(2) {
            let halves = ((pair[1] - pair[0]) * 2.0).round();
            let at_steps = (pair[0] - steps).abs() < 0.1;
            let lost = state >= Broken && self.dice.hits(0.35);
            if !at_steps && !lost {
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "a porch has some modules"
                )]
                self.add(What::PorchRail(halves as u8), state, front(pair[0]));
            }
        }
    }

    /// The door of the front, and that of the back with its steps.
    fn doors(&mut self, front: f32, back: f32, opens: bool) {
        for (side, along, opens) in [(0, front, opens), (2, back, false)] {
            let state = self.state(side);
            let hinge = Frame::at(HINGE[0], HINGE[1], HINGE[2]);
            let at = self.side(side, along, FLOOR).on(hinge);
            if state < Ruined {
                self.add(What::Leaf { opens }, state, at);
            }
        }
        let state = self.state(2);
        let at = self.side(2, back, 0.0);
        self.add(What::Steps { porch: false }, state, at);
        // The letters have to be found: on the side of the knob.
        let state = self.state(0);
        let at = self
            .side(0, front + 1.0, FLOOR)
            .on(Frame::at(0.22, 0.0, 0.0));
        self.add(What::Letters, state, at);
    }

    /// Pipes, an antenna, a hose, and what fell down.
    fn rest(&mut self) {
        let (pitch, storeys, top) = (self.pitch, self.storeys(), self.top());
        let state = self.look.state;
        if let Some((side, along)) = self.chimney {
            let at = self.side(side, along, 0.0);
            self.add(What::Chimney(pitch, storeys), state, at);
        }
        let long = f32::from(self.depth);
        for (side, along) in [(3, long - 0.28), (1, long - 0.28)] {
            if state < Ruined {
                let at = self.side(side, along, 0.0);
                self.add(What::Downpipe(pitch, storeys), state, at);
            }
        }
        let slope = pitch.slope();
        if state < Ruined {
            let z = 0.62 * long * MODULE;
            let at = Frame::at(slope.run, top + slope.ridge() - 0.02, z);
            self.add(What::Antenna, state, at);
        }
        let from_wall = 0.9;
        let at = self.side(1, long * 0.7, top + slope.high(from_wall));
        let at = at.on(Frame::at(0.0, 0.0, from_wall));
        self.add(What::Vent, state, at);
        let at = self.side(3, long * 0.5 + 0.2, 0.0);
        self.add(What::Hose, state, at);
        for side in 0..4 {
            let state = self.state(side);
            let often = match state {
                Kept => 0.0,
                Worn => 0.35,
                Broken => 0.75,
                Ruined => 1.0,
            };
            for n in (0..self.long(side) - 1).step_by(3) {
                // On the front there is a porch.
                let free = side != 0 || n < 2;
                if free && self.dice.hits(often) {
                    let at = self.side(side, f32::from(n), 0.0);
                    self.add(What::Fallen, state, at);
                }
            }
        }
    }
}

const SHUTTERS: Option<What> = Some(What::Shutters);
const AWNING: Option<What> = Some(What::Awning);
const COOLER: Option<What> = Some(What::Cooler);
const PLANTER: Option<What> = Some(What::Planter);

/// The houses of the town. Those of the lots 12 and 15 are ruins of their own.
pub(super) fn houses(map: &Map) -> Vec<House> {
    let lots = map.lots().iter();
    lots.filter_map(|lot| match lot.holds {
        Holds::House { plan, open } => Some(house(lot, plan, open)),
        _ => None,
    })
    .collect()
}

fn house(lot: &Lot, plan: char, open: bool) -> House {
    let (width, depth, pitch) = match plan {
        'B' => (7, 10, Pitch::Low),
        _ => (6, 8, Pitch::Steep),
    };
    let mut builder = Builder {
        look: look(lot.number, plan, lot.state),
        width,
        depth,
        pitch,
        chimney: match (plan, lot.number) {
            ('A', _) => Some((1, 3.0)),
            (_, 6) => None,
            _ => Some((3, 5.0)),
        },
        dice: Dice::new("house", u32::from(lot.number)),
        parts: Vec::new(),
        count: BTreeMap::new(),
    };
    // The next house begins with another variant.
    for state in State::ALL {
        for what in [
            What::Wall(1),
            What::Wall(2),
            What::Roof(pitch),
            What::Window(Whole),
        ] {
            builder.count.insert((what, state), lot.number % VARIANTS);
        }
    }
    if lot.number == 12 {
        footing_only(&mut builder);
    } else {
        builder.walls();
        builder.roof(|side, n| match lot.number {
            15 => side == 1 || n > 2,
            9 => side == 3 && n == 2,
            13 => side == 1 && (n == 4 || n == 6),
            _ => false,
        });
        let (porch_from, porch_to, _) = porch_of(plan);
        match plan {
            'A' => {
                builder.porch(porch_from, porch_to, 2.0, &[2.0, 3.0, 4.5, 6.0]);
                builder.doors(2.0, 3.0, open);
                builder.rest();
            }
            'B' => {
                builder.porch(porch_from, porch_to, 3.0, &[0.0, 1.5, 3.0, 4.0, 5.5, 7.0]);
                builder.doors(3.0, 1.0, open);
                builder.rest();
            }
            _ => {
                builder.porch(porch_from, porch_to, 2.5, &[2.0, 2.5, 3.5, 4.0]);
                builder.doors(2.0, 3.0, open);
                builder.rest();
            }
        }
    }
    let room = if open {
        super::rooms::inside(&builder, lot.front.yaw)
    } else {
        Vec::new()
    };
    let half = f32::from(width) * MODULE / 2.0;
    House {
        room,
        lot: lot.number,
        at: lot.front.on(Frame::at(-half, 0.0, BACK)),
        #[cfg(test)]
        storeys: builder.storeys(),
        parts: builder.parts,
        #[cfg(test)]
        size: [width, depth],
    }
}

/// What a house leaves that somebody took apart for its wood: the footing, the steps, the chimney, and boards.
fn footing_only(builder: &mut Builder) {
    builder.footing();
    let steps = Frame::at(2.0 * MODULE, 0.0, 0.0);
    builder.add(What::Steps { porch: false }, Ruined, steps);
    let at = builder.side(1, 3.0, 0.0);
    builder.add(What::Chimney(builder.pitch, 1), Broken, at);
    let places = [
        (0, 3.0),
        (1, 0.0),
        (1, 4.0),
        (2, 1.0),
        (2, 3.0),
        (3, 2.0),
        (3, 5.0),
    ];
    for (side, along) in places {
        // Inside of where the walls were.
        let at = builder.side(side, along, 0.0).on(Frame::at(0.0, 0.0, 1.6));
        builder.add(What::Fallen, Ruined, at);
    }
}

/// Which colour a house has, how far each side has come down, and what is in its walls.
fn look(lot: u8, plan: char, state: State) -> Look {
    let paint = match lot {
        5 | 13 => 0,
        7 | 11 => 1,
        6 | 14 => 2,
        4 | 9 => 3,
        1 => 4,
        15 => 6,
        _ => 5,
    };
    // Rain comes from the west and the sun from the south: no house is equally old on every side.
    let worse = match state {
        Kept => Worn,
        Worn => Broken,
        _ => Ruined,
    };
    let sides = match lot % 4 {
        0 => [state, state, worse, state],
        1 => [state, state, worse, worse],
        2 => [state, worse, state, state],
        _ => [state, worse, worse, state],
    };
    Look {
        paint,
        state,
        sides,
        bays: match (plan, state) {
            ('A', Kept) => A_KEPT,
            ('A', Worn) => A_WORN,
            ('A', _) => A_BROKEN,
            ('B', Kept | Worn) => B_KEPT,
            ('B', _) => B_BROKEN,
            (_, Kept | Worn) => C_KEPT,
            (_, _) => C_BROKEN,
        },
    }
}

const A_KEPT: [Bays; 4] = [
    &[&[Window(Whole, PLANTER), Door, Wall(1), Window(Whole, None)]],
    &[&[
        Window(Whole, None),
        Wall(2),
        Window(Whole, COOLER),
        Window(Cracked, None),
    ]],
    &[&[Window(Whole, None), Wall(1), Door, Window(Whole, None)]],
    &[&[
        Wall(2),
        Window(Whole, SHUTTERS),
        Wall(2),
        Window(Whole, SHUTTERS),
    ]],
];
const A_WORN: [Bays; 4] = [
    &[&[
        Window(Cracked, SHUTTERS),
        Door,
        Wall(1),
        Window(Boarded, None),
    ]],
    &[&[
        Window(Whole, None),
        Wall(2),
        Window(Boarded, None),
        Window(Out, None),
    ]],
    &[&[Window(Boarded, None), Wall(1), Door, Window(Cracked, None)]],
    &[&[
        Wall(2),
        Window(Boarded, None),
        Wall(2),
        Window(Cracked, AWNING),
    ]],
];
const A_BROKEN: [Bays; 4] = [
    &[&[Window(Boarded, None), Door, Wall(1), Window(Out, None)]],
    &[&[
        Window(Out, None),
        Wall(2),
        Window(Boarded, None),
        Window(Out, None),
    ]],
    &[&[Window(Out, None), Wall(1), Door, Window(Boarded, None)]],
    &[&[
        Wall(2),
        Window(Out, SHUTTERS),
        Wall(2),
        Window(Boarded, None),
    ]],
];
const B_KEPT: [Bays; 4] = [
    &[&[
        Wall(1),
        Window(Whole, SHUTTERS),
        Door,
        Window(Cracked, SHUTTERS),
        Wall(1),
    ]],
    &[&[
        Window(Cracked, AWNING),
        Window(Whole, COOLER),
        Wall(2),
        Window(Whole, None),
        Wall(2),
    ]],
    &[&[
        Wall(1),
        Door,
        Wall(1),
        Window(Cracked, None),
        Window(Boarded, None),
    ]],
    &[&[
        Wall(2),
        Window(Whole, None),
        Wall(2),
        Window(Boarded, None),
        Window(Cracked, None),
    ]],
];
const B_BROKEN: [Bays; 4] = [
    &[&[
        Wall(1),
        Window(Out, SHUTTERS),
        Door,
        Window(Boarded, None),
        Wall(1),
    ]],
    &[&[
        Window(Out, None),
        Window(Out, COOLER),
        Wall(2),
        Window(Boarded, None),
        Wall(2),
    ]],
    &[&[Wall(1), Door, Wall(1), Window(Out, None), Window(Out, None)]],
    &[&[
        Wall(2),
        Window(Boarded, None),
        Wall(2),
        Window(Out, None),
        Window(Out, None),
    ]],
];
const C_KEPT: [Bays; 4] = [
    &[
        &[
            Window(Whole, SHUTTERS),
            Door,
            Wall(1),
            Window(Whole, SHUTTERS),
        ],
        &[
            Window(Whole, SHUTTERS),
            Window(Whole, SHUTTERS),
            Window(Cracked, SHUTTERS),
        ],
    ],
    &[
        &[
            Window(Whole, AWNING),
            Wall(2),
            Window(Cracked, None),
            Wall(2),
        ],
        &[
            Window(Whole, None),
            Wall(2),
            Window(Whole, None),
            Window(Whole, None),
        ],
    ],
    &[
        &[Window(Whole, None), Wall(1), Door, Window(Boarded, None)],
        &[Window(Whole, None), Wall(2), Window(Cracked, None)],
    ],
    &[
        &[
            Window(Boarded, None),
            Wall(2),
            Wall(2),
            Window(Whole, COOLER),
        ],
        &[Window(Whole, None), Wall(2), Wall(2), Window(Whole, None)],
    ],
];
const C_BROKEN: [Bays; 4] = [
    &[
        &[Window(Boarded, None), Door, Wall(1), Window(Out, SHUTTERS)],
        &[
            Window(Out, SHUTTERS),
            Window(Out, None),
            Window(Out, SHUTTERS),
        ],
    ],
    &[
        &[Window(Out, None), Wall(2), Window(Out, None), Wall(2)],
        &[
            Window(Out, None),
            Wall(2),
            Window(Out, None),
            Window(Out, None),
        ],
    ],
    &[
        &[Window(Out, None), Wall(1), Door, Window(Boarded, None)],
        &[Window(Out, None), Wall(2), Window(Out, None)],
    ],
    &[
        &[Window(Boarded, None), Wall(2), Wall(2), Window(Out, None)],
        &[Window(Out, None), Wall(2), Wall(2), Window(Out, None)],
    ],
];
