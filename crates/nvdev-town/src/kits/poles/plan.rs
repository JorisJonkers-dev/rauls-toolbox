// SPDX-License-Identifier: GPL-3.0-only

//! Where everything of this kit stands in the town, and which lamp burns.
//!
//! Most of it follows from the [`Map`]. What the map does not say is in the constants and the tables of this file.

use std::f32::consts::{FRAC_PI_2, PI};

use super::light::{self, Burns, Which};
use super::pole::{self, Length};
use super::shape::{Point, chance, less, plus, times, unit, within};
use super::wire::{self, Sort, Wire};
use super::{NAME, arm, mast};
use crate::kit::{Holds, Lot, MODULE, Map, Name, Piece, Space, Spot, State, Town};
use crate::write::Turn;

/// How high things are fastened on a pole of 40 feet.
const ARM: f32 = 10.05;
const SECOND_ARM: f32 = 9.40;
const CAN: f32 = ARM - arm::CAN_BELOW;
const RACK: f32 = CAN - arm::RACK_BELOW;
const LIGHT: f32 = 8.75;
pub(super) const CLAMP: f32 = 6.75;
/// How high they are on a pole of 35 feet.
const RACK_35: f32 = 7.35;
const LIGHT_35: f32 = 8.20;
/// How high a wire is fastened from which something hangs over a crossing, and how much lower that hangs.
const ROPE: f32 = 8.05;
const DIP: f32 = 0.95;

/// How far the front wall of a house is behind the front of its lot, and how far the mast is behind the wall.
pub(super) const FRONT: f32 = 5.0 * MODULE;
const BEHIND: f32 = 0.35;
/// How far the mast is from the wall at its side.
const ASIDE: f32 = 0.06;

/// How wide the front of a house is, in modules: the first number of its plan.
pub(super) const fn wide(plan: char) -> f32 {
    match plan {
        'B' => 7.0,
        _ => 6.0,
    }
}

/// A pole in its place.
#[derive(Debug, Clone)]
struct Post {
    foot: Point,
    yaw: f32,
    /// How far it leans, about X and about Z.
    lean: [f32; 2],
    length: Length,
    variant: usize,
    state: State,
    /// The state of its arm: one arm broke while its pole still stands.
    arm: State,
}

impl Post {
    fn turn(&self) -> Point {
        [self.lean[0], self.yaw, self.lean[1]]
    }

    /// Where a point of the pole is in the town, and what is turned with it. The top of a broken pole has gone with it.
    fn on(&self, at: Point) -> Point {
        plus(
            self.foot,
            Turn::new(self.turn()).of(pole::folded(self.length, self.state, at)),
        )
    }

    /// The turn of something that is fastened on the upper part of the pole.
    fn turn_above(&self) -> Point {
        let turn = self.turn();
        pole::fold(self.length, self.state).map_or(turn, |(_, fold)| plus(turn, fold))
    }

    /// The same for something that is turned by quarters against the clock on the pole. It is exact to the product of the two
    /// leans, which is less than a hundredth.
    fn turn_beside(&self, quarters: i8) -> Point {
        let [x, y, z] = self.turn_above();
        match quarters.rem_euclid(4) {
            0 => [x, y, z],
            1 => [-z, y + FRAC_PI_2, x],
            2 => [-x, y + PI, -z],
            _ => [z, y - FRAC_PI_2, -x],
        }
    }

    /// Where a point is in the town that lies on something that is fastened at a height.
    fn fastened(&self, high: f32, quarters: i8, at: Point) -> Point {
        plus(
            self.on([0.0, high, 0.0]),
            Turn::new(self.turn_beside(quarters)).of(at),
        )
    }

    /// The point of its side at a height that is nearest to somewhere.
    fn side(&self, high: f32, to: Point) -> Point {
        let at = self.on([0.0, high, 0.0]);
        let [x, _, z] = less(to, at);
        plus(
            at,
            times(unit([x, 0.0, z]), pole::radius(self.length, high)),
        )
    }
}

/// Something of the kit that stands somewhere.
struct Stands {
    name: Name,
    at: Point,
    turn: Point,
}

/// A lamp before somebody says whether it burns.
struct Hung {
    which: Which,
    at: Point,
    turn: Point,
    state: State,
    /// What a view needs, if one does.
    needs: Option<Burns>,
}

/// Everything that stands, and the pieces that are made for their place.
pub(super) struct Plan {
    stands: Vec<Stands>,
    made: Vec<Piece>,
    hung: Vec<Hung>,
    /// Every wire with what it ends at, for the tests.
    pub(super) wires: Vec<Wire>,
}

impl Plan {
    pub(super) fn new(map: &Map, seed: u32) -> Self {
        let mut plan = Self {
            stands: Vec::new(),
            made: Vec::new(),
            hung: Vec::new(),
            wires: Vec::new(),
        };
        let line = plan.county(map, seed);
        let branch = plan.street(map, seed, &line);
        plan.lights(map, seed, &line, &branch);
        plan.houses(map, &branch);
        plan
    }

    pub(super) fn into_pieces(self) -> Vec<Piece> {
        self.made
    }

    pub(super) fn put(&self, seed: u32, town: &mut Town) {
        for one in &self.stands {
            town.put_free(&one.name, one.at, one.turn, 1.0, Space::Open);
        }
        for (one, burns) in self.hung.iter().zip(self.burning(seed)) {
            let name = light::name(one.which, burns, one.state);
            town.put_free(&name, one.at, one.turn, 1.0, Space::Open);
        }
    }

    /// Which lamps burn: of what no view needs a part burns, a part flickers, and the rest is dead, and the more has come
    /// down where it hangs, the more are dead.
    fn burning(&self, seed: u32) -> Vec<Burns> {
        let each = self.hung.iter().zip(0_u32..);
        each.map(|(one, n)| {
            if let Some(burns) = one.needs {
                return burns;
            }
            let dead = 0.25 + 0.45 * one.state.wear();
            let dice = chance(seed, 900 + n);
            if dice < dead {
                Burns::Dead
            } else if dice < dead + 0.2 {
                Burns::Flickers
            } else {
                Burns::Lit
            }
        })
        .collect()
    }

    fn stand(&mut self, name: Name, at: Point, turn: Point) {
        self.stands.push(Stands { name, at, turn });
    }

    fn fasten(&mut self, name: Name, post: &Post, high: f32, quarters: i8) {
        self.stand(name, post.on([0.0, high, 0.0]), post.turn_beside(quarters));
    }

    fn post(&mut self, post: &Post) {
        self.stand(
            pole::name(post.length, post.variant, post.state),
            post.foot,
            post.turn(),
        );
    }

    fn make(&mut self, (piece, at): (Piece, Point)) {
        self.stand(piece.name.clone(), at, [0.0; 3]);
        self.made.push(piece);
    }

    fn hang(&mut self, name: &str, wires: &[Wire]) {
        if wires.is_empty() {
            return;
        }
        self.wires.extend(wires);
        self.make(wire::piece(Name::new(NAME, name, State::Worn), wires));
    }

    /// Wires that hang down from points above the ground. They lie along the nearest street, to the side where `to` is, and
    /// their curls are on the side away from it.
    fn loose(&mut self, map: &Map, name: &str, from: &[Point], to: Point, sort: Sort) {
        let [x, _, z] = from[0];
        let ways = map.streets().iter().map(|street| {
            let [[ax, az], [bx, bz]] = [street.line[0], street.line[1]];
            let north = (ax - bx).abs() < 0.1;
            let [near, low, high] = if north { [z, az, bz] } else { [x, ax, bx] };
            let past = (low.min(high) - near).max(near - low.max(high)).max(0.0);
            let aside = if north { x - ax } else { z - az };
            (aside.abs() + past, north, aside.signum())
        });
        let near = ways.min_by(|a, b| a.0.total_cmp(&b.0));
        let (_, north, away) = near.expect("the town has streets");
        let [lies, aside] = if north {
            [[0.0, 0.0, to[2].signum()], [away, 0.0, 0.0]]
        } else {
            [[to[0].signum(), 0.0, 0.0], [0.0, 0.0, away]]
        };
        let ground = map.height(x, z);
        self.make(wire::loose(
            Name::new(NAME, name, State::Worn),
            from,
            ground,
            [lies, aside],
            sort,
        ));
    }

    /// The poles along the county road with their arms, and the wires between them.
    fn county(&mut self, map: &Map, seed: u32) -> Vec<Post> {
        const STATES: [State; 7] = [
            State::Worn,
            State::Worn,
            State::Worn,
            State::Kept,
            State::Worn,
            State::Worn,
            State::Broken,
        ];
        let line = posts(map, map.pole_line(), &STATES, seed);
        for post in &line {
            self.post(post);
            self.fasten(arm::arm_name(post.arm), post, ARM, 0);
        }
        for (n, pair) in line.windows(2).enumerate() {
            let name = format!("wire_span_county_{n}");
            self.span(
                map,
                &name,
                [&pair[0], &pair[1]],
                seed + 10 * u32::try_from(n).unwrap_or(0),
            );
        }
        // A rope holds the first one against the pull of the wires.
        let first = &line[0];
        let top = first.side(ARM - 0.35, plus(first.foot, [-4.0, 0.0, 0.0]));
        let anchor = plus(first.foot, [-5.4, 0.0, 0.2]);
        let anchor = [anchor[0], map.height(anchor[0], anchor[2]), anchor[2]];
        self.make(mast::guy(
            Name::new(NAME, "guy_county", State::Worn),
            top,
            anchor,
            false,
        ));
        line
    }

    /// The wires between two poles of a line. A broken pole has none: they hang down from the other one.
    fn span(&mut self, map: &Map, name: &str, [from, to]: [&Post; 2], seed: u32) {
        let slack = |which: u32| within(seed, which, [1.0, 1.35]);
        if to.state >= State::Broken {
            let way = less(to.foot, from.foot);
            let pins = [from.fastened(ARM, 0, arm::groove(1))];
            self.loose(map, &format!("{name}_loose"), &pins, way, Sort::Bare);
            let ends = [
                from.fastened(CLAMP, 0, arm::cable()),
                to.on([-pole::radius(to.length, 2.4), 2.4, 0.0]),
            ];
            self.hang(name, &[Wire::new(ends, Sort::Cable, 1.6)]);
            return;
        }
        let has = [from, to].map(|post| arm::insulators(post.arm));
        let mut wires = Vec::new();
        for pin in 0..4 {
            if has[0][pin] && has[1][pin] {
                let ends = [from, to].map(|post| post.fastened(ARM, 0, arm::groove(pin)));
                wires.push(Wire::new(
                    ends,
                    Sort::Bare,
                    slack(u32::try_from(pin).unwrap_or(0)),
                ));
            }
        }
        let ends = [from, to].map(|post| post.fastened(CLAMP, 0, arm::cable()));
        wires.push(Wire::new(ends, Sort::Cable, slack(7)));
        self.hang(name, &wires);
    }

    /// The poles along Alder Street, from the one at the junction to the last one, which broke.
    fn street(&mut self, map: &Map, seed: u32, line: &[Post]) -> Vec<Post> {
        const STATES: [State; 6] = [
            State::Kept,
            State::Kept,
            State::Worn,
            State::Worn,
            State::Worn,
            State::Broken,
        ];
        let mut branch = posts(map, map.pole_branch(), &STATES, seed + 77);
        let at_junction = line.iter().find(|post| {
            let far = less(post.foot, branch[0].foot);
            far[0].abs() + far[2].abs() < 0.1
        });
        branch[0] = at_junction
            .expect("the branch begins at a pole of the line")
            .clone();
        // The one before the hole has nothing that holds it any more.
        branch[4].lean = [4.6_f32.to_radians(), -4.9_f32.to_radians()];
        branch[4].arm = State::Broken;
        let first = branch[0].clone();
        self.fasten(arm::arm_name(State::Kept), &first, SECOND_ARM, -1);
        self.fasten(arm::clamp_name(State::Kept), &first, CLAMP + 0.15, -1);
        for (n, post) in branch.iter().enumerate().skip(1) {
            self.post(post);
            self.fasten(arm::arm_name(post.arm), post, ARM, 0);
            if n < 5 {
                self.fasten(arm::rack_name(post.state, true), post, RACK, 0);
            }
            if n == 1 || n == 3 {
                self.fasten(arm::transformer_name(post.state), post, CAN, 0);
            }
        }
        // From the line to the branch: over the two arms of the first pole, and on to the second.
        let taps = [0, 1, 3].map(|pin| {
            let ends = [
                first.fastened(ARM, 0, arm::groove(pin)),
                first.fastened(SECOND_ARM, -1, arm::groove(pin)),
            ];
            Wire::new(ends, Sort::Bare, 9.0)
        });
        self.hang("wire_tap", &taps);
        let has = arm::insulators(branch[1].arm);
        let mut wires: Vec<Wire> = [0, 1, 3]
            .into_iter()
            .filter(|pin| has[*pin])
            .map(|pin| {
                let ends = [
                    first.fastened(SECOND_ARM, -1, arm::groove(pin)),
                    branch[1].fastened(ARM, 0, arm::groove(pin)),
                ];
                Wire::new(
                    ends,
                    Sort::Bare,
                    within(seed, 40 + u32::try_from(pin).unwrap_or(0), [1.0, 1.2]),
                )
            })
            .collect();
        let ends = [
            first.fastened(CLAMP + 0.15, -1, arm::cable()),
            branch[1].fastened(CLAMP, 0, arm::cable()),
        ];
        wires.push(Wire::new(ends, Sort::Cable, 1.1));
        self.hang("wire_span_street_0", &wires);
        for n in 1..5 {
            let pair = [&branch[n], &branch[n + 1]];
            let name = format!("wire_span_street_{n}");
            self.span(
                map,
                &name,
                pair,
                seed + 300 + 10 * u32::try_from(n).unwrap_or(0),
            );
            if n < 4 {
                let wires = [0, 1, 2].map(|spool| {
                    let ends = pair.map(|post| post.fastened(RACK, 0, arm::spool(spool)));
                    let which = u32::try_from(spool + n * 5).unwrap_or(0);
                    Wire::new(ends, Sort::Covered, within(seed, 60 + which, [0.95, 1.3]))
                });
                self.hang(&format!("wire_houses_{n}"), &wires);
            }
        }
        // The rope that held the last pole that stands has come loose.
        let last = &branch[4];
        let top = last.side(ARM - 0.4, plus(last.foot, [0.0, 0.0, -4.0]));
        let anchor = plus(last.foot, [0.15, 0.0, -5.6]);
        self.make(mast::guy(
            Name::new(NAME, "guy_street", State::Broken),
            top,
            anchor,
            true,
        ));
        branch
    }

    /// The street lights with their poles, and what hangs over the two crossings.
    fn lights(&mut self, map: &Map, seed: u32, line: &[Post], branch: &[Post]) {
        // On the poles of the line: over the junction, along Alder Street, and one down the road.
        self.on_pole(&line[3], LIGHT, State::Kept, Some(Burns::Lit));
        self.on_pole(&line[4], LIGHT, State::Worn, None);
        for (n, needs) in [(2, Some(Burns::Lit)), (4, Some(Burns::Flickers))] {
            self.on_pole(&branch[n], LIGHT, branch[n].state, needs);
        }
        // Those with a pole of their own. On Alder Street they are of steel and get their wire from below, and on Second
        // Street they stand on wood.
        let mut wooden: Vec<Post> = Vec::new();
        for (spot, n) in map.spots(Spot::Light).into_iter().zip(0_u32..) {
            let state = nearest(map, spot.at).state;
            let foot = [
                spot.at[0],
                spot.at[1] + map.height(spot.at[0], spot.at[2]),
                spot.at[2],
            ];
            let yaw = spot.yaw - FRAC_PI_2;
            if foot[0].abs() < 10.0 {
                self.steel(foot, yaw, state.min(State::Broken), None);
                continue;
            }
            let last = wooden
                .iter()
                .any(|post| (post.foot[2] - foot[2]).abs() < 1.0);
            let state = if foot[0] < 0.0 && last {
                State::Ruined
            } else {
                State::Worn
            };
            wooden.push(Post {
                foot,
                yaw,
                lean: if state == State::Ruined {
                    [0.0; 2]
                } else {
                    lean(seed + 500 + n)
                },
                length: Length::Feet35,
                variant: n as usize,
                state,
                arm: state,
            });
        }
        // A light where the road stop begins.
        self.steel([51.3, 0.0, -7.2], FRAC_PI_2, State::Worn, Some(Burns::Lit));
        for post in &wooden {
            self.post(post);
            if post.state == State::Ruined {
                self.on_pole(post, LIGHT_35, State::Broken, Some(Burns::Dead));
                continue;
            }
            self.fasten(arm::rack_name(post.state, false), post, RACK_35, 0);
            self.on_pole(post, LIGHT_35, post.state, None);
        }
        self.feed(map, seed, &branch[3], &wooden);
        self.over_crossings(map, seed, line, branch);
    }

    /// The wires along Second Street that feed its lights, from the pole of Alder Street to the west and to the east.
    fn feed(&mut self, map: &Map, seed: u32, from: &Post, wooden: &[Post]) {
        for (n, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
            let mut before: Option<&Post> = None;
            for (step, post) in wooden
                .iter()
                .filter(|post| post.foot[0] * side > 0.0)
                .enumerate()
            {
                let name = format!("wire_feed_{}", n * 2 + step);
                let start = |spool: usize| match before {
                    Some(last) => last.fastened(RACK_35, 0, arm::spool(spool)),
                    None => from.fastened(RACK, if side < 0.0 { 0 } else { 2 }, arm::spool(spool)),
                };
                if post.state == State::Ruined {
                    let way = less(post.foot, before.unwrap_or(from).foot);
                    self.loose(map, &name, &[start(0), start(1)], way, Sort::Covered);
                    continue;
                }
                let wires = [0, 1].map(|spool| {
                    let ends = [start(spool), post.fastened(RACK_35, 0, arm::spool(spool))];
                    let which = u32::try_from(n * 9 + step * 3 + spool).unwrap_or(0);
                    Wire::new(ends, Sort::Covered, within(seed, 600 + which, [1.0, 1.2]))
                });
                self.hang(&name, &wires);
                before = Some(post);
            }
        }
    }

    /// A beacon over the junction and a lamp over the crossing in the town, each on a rope between two poles.
    fn over_crossings(&mut self, map: &Map, seed: u32, line: &[Post], branch: &[Post]) {
        let foot = [-6.25, 0.0, 7.6];
        self.steel(foot, -FRAC_PI_2, State::Kept, Some(Burns::Dead));
        let to = line[3].side(ROPE, foot);
        let way = less(to, foot);
        let from = plus(
            [foot[0], ROPE, foot[2]],
            times(unit([way[0], 0.0, way[2]]), 0.055),
        );
        self.rope(
            "wire_rope_junction",
            [from, to],
            Which::Beacon,
            State::Worn,
            Burns::Flickers,
        );
        // The other pole stands across the crossing from the third one of the street.
        let third = &branch[3];
        let at = [-6.25, 0.0, 2.0 * -110.0 * MODULE - third.foot[2]];
        let post = Post {
            foot: [at[0], map.height(at[0], at[2]), at[2]],
            yaw: 0.0,
            lean: lean(seed + 540),
            length: Length::Feet35,
            variant: 1,
            state: State::Worn,
            arm: State::Worn,
        };
        self.post(&post);
        let ends = [third.side(ROPE, post.foot), post.side(ROPE, third.foot)];
        self.rope(
            "wire_rope_crossing",
            ends,
            Which::Wave,
            State::Worn,
            Burns::Flickers,
        );
    }

    /// A rope between two poles with a lamp in its middle.
    fn rope(&mut self, name: &str, ends: [Point; 2], which: Which, state: State, burns: Burns) {
        let mut middle = [0, 1, 2].map(|n| f32::midpoint(ends[0][n], ends[1][n]));
        middle[1] -= DIP;
        let wires = [
            Wire::new([ends[0], middle], Sort::Bare, 0.6),
            Wire::new([middle, ends[1]], Sort::Bare, 0.6),
        ];
        self.hang(name, &wires);
        self.hung.push(Hung {
            which,
            at: less(middle, which.hangs()),
            turn: [0.0; 3],
            state,
            needs: Some(burns),
        });
    }

    fn on_pole(&mut self, post: &Post, high: f32, state: State, needs: Option<Burns>) {
        self.fasten(light::arm_name(state), post, high, 0);
        let mut turn = post.turn_above();
        turn[2] += light::droop(state);
        self.hung.push(Hung {
            which: Which::Wave,
            at: post.fastened(high, 0, light::arm_tip(state)),
            turn,
            state,
            needs,
        });
    }

    fn steel(&mut self, foot: Point, yaw: f32, state: State, needs: Option<Burns>) {
        // It stands on a slab, so it leans less than one of wood.
        let turn = [0.004, yaw, 0.006];
        self.stand(light::steel_name(state), foot, turn);
        let above = plus(turn, light::steel_turn(state));
        let needs = if state >= State::Broken {
            Some(Burns::Dead)
        } else {
            needs
        };
        self.hung.push(Hung {
            which: Which::Drop,
            at: plus(foot, Turn::new(turn).of(light::steel_tip(state))),
            turn: above,
            state,
            needs,
        });
    }

    /// The mast of each house, and the wire to it.
    fn houses(&mut self, map: &Map, branch: &[Post]) {
        for lot in map.lots() {
            let Holds::House { plan, .. } = lot.holds else {
                continue;
            };
            let standing = &branch[1..5];
            let near = |post: &&Post| (post.foot[2] - lot.front.at[2]).abs();
            let post = standing
                .iter()
                .min_by(|a, b| near(a).total_cmp(&near(b)))
                .expect("the street has poles");
            let quarters = if lot.front.at[0] < 0.0 { 0 } else { 2 };
            let from = post.fastened(RACK, quarters, arm::spool(0));
            let name = format!("service_drop_{}", lot.number);
            // Of lot 12 the foundation and the chimney are left, and the house of lot 15 has burnt.
            if lot.number == 12 || lot.number == 15 {
                let way = less(lot.front.at, [post.foot[0], 0.0, post.foot[2]]);
                self.loose(map, &name, &[from], way, Sort::Twisted);
                continue;
            }
            let foot = corner(lot, plan, post.foot);
            let state = lot.state;
            self.stand(mast::name(state), foot, [0.0, lot.front.yaw, 0.0]);
            let knob = plus(
                foot,
                Turn::new([0.0, lot.front.yaw, 0.0]).of(mast::knob(state)),
            );
            let far = less(knob, from);
            if state == State::Ruined || far[0] * far[0] + far[2] * far[2] > 34.0 * 34.0 {
                let way = less(post.foot, foot);
                self.loose(map, &name, &[knob], way, Sort::Twisted);
            } else {
                self.hang(&name, &[Wire::new([from, knob], Sort::Twisted, 1.0)]);
            }
        }
    }
}

/// The corner of the house on a lot that is nearest to a pole, where its mast stands, on the ground of the lot.
pub(super) fn corner(lot: &Lot, plan: char, pole: Point) -> Point {
    let half = wide(plan) * MODULE / 2.0 + ASIDE;
    let both = [-half, half].map(|x| {
        let inner = crate::kit::Frame::at(x, 0.0, FRONT + BEHIND);
        lot.front.on(inner).at
    });
    let far = |at: &Point| (at[2] - pole[2]).abs();
    if far(&both[0]) < far(&both[1]) {
        both[0]
    } else {
        both[1]
    }
}

/// How a pole leans: up to 4 degrees, to any side, and no two alike.
fn lean(seed: u32) -> [f32; 2] {
    let far = within(seed, 1, [0.5, 3.2]).to_radians();
    let [sine, cosine] = crate::kit::sine_and_cosine(chance(seed, 2) * 2.0 * PI);
    [far * cosine, far * sine]
}

fn posts(map: &Map, frames: &[crate::kit::Frame], states: &[State], seed: u32) -> Vec<Post> {
    let each = frames.iter().zip(states).zip(0_u32..);
    each.map(|((frame, state), n)| {
        let [x, y, z] = frame.at;
        Post {
            foot: [x, y + map.height(x, z), z],
            yaw: frame.yaw,
            lean: lean(seed + 30 + n),
            length: Length::Feet40,
            variant: (n + seed) as usize,
            state: *state,
            arm: *state,
        }
    })
    .collect()
}

/// The lot that is nearest to a place.
fn nearest(map: &Map, at: Point) -> &Lot {
    let far = |lot: &&Lot| {
        let [x, z] = [0, 1].map(|n| lot.corner[n] + lot.size[n] / 2.0);
        (x - at[0]).powi(2) + (z - at[2]).powi(2)
    };
    map.lots()
        .iter()
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .expect("the town has lots")
}
