// SPDX-License-Identifier: GPL-3.0-only

//! The inside of the houses that can be entered. A room has the axes of its house, with its floor at height 0: the front
//! room along the street, and a kitchen and a bedroom behind it.

use std::f32::consts::{FRAC_PI_2, PI};

use super::inside::{Finish, HALF, OUTER};
use super::openings::HINGE;
use super::plans::{Bay, Builder};
use super::{Inside, Spec, What};
use crate::kit::{Frame, MODULE, State};

/// How a house is divided. Numbers are modules.
struct Layout {
    /// How deep the front room is.
    cross: u8,
    /// Where the wall between the two rooms behind it is.
    split: u8,
    /// Whether the kitchen is on the +X side of that wall.
    kitchen_right: bool,
    /// The doors from the front room into the two others.
    doors: [u8; 2],
}

/// The pieces of the inside, and the place of the leaf that leads out, which is the last one.
pub(super) fn inside(builder: &Builder, turn: f32) -> Vec<(Spec, Frame)> {
    let layout = if builder.width == 6 {
        Layout {
            cross: 4,
            split: 3,
            kitchen_right: false,
            doors: [1, 4],
        }
    } else {
        Layout {
            cross: 4,
            split: 4,
            kitchen_right: true,
            doors: [2, 5],
        }
    };
    let mut inside = builder.empty();
    layout.outer_walls(&mut inside, turn);
    layout.inner_walls(&mut inside);
    layout.floors(&mut inside);
    let state = inside.state(0);
    for (x, z) in [(4.6, 1.3), (1.2, 2.9), (1.4, 6.2), (4.9, 6.6)] {
        let at = Frame::at(x * MODULE, 0.0, z * MODULE).yaw(x);
        inside.add(What::Inside(Inside::Rubble), state, at);
    }
    // The way out.
    let mut along = 0;
    for bay in builder.look.bays[0][0] {
        if *bay == Bay::Door {
            let at = inner(&inside, 0, along, 1);
            let at = at.on(Frame::at(HINGE[0], HINGE[1], 0.030));
            inside.add(What::Leaf { opens: true }, state, at);
        }
        along += bay.modules();
    }
    inside.parts
}

/// The frame of the inner face of an outer wall, for a piece with so many modules that begins so far along the side.
fn inner(house: &Builder, side: usize, along: u8, modules: u8) -> Frame {
    let end = house.side(side, f32::from(along + modules), 0.0);
    end.on(Frame::at(0.0, 0.0, OUTER).yaw(PI))
}

impl Layout {
    /// What is on the walls of the room at this place.
    fn finish(&self, [x, z]: [f32; 2]) -> Finish {
        if z < f32::from(self.cross) * MODULE {
            Finish::Parlour
        } else if (x > f32::from(self.split) * MODULE) == self.kitchen_right {
            Finish::Kitchen
        } else {
            Finish::Bedroom
        }
    }

    fn outer_walls(&self, inside: &mut Builder, turn: f32) {
        let bays = inside.look.bays;
        for (side, bays) in bays.into_iter().enumerate() {
            let state = inside.state(side);
            let mut along = 0;
            for bay in bays[0] {
                let modules = bay.modules();
                let at = inner(inside, side, along, modules);
                let middle = at.on(Frame::at(f32::from(modules) * MODULE / 2.0, 0.0, -0.5));
                let finish = self.finish([middle.at[0], middle.at[2]]);
                let what = match *bay {
                    Bay::Wall(modules) => Inside::Wall(finish, modules),
                    Bay::Window(glass, _) => Inside::Window(finish, glass),
                    Bay::Door => Inside::Doorway {
                        finish,
                        outer: true,
                    },
                };
                inside.add(What::Inside(what), state, at);
                if matches!(bay, Bay::Window(..)) {
                    // Which way the wall looks in the town says whether the sun is on it.
                    let quarter = quarters(at.yaw + turn);
                    let light = middle.on(Frame::at(0.0, 1.4, 0.0));
                    inside.add(What::Inside(Inside::Daylight { quarter }), state, light);
                }
                if let Some((chimney, middle)) = inside.chimney
                    && chimney == side
                    && *bay == Bay::Wall(2)
                    && (f32::from(along) + 1.0 - middle).abs() < 0.1
                {
                    inside.add(What::Inside(Inside::Fireplace), state, at);
                }
                along += modules;
            }
        }
    }

    fn inner_walls(&self, inside: &mut Builder) {
        let state = inside.look.state;
        let [width, depth, cross, split] = [inside.width, inside.depth, self.cross, self.split];
        let mut from = 0;
        while from < width {
            let is_door = |n: u8| self.doors.contains(&n);
            let two = !is_door(from) && from + 1 < width && !is_door(from + 1) && from + 1 != split;
            let modules = if two { 2 } else { 1 };
            let z = f32::from(cross) * MODULE;
            let front = Frame::at(f32::from(from) * MODULE, 0.0, z - HALF);
            let back = Frame::at(f32::from(from + modules) * MODULE, 0.0, z + HALF).yaw(PI);
            for at in [front, back] {
                let middle = at.on(Frame::at(0.6, 0.0, -0.5));
                let finish = self.finish([middle.at[0], middle.at[2]]);
                let what = if is_door(from) {
                    Inside::Doorway {
                        finish,
                        outer: false,
                    }
                } else {
                    Inside::Wall(finish, modules)
                };
                inside.add(What::Inside(what), state, at);
            }
            from += modules;
        }
        let x = f32::from(split) * MODULE;
        for from in (cross..depth).step_by(2) {
            let [near, far] = [from, from + 2].map(|n| f32::from(n) * MODULE);
            let west = Frame::at(x - HALF, 0.0, far).yaw(FRAC_PI_2);
            let east = Frame::at(x + HALF, 0.0, near).yaw(-FRAC_PI_2);
            for at in [west, east] {
                let middle = at.on(Frame::at(1.0, 0.0, -0.5));
                let finish = self.finish([middle.at[0], middle.at[2]]);
                inside.add(What::Inside(Inside::Wall(finish, 2)), state, at);
            }
        }
    }

    fn floors(&self, inside: &mut Builder) {
        let state = inside.look.state;
        for z in (0..inside.depth).step_by(2) {
            // A floor ends below the wall between two rooms.
            let split = if z < self.cross {
                inside.width
            } else {
                self.split
            };
            let mut x = 0;
            while x < inside.width {
                let end = if x < split { split } else { inside.width };
                let modules = (end - x).min(2);
                let at = Frame::at(f32::from(x) * MODULE, 0.0, f32::from(z) * MODULE);
                let finish = self.finish([at.at[0] + 0.5, at.at[2] + 0.5]);
                inside.add(What::Inside(Inside::Floor(finish, modules)), state, at);
                inside.add(
                    What::Inside(Inside::Ceiling(modules)),
                    worse(state, x + z),
                    at,
                );
                x += modules;
            }
        }
    }
}

/// Rain comes through some places of a roof and not through others.
const fn worse(state: State, place: u8) -> State {
    let dry = matches!(state, State::Worn) && !place.is_multiple_of(3);
    if dry || matches!(state, State::Kept) {
        State::Worn
    } else {
        State::Broken
    }
}

/// So many quarters of a turn, from 0 to 3.
fn quarters(turn: f32) -> u8 {
    let quarters = (turn / FRAC_PI_2).round();
    (0..4_u8)
        .find(|n| {
            let apart = quarters - f32::from(*n);
            (apart / 4.0 - (apart / 4.0).round()).abs() < 1e-3
        })
        .unwrap_or(0)
}
