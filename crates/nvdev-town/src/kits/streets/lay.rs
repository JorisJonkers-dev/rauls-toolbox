// SPDX-License-Identifier: GPL-3.0-only

//! The streets of the map from the pieces of the kit. A street is laid as arms: from a crossing on, one piece after the
//! other, each at the end of the one before, up and down with the land.

use std::f32::consts::{FRAC_PI_2, PI};

use super::cross::{CORNER, REACH, STEM};
use super::lines::{BEFORE, DASH, EDGE_LONG, EVERY, FIRST, STOP};
use super::net::{Dice, Flat, mix};
use super::rail::RAIL;
use super::section::{HALF, LONG, SHOULDER, WALK, WIDE, county, street};
use super::{KIT, letter};
use crate::kit::{MODULE, Map, Name, Space, Spot, State, Town, sine_and_cosine};

/// Where Second Street crosses Alder Street, in metres to the south.
const SECOND: f32 = -110.0 * MODULE;

/// How high the lots beside a street are at a place.
type Land<'a> = &'a dyn Fn(f32, f32) -> f32;

/// One place on the way of an arm: the middle of the road, and how steep the next piece is.
#[derive(Debug, Clone, Copy)]
struct Step {
    at: [f32; 3],
    /// The angle by which it rises.
    rise: f32,
    /// How long the piece is that begins here.
    long: f32,
}

/// A straight road from a crossing on.
struct Arm {
    /// The turn of its pieces: they go along their +X.
    yaw: f32,
    steps: Vec<Step>,
}

impl Arm {
    /// An arm from this place, with pieces of these lengths. Each begins where the one before it ends, also on a slope.
    fn new(from: Flat, yaw: f32, long: &[f32], land: Land) -> Self {
        let [sine, cosine] = sine_and_cosine(yaw);
        // The lots on both sides, just behind the walk.
        let height = |[x, z]: Flat| {
            let aside = HALF + WALK + 0.8;
            let on = |side: f32| land(x + side * aside * sine, z + side * aside * cosine);
            f32::midpoint(on(-1.0), on(1.0))
        };
        let mut here = from;
        let mut up = height(here);
        let steps = long.iter().map(|long| {
            // Where the piece ends depends on how steep it is, and that on where it ends.
            let (mut run, mut rise) = (*long, 0.0);
            for _ in 0..4 {
                let to = [here[0] + cosine * run, here[1] - sine * run];
                rise = (height(to) - up).clamp(-0.3 * long, 0.3 * long);
                run = (long * long - rise * rise).sqrt();
            }
            let step = Step {
                at: [here[0], up, here[1]],
                rise: angle(rise / long),
                long: *long,
            };
            here = [here[0] + cosine * run, here[1] - sine * run];
            up += rise;
            step
        });
        let steps = steps.collect();
        Self { yaw, steps }
    }

    /// The place on the arm, so far along it, across it to the right and up from it, with the turn of a piece there.
    fn on(&self, along: f32, across: f32, up: f32) -> ([f32; 3], [f32; 3]) {
        let mut left = along;
        let last = self.steps.len() - 1;
        let number = self.steps.iter().position(|step| {
            let here = left < step.long - 1e-3;
            if !here {
                left -= step.long;
            }
            here
        });
        if number.is_none() {
            left += self.steps[last].long;
        }
        let step = &self.steps[number.unwrap_or(last)];
        let [[sine, cosine], [climb, flat]] = [self.yaw, step.rise].map(sine_and_cosine);
        // Turned about Z by the rise, and then about Y.
        let [x, y] = [left * flat - up * climb, left * climb + up * flat];
        let at = [
            step.at[0] + x * cosine + across * sine,
            step.at[1] + y,
            step.at[2] - x * sine + across * cosine,
        ];
        (at, [0.0, self.yaw, step.rise])
    }

    /// The same place for a piece that goes the other way.
    fn back(&self, along: f32, across: f32, up: f32) -> ([f32; 3], [f32; 3]) {
        // What ends at the beginning of a step belongs to the step before it.
        let (_, turn) = self.on((along - 0.01).max(0.0), across, up);
        let (at, _) = self.on(along, across, up);
        (at, [0.0, turn[1] + PI, -turn[2]])
    }
}

/// The angle of a small rise.
fn angle(sine: f32) -> f32 {
    // The first terms of the series: a road is not steep.
    let square = sine * sine;
    sine * (1.0 + square / 6.0 + 3.0 * square * square / 40.0)
}

fn name(what: &str, state: State) -> Name {
    Name::new(KIT, what, state)
}

/// Lays the streets.
struct Laying<'a> {
    town: &'a mut Town,
    dice: Dice,
    /// Where poles, lights, trees and signs stand: nobody makes a drive there.
    taken: Vec<Flat>,
}

impl Laying<'_> {
    fn put(&mut self, piece: &Name, (at, turn): ([f32; 3], [f32; 3])) {
        self.town.put_free(piece, at, turn, 1.0, Space::Open);
    }

    /// A state near this one: 0 is kept and 3 a ruin.
    fn state(&mut self, wear: f32) -> State {
        let on = wear + self.dice.between(-0.62, 0.62);
        match on {
            on if on < 0.5 => State::Kept,
            on if on < 1.5 => State::Worn,
            on if on < 2.5 => State::Broken,
            _ => State::Ruined,
        }
    }

    /// The road of an arm in pieces of four modules. The states come in runs, and where one ends
    /// a trench was dug across the road and filled. One that is `buried` goes below the sand before it ends. Gives the state
    /// of each piece.
    fn road(
        &mut self,
        arm: &Arm,
        kind: &str,
        buried: bool,
        wear: &dyn Fn(f32) -> f32,
    ) -> Vec<State> {
        let town = kind == "road_4";
        let half = if town { HALF } else { WIDE };
        let mut all: Vec<State> = Vec::new();
        let mut left = 0_u8;
        for (number, _) in (0_u8..).zip(&arm.steps) {
            let along = f32::from(number) * LONG;
            let before = all.last().copied();
            let mut state = before.unwrap_or(State::Kept);
            if left == 0 {
                state = self.state(wear(along));
                left = 3 + self.dice.below(3);
            }
            // Sand goes on until the end of a road.
            let last = usize::from(number) + 1 == arm.steps.len();
            if before == Some(State::Ruined) || buried && last {
                state = State::Ruined;
            }
            left -= 1;
            let third = number % 3;
            let variant = third + 3 * self.dice.below(2);
            let piece = match before {
                None if town => format!("{kind}_stop_{}", letter(self.dice.below(2))),
                Some(before) if state == State::Ruined && before != state => {
                    format!("{kind}_into_{}", letter(third))
                }
                _ => format!("{kind}_{}", letter(variant)),
            };
            self.put(&name(&piece, state), arm.on(along, -half, 0.0));
            if before.is_some_and(|before| before != state && state != State::Ruined) {
                let what = if town { "road_1" } else { "highway_1" };
                let which = format!("{what}_{}", letter(self.dice.below(2)));
                let newer = if state == State::Kept {
                    State::Kept
                } else {
                    State::Worn
                };
                self.put(&name(&which, newer), arm.on(along, -half, 0.0));
            }
            all.push(state);
        }
        all
    }

    /// What lies beside a street of the town, on both sides: pieces with these lengths in modules, a 3 being a drive.
    fn sides(&mut self, arm: &Arm, long: &[u8], wear: &dyn Fn(f32) -> f32) {
        for right in [true, false] {
            // Where something stands is no drive, and the walk goes on.
            let stands = |along: f32| {
                let side = if right { 1.0 } else { -1.0 };
                let (at, _) = arm.on(along + 1.5 * MODULE, side * (HALF + 0.5 * WALK), 0.0);
                self.taken
                    .iter()
                    .any(|thing| super::net::apart(*thing, [at[0], at[2]]) < 2.0)
            };
            let mut pieces = Vec::new();
            let mut along = 0.0;
            for modules in long {
                if *modules == 3 && stands(along) {
                    pieces.extend([1; 3]);
                } else {
                    pieces.push(*modules);
                }
                along += f32::from(*modules) * MODULE;
            }
            let mut along = 0.0;
            let mut before = [9_u8; 2];
            for modules in &pieces {
                let long = f32::from(*modules) * MODULE;
                let state = self.state(wear(along));
                let what = match modules {
                    3 => "drive_3",
                    1 => "walk_1",
                    _ => "walk_4",
                };
                let mut variant = self.dice.below(super::side::VARIANTS);
                while before.contains(&variant) {
                    variant = (variant + 1) % super::side::VARIANTS;
                }
                before = [before[1], variant];
                let piece = name(&format!("{what}_{}", letter(variant)), state);
                let at = if right {
                    arm.on(along, HALF, 0.0)
                } else {
                    arm.back(along + long, -HALF, 0.0)
                };
                self.put(&piece, at);
                along += long;
            }
        }
    }

    /// Lines in the middle: a double one near the crossing, then a broken one. `states` are those of the road.
    fn middle(&mut self, arm: &Arm, kind: &str, double: [f32; 2], states: &[State], ends: &[f32]) {
        let state_at = |along: f32| {
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a small number of pieces"
            )]
            let number = (along / LONG).max(0.0) as usize;
            states.get(number).copied().unwrap_or(State::Ruined)
        };
        let [from, to] = double;
        let mut along = from;
        while along + LONG <= to + 0.01 {
            let state = state_at(along + 0.5 * LONG);
            if state != State::Ruined {
                self.put(
                    &name(&format!("line_double_{kind}"), state),
                    arm.on(along, 0.0, 0.0),
                );
            }
            along += LONG;
        }
        let [first, last] = [ends[0], ends[1]];
        let mut along = first;
        while along + DASH < last {
            // A line of the paint where the state is that of both its ends.
            let [a, b] = [along, along + DASH].map(state_at);
            let state = a.max(b);
            if state != State::Ruined && self.dice.part() > 0.12 * state.wear() {
                let which = letter(self.dice.below(3));
                self.put(
                    &name(&format!("line_centre_{kind}_{which}"), state),
                    arm.on(along, 0.0, 0.0),
                );
            }
            along += EVERY;
        }
    }
}

/// What the map puts on the strips beside the streets.
fn standing(map: &Map) -> Vec<Flat> {
    let spots = [Spot::Light, Spot::Tree, Spot::Sign].map(|spot| map.spots(spot));
    let all = map.pole_branch().iter().chain(spots.iter().flatten());
    all.map(|at| [at.at[0], at.at[2]]).collect()
}

/// Puts everything on the map.
pub(super) fn lay(map: &Map, town: &mut Town) {
    let land = |x: f32, z: f32| {
        // Only the lots count: the height of a street is that of its own pieces.
        if x.abs() < 230.0 && z > -224.0 {
            0.0
        } else {
            map.height(x, z)
        }
    };
    let mut laying = Laying {
        town,
        dice: Dice::new(708),
        taken: standing(map),
    };
    laying.county(&land);
    laying.alder(&land);
    laying.second(&land);
    laying.signs(map);
}

impl Laying<'_> {
    fn county(&mut self, land: Land) {
        self.put(
            &name("cross_3", State::Worn),
            ([-CORNER, land(0.0, 0.0), 0.0], [0.0; 3]),
        );
        let up = land(HALF, -SHOULDER);
        self.put(
            &name("kerb_corner_x", State::Worn),
            ([-HALF, up, -SHOULDER], [0.0, PI, 0.0]),
        );
        self.put(
            &name("kerb_corner_z", State::Worn),
            ([HALF, up, -SHOULDER], [0.0, FRAC_PI_2, 0.0]),
        );
        // The gravel and the earth on the other side of the junction.
        let south = Arm::new([-CORNER, 0.0], 0.0, &[LONG, LONG, LONG, 3.0 * MODULE], land);
        for (number, along) in (0_u8..).zip([0.0, LONG, 2.0 * LONG, 3.0 * LONG]) {
            let long = if number < 3 { 4 } else { 3 };
            for what in ["shoulder", "verge"] {
                let piece = name(
                    &format!("{what}_{long}_{}", letter(number % 3)),
                    State::Worn,
                );
                self.put(&piece, south.on(along, WIDE, 0.0));
            }
        }

        let long = [LONG; 43];
        for (yaw, from) in [(0.0, CORNER), (PI, -CORNER)] {
            let arm = Arm::new([from, 0.0], yaw, &long, land);
            // Kept best at the junction, and gone under sand at both ends.
            let wear =
                |along: f32| 0.75 + 0.9 * along / 210.0 + 1.6 * ((along - 160.0) / 50.0).max(0.0);
            let states = self.road(&arm, "highway_4", true, &wear);
            let end = 43.0 * LONG;
            self.put(&name("highway_end", State::Ruined), arm.on(end, -WIDE, 0.0));
            self.middle(
                &arm,
                "county",
                [1.0, 1.0 + 2.0 * LONG],
                &states,
                &[1.0 + 2.0 * LONG + 3.0, end],
            );
            for number in 0..21_u8 {
                let along = f32::from(number) * EDGE_LONG * MODULE;
                let two = &states[usize::from(number) * 2..usize::from(number) * 2 + 2];
                let state = two[0].max(two[1]);
                if state != State::Ruined {
                    let which = letter(number % 2);
                    self.put(
                        &name(&format!("line_edge_{which}"), state),
                        arm.on(along, 0.0, 0.0),
                    );
                }
            }
            let mut before = [0, 1];
            for (number, state) in (0_u8..).zip(&states) {
                let along = f32::from(number) * LONG;
                for (right, before) in [true, false].into_iter().zip(&mut before) {
                    let state = if *state == State::Ruined {
                        *state
                    } else {
                        self.state(wear(along))
                    };
                    *before = (*before + 1 + self.dice.below(super::verge::VARIANTS - 1))
                        % super::verge::VARIANTS;
                    let which = letter(*before);
                    // The road stop and Alder Street are to the north of it without a ditch, for longer than in the south.
                    let south = right == (yaw == 0.0);
                    let bank = bank(number, south, right);
                    let bank = if bank.ends_with('4') {
                        format!("{bank}_{which}")
                    } else {
                        bank.to_owned()
                    };
                    let gravel = format!("shoulder_4_{which}");
                    for piece in [gravel, bank] {
                        let at = if right {
                            arm.on(along, WIDE, 0.0)
                        } else {
                            arm.back(along + LONG, -WIDE, 0.0)
                        };
                        self.put(&name(&piece, state), at);
                    }
                }
            }
            // The culvert and the rail beside it.
            for right in [true, false] {
                let side = if right { 1.0 } else { -1.0 };
                let state = if right { State::Worn } else { State::Broken };
                let across = side * (SHOULDER + 1.40);
                let along = 11.0 * LONG + 1.2;
                let (at, turn) = if right {
                    arm.back(along, across, 0.0)
                } else {
                    arm.on(along, across, 0.0)
                };
                self.put(&name("culvert", state), (at, turn));
                for number in 0..5_u8 {
                    let end = number == 0 || number == 4;
                    let from = along - 2.5 * RAIL + f32::from(number) * RAIL;
                    let across = side * (SHOULDER - 0.45);
                    // Its front is to the road, which is to the north of a rail that goes along +X.
                    let what = match (end, right == (number == 0)) {
                        (true, true) => "rail_end",
                        (true, false) => "rail_last",
                        _ => "rail_3",
                    };
                    let state = if number == 3 && right {
                        State::Broken
                    } else {
                        self.state(1.0)
                    };
                    let state = state.min(State::Broken);
                    let up = county(WIDE) - 0.055;
                    let at = if right {
                        arm.on(from, across, up)
                    } else {
                        arm.back(from + RAIL, across, up)
                    };
                    self.put(&name(what, state), at);
                }
            }
        }
    }

    /// Alder Street from the county road to the hole in which it ends.
    fn alder(&mut self, land: Land) {
        let begins = -STEM;
        let south = Arm::new([0.0, begins], FRAC_PI_2, &[LONG; 23], land);
        let wear = |along: f32| 0.35 + 1.0 * (along / 112.0);
        let states = self.road(&south, "road_4", false, &wear);
        self.middle(
            &south,
            "town",
            [0.0, 2.0 * LONG],
            &states,
            &[2.0 * LONG + 3.0, 21.0 * LONG],
        );
        self.middle(
            &south,
            "town",
            [21.0 * LONG, 23.0 * LONG],
            &states,
            &[0.0, 0.0],
        );
        // Who comes to the county road stops 12 feet before it.
        let to_road = Arm::new([0.0, begins], -FRAC_PI_2, &[LONG], land);
        let state = self.state(0.6).min(State::Worn);
        self.put(&name("line_stop", state), to_road.on(LONG, 0.0, 0.0));

        // From Second Street to the south: before every drive stand the numbers of modules from the last one.
        let to_south = Arm::new([0.0, SECOND + REACH], -FRAC_PI_2, &[MODULE; 95], land);
        let long = [
            4, 4, 1, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4,
        ];
        self.sides(&to_south, &long, &|along| 1.35 - 1.0 * (along / 112.0));

        let north = Arm::new([0.0, SECOND - REACH], FRAC_PI_2, &[LONG; 15], land);
        let wear = |along: f32| 1.6 + 1.0 * (along / 73.0);
        let states = self.road(&north, "road_4", true, &wear);
        self.middle(
            &north,
            "town",
            [0.0, LONG],
            &states,
            &[LONG + 3.0, 14.0 * LONG],
        );
        let end = Arm::new(
            [0.0, SECOND - REACH - 15.0 * LONG],
            FRAC_PI_2,
            &[LONG],
            land,
        );
        self.put(&name("dead_end", State::Ruined), end.on(0.0, -HALF, 0.0));
        let to_north = Arm::new([0.0, SECOND - REACH], FRAC_PI_2, &[MODULE; 61], land);
        let long = [4, 4, 1, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4, 4, 4, 3, 4];
        self.sides(&to_north, &long, &|along| 1.6 + 1.1 * (along / 73.0));
        self.irons(
            &south,
            &[(4.0, 1.1), (12.0, -2.4), (19.0, 1.3)],
            &[(1.0, 1.0), (10.0, -1.0), (17.0, 1.0)],
            1.0,
        );
        self.irons(
            &north,
            &[(2.0, -1.2), (9.0, 2.2)],
            &[(1.0, -1.0), (8.0, 1.0)],
            2.0,
        );
    }

    fn second(&mut self, land: Land) {
        let up = land(0.0, SECOND);
        self.put(
            &name("cross_4", State::Worn),
            ([-REACH, up, SECOND - REACH], [0.0; 3]),
        );
        for (quarter, side) in (0_u8..).zip([[1.0, 1.0], [1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0]]) {
            let state = if side[1] > 0.0 {
                State::Worn
            } else {
                State::Broken
            };
            let which = format!("kerb_corner_{}", letter(quarter % 2));
            let turn = [0.0, FRAC_PI_2 * f32::from(quarter), 0.0];
            self.put(
                &name(&which, state),
                ([side[0] * HALF, up, SECOND + side[1] * HALF], turn),
            );
            let arm = Arm::new(
                [0.0, SECOND],
                FRAC_PI_2 * f32::from(quarter),
                &[LONG, LONG],
                land,
            );
            // The walks begin one module after the corners.
            let state = State::Worn.max(state);
            for (at, which) in [
                (arm.on(CORNER, HALF, 0.0), quarter),
                (arm.back(CORNER + MODULE, -HALF, 0.0), quarter + 1),
            ] {
                let piece = format!("walk_1_{}", letter(which % super::side::VARIANTS));
                self.put(&name(&piece, state), at);
            }
            // A crossing over each arm.
            let state = if quarter == 3 {
                State::Kept
            } else {
                State::Worn
            };
            self.put(&name("line_cross", state), arm.on(FIRST, 0.0, 0.0));
        }
        for (yaw, side) in [(0.0, 1.0), (PI, -1.0)] {
            let arm = Arm::new([side * REACH, SECOND], yaw, &[LONG; 16], land);
            let wear = |along: f32| 1.3 + 1.5 * (along / 78.0);
            let states = self.road(&arm, "road_4", true, &wear);
            self.put(
                &name("dead_end", State::Ruined),
                arm.on(16.0 * LONG, -HALF, 0.0),
            );
            // Who comes to Alder Street stops before its crossing.
            let line = FIRST + BEFORE - REACH;
            self.put(
                &name("line_stop", states[0].min(State::Broken)),
                arm.back(line + STOP, 0.0, 0.0),
            );
            let from = line + STOP + 0.1;
            self.middle(
                &arm,
                "town",
                [from, from + LONG],
                &states,
                &[from + LONG + 3.0, 15.0 * LONG],
            );
            let walks = Arm::new([side * REACH, SECOND], yaw, &[MODULE; 64], land);
            // A way to the back of the lots after 24 modules.
            let mut long = vec![4_u8; 6];
            long.extend([3, 1]);
            long.extend([4; 9]);
            self.sides(&walks, &long, &|along| 1.3 + 1.5 * (along / 78.0));
            self.irons(
                &arm,
                &[(3.0, 1.2 * side), (10.0, -2.3)],
                &[(1.0, side), (9.0, -side)],
                1.7,
            );
        }
    }

    /// Covers of manholes and drains. The first number is that of the piece at whose beginning they lie; the second is how
    /// far to the right, and for a drain on which side.
    fn irons(&mut self, arm: &Arm, holes: &[(f32, f32)], drains: &[(f32, f32)], wear: f32) {
        for (number, across) in holes {
            let state = self.state(wear).min(State::Broken);
            let at = arm.on(number * LONG, *across, street(*across));
            self.put(&name("manhole", state), at);
        }
        for (number, side) in drains {
            let state = self.state(wear).min(State::Broken);
            let across = side * (HALF - 0.26);
            let along = number * LONG + 1.7;
            for (what, across, up) in [
                ("drain", across, street(across)),
                ("inlet", side * HALF, 0.0),
            ] {
                let at = if *side > 0.0 {
                    arm.on(along, across, up)
                } else {
                    arm.back(along, across, up)
                };
                self.put(&name(what, state), at);
            }
        }
    }

    /// Signs where the map wants them, names at the corners, and hydrants on the strips.
    fn signs(&mut self, map: &Map) {
        for at in map.spots(Spot::Sign) {
            let [x, _, z] = at.at;
            // Who comes from a side street stops; on the long roads there is a limit.
            let near = |to: Flat| (x - to[0]).abs() < 12.0 && (z - to[1]).abs() < 12.0;
            let what = if near([0.0, 0.0]) || near([0.0, SECOND]) {
                "sign_stop"
            } else {
                "sign_speed"
            };
            let wear = mix(1.0, 2.0, (-z / 134.0).clamp(0.0, 1.0));
            let state = self.state(wear).min(State::Broken).max(State::Worn);
            self.town.put(&name(what, state), at, Space::Open);
        }
        let strip = HALF + 0.75;
        for (what, x, z, yaw, state) in [
            ("sign_name_county", strip, -10.2, 0.0, State::Worn),
            (
                "sign_name_second",
                strip + 0.2,
                SECOND + 9.6,
                0.0,
                State::Worn,
            ),
            (
                "sign_name_second",
                -strip - 0.2,
                SECOND - 9.6,
                PI,
                State::Broken,
            ),
            ("sign_post", 6.3, -183.0, 0.4, State::Ruined),
            ("hydrant", -strip, -57.3, -FRAC_PI_2, State::Worn),
            ("hydrant", strip, -121.0, FRAC_PI_2, State::Worn),
            ("hydrant", -strip, -164.0, -FRAC_PI_2, State::Broken),
        ] {
            let at = crate::kit::Frame::at(x, 0.0, z).yaw(yaw);
            self.town.put(&name(what, state), at, Space::Open);
        }
        for (x, side) in [(38.0, 1.0), (-52.0, -1.0)] {
            let at = crate::kit::Frame::at(x, 0.0, SECOND + side * strip);
            let at = at.yaw(if side > 0.0 { 0.0 } else { PI });
            self.town
                .put(&name("hydrant", State::Broken), at, Space::Open);
        }
    }
}

/// The earth beside the county road at this piece of an arm that begins at the junction.
fn bank(number: u8, south: bool, right: bool) -> &'static str {
    // The pieces on the left of an arm go the other way, and so do their ditches.
    let first = if south { 0 } else { 9 };
    match (number, right) {
        (n, _) if n < first => "verge_4",
        (n, true) if n == first => "ditch_in",
        (n, true) if n == first + 1 => "ditch_on",
        (n, false) if n == first => "ditch_in_left",
        (n, false) if n == first + 1 => "ditch_on_left",
        (42, true) => "ditch_out",
        (42, false) => "ditch_out_left",
        _ => "ditch_4",
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::section::{KERB, RADIUS, beside};
    use super::*;
    use crate::kit::{Piece, Put, View, With};
    use crate::write::Turn;

    /// Where a point of a thing is.
    fn on(put: &Put, at: [f32; 3]) -> [f32; 3] {
        let turned = Turn::new(put.turn).of(at);
        [0, 1, 2].map(|n| put.at[n] + turned[n])
    }

    fn laid() -> (Town, BTreeMap<Name, Piece>) {
        let map = Map::tamarisk();
        let mut town = Town::new(map.clone());
        super::super::kit().place(&map, &mut town);
        let pieces = super::super::kit().pieces(&With::plain());
        let pieces = pieces.into_iter().map(|piece| (piece.name.clone(), piece));
        (town, pieces.collect())
    }

    #[test]
    fn two_pieces_of_a_road_meet_on_flat_and_on_sloping_land() {
        let flat = |_: f32, _: f32| 0.0_f32;
        let hills = |x: f32, z: f32| 0.05 * x + 1.5 * sine_and_cosine(0.03 * z)[0];
        for land in [&flat as Land, &hills] {
            for yaw in [0.0, FRAC_PI_2, PI, 0.7] {
                let arm = Arm::new([3.0, -40.0], yaw, &[LONG; 12], land);
                let mut steepest = 0.0_f32;
                for number in 1..12_u8 {
                    let along = f32::from(number) * LONG;
                    // The end of the piece before, as its own turn puts it there, and the beginning of this one.
                    for across in [-HALF, 0.0, HALF] {
                        let (from, turn) = arm.on(along - LONG, across, 0.0);
                        let end = Turn::new(turn).of([LONG, 0.0, 0.0]);
                        let end = [0, 1, 2].map(|n| from[n] + end[n]);
                        let (begin, _) = arm.on(along, across, 0.0);
                        for n in 0..3 {
                            assert!((end[n] - begin[n]).abs() < 3e-3, "{end:?} {begin:?}");
                        }
                        // A piece that goes the other way begins there too.
                        let (back, turn) = arm.back(along, across, 0.0);
                        let to = Turn::new(turn).of([LONG, 0.0, 0.0]);
                        for n in 0..3 {
                            assert!((back[n] - begin[n]).abs() < 1e-3);
                            assert!((back[n] + to[n] - from[n]).abs() < 3e-3);
                        }
                        steepest = steepest.max(turn[2].abs());
                    }
                }
                assert_eq!(steepest > 0.02, land(9.0, 0.0) != 0.0, "{steepest}");
            }
        }
    }

    #[test]
    fn the_streets_are_as_high_as_the_map_says() {
        let map = Map::tamarisk();
        let (town, pieces) = laid();
        let mut seen = 0;
        for put in town.puts() {
            let kind = &put.piece.piece;
            let town_road = kind.starts_with("road_4") || kind.starts_with("highway_4");
            if !(town_road || kind.starts_with("cross_") || kind.starts_with("walk_4")) {
                continue;
            }
            // The solid shape is the road without its holes.
            for shape in &pieces[&put.piece].solid {
                let crate::kit::Solid::Mesh(points, _) = shape else {
                    continue;
                };
                // Behind a walk the earth goes on below the land.
                for point in points
                    .iter()
                    .filter(|at| !kind.starts_with("walk") || at[2] < WALK + 0.8)
                {
                    let [x, y, z] = on(put, *point);
                    // Within the end of the map, and not at the edge of something.
                    let ground = map.height(x, z);
                    let edge = [0.3, -0.3].iter().any(|by| {
                        (map.height(x + by, z) - ground).abs() > 0.05
                            || (map.height(x, z + by) - ground).abs() > 0.05
                    });
                    let crossing =
                        |at: Flat| (x - at[0]).abs() < REACH && (z - at[1]).abs() < REACH;
                    if edge
                        || crossing([0.0, 0.0])
                        || crossing([0.0, SECOND])
                        || x.abs() > 215.0
                        || z < -217.5
                    {
                        continue;
                    }
                    seen += 1;
                    assert!(
                        (ground - y).abs() < 0.03,
                        "{kind} at {x} {z}: {y} and not {ground}"
                    );
                }
            }
        }
        assert!(seen > 2_000, "{seen}");
    }

    #[test]
    fn no_piece_follows_its_like() {
        let (town, _) = laid();
        // Every kind along its street: those that begin where another one ends.
        let kinds = ["road_4", "highway_4", "walk_4", "shoulder_4"];
        for kind in kinds {
            let of: Vec<&Put> = town
                .puts()
                .iter()
                .filter(|put| put.piece.piece.starts_with(kind))
                .collect();
            let (mut pairs, mut same) = (0, 0);
            for put in &of {
                let end = on(put, [LONG, 0.0, 0.0]);
                let next = of.iter().filter(|other| {
                    let far = [0, 1, 2].map(|n| (other.at[n] - end[n]).abs());
                    far.iter().all(|n| *n < 0.01) && (other.turn[1] - put.turn[1]).abs() < 0.01
                });
                for next in next {
                    pairs += 1;
                    same += usize::from(next.piece.piece == put.piece.piece);
                }
            }
            assert!(pairs > 40, "{kind}: {pairs}");
            assert_eq!(same, 0, "{kind}: {same} of {pairs}");
        }
    }

    #[test]
    fn a_road_that_ends_goes_below_the_sand_before() {
        let (town, _) = laid();
        let is = |put: &Put, kinds: [&str; 2]| {
            kinds.iter().any(|kind| put.piece.piece.starts_with(kind))
        };
        let ends = |put: &&Put| is(put, ["dead_end", "highway_end"]);
        let mut seen = 0;
        for end in town.puts().iter().filter(ends) {
            let before = town
                .puts()
                .iter()
                .filter(|put| is(put, ["road_4", "highway_4"]));
            let before = before.map(|put| (put, on(put, [LONG, 0.0, 0.0])));
            let mut before = before.filter(|(_, at)| {
                let far = [0, 1, 2].map(|n| (at[n] - end.at[n]).abs());
                far.iter().all(|n| *n < 0.02)
            });
            let (road, _) = before.next().expect("a road comes to its end");
            assert_eq!(road.piece.state, State::Ruined, "{:?}", road.piece);
            seen += 1;
        }
        assert_eq!(seen, 5);
    }

    #[test]
    fn nothing_of_another_kit_stands_on_a_drive() {
        let map = Map::tamarisk();
        let (town, _) = laid();
        let drives = town
            .puts()
            .iter()
            .filter(|put| put.piece.piece.starts_with("drive_"));
        let mut seen = 0;
        for put in drives {
            seen += 1;
            let middle = on(put, [1.5 * MODULE, 0.0, 0.5 * WALK]);
            for thing in standing(&map) {
                let far = super::super::net::apart(thing, [middle[0], middle[2]]);
                assert!(far > 1.9, "{thing:?} stands on the drive at {middle:?}");
            }
        }
        assert!(seen >= 14, "{seen}");
    }

    /// What is drawn from a view: triangles and things to draw.
    fn cost(view: &View, town: &Town, pieces: &BTreeMap<Name, Piece>) -> [usize; 2] {
        let less = |a: [f32; 3], b: [f32; 3]| [0, 1, 2].map(|n| a[n] - b[n]);
        let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let look = less(view.looks_at, view.eye);
        let long = dot(look, look).sqrt();
        let mut sum = [0, 0];
        for put in town.puts() {
            let middle = on(put, [0.5 * LONG, 0.0, 0.0]);
            let to = less(middle, view.eye);
            let far = dot(to, to).sqrt();
            // A wide lens sees half a right angle to each side; a piece is 6 metres large.
            let ahead = dot(to, look) / long;
            if ahead < 0.68 * far - 6.0 {
                continue;
            }
            let piece = &pieces[&put.piece];
            let parts = if far < 60.0 { &piece.near } else { &piece.far };
            sum[0] += parts.iter().map(|part| part.triangles.len()).sum::<usize>();
            sum[1] += parts.len();
        }
        sum
    }

    #[test]
    fn the_view_of_the_whole_town_costs_no_more_than_the_budget() {
        let (town, pieces) = laid();
        let budget = super::super::kit().budget();
        let mut lines = Vec::new();
        for view in Map::tamarisk()
            .views()
            .iter()
            .filter(|view| view.room.is_none())
        {
            let [triangles, drawn] = cost(view, &town, &pieces);
            lines.push(format!(
                "{}: {triangles} triangles, {drawn} drawn",
                view.name
            ));
            if view.name == "tower" {
                assert!(triangles <= budget.triangles as usize, "{lines:?}");
                assert!(drawn <= budget.drawn as usize, "{lines:?}");
            }
        }
        // Kept in the text of the change.
        println!("{}", lines.join("\n"));
    }

    #[test]
    fn the_pictures_of_the_kit_fit_into_its_memory() {
        let (town, pieces) = laid();
        let mut kinds = Vec::new();
        for part in town.puts().iter().flat_map(|put| &pieces[&put.piece].near) {
            if !kinds.contains(&part.surface) {
                kinds.push(part.surface);
            }
        }
        // Two files of 1024 by 1024, a byte for each point, and a third more for the smaller sizes.
        let kib = kinds.len() * 2 * 1024 * 4 / 3;
        let most = super::super::kit().budget().texture_mib as usize * 1024;
        assert!(kib <= most, "{kib} KiB for {} surfaces", kinds.len());
        println!("{kib} KiB for {} surfaces", kinds.len());
    }

    #[test]
    fn who_comes_to_the_county_road_stops_twelve_feet_before_it() {
        let (town, _) = laid();
        // The stop line on Alder Street, which leaves the county road that goes along X.
        let line = town
            .puts()
            .iter()
            .find(|put| {
                put.piece.piece == "line_stop"
                    && put.at[0].abs() < 1.0
                    && (-13.0..-5.0).contains(&put.at[2])
            })
            .expect("the stop line before the county road");
        // The bar of paint reaches from the piece to the end of its two feet.
        let end = on(line, [STOP, 0.0, 0.0]);
        assert!(
            (end[2] + WIDE + RADIUS).abs() < 0.02,
            "the paint ends at {end:?} and not {} m before the county road",
            -(WIDE + RADIUS)
        );
    }

    #[test]
    fn a_state_comes_with_its_place() {
        let (town, _) = laid();
        let roads = town
            .puts()
            .iter()
            .filter(|put| put.piece.piece.starts_with("road_4"));
        let wear = |north: bool| {
            let of = roads
                .clone()
                .filter(|put| put.at[0].abs() < 6.0 && (put.at[2] < SECOND) == north);
            let of: Vec<f32> = of.map(|put| put.piece.state.wear()).collect();
            #[allow(clippy::cast_precision_loss, reason = "few pieces")]
            let count = of.len() as f32;
            of.iter().sum::<f32>() / count
        };
        assert!(
            wear(true) > wear(false) + 0.2,
            "{} {}",
            wear(true),
            wear(false)
        );
        assert!(beside(0.0).abs() < 1e-6 && KERB > 0.1);
    }
}
