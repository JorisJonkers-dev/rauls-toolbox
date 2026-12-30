// SPDX-License-Identifier: GPL-3.0-only

//! The wooden pole: a tapered log with splits along the grain, climbing steps, a ground wire below a strip of wood, a plate
//! with its number, staples and what is left of posters. It stands with the middle of its foot at 0, 0, and its street side
//! is -X.

use std::f32::consts::{FRAC_PI_2, TAU};

use super::plan::CLAMP;
use super::shape::{
    Corner, DARK, DULL, Point, RUSTY, Tint, WHITE, beam, between, chance, less, metal, over, plus,
    point, rod, shard, skin, times, triangle, turn_about, unit, within, wood,
};
use super::{NAME, STATES, arm, digits};
use crate::kit::{
    Frame, Material, Name, Part, Piece, Socket, Solid, State, Surface, sine_and_cosine,
};

/// The two lengths of the plan, 35 and 40 feet, without the 6 feet that are in the ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Length {
    /// For street lights.
    Feet35,
    /// For the line.
    Feet40,
}

impl Length {
    /// From the ground to the top.
    pub(super) const fn high(self) -> f32 {
        match self {
            Self::Feet35 => 29.0 * 0.3048,
            Self::Feet40 => 34.0 * 0.3048,
        }
    }

    const fn word(self) -> &'static str {
        match self {
            Self::Feet35 => "pole_35",
            Self::Feet40 => "pole_40",
        }
    }

    const fn variants(self) -> &'static [&'static str] {
        match self {
            Self::Feet35 => &["a", "b"],
            Self::Feet40 => &["a", "b", "c"],
        }
    }
}

/// Its radius at the ground and at the top: 0.30 and 0.19 metres across, as the plan says.
const FOOT: f32 = 0.150;
const HEAD: f32 = 0.095;
/// How far a pole goes on below the ground, so that it stands in it when it leans.
const BELOW: f32 = -0.35;
/// Where a pole breaks off. The top is still on the splinters and lies with its end on the ground.
pub(super) const BREAK: f32 = 3.1;
/// How high the stump of a fallen pole is.
const STUMP: f32 = 0.55;

/// The radius of a pole at a height.
pub(super) fn radius(length: Length, y: f32) -> f32 {
    between(FOOT, HEAD, (y / length.high()).clamp(0.0, 1.0))
}

/// The name of a pole.
pub(super) fn name(length: Length, variant: usize, state: State) -> Name {
    let variants = length.variants();
    let variant = variants[variant % variants.len()];
    Name::new(NAME, &format!("{}_{variant}", length.word()), state)
}

/// What the upper part of a pole does when it is broken: a turn about a point on the pole. What is fastened there goes with
/// it. A whole pole has none.
pub(super) fn fold(length: Length, state: State) -> Option<(Point, Point)> {
    match state {
        State::Kept | State::Worn => None,
        // The top lies on the ground on the side away from the street, and the shorter one lies the steeper.
        State::Broken => {
            let turn = match length {
                Length::Feet35 => -123.6_f32,
                Length::Feet40 => -115.8,
            };
            Some(([0.0, BREAK, 0.0], [0.0, 0.0, turn.to_radians()]))
        }
        // It fell along the street, and lies.
        State::Ruined => Some(([0.12, 0.17, -0.45], [-91.0_f32.to_radians(), 0.0, 0.05])),
    }
}

/// All poles, in every state.
pub(super) fn pieces(seed: u32) -> Vec<Piece> {
    let mut all = Vec::new();
    for length in [Length::Feet35, Length::Feet40] {
        for variant in 0..length.variants().len() {
            for state in STATES {
                all.push(piece(length, variant, state, seed));
            }
        }
    }
    all
}

/// A split along the grain.
struct Split {
    /// Where around the log.
    turn: f32,
    from: f32,
    to: f32,
    wide: f32,
}

impl Split {
    /// How wide it is at a height.
    fn wide(&self, y: f32) -> f32 {
        let part = ((y - self.from) / (self.to - self.from)).clamp(0.0, 1.0);
        self.wide * 4.0 * part * (1.0 - part)
    }
}

/// A log along Y: its radii belong to a whole pole of this length.
struct Log {
    length: Length,
    seed: u32,
    from: f32,
    to: f32,
    /// Whether it ends in splinters below and above.
    torn: [bool; 2],
    splits: Vec<Split>,
}

/// How many points a ring has without the splits.
const SIDES: u16 = 12;

impl Log {
    fn new(length: Length, seed: u32, state: State, [from, to]: [f32; 2], torn: [bool; 2]) -> Self {
        let wide = between(0.007, 0.022, state.wear());
        let splits = (0..3_u16).map(|n| {
            let which = u32::from(n) * 7 + 20;
            let whole = to - from;
            let start = from + whole * within(seed, which, [-0.15, 0.45]);
            Split {
                turn: (f32::from(n) + within(seed, which + 1, [0.15, 0.85])) / 3.0 * TAU,
                from: start,
                to: start + whole * within(seed, which + 2, [0.35, 0.8]),
                wide: wide * within(seed, which + 3, [0.6, 1.3]),
            }
        });
        Self {
            length,
            seed,
            from,
            to,
            torn,
            splits: splits.collect(),
        }
    }

    /// The middle of the log at a height: no pole is straight.
    fn middle(&self, y: f32) -> Point {
        let part = (y / self.length.high()).clamp(0.0, 1.0);
        let bow = 4.0 * part * (1.0 - part);
        let [sine, cosine] = sine_and_cosine(chance(self.seed, 1) * TAU);
        let far = within(self.seed, 2, [0.02, 0.06]);
        let [wave, _] = sine_and_cosine(y * 1.9 + self.seed_turn(3));
        [cosine * far * bow + 0.006 * wave, y, sine * far * bow]
    }

    fn seed_turn(&self, which: u32) -> f32 {
        chance(self.seed, which) * TAU
    }

    /// A point on its side, `out` metres above it, at an angle against the clock from +X, seen from above.
    fn side(&self, turn: f32, y: f32, out: f32) -> Point {
        let [sine, cosine] = sine_and_cosine(turn);
        let [oval, _] = sine_and_cosine(2.0 * turn + self.seed_turn(4) + 0.25 * y);
        let [lobe, _] = sine_and_cosine(3.0 * turn + self.seed_turn(5) - 0.4 * y);
        let round = 1.0 + 0.022 * oval + 0.016 * lobe;
        let far = radius(self.length, y) * round + out;
        plus(self.middle(y), [cosine * far, 0.0, -sine * far])
    }

    /// Dark with creosote and damp at the foot, bleached above.
    fn tint(&self, turn: f32, y: f32) -> Tint {
        let foot = (1.0 - y / 2.6).clamp(0.0, 1.0);
        let ring = (1.0 - (y - 0.05).abs() / 0.30).clamp(0.0, 1.0);
        // It bled more on one side.
        let [side, _] = sine_and_cosine(turn + self.seed_turn(6));
        let above = (y / self.length.high()).clamp(0.0, 1.0);
        let light =
            0.84 + 0.14 * above - 0.34 * foot * (0.8 + 0.2 * side) - 0.10 * ring + 0.03 * side;
        let [red, green, blue, solid] = over(WHITE, light);
        // Brown below, where the creosote sank to, and grey above, where the sun took it.
        let less = |part: u8, by: f32| over([part; 4], 1.0 - by * (1.0 - above))[0];
        [red, less(green, 0.07), less(blue, 0.16), solid]
    }

    /// The heights at which the log has a ring.
    fn heights(&self) -> Vec<f32> {
        let mut all = vec![self.from, self.to];
        all.extend([0.0, 0.3, 1.0, 2.2, 3.8, 5.6, 7.4, 9.0]);
        for split in &self.splits {
            let half = f32::midpoint(split.from, split.to);
            all.extend([split.from, half, split.to]);
        }
        all.retain(|y| (self.from..=self.to).contains(y));
        all.sort_by(f32::total_cmp);
        // Rings that are nearly at one height are one.
        let mut kept: Vec<f32> = Vec::new();
        for y in all {
            if kept.last().is_none_or(|last| y - last > 0.22) {
                kept.push(y);
            }
        }
        if let Some(last) = kept.last_mut() {
            *last = self.to;
        }
        kept
    }

    /// The angles of a ring, with the split that opens there.
    fn around(&self) -> Vec<(f32, Option<usize>)> {
        let mut all = Vec::new();
        let count = self.splits.len();
        for (n, split) in self.splits.iter().enumerate() {
            let next = &self.splits[(n + 1) % count];
            let mut to = next.turn;
            if n + 1 == count {
                to += TAU;
            }
            all.push((split.turn, Some(n)));
            let between_them = SIDES / 3;
            for step in 1..=between_them {
                let part = f32::from(step) / f32::from(between_them + 1);
                all.push((between(split.turn, to, part), None));
            }
        }
        all.push((self.splits[0].turn + TAU, Some(0)));
        all
    }

    /// How far a torn end goes beyond its height at an angle: long splinters beside short ones.
    fn tear(&self, end: usize, step: usize) -> f32 {
        let which = 100 + u32::try_from(end * 40 + step).unwrap_or(0);
        let one = chance(self.seed, which);
        // The last point of a ring is the first one again.
        let long = if step.is_multiple_of(3) { 0.62 } else { 0.24 };
        one * one * long
    }

    /// One ring at a height. Where a split is open it goes in and out again.
    fn ring(&self, y: f32) -> Vec<Corner> {
        let around = self.around();
        let last = around.len() - 1;
        let mut ring = Vec::new();
        for (step, (turn, split)) in around.into_iter().enumerate() {
            let mut at = y;
            for (end, there) in [self.from, self.to].into_iter().enumerate() {
                if self.torn[end] && (y - there).abs() < 1e-4 {
                    let sign = if end == 0 { -1.0 } else { 1.0 };
                    at += sign * self.tear(end, step % last);
                }
            }
            // The grain winds a little around the log.
            let twist = 0.035 * at;
            let far = radius(self.length, at);
            let corner = |turn: f32, out: f32, facing: f32, tint: Tint| {
                let [sine, cosine] = sine_and_cosine(turn + twist + facing);
                Corner {
                    at: self.side(turn + twist, at, out),
                    normal: [cosine, 0.0, -sine],
                    on: [turn * FOOT * 0.88, -at],
                    tint,
                }
            };
            let tint = self.tint(turn, at);
            let wide = split.map_or(0.0, |n| self.splits[n].wide(at));
            if split.is_none() {
                ring.push(corner(turn, 0.0, 0.0, tint));
                continue;
            }
            let half = (wide / far * 0.5).max(0.001);
            let deep = -(wide * 2.4).min(far * 0.55);
            let inside = over(tint, 0.42);
            // Edge, wall, bottom, wall, edge. The first and the last ring of points share the split, one half each.
            let five = [
                corner(turn - half, 0.0, 0.0, tint),
                corner(turn - half, 0.0, FRAC_PI_2, inside),
                corner(turn, deep, 0.0, DARK),
                corner(turn + half, 0.0, -FRAC_PI_2, inside),
                corner(turn + half, 0.0, 0.0, tint),
            ];
            match step {
                0 => ring.extend(&five[2..]),
                step if step == last => ring.extend(&five[..3]),
                _ => ring.extend(&five),
            }
        }
        ring
    }

    /// The log with its ends.
    fn draw(&self, part: &mut Part) {
        let heights = self.heights();
        let rings: Vec<_> = heights.iter().map(|y| self.ring(*y)).collect();
        skin(part, &rings);
        for (end, ring) in [(0, &rings[0]), (1, &rings[rings.len() - 1])] {
            if end == 0 && !self.torn[0] && self.from < 0.0 {
                continue;
            }
            self.end(part, end, ring);
        }
    }

    /// What closes an end: old grey end grain, or fresh wood that is torn.
    fn end(&self, part: &mut Part, end: usize, ring: &[Corner]) {
        let (y, sign) = if end == 0 {
            (self.from, -1.0)
        } else {
            (self.to, 1.0)
        };
        let torn = self.torn[end];
        let middle = plus(
            self.middle(y),
            [0.0, if torn { -sign * 0.10 } else { sign * 0.012 }, 0.0],
        );
        let tint = if torn { WHITE } else { [128, 118, 108, 255] };
        let edge: Vec<u32> = ring
            .iter()
            .map(|corner| {
                let out = unit(less(corner.at, middle));
                let normal = if torn {
                    times(out, -1.0)
                } else {
                    [0.0, sign, 0.0]
                };
                point(
                    part,
                    Corner {
                        normal,
                        tint,
                        on: [corner.on[0], corner.on[1]],
                        ..*corner
                    },
                )
            })
            .collect();
        let middle = point(
            part,
            Corner {
                at: middle,
                normal: [0.0, sign, 0.0],
                on: [0.0, -y],
                tint: if torn { over(WHITE, 0.6) } else { DARK },
            },
        );
        for pair in edge.windows(2) {
            let [a, b] = if end == 1 {
                [pair[0], pair[1]]
            } else {
                [pair[1], pair[0]]
            };
            triangle(part, [middle, a, b]);
        }
        if torn {
            // What stood in the middle of the log: flat pieces along the grain, a few long ones beside many short ones.
            for n in 0..9_u16 {
                let which = 200 + u32::from(n) * 5 + u32::try_from(end).unwrap_or(0) * 50;
                let turn = (f32::from(n) + chance(self.seed, which)) / 9.0 * TAU;
                let far = -radius(self.length, y) * within(self.seed, which + 1, [0.14, 0.62]);
                let foot = self.side(turn, y - sign * 0.16, far);
                let one = chance(self.seed, which + 2);
                let long = sign * (0.06 + 0.42 * one * one);
                let tip = plus(self.side(turn, y, far * 0.8), [0.0, long, 0.0]);
                let [sine, cosine] = sine_and_cosine(turn);
                let wide = within(self.seed, which + 3, [0.016, 0.034]);
                shard(
                    part,
                    [foot, tip],
                    [-sine, 0.0, -cosine],
                    wide,
                    over(WHITE, 0.92),
                );
            }
        }
    }
}

/// Paper that was printed once, and that nobody can read any more.
fn paper() -> Part {
    Part::new(Surface::new(Material::Wallpaper, State::Worn).colour([206, 196, 168]))
}

/// Earth that was heaped up around the foot, and dust that the wind left there.
pub(super) fn earth(at: Point, seed: u32, wide: f32) -> Part {
    let mut part = Part::new(Surface::new(Material::DryEarth, State::Worn));
    let ring = |far: f32, high: f32, light: f32, rough: f32, solid: u8| -> Vec<Corner> {
        let [red, green, blue, _] = over(WHITE, light);
        let corner = (0..=18_u16).map(|step| {
            let turn = f32::from(step % 18) / 18.0 * TAU;
            let [sine, cosine] = sine_and_cosine(turn);
            // Two waves: a heap that the wind made longer on one side, and no star.
            let [two, _] = sine_and_cosine(2.0 * turn + chance(seed, 300) * TAU);
            let [three, _] = sine_and_cosine(3.0 * turn + chance(seed, 301) * TAU);
            let far = far * (1.0 + rough * (0.32 * two + 0.24 * three));
            let on = [cosine * far, -sine * far];
            Corner {
                at: plus(at, [on[0], high, on[1]]),
                normal: [cosine * 0.35, 1.0, -sine * 0.35],
                on: [at[0] + on[0], at[2] + on[1]],
                tint: [red, green, blue, solid],
            }
        });
        corner.collect()
    };
    let rings = [
        ring(wide * 3.0, 0.004, 0.86, 0.5, 0),
        ring(wide * 1.9, 0.024, 0.84, 0.35, 215),
        ring(wide * 1.3, 0.055, 0.72, 0.2, 255),
        ring(wide * 0.62, 0.095, 0.55, 0.0, 255),
    ];
    skin(&mut part, &rings);
    part
}

/// The steps, the ground wire, the plate and the small things on a log.
fn fittings(steel: &mut Part, wooden: &mut Part, paper: &mut Part, log: &Log, state: State) {
    let seed = log.seed;
    let high = log.to.min(log.length.high());
    // Steps from above the reach of a child, one on each side in turn.
    if log.from < 0.0 && log.to > 2.5 && (log.length == Length::Feet40) {
        let mut y = 2.45;
        let mut n = 0_u32;
        while y < high - 1.9 {
            let turn = 0.4
                + if n.is_multiple_of(2) {
                    FRAC_PI_2
                } else {
                    -FRAC_PI_2
                };
            let gone = chance(seed, 400 + n) < state.wear() * 0.35;
            if !gone {
                let bent = if chance(seed, 430 + n) < state.wear() * 0.3 {
                    -0.05
                } else {
                    0.004
                };
                let path = [
                    log.side(turn, y, -0.02),
                    log.side(turn, y + bent * 0.4, 0.125),
                    log.side(turn, y + bent + 0.028, 0.142),
                ];
                rod(steel, &path, 0.0085, 4, RUSTY);
            }
            y += 0.4572;
            n += 1;
        }
    }
    if log.from < 0.0 {
        // The ground wire goes down the pole, and a strip of wood covers it as far as somebody reaches.
        let turn = 2.35;
        let cover = high.min(2.3);
        let mut path = vec![log.side(turn, 0.02, 0.012)];
        let top = high - 0.2;
        for n in 0..=6_u16 {
            let y = between(cover - 0.1, top, f32::from(n) / 6.0);
            if y > cover - 0.2 && top > cover {
                let off = turn + 0.05 * (chance(seed, 460 + u32::from(n)) - 0.5);
                path.push(log.side(off, y, 0.006));
            }
        }
        rod(
            steel,
            &path[1.min(path.len() - 1)..],
            0.0045,
            3,
            [128, 150, 128, 255],
        );
        let ends = [log.side(turn, 0.02, 0.006), log.side(turn, cover, 0.006)];
        beam(wooden, ends, [0.024, 0.018], 0.012, over(WHITE, 0.8));
        for n in 0..4_u16 {
            let y = 0.35 + f32::from(n) * 0.55;
            let around = [-0.24_f32, -0.1, 0.1, 0.24].map(|d| {
                let out = if d.abs() < 0.2 { 0.027 } else { 0.002 };
                log.side(turn + d, y, out)
            });
            for pair in around.windows(2) {
                strap(steel, [pair[0], pair[1]], 0.010, RUSTY, log.middle(y));
            }
        }
    }
    // The cable of the telephones is clamped to every pole of the line.
    if log.length == Length::Feet40 && (log.from..log.to).contains(&CLAMP) {
        arm::clamped(steel, CLAMP);
    }
    if log.from < 0.0 && log.to > 2.0 {
        plate(steel, log, seed);
        posters(steel, paper, log, state);
    }
}

/// A thin strap over the log between two points: only its outside is seen.
fn strap(part: &mut Part, ends: [Point; 2], half: f32, tint: Tint, middle: Point) {
    let up = [0.0, half, 0.0];
    let out = |at: Point| {
        let [x, _, z] = less(at, middle);
        unit([x, 0.0, z])
    };
    let corners = [
        (less(ends[0], up), out(ends[0])),
        (less(ends[1], up), out(ends[1])),
        (plus(ends[1], up), out(ends[1])),
        (plus(ends[0], up), out(ends[0])),
    ];
    let numbers = corners.map(|(at, normal)| {
        point(
            part,
            Corner {
                at,
                normal,
                on: [at[0] + at[2], -at[1]],
                tint,
            },
        )
    });
    triangle(part, [numbers[0], numbers[1], numbers[2]]);
    triangle(part, [numbers[0], numbers[2], numbers[3]]);
}

/// The plate with the number of the pole, on the side of the street: a number is no text.
fn plate(steel: &mut Part, log: &Log, seed: u32) {
    let turn = std::f32::consts::PI + 0.25;
    let y = 1.92;
    let [sine, cosine] = sine_and_cosine(turn);
    let out = [cosine, 0.0, -sine];
    let right = [-sine, 0.0, -cosine];
    let at = log.side(turn, y, 0.004);
    beam(
        steel,
        [plus(at, times(out, -0.004)), plus(at, times(out, 0.002))],
        [0.036, 0.085],
        0.0,
        DULL,
    );
    for sign in [1.0, -1.0] {
        let nail = plus(plus(at, times(out, 0.002)), [0.0, sign * 0.076, 0.0]);
        beam(
            steel,
            [nail, plus(nail, times(out, 0.004))],
            [0.005; 2],
            0.0,
            RUSTY,
        );
    }
    let number = 100 + seed % 900;
    let front = plus(at, times(out, 0.0035));
    digits::down(steel, number, front, right, 0.040, out);
}

/// Staples and nails where people look, and corners of paper below some of them.
fn posters(steel: &mut Part, paper: &mut Part, log: &Log, state: State) {
    let seed = log.seed;
    for n in 0..16_u32 {
        let turn = 3.6 + 2.3 * chance(seed, 500 + n * 3);
        let y = within(seed, 501 + n * 3, [1.05, 1.85]);
        let ends = [
            log.side(turn - 0.035, y, 0.003),
            log.side(turn + 0.035, y, 0.003),
        ];
        strap(steel, ends, 0.0016, over(RUSTY, 0.8), log.middle(y));
    }
    let count = if state == State::Kept { 2 } else { 3 };
    for n in 0..count {
        let which = 560 + n * 60;
        let turn = 3.7
            + 0.75
                * between(
                    chance(seed, which),
                    f32::from(u16::try_from(n).unwrap_or(0)),
                    0.6,
                );
        let top = within(seed, which + 1, [1.45, 1.80]);
        let [wide, high] = [
            within(seed, which + 2, [0.09, 0.14]),
            within(seed, which + 3, [0.10, 0.24]),
        ];
        scrap(paper, log, [turn, top], [wide, high], seed + which);
    }
}

/// A piece of paper that is torn at the sides and below, with a corner that stands off.
fn scrap(paper: &mut Part, log: &Log, [turn, top]: [f32; 2], [wide, high]: [f32; 2], seed: u32) {
    const ACROSS: u16 = 4;
    let far = radius(log.length, top);
    let curl = within(seed, 1, [0.015, 0.05]);
    let row = |down: f32, back: bool| -> Vec<Corner> {
        (0..=ACROSS)
            .map(|step| {
                let part = f32::from(step) / f32::from(ACROSS);
                let part = if back { 1.0 - part } else { part };
                let which = 10 + u32::from(if back { ACROSS - step } else { step });
                let long = high * (0.45 + 0.55 * chance(seed, which));
                let narrow = 1.0 - 0.35 * down * chance(seed, 40);
                let angle = turn + (part - 0.5) * wide * narrow / far;
                let lift = 0.002 + curl * down * down * part * part;
                let y = top - down * long;
                let [sine, cosine] = sine_and_cosine(angle);
                let sign = if back { -1.0 } else { 1.0 };
                Corner {
                    at: log.side(angle, y, lift + if back { -0.0005 } else { 0.0 }),
                    normal: [cosine * sign, 0.25 * down * sign, -sine * sign],
                    on: [part * wide, down * long],
                    tint: over(WHITE, between(1.0, 0.72, down * chance(seed, which + 9))),
                }
            })
            .collect()
    };
    for back in [false, true] {
        let mut rows: Vec<_> = [1.0, 0.55, 0.0].map(|down| row(down, back)).into();
        if back && curl < 0.03 {
            continue;
        }
        skin(paper, &std::mem::take(&mut rows));
    }
}

fn piece(length: Length, variant: usize, state: State, town: u32) -> Piece {
    let index = u32::try_from(variant).unwrap_or(0);
    let feet = if length == Length::Feet35 { 35 } else { 40 };
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a small number"
    )]
    let seed = town.wrapping_mul(97) + feet * 31 + index * 7 + (state.wear() * 100.0) as u32;
    let high = length.high();
    let [mut wooden, mut steel, mut scraps] = [wood(state), metal(state), paper()];
    let mut solid = Vec::new();
    let mut logs = Vec::new();
    match state {
        State::Kept | State::Worn => {
            logs.push(Log::new(length, seed, state, [BELOW, high], [false; 2]));
            solid.push(post(high));
        }
        State::Broken => {
            logs.push(Log::new(length, seed, state, [BELOW, BREAK], [false, true]));
            logs.push(Log::new(
                length,
                seed + 1,
                state,
                [BREAK, high],
                [true, false],
            ));
            solid.push(post(BREAK));
        }
        State::Ruined => {
            logs.push(Log::new(length, seed, state, [BELOW, STUMP], [false, true]));
            logs.push(Log::new(
                length,
                seed + 1,
                state,
                [STUMP, high],
                [true, false],
            ));
            solid.push(post(STUMP));
        }
    }
    for (n, log) in logs.iter().enumerate() {
        let first = [wooden.at.len(), steel.at.len(), scraps.at.len()];
        log.draw(&mut wooden);
        fittings(&mut steel, &mut wooden, &mut scraps, log, state);
        if n == 1 {
            let (about, turn) = fold(length, state).expect("a broken pole is folded");
            for (part, first) in [(&mut wooden, first[0]), (&mut steel, first[1])] {
                turn_about(part, first, [0.0, log.from, 0.0], turn);
                let first = part.at.split_at_mut(first).1;
                for at in first {
                    *at = plus(*at, less(about, [0.0, log.from, 0.0]));
                }
            }
            let ends = [log.from + 0.2, high].map(|y| folded(length, state, [0.0, y, 0.0]));
            solid.push(hull(ends));
        }
    }
    let mut near = vec![wooden, steel];
    if !scraps.triangles.is_empty() {
        near.push(scraps);
    }
    near.push(earth([0.0; 3], seed, FOOT * 1.35));
    let mut far = wood(state);
    match state {
        State::Kept | State::Worn => {
            far.tube(&[([0.0, -0.1, 0.0], FOOT), ([0.0, high, 0.0], HEAD)], 4);
        }
        State::Broken | State::Ruined => {
            let from = if state == State::Broken { BREAK } else { STUMP };
            far.tube(&[([0.0, -0.1, 0.0], FOOT), ([0.0, from, 0.0], FOOT)], 4);
            let ends = [from, high].map(|y| folded(length, state, [0.0, y, 0.0]));
            far.tube(&[(ends[0], FOOT), (ends[1], HEAD)], 4);
        }
    }
    let [x, y, z] = folded(length, state, [0.0, high, 0.0]);
    let mut sockets = vec![Socket {
        name: "top",
        at: Frame::at(x, y, z),
    }];
    if length == Length::Feet40 {
        let [x, _, z] = arm::cable();
        let [x, y, z] = folded(length, state, [x, CLAMP, z]);
        sockets.push(Socket {
            name: "wire_0",
            at: Frame::at(x, y, z),
        });
    }
    Piece {
        near,
        far: vec![far],
        solid,
        sockets,
        ..Piece::new(name(length, variant, state))
    }
}

/// Where something on the whole pole is after the pole broke.
pub(super) fn folded(length: Length, state: State, at: Point) -> Point {
    let Some((about, turn)) = fold(length, state) else {
        return at;
    };
    let from = if state == State::Broken { BREAK } else { STUMP };
    if at[1] < from {
        return at;
    }
    let turn = crate::write::Turn::new(turn);
    plus(about, turn.of(less(at, [0.0, from, 0.0])))
}

fn post(high: f32) -> Solid {
    Solid::Box {
        centre: [0.0, high / 2.0, 0.0],
        half: [FOOT, high / 2.0, FOOT],
        yaw: 0.0,
    }
}

/// A box around a log that lies.
fn hull(ends: [Point; 2]) -> Solid {
    let way = unit(less(ends[1], ends[0]));
    let [right, up] = super::shape::across(way);
    let corners = ends.into_iter().flat_map(|end| {
        [[1.0, 1.0], [1.0, -1.0], [-1.0, 1.0], [-1.0, -1.0]]
            .map(|[a, b]| plus(end, plus(times(right, a * 0.12), times(up, b * 0.12))))
    });
    Solid::Hull(corners.collect())
}
