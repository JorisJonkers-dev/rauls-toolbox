// SPDX-License-Identifier: GPL-3.0-only

//! What lies beside the road of a street: the kerb with its concrete gutter, a strip of earth, and the walk of slabs. A
//! piece begins at the face of the kerb, which is its outside at Z 0, and goes to the lots along +Z.

use super::net::{
    Dice, Flat, Look, Net, Point, lump, mix, parts, push, scatter, shade, steps, tuft, unit,
    wander, wave,
};
use super::road::{SAND, inner, on_sand, sand};
use super::section::{HALF, INCH, KERB, LONG, PAN, REVEAL, STRIP, WALK, beside, street};
use crate::kit::{Frame, MODULE, Material, Name, Part, Piece, Socket, Solid, State, Surface};
use crate::map::noise::smooth;

/// How many different pieces of the same length there are in a state.
pub(super) const VARIANTS: u8 = 4;

/// The concrete of the walk. Two of them serve the four states.
pub(super) const fn slabs(state: State) -> Surface {
    Surface::new(Material::Slabs, two(state))
}

/// The concrete of the kerb.
pub(super) const fn kerbs(state: State) -> Surface {
    Surface::new(Material::Kerb, two(state))
}

const fn two(state: State) -> State {
    match state {
        State::Kept | State::Worn => State::Worn,
        State::Broken | State::Ruined => State::Broken,
    }
}

/// How high a film lies over the flat land at least, where it ends.
pub(super) const OVER_LAND: f32 = 0.008;

/// The earth of the strip: the same as that of the land.
pub(super) const fn earth() -> Surface {
    Surface::new(Material::DryEarth, State::Worn)
}

/// The place in the picture of a point of one slab, `on` going from 0 to 1 along and across it. The tile has four slabs, and
/// each lies in it in four ways, so sixteen look different.
fn on_slab(on: Flat, which: u8) -> [f32; 2] {
    let [mut u, mut v] = on;
    if which & 1 == 1 {
        u = 1.0 - u;
    }
    if which & 2 == 2 {
        v = 1.0 - v;
    }
    let [right, down] = [(which >> 2) & 1, (which >> 3) & 1].map(f32::from);
    [f32::midpoint(u, right), f32::midpoint(v, down)]
}

/// A slab that lies in its place, sinks, leans or breaks.
pub(super) struct Slab {
    /// Its corner, and the one across.
    pub(super) from: Flat,
    pub(super) to: Flat,
    /// How far its middle is above where it was laid, and how it leans along and across, in metres for each metre.
    pub(super) up: f32,
    pub(super) leans: Flat,
    /// Which of the sixteen looks it has.
    pub(super) look: u8,
    /// How light it is.
    pub(super) light: f32,
    /// The part of it that a crack cuts off, and how far that has sunk.
    pub(super) cut: Option<[f32; 2]>,
    pub(super) seed: u32,
}

impl Slab {
    /// Adds it. `height` is where the top was laid.
    pub(super) fn draw(&self, part: &mut Part, height: &dyn Fn(Flat) -> f32) {
        let middle = [0, 1].map(|n| f32::midpoint(self.from[n], self.to[n]));
        let size = [0, 1].map(|n| self.to[n] - self.from[n]);
        let lies = |at: Flat, sunk: f32| {
            let lean = [0, 1].map(|n| self.leans[n] * (at[n] - middle[n]));
            height(at) + self.up + lean[0] + lean[1] - sunk
        };
        let mut dice = Dice::new(self.seed);
        // Half of a joint is on each side.
        let gap = 0.005;
        let [low, high] = [self.from.map(|n| n + gap), self.to.map(|n| n - gap)];
        let mut outlines: Vec<(Vec<Flat>, f32)> = Vec::new();
        let corners = [low, [low[0], high[1]], high, [high[0], low[1]]];
        if let Some([part_of, sunk]) = self.cut {
            // The crack goes across from one long side to the other.
            let x = mix(low[0], high[0], part_of);
            let to = x + dice.between(-0.3, 0.3) * size[0];
            let way = wander([x, low[1]], [to, high[1]], 0.13, 0.9, &mut dice);
            let aside = |by: f32| move |at: &Flat| [at[0] + by, at[1]];
            let mut left = vec![corners[0], corners[1]];
            left.extend(way.iter().rev().map(aside(-0.006)));
            let mut right = vec![corners[2], corners[3]];
            right.extend(way.iter().map(aside(0.006)));
            outlines.push((left, 0.0));
            outlines.push((right, sunk));
        } else {
            outlines.push((corners.to_vec(), 0.0));
        }
        for (outline, sunk) in outlines {
            self.block(part, &outline, |at| lies(at, sunk), size);
        }
    }

    /// A flat stone with this outline, which goes round against the clock when seen from above, with a cut edge.
    fn block(&self, part: &mut Part, outline: &[Flat], up: impl Fn(Flat) -> f32, size: Flat) {
        let count = outline.len();
        let centre = [0, 1].map(|n| {
            let sum: f32 = outline.iter().map(|at| at[n]).sum();
            #[allow(clippy::cast_precision_loss, reason = "an outline has few corners")]
            let all = count as f32;
            sum / all
        });
        let look = |at: Flat, light: f32| Look {
            uv: on_slab([0, 1].map(|n| (at[n] - self.from[n]) / size[n]), self.look),
            tint: shade([1.0, 0.97, 0.91], self.light * light, 1.0),
        };
        let bevel = 0.012;
        let inward = |n: usize| {
            let [back, here, on] =
                [(n + count - 1) % count, n, (n + 1) % count].map(|n| outline[n]);
            let side = |a: Flat, b: Flat| {
                let long = super::net::apart(a, b).max(1e-6);
                [(a[1] - b[1]) / -long, (b[0] - a[0]) / -long]
            };
            let [first, second] = [side(back, here), side(here, on)];
            let sum = [0, 1].map(|n| first[n] + second[n]);
            let turn = 1.0 + first[0] * second[0] + first[1] * second[1];
            [0, 1].map(|n| sum[n] / turn.max(0.3))
        };
        let inner: Vec<Flat> = (0..count)
            .map(|n| {
                let way = inward(n);
                [0, 1].map(|k| outline[n][k] + way[k] * bevel)
            })
            .collect();
        let [left, right, near, far] = [
            [centre[0] - 0.01, centre[1]],
            [centre[0] + 0.01, centre[1]],
            [centre[0], centre[1] - 0.01],
            [centre[0], centre[1] + 0.01],
        ]
        .map(&up);
        let normal = unit([(left - right) / 0.02, 1.0, (near - far) / 0.02]);
        let top: Vec<u32> = inner
            .iter()
            .map(|at| push(part, [at[0], up(*at), at[1]], normal, look(*at, 1.0)))
            .collect();
        let middle = push(
            part,
            [centre[0], up(centre), centre[1]],
            normal,
            look(centre, 1.0),
        );
        for n in 0..count {
            let on = (n + 1) % count;
            part.triangles.push([middle, top[n], top[on]]);
            let [a, b] = [n, on].map(|n| outline[n]);
            let way = inward(n);
            let out = unit([-way[0], 0.0, -way[1]]);
            let soft = unit([out[0] * 0.7, 0.7, out[2] * 0.7]);
            // Its cut side gets light from the ground before it.
            let foot = unit([out[0], 0.45, out[2]]);
            let mut edge = |at: Flat, down: f32, normal: Point, light: f32| {
                push(part, [at[0], up(at) - down, at[1]], normal, look(at, light))
            };
            let rim = [
                edge(a, bevel * 0.8, soft, 0.90),
                edge(b, bevel * 0.8, soft, 0.90),
            ];
            let foot = [edge(a, 0.09, foot, 0.74), edge(b, 0.09, foot, 0.74)];
            part.triangles.extend([
                [top[n], rim[0], rim[1]],
                [top[n], rim[1], top[on]],
                [rim[0], foot[0], foot[1]],
                [rim[0], foot[1], rim[1]],
            ]);
        }
    }
}

/// How a kerb lies: how much lower it is than a whole one at a place along it, and how much of its edge has gone there.
pub(super) struct Kerb<'a> {
    pub(super) long: f32,
    /// From 0, a whole kerb, to 1, one that cars go over.
    pub(super) low: &'a dyn Fn(f32) -> f32,
    pub(super) state: State,
    pub(super) seed: u32,
    /// Where a point along it and across it is in the piece.
    pub(super) bend: &'a dyn Fn(f32, f32) -> Flat,
    /// How high the road is there.
    pub(super) floor: &'a dyn Fn(f32, f32) -> f32,
}

/// The kerb across, from the asphalt to the earth behind it: how far from its face, how high from the gutter up to its top
/// as a part, and how far down in the picture of the material.
const ACROSS: [([f32; 2], f32); 9] = [
    ([-PAN, 0.0], 1.0),
    ([-PAN + 0.012, 0.0], 0.985),
    ([-0.02, 0.0], 0.82),
    ([-0.008, 0.06], 0.80),
    ([0.010, 0.80], 0.46),
    ([0.018, 0.93], 0.42),
    ([0.034, 1.0], 0.39),
    ([KERB - 0.012, 1.0], 0.04),
    ([KERB, 0.45], 0.0),
];

impl Kerb<'_> {
    pub(super) fn draw(&self, part: &mut Part) {
        let mut dice = Dice::new(self.seed);
        // Cast in pieces of about 5 feet.
        let count = steps(self.long / (5.0 * 12.0 * INCH));
        let bad = matches!(self.state, State::Broken | State::Ruined);
        let much = match self.state {
            State::Kept => 0.002,
            State::Worn => 0.006,
            State::Broken | State::Ruined => 0.022,
        };
        for number in 0..count {
            let [from, to] =
                [number, number + 1].map(|n| self.long * f32::from(n) / f32::from(count));
            let (half_tile, turned) = (f32::from(dice.below(2)) * 0.5, dice.part() < 0.5);
            let light = dice.between(0.76, 0.88);
            // The ends of a piece of the kit stay where they are.
            let lies = |x: f32| {
                if x > 0.05 && x < self.long - 0.05 {
                    1.0
                } else {
                    0.0
                }
            };
            let [sinks, leans, slides] = [-much, much, much].map(|by| dice.between(-0.2, 1.0) * by);
            let gone = bad && dice.part() < 0.30;
            let bite = dice.between(0.25, 0.75);
            let slices = steps((to - from) / if bad { 0.14 } else { 0.32 });
            let mut before: Option<Vec<[u32; 2]>> = None;
            for piece in parts(slices) {
                let x = mix(from + 0.004, to - 0.004, piece);
                // Chips along the edge, and in a broken one a bite out of it.
                let rough = wave([x, 7.0], 0.09, self.seed + 1).max(0.0);
                let chip = rough * rough * if bad { 0.05 } else { 0.016 };
                let near_bite = 1.0 - smooth((piece - bite).abs(), 0.10, 0.30);
                let bite = if gone {
                    near_bite * (0.09 + 0.03 * wave([x, 1.0], 0.1, self.seed))
                } else {
                    0.0
                };
                let low = (self.low)(x);
                let on = lies(x);
                let profile: Vec<Point> = ACROSS
                    .iter()
                    .map(|([across, up], _)| {
                        let edge = if (0.3..0.95).contains(up) || (0.0..0.05).contains(across) {
                            1.0
                        } else {
                            0.0
                        };
                        let floor = (self.floor)(x, across.min(0.0))
                            + if *across < -0.1 { 0.004 } else { 0.0 };
                        let whole = up * REVEAL * (1.0 - 0.82 * low);
                        let taken = (chip * edge * up + bite * up).min(whole.max(0.0));
                        let tilt = on * up * (sinks + leans * (piece - 0.5));
                        let back = on * up * slides
                            + taken * edge * 0.6
                            + low * 0.05 * f32::from(u8::from(*up > 0.5));
                        let at = (self.bend)(x, across + back);
                        [at[0], floor + whole - taken + tilt, at[1]]
                    })
                    .collect();
                let across = {
                    // Along the kerb at this place.
                    let [a, b] = [(self.bend)(x - 0.01, 0.0), (self.bend)(x + 0.01, 0.0)];
                    unit([b[0] - a[0], 0.0, b[1] - a[1]])
                };
                let tile = |v: f32| {
                    let along = (x - from) / (to - from);
                    let along = if turned { 1.0 - along } else { along };
                    [half_tile + 0.5 * mix(0.004, 0.996, along), v]
                };
                let row: Vec<[u32; 2]> = profile
                    .iter()
                    .enumerate()
                    .map(|(n, at)| {
                        // One normal for the side before the point and one for that after it, or one for both where it is round.
                        let side = |a: Point, b: Point| {
                            let up = super::net::cross(super::net::less(b, a), across);
                            unit(up)
                        };
                        let back = side(profile[n.max(1) - 1], profile[n.max(1)]);
                        let on = side(profile[n.min(7)], profile[n.min(7) + 1]);
                        let round = matches!(n, 3 | 5 | 6);
                        let dark = match n {
                            0 => 0.55,
                            8 => 0.72,
                            2 | 3 => 0.62,
                            4 => 0.86,
                            _ => 1.0,
                        };
                        let [_, v] = [0.0, ACROSS[n].1];
                        let look = Look {
                            uv: tile(v),
                            tint: shade([1.0, 0.97, 0.91], light * dark, 1.0),
                        };
                        if round {
                            let both = unit([0, 1, 2].map(|k| back[k] + on[k]));
                            let one = push(part, *at, both, look);
                            [one, one]
                        } else {
                            [push(part, *at, back, look), push(part, *at, on, look)]
                        }
                    })
                    .collect();
                if let Some(old) = before {
                    for n in 0..row.len() - 1 {
                        let [a, b] = [old[n][1], old[n + 1][0]];
                        let [c, d] = [row[n][1], row[n + 1][0]];
                        part.triangles.extend([[a, b, d], [a, d, c]]);
                    }
                }
                before = Some(row);
            }
        }
    }
}

/// What of a side is made: the kerb with the strip and the walk.
pub(super) enum Side {
    /// A walk of this many modules.
    Walk(u8),
    /// Three modules where cars go over the kerb.
    Drive,
}

/// A piece of a side, along +X from X 0.
pub(super) fn side(name: Name, side: &Side, seed: u32) -> Piece {
    let state = name.state;
    let modules = match side {
        Side::Walk(modules) => *modules,
        Side::Drive => 3,
    };
    let long = f32::from(modules) * MODULE;
    let drive = matches!(side, Side::Drive);
    // Between the two flares the kerb is low.
    let low = |x: f32| {
        if drive {
            smooth(x, 0.12, 0.62) * (1.0 - smooth(x, long - 0.62, long - 0.12))
        } else {
            0.0
        }
    };
    let mut dice = Dice::new(seed);
    let mut stone = Part::new(kerbs(state));
    let kerb = Kerb {
        long,
        low: &low,
        state,
        seed: seed + 1,
        bend: &|x, across| [x, across],
        floor: &|_, across| street(HALF + across),
    };
    kerb.draw(&mut stone);

    let mut walk = Part::new(slabs(state));
    let top = |at: Flat| beside(at[1]);
    let much = match state {
        State::Kept => 0.003,
        State::Worn => 0.010,
        State::Broken => 0.013,
        State::Ruined => 0.018,
    };
    let count = steps(long / (5.0 * 12.0 * INCH));
    for number in 0..count {
        let [from, to] = [number, number + 1].map(|n| long * f32::from(n) / f32::from(count));
        let missing = state == State::Ruined && !drive && dice.part() < 0.25;
        let edge = number == 0 || number + 1 == count;
        let lifts = if dice.part() < 0.25 { 2.2 } else { 1.0 };
        let cracked = match state {
            State::Kept => 0.0,
            State::Worn => 0.25,
            State::Broken | State::Ruined => 0.6,
        };
        let slab = Slab {
            from: [from, STRIP],
            to: [to, WALK],
            up: dice.between(-0.5, 0.8) * much * if edge { 0.7 } else { lifts },
            leans: [0, 1].map(|_| dice.between(-1.0, 1.0) * much * if edge { 0.8 } else { lifts }),
            look: dice.below(16),
            light: dice.between(0.84, 1.0),
            cut: (dice.part() < cracked)
                .then(|| [dice.between(0.3, 0.7), dice.between(0.2, 1.2) * much]),
            seed: seed + 10 + u32::from(number),
        };
        if !missing {
            slab.draw(&mut walk, &top);
        }
    }
    if drive {
        // The concrete between the gutter and the walk, in two halves with a joint.
        let ramp = |at: Flat| {
            let rise = smooth(at[1], KERB, STRIP);
            let [near, far] = [street(HALF) + 0.036, beside(STRIP) + 0.004];
            mix(
                near,
                far,
                0.35 * rise + 0.65 * (at[1] - KERB) / (STRIP - KERB),
            )
        };
        for (number, ends) in (0_u32..).zip([[0.40, 0.5 * long], [0.5 * long, long - 0.40]]) {
            let slab = Slab {
                from: [ends[0], KERB + 0.004],
                to: [ends[1], STRIP],
                up: dice.between(-0.5, 0.5) * much,
                leans: [0, 1].map(|_| dice.between(-0.5, 0.5) * much),
                look: dice.below(16),
                light: dice.between(0.62, 0.78),
                cut: (state != State::Kept).then(|| [dice.between(0.3, 0.7), 0.5 * much]),
                seed: seed + 30 + number,
            };
            slab.draw(&mut walk, &ramp);
        }
    }

    let beside_it = strip(state, long, drive, seed + 60, &mut dice);
    let mut piece = Piece::new(name);
    piece.near = vec![stone, walk];
    piece.near.extend(beside_it);
    piece.near.retain(|part| !part.triangles.is_empty());
    piece.solid = vec![solid(long, drive)];
    piece.sockets = vec![Socket {
        name: "next",
        at: Frame::at(long, 0.0, 0.0),
    }];
    piece
}

/// The earth between the kerb and the walk, what grows there and behind the walk, and the sand on all of it. The sand behind
/// the walk gets thin where the land begins, so nobody sees an edge there.
fn strip(state: State, long: f32, drive: bool, seed: u32, dice: &mut Dice) -> [Part; 3] {
    let mut ground = Part::new(earth());
    let [mut weeds, mut loose] = [sand(), sand()].map(Part::new);
    let count = steps(long / 0.42);
    let bumps = match state {
        State::Kept => 0.008,
        State::Worn => 0.016,
        State::Broken | State::Ruined => 0.024,
    };
    // Between the kerb and the walk the earth lies lower than both, and it is bare where people cut across it.
    let height = |at: Flat| {
        let part = (at[1] - KERB) / (STRIP - KERB);
        let free = inner(at[0], long) * bumps;
        let sag = if part < 1.0 {
            0.020 * smooth(part * (1.0 - part), 0.0, 0.2)
        } else {
            0.0
        };
        let slope = if part < 1.0 {
            beside(at[1])
        } else {
            beside(at[1]) + 0.012
        };
        let deep = if drive {
            street(HALF) - beside(0.0) + 0.02
        } else {
            0.0
        };
        let drop = if part < 1.0 {
            deep * (1.0 - part) * low_at(at[0], long, drive)
        } else {
            0.0
        };
        slope - 0.018 - sag + drop + free * (wave(at, 0.55, seed) + 0.5 * wave(at, 0.2, seed + 1))
    };
    let mut nets = Vec::new();
    for (from, to, across) in [(KERB - 0.01, STRIP + 0.02, 4), (WALK - 0.03, WALK + 1.0, 3)] {
        let points = scatter([0.0, from], [long, to], [count, across], dice);
        nets.push(Net::over(&points, height, |_| true));
    }
    let look = |at: Point| {
        let at = [at[0], at[2]];
        let edge =
            0.22 * (1.0 - smooth((at[1] - KERB).abs().min((at[1] - STRIP).abs()), 0.0, 0.15));
        let light = 0.90 + 0.10 * inner(at[0], long) * wave(at, 0.8, seed + 2) - edge;
        Look {
            uv: earth().uv(at[0] * 0.96 + at[1] * 0.28, at[1] * 0.96 - at[0] * 0.28),
            tint: shade([0.97, 0.95, 0.93], light, 1.0),
        }
    };
    nets[0].draw(&mut ground, look, |_| true, |_| None);
    for at in &mut nets[1].at {
        at[1] = at[1].max(OVER_LAND);
    }
    let look = |at: Point| {
        let at = [at[0], at[2]];
        let ends = WALK + 0.75 + 0.22 * inner(at[0], long) * wave([at[0], 4.0], 0.7, seed + 3);
        Look {
            uv: on_sand(at),
            tint: shade(SAND, 0.94, 0.96 * (1.0 - smooth(at[1], ends - 0.55, ends))),
        }
    };
    nets[1].draw(&mut loose, look, |_| true, |_| None);
    // Weeds along the edges first: at the back of the kerb, in the joints of the walk and behind it.
    let (tufts, high, blades) = match state {
        State::Kept => (3_u8, 0.13, 7),
        State::Worn => (6, 0.20, 8),
        State::Broken => (8, 0.30, 9),
        State::Ruined => (6, 0.30, 9),
    };
    let tufts = steps(f32::from(tufts) * long / LONG);
    for number in 0..tufts {
        let x = dice.between(0.05, long - 0.05);
        let across = match number % 4 {
            0 => KERB + dice.between(0.0, 0.05),
            1 => STRIP - dice.between(0.0, 0.07),
            2 => mix(KERB, STRIP, dice.part()),
            _ => WALK + dice.between(0.0, 0.25),
        };
        if drive && across < STRIP && low_at(x, long, true) > 0.3 {
            continue;
        }
        let tall = high * dice.between(0.4, 1.0);
        let net = &nets[usize::from(across > STRIP + 0.1)];
        let at = [x, net.height([x, across]), across];
        tuft(&mut weeds, at, tall, blades + dice.below(5), dice);
    }
    // Weeds and dirt in the joints of the walk.
    let joints = steps(long / (5.0 * 12.0 * INCH));
    for joint in 1..joints {
        let x = long * f32::from(joint) / f32::from(joints);
        if state != State::Kept && dice.part() < 0.7 {
            let across = dice.between(STRIP + 0.1, WALK - 0.1);
            let at = [x, beside(across) - 0.01, across];
            tuft(
                &mut weeds,
                at,
                0.5 * high * dice.between(0.4, 1.0),
                5 + dice.below(4),
                dice,
            );
        }
    }
    if matches!(state, State::Broken | State::Ruined) {
        for _ in 0..steps(5.0 * long / LONG) {
            let on = [dice.between(0.1, long - 0.1), dice.between(KERB, STRIP)];
            let at = [on[0], nets[0].height(on), on[1]];
            lump(
                &mut ground,
                at,
                dice.between(0.015, 0.05),
                dice.between(0.8, 1.0),
                dice,
            );
        }
    }
    drifts(&mut loose, state, long, seed, dice);
    [ground, weeds, loose]
}

/// How low the kerb is at a place along a piece.
fn low_at(x: f32, long: f32, drive: bool) -> f32 {
    if drive {
        smooth(x, 0.12, 0.62) * (1.0 - smooth(x, long - 0.62, long - 0.12))
    } else {
        0.0
    }
}

/// Sand that lies on the walk and against its edges, solid where it is thick and gone where it ends.
fn drifts(loose: &mut Part, state: State, long: f32, seed: u32, dice: &mut Dice) {
    let from = STRIP - 0.12;
    let points = scatter(
        [0.0, from],
        [long, WALK + 0.3],
        [steps(long / 0.42), 6],
        dice,
    );
    let much = match state {
        State::Kept => -0.55,
        State::Worn => -0.25,
        State::Broken => 0.0,
        State::Ruined => 0.75,
    };
    let solid = |at: Flat| {
        let ends = [at[1] - from, WALK + 0.3 - at[1]];
        let ends = smooth(ends[0].min(ends[1]), 0.0, 0.2);
        let near = (at[1] - STRIP).abs().min((at[1] - WALK).abs());
        let edge = 0.7 * (1.0 - smooth(near, 0.05, 0.4));
        let cloud = wave(at, 0.9, seed + 7) + 0.4 * wave(at, 0.3, seed + 8);
        let inner = if state == State::Ruined {
            1.0
        } else {
            inner(at[0], long)
        };
        ends * smooth(cloud + edge + much, 0.15, 1.0) * inner
    };
    let up = |at: Flat| {
        beside(at[1].min(WALK))
            + 0.010
            + 0.022 * solid(at) * if state == State::Ruined { 1.8 } else { 1.0 }
    };
    let net = Net::over(&points, up, |_| true);
    let look = |at: Point| {
        let at = [at[0], at[2]];
        Look {
            uv: on_sand(at),
            tint: shade(SAND, 0.95, 0.92 * solid(at)),
        }
    };
    net.draw(loose, look, |at| solid([at[0], at[2]]) > 0.03, |_| None);
}

/// What one walks on: the gutter, the kerb and the walk.
fn solid(long: f32, drive: bool) -> Solid {
    let floor = street(HALF);
    let row = [
        [-PAN, street(HALF - PAN)],
        [0.0, floor],
        [0.02, if drive { floor + 0.03 } else { 0.0 }],
        [STRIP, beside(STRIP)],
        [WALK, beside(WALK - 1e-3)],
        [WALK + 0.6, 0.01],
        [WALK + 1.0, -0.09],
    ];
    let mut points = Vec::new();
    let mut triangles = Vec::new();
    for (number, [across, up]) in (0_u32..).zip(row) {
        points.extend([0.0, long].map(|x| [x, up, across]));
        if number > 0 {
            let a = 2 * number - 2;
            triangles.extend([[a, a + 2, a + 3], [a, a + 3, a + 1]]);
        }
    }
    Solid::Mesh(points, triangles)
}
