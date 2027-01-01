// SPDX-License-Identifier: GPL-3.0-only

//! Outer walls: siding of boards that lie over each other, what is behind it where boards are gone, corners and gables.
//!
//! A board goes on over the edge of a piece into the next one, so that nobody sees where a piece ends. Every variant has the
//! same boards at its edges for that, and others between them.

use super::roof::Slope;
use super::timber::{Board, Dice, End, Heap, LAP, Point, STUD, grey, mix, plane, plus, quad, unit};
use super::{Paint, bare_wood};
use crate::kit::{MODULE, Material, Part, STOREY, State, Surface};
use crate::map::noise::{chance, noise, smooth};

/// An opening in a wall: from the left to the right and from its foot to its head.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Hole {
    pub(super) x: [f32; 2],
    pub(super) y: [f32; 2],
}

/// How many boards of a wall are gone, hang, and have broken off.
const fn harm(state: State) -> [f32; 3] {
    match state {
        State::Kept => [0.0; 3],
        State::Worn => [0.010, 0.035, 0.018],
        State::Broken => [0.10, 0.10, 0.09],
        State::Ruined => [0.34, 0.16, 0.16],
    }
}

/// What became of a board.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fate {
    Sound,
    Gone,
    /// It hangs at one end: at the left or at the right one.
    Hangs(usize),
    /// It broke off so far from one end.
    Broke(usize, f32),
}

/// A board of siding before it is made.
#[derive(Debug, Clone, Copy)]
struct Lap {
    /// Its left and its right end at its foot, and at its head.
    foot: [f32; 2],
    head: [f32; 2],
    /// Where the picture has x = 0, and which of its sixteen boards this is.
    from: f32,
    row: u8,
    fate: Fate,
    light: f32,
}

/// A wall of siding that looks along -Z.
pub(super) struct Siding<'a> {
    pub(super) surface: Surface,
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) holes: &'a [Hole],
    /// Its left and its right edge at a height, for a gable. None: the edges of the piece, where the boards go on.
    pub(super) edges: Option<&'a dyn Fn(f32) -> [f32; 2]>,
    pub(super) state: State,
}

impl Siding<'_> {
    fn edges(&self, y: f32) -> [f32; 2] {
        self.edges.map_or([0.0, self.width], |edges| edges(y))
    }

    /// The boards of a row, from the left to the right.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a wall has some rows of some boards"
    )]
    fn row(&self, row: i32, dice: &mut Dice) -> Vec<Lap> {
        let same = |which: i32| chance(row, which, 0x51de);
        // The boards that go on over both edges of the piece.
        let studs = if self.width > 2.0 { 2.99 } else { 1.99 };
        let [first, last] = if self.edges.is_some() {
            [0.0, self.width]
        } else {
            [
                (same(1) * studs).floor() * STUD,
                self.width - (same(2) * studs).floor() * STUD,
            ]
        };
        let shared = (same(3) * 2.032, (same(4) * 15.99) as u8);
        let mut ends = vec![0.0];
        if first > 0.0 {
            ends.push(first);
        }
        let mut at = first;
        loop {
            at += (dice.of(2.0, 6.0)).round() * STUD;
            if at > last - 1.5 * STUD {
                break;
            }
            ends.push(at);
        }
        if last < self.width {
            ends.push(last);
        }
        ends.push(self.width);

        let y = f32::from(i16::try_from(row).unwrap_or(0)) * LAP;
        let [low, high] = [self.edges(y), self.edges((y + LAP).min(self.height))];
        let mut all = Vec::new();
        for pair in ends.windows(2) {
            let own = (dice.of(0.0, 2.032), dice.one(16) as u8);
            let (from, picture) = if self.edges.is_none() && pair[0] == 0.0 && first > 0.0 {
                shared
            } else if self.edges.is_none() && pair[1] >= self.width && last < self.width {
                (shared.0 + self.width, shared.1)
            } else {
                own
            };
            // Without the openings.
            let mut rest = vec![[pair[0], pair[1]]];
            for hole in self.holes {
                if hole.y[0] < y + LAP * 0.8 && hole.y[1] > y + LAP * 0.2 {
                    rest = rest
                        .into_iter()
                        .flat_map(|[a, b]| [[a, b.min(hole.x[0])], [a.max(hole.x[1]), b]])
                        .filter(|[a, b]| b - a > 0.004)
                        .collect();
                }
            }
            let light = dice.of(0.90, 1.0);
            for [a, b] in rest {
                let foot = [a.max(low[0]), b.min(low[1])];
                if foot[1] - foot[0] < 0.01 {
                    continue;
                }
                // Below a slope a short board has a head without a width.
                let head = [a.max(high[0]).min(foot[1]), b.min(high[1]).max(foot[0])];
                let long = foot[1] - foot[0];
                all.push(Lap {
                    foot,
                    head,
                    from,
                    row: picture,
                    fate: self.fate(f32::midpoint(a, b), y, long, dice),
                    light,
                });
            }
        }
        all
    }

    /// Boards do not go one here and one there: where water came in, several are gone.
    fn fate(&self, x: f32, y: f32, long: f32, dice: &mut Dice) -> Fate {
        let place = noise([x * 0.9 + dice_of(self.state), y * 1.1], 0x77);
        let bad = 0.25 + 3.0 * smooth(place, 0.45, 0.85);
        let [gone, hangs, broke] = harm(self.state).map(|likely| likely * bad);
        let roll = dice.roll();
        let side = usize::from(dice.hits(0.5));
        if roll < gone {
            Fate::Gone
        } else if roll < gone + hangs && long > 0.5 {
            Fate::Hangs(side)
        } else if roll < gone + hangs + broke && long > 0.4 {
            Fate::Broke(side, dice.of(0.15, 0.6) * long)
        } else {
            Fate::Sound
        }
    }

    /// Adds the boards, and what is behind them.
    pub(super) fn add(&self, heap: &mut Heap, dice: &mut Dice) {
        #[allow(clippy::cast_possible_truncation, reason = "a wall has some rows")]
        let rows = (self.height / LAP).ceil() as i32;
        for row in 0..rows {
            let y = f32::from(i16::try_from(row).unwrap_or(0)) * LAP;
            let laps = self.row(row, dice);
            for (number, lap) in laps.iter().enumerate() {
                let open = |other: Option<&Lap>| {
                    other.is_none_or(|other| other.fate != Fate::Sound) && lap.fate != Fate::Gone
                };
                let left = number.checked_sub(1).and_then(|number| laps.get(number));
                let ends = [open(left), open(laps.get(number + 1))];
                self.lap(
                    heap.on(self.surface),
                    dice,
                    lap,
                    [y, (y + LAP).min(self.height)],
                    ends,
                );
            }
        }
        self.behind(heap, dice);
    }

    /// One board: its face, the shade below the board above, its lower edge, and its ends where one sees them.
    fn lap(
        &self,
        part: &mut Part,
        dice: &mut Dice,
        lap: &Lap,
        [low, high]: [f32; 2],
        ends: [bool; 2],
    ) {
        let mut foot = lap.foot;
        let mut head = lap.head;
        // How far each end has come down and stands off.
        let mut down = [0.0; 2];
        let mut off = [0.0; 2];
        let mut broken = None;
        match lap.fate {
            Fate::Gone => return,
            Fate::Sound => {}
            Fate::Hangs(side) => {
                down[side] = dice
                    .of(0.012, 0.075)
                    .min((lap.foot[1] - lap.foot[0]) * 0.08);
                off[side] = dice.of(0.004, 0.030);
            }
            Fate::Broke(side, long) => {
                if side == 0 {
                    foot[0] += long;
                } else {
                    foot[1] -= long;
                }
                head = head.map(|x| x.clamp(foot[0], foot[1]));
                broken = Some(side);
                off[side] = dice.of(0.0, 0.012);
            }
        }
        let [tile, tall] = part.surface.kind.facts().metres;
        let top = f32::from(lap.row) * LAP;
        let stands = 0.012 + dice.of(0.0, 0.003);
        let long = (foot[1] - foot[0]).max(0.01);
        let place = |x: f32, y: f32| -> Point {
            let along = ((x - lap.foot[0]) / (lap.foot[1] - lap.foot[0]).max(0.01)).clamp(0.0, 1.0);
            let part = (y - low) / LAP;
            let out = mix(stands, 0.002, part) + mix(off[0], off[1], along);
            [x, y - mix(down[0], down[1], along), -out]
        };
        let uv = |x: f32, y: f32| {
            let v = (top + LAP - (y - low)).clamp(top + 0.002, top + LAP - 0.0005);
            [(lap.from - x) / tile, v / tall]
        };
        let leans = unit([0.0, -0.09, -1.0]);
        let mut strip = |x: [f32; 2], above: [f32; 2], y: [f32; 2], light: [f32; 2]| {
            let at = [
                (x[1], y[0]),
                (x[0], y[0]),
                (above[0], y[1]),
                (above[1], y[1]),
            ];
            quad(
                part,
                at.map(|(x, y)| place(x, y)),
                [leans; 4],
                at.map(|(x, y)| uv(x, y)),
                [light[0], light[0], light[1], light[1]],
            );
        };
        // Where it broke it is longer in some fibres than in others.
        if let Some(side) = broken {
            for step in 0..4_u8 {
                let [from, to] = [step, step + 1].map(|n| mix(low, high, f32::from(n) / 4.0));
                let more = dice.of(0.0, 0.11).min(long * 0.4);
                let x = if side == 0 {
                    [foot[0] - more, foot[0]]
                } else {
                    [foot[1], foot[1] + more]
                };
                strip(x, x, [from, to], [lap.light * 0.9; 2]);
            }
        }
        let shade = high - 0.016;
        let sides = |y: f32| {
            let part = (y - low) / (high - low);
            [mix(foot[0], head[0], part), mix(foot[1], head[1], part)]
        };
        strip(foot, sides(shade), [low, shade], [lap.light; 2]);
        // The rest goes below the board above, and one sees it where that one is gone.
        let below = if self.state == State::Kept || self.edges.is_some() {
            0.0
        } else {
            0.015
        };
        strip(
            sides(shade),
            head,
            [shade, high + below],
            [lap.light, lap.light * 0.45],
        );
        // The lower edge looks down.
        let lower = [foot[0], foot[1]].map(|x| place(x, low));
        let inner = lower.map(|at| [at[0], at[1] + 0.001, at[2] + 0.010]);
        quad(
            part,
            [lower[0], lower[1], inner[1], inner[0]],
            [[0.0, -1.0, 0.0]; 4],
            [
                uv(foot[0], low),
                uv(foot[1], low),
                uv(foot[1], low + 0.01),
                uv(foot[0], low + 0.01),
            ],
            [0.5; 4],
        );
        for (side, open) in ends.into_iter().enumerate() {
            if !open {
                continue;
            }
            let [x, x_high] = [foot[side], head[side]];
            let [a, b] = [place(x, low), place(x_high, high)];
            let [c, d] = [[a[0], a[1], 0.0], [b[0], b[1], 0.0]];
            let corners = if side == 0 {
                [a, c, d, b]
            } else {
                [c, a, b, d]
            };
            let looks = [if side == 0 { -1.0 } else { 1.0 }, 0.0, 0.0];
            quad(
                part,
                corners,
                [looks; 4],
                [
                    uv(x, low),
                    uv(x + 0.012, low),
                    uv(x + 0.012, high),
                    uv(x, high),
                ],
                [0.7; 4],
            );
        }
    }

    /// The boards behind the siding, and the studs where those are gone too.
    fn behind(&self, heap: &mut Heap, dice: &mut Dice) {
        if self.state == State::Kept {
            return;
        }
        let bare = heap.on(bare_wood(self.state));
        let high = 2.0 * LAP;
        let mut y = 0.0;
        while y < self.height - 0.01 {
            let top = (y + high).min(self.height);
            let [low_edge, high_edge] = [self.edges(y), self.edges(top)];
            let mut rest = vec![[0.0, self.width]];
            for hole in self.holes {
                // The casing hides what is a little too short.
                if hole.y[0] < top - 0.02 && hole.y[1] > y + 0.02 {
                    rest = rest
                        .into_iter()
                        .flat_map(|[a, b]| [[a, b.min(hole.x[0])], [a.max(hole.x[1]), b]])
                        .filter(|[a, b]| b - a > 0.004)
                        .collect();
                }
            }
            if self.state == State::Ruined {
                // Some of these boards are gone too.
                let mut left = Vec::new();
                for [a, b] in rest {
                    let cut = mix(a, b, dice.of(0.3, 0.7));
                    left.extend(
                        [[a, cut], [cut, b]]
                            .into_iter()
                            .filter(|_| !dice.hits(0.45)),
                    );
                }
                rest = left;
            }
            for [a, b] in rest {
                let [low_a, low_b] = [a.max(low_edge[0]), b.min(low_edge[1])];
                let [high_a, high_b] = [a.max(high_edge[0]), b.min(high_edge[1])];
                if low_b - low_a < 0.01 {
                    continue;
                }
                let corners = [
                    [low_b, y, 0.0],
                    [low_a, y, 0.0],
                    [high_a.min(high_b), top, 0.0],
                    [high_b.max(high_a), top, 0.0],
                ];
                plane(bare, corners, 0.62);
                if self.state == State::Ruined {
                    let [p, q, r, s] = corners.map(|[x, y, _]| [x, y, 0.02]);
                    plane(bare, [q, p, s, r], 0.5);
                }
            }
            y = top;
        }
        if self.state == State::Ruined {
            let top = |x: f32| {
                let mut y = self.height;
                while y > 0.1 && !(self.edges(y)[0]..=self.edges(y)[1]).contains(&x) {
                    y -= 0.02;
                }
                y
            };
            studs(heap, dice, self.width, &top, self.holes);
        }
    }
}

/// Two walls in one state do not come down in the same places.
const fn dice_of(state: State) -> f32 {
    match state {
        State::Kept => 0.0,
        State::Worn => 13.0,
        State::Broken => 29.0,
        State::Ruined => 47.0,
    }
}

/// The frame of a wall: a post every 16 inches between two plates. The function says how high the wall is at each place.
fn studs(heap: &mut Heap, dice: &mut Dice, width: f32, top: &dyn Fn(f32) -> f32, holes: &[Hole]) {
    let bare = heap.on(bare_wood(State::Broken));
    let front = [0.0, 0.0, -1.0];
    // Below a slope the upper plate goes up to the ridge and down again.
    let middle = width / 2.0;
    let mut plates = vec![[[0.0, 0.02], [width, 0.02]]];
    if top(0.0) < top(middle) - 0.1 {
        plates.extend([0.0, width].map(|x| [[x, top(x) - 0.03], [middle, top(middle) - 0.03]]));
    } else {
        plates.push([0.0, width].map(|x| [x, top(x) - 0.02]));
    }
    for ends in plates {
        let [from, to] = ends.map(|[x, y]| [x, y, 0.11]);
        Board::new(from, to, front, 0.038, 0.089)
            .beam()
            .ends([End::Hidden; 2])
            .add(bare, dice);
    }
    let mut x = 0.02;
    while x < width {
        let height = top(x);
        let blocks = |hole: &&Hole| hole.x[0] < x && x < hole.x[1];
        let spans = holes.iter().find(blocks).map_or_else(
            || vec![[0.04, height - 0.04]],
            |hole| vec![[0.04, hole.y[0]], [hole.y[1], height - 0.04]],
        );
        for [low, high] in spans {
            if high - low > 0.1 {
                Board::new([x, low, 0.11], [x, high, 0.11], front, 0.038, 0.089)
                    .beam()
                    .ends([End::Hidden; 2])
                    .light(dice.of(0.7, 0.95))
                    .add(bare, dice);
            }
        }
        x += STUD;
    }
}

/// How dark a wall is right below the roof.
const BELOW_ROOF: f32 = 0.22;

/// Dirt on a wall: splashes at its foot, soot and shade below the roof, and patches that nobody can explain. The shade goes
/// on a little into a gable, so that nobody sees where the wall below it ends.
pub(super) fn weathered(heap: &mut Heap, foot: bool, gable: bool, seed: u32) {
    heap.soiled(|[x, y, z], _| {
        let patch = noise([x * 0.7 + z, y * 0.6], seed) - 0.5;
        let fine = noise([x * 5.0 + z * 3.0, y * 4.0], seed + 1) - 0.5;
        let splash = if foot {
            smooth(0.62 + 0.5 * patch + 0.25 * fine - y, 0.0, 0.62)
        } else {
            0.0
        };
        let roof = if gable {
            smooth(0.6 - y, 0.0, 0.6) * BELOW_ROOF
        } else {
            smooth(y, STOREY - 0.55, STOREY) * BELOW_ROOF
        };
        let light = 1.0 + 0.10 * patch - roof;
        [
            light * mix(1.0, 0.76, splash),
            light * mix(1.0, 0.64, splash),
            light * mix(1.0, 0.50, splash),
        ]
    });
}

/// A plain piece of wall, one or two modules wide.
pub(super) fn wall(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State, modules: f32) {
    let width = modules * MODULE;
    Siding {
        surface: paint.body(state),
        width,
        height: STOREY,
        holes: &[],
        edges: None,
        state,
    }
    .add(heap, dice);
    heap.holds([0.0, 0.0, 0.0], [width, STOREY, 0.12]);
}

/// The two boards at an outer corner. The walls go from it along X and along Z.
pub(super) fn corner(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State, high: f32) {
    let trim = heap.on(paint.trim(state));
    let front = [0.0, 0.0, -1.0];
    let side = [-1.0, 0.0, 0.0];
    let gone = match state {
        State::Kept | State::Worn => 0.0,
        State::Broken => dice.of(0.0, 0.5),
        State::Ruined => dice.of(0.4, 1.5),
    };
    let end = if gone > 0.1 { End::Broken } else { End::Sawn };
    Board::new([0.030, 0.0, 0.0], [0.030, high, 0.0], front, 0.118, 0.027)
        .ends([End::Sawn, End::Hidden])
        .add(trim, dice);
    Board::new([0.0, gone, 0.045], [0.0, high, 0.045], side, 0.09, 0.027)
        .ends([end, End::Hidden])
        .light(0.94)
        .add(trim, dice);
}

/// The board between two storeys, which hides where one wall ends and the next one begins.
pub(super) fn belt(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State) {
    let width = 2.0 * MODULE;
    let trim = heap.on(paint.trim(state));
    let front = [0.0, 0.0, -1.0];
    let slip = if state >= State::Broken {
        dice.off(0.02)
    } else {
        0.0
    };
    Board::new(
        [0.0, 0.02, 0.0],
        [width, 0.02 + slip, 0.0],
        front,
        0.19,
        0.026,
    )
    .ends([End::Hidden; 2])
    .light(dice.of(0.92, 1.0))
    .add(trim, dice);
    Board::new(
        [0.0, 0.122, -0.022],
        [width, 0.122 + slip, -0.022],
        unit([0.0, 1.0, -0.3]),
        0.052,
        0.015,
    )
    .beam()
    .ends([End::Hidden; 2])
    .add(trim, dice);
}

/// How high the wall below a roof goes on above the last storey, up to the wood of the roof.
const PLATE: f32 = 0.14;

/// The wall below the two slopes of a roof, with a vent in it.
pub(super) fn gable(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State, slope: Slope) {
    let width = 2.0 * slope.run;
    let pitch = slope.pitch;
    let rise = PLATE + slope.run * pitch;
    let edges = |y: f32| {
        let in_by = ((y - PLATE) / pitch).clamp(0.0, width / 2.0);
        [in_by, width - in_by]
    };
    let middle = width / 2.0;
    let vent = Hole {
        x: [middle - 0.30, middle + 0.30],
        y: [rise * 0.42, rise * 0.42 + 0.62],
    };
    let siding = Siding {
        surface: paint.body(state),
        width,
        height: rise,
        holes: &[vent],
        edges: Some(&edges),
        state,
    };
    siding.add(heap, dice);
    louvre(heap, dice, paint, state, vent);
    // A board along each slope, below the roof.
    for side in [-1.0, 1.0] {
        let foot = [middle + side * (middle + 0.02), PLATE - 0.01, 0.0];
        let head = [middle, rise + 0.01, 0.0];
        let trim = heap.on(paint.trim(state));
        let down = unit([side * pitch, -1.0, 0.0]);
        let [from, to] = [foot, head].map(|at| plus(at, down, 0.085));
        Board::new(from, to, [0.0, 0.0, -1.0], 0.15, 0.026)
            .ends([End::Hidden; 2])
            .light(0.8)
            .add(trim, dice);
    }
    weathered(heap, false, true, 31);
    let corners = vec![
        [0.0, 0.0, 0.0],
        [width, 0.0, 0.0],
        [0.0, PLATE, 0.0],
        [width, PLATE, 0.0],
        [middle, rise, 0.0],
        [0.0, 0.0, 0.12],
        [width, 0.0, 0.12],
        [middle, rise, 0.12],
    ];
    heap.solid.push(crate::kit::Solid::Hull(corners));
}

/// Slats that let the air out of the roof and keep the rain away.
fn louvre(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State, hole: Hole) {
    let [left, right] = hole.x;
    let [low, high] = hole.y;
    let dark = heap.on(bare_wood(state));
    // Larger than the opening, for whoever looks in from the side.
    let [x, y] = [[left - 0.1, right + 0.1], [low - 0.1, high + 0.1]];
    let back = [
        [x[1], y[0], 0.05],
        [x[0], y[0], 0.05],
        [x[0], y[1], 0.05],
        [x[1], y[1], 0.05],
    ];
    plane(dark, back, 0.06);
    let trim = heap.on(paint.trim(state));
    let front = [0.0, 0.0, -1.0];
    for (x, out) in [(left, -0.035), (right, 0.035)] {
        Board::new(
            [x + out, low - 0.07, 0.0],
            [x + out, high + 0.07, 0.0],
            front,
            0.08,
            0.030,
        )
        .add(trim, dice);
    }
    for y in [low - 0.035, high + 0.035] {
        Board::new([left, y, 0.0], [right, y, 0.0], front, 0.08, 0.030)
            .ends([End::Hidden; 2])
            .add(trim, dice);
    }
    let lost = harm(state)[0] * 2.5;
    let mut y = low + 0.03;
    while y < high {
        if !dice.hits(lost) {
            let hang = if dice.hits(lost) {
                dice.of(-0.06, 0.06)
            } else {
                dice.off(0.003)
            };
            let looks = unit([0.0, 0.62, -0.78]);
            Board::new(
                [left, y, 0.022],
                [right, y + hang, 0.022],
                looks,
                0.075,
                0.010,
            )
            .ends([End::Hidden; 2])
            .light(dice.of(0.75, 0.95))
            .beam()
            .add(trim, dice);
        }
        y += 0.062;
    }
}

/// Streaks and splashes that lie on a wall: a layer with this material from the left to the right, down from `top`.
pub(super) fn streaks(
    heap: &mut Heap,
    kind: Material,
    x: [f32; 2],
    y: [f32; 2],
    out: f32,
    light: f32,
) {
    let layer = heap.on(Surface::new(kind, State::Broken));
    let from = layer.at.len();
    layer.tint.resize(from, [255; 4]);
    let corners = [
        [x[1], y[0], -out],
        [x[0], y[0], -out],
        [x[0], y[1], -out],
        [x[1], y[1], -out],
    ];
    layer.flat(&corners);
    layer.tint.resize(layer.at.len(), [255; 4]);
    let [tile, tall] = kind.facts().metres;
    for number in from..layer.at.len() {
        let at = layer.at[number];
        // These pictures begin at their upper edge, and the dirt of a foot ends at its lower one.
        let v = if kind == Material::FootDirt {
            1.0 - (at[1] - y[0]) / tall
        } else {
            (y[1] - at[1]) / tall
        };
        layer.uv[number] = [-(at[0] + 0.37 * y[1]) / tile, v];
        layer.tint[number] = grey(light);
    }
}

/// What a piece of wall looks like from afar: one plane, and a dark one for each opening.
pub(super) fn far(paint: &Paint, state: State, width: f32, holes: &[Hole]) -> Vec<Part> {
    let mut heap = Heap::default();
    let high = STOREY;
    plane(
        heap.on(paint.body(state)),
        [
            [width, 0.0, -0.01],
            [0.0, 0.0, -0.01],
            [0.0, high, -0.01],
            [width, high, -0.01],
        ],
        0.92,
    );
    for hole in holes {
        let [[left, right], [low, top]] = [hole.x, hole.y];
        plane(
            heap.on(bare_wood(state)),
            [
                [right, low, -0.03],
                [left, low, -0.03],
                [left, top, -0.03],
                [right, top, -0.03],
            ],
            0.12,
        );
    }
    heap.parts
}

/// A gable from afar.
pub(super) fn far_gable(paint: &Paint, state: State, slope: Slope) -> Vec<Part> {
    let mut heap = Heap::default();
    let body = heap.on(paint.body(state));
    let [z, width] = [-0.01, 2.0 * slope.run];
    let rise = PLATE + slope.run * slope.pitch;
    let corners = [
        [width, 0.0, z],
        [0.0, 0.0, z],
        [0.0, PLATE, z],
        [slope.run, rise, z],
        [width, PLATE, z],
    ];
    body.flat(&corners);
    heap.parts
}

#[cfg(test)]
mod tests {
    use super::super::timber::{dot, less};
    use super::*;
    use crate::kits::houses::PAINTS;

    /// What is above and below a height of a row that goes over the edge of a piece.
    fn at_edge(name: &str, state: State, x: f32) -> Vec<(i32, i32)> {
        let mut heap = Heap::default();
        wall(&mut heap, &mut Dice::new(name, 1), &PAINTS[0], state, 2.0);
        let part = heap.on(PAINTS[0].body(state)).clone();
        let near = part.at.iter().zip(&part.uv);
        #[allow(clippy::cast_possible_truncation, reason = "for a comparison")]
        let near = near
            .filter(|(at, _)| (at[0] - x).abs() < 1e-4)
            .map(|(at, uv)| {
                (
                    (at[1] * 500.0).round() as i32,
                    ((uv[1] * 1e3).round()) as i32,
                )
            });
        let mut all: Vec<_> = near.collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    #[test]
    fn a_board_goes_on_from_one_piece_into_the_next() {
        let right = at_edge("one", State::Kept, 2.0 * MODULE);
        let left = at_edge("another", State::Kept, 0.0);
        assert!(right.len() > 60);
        let same = right.iter().filter(|one| left.contains(one)).count();
        // Two rows of three go over the edge, and a third ends there.
        assert!(same * 3 > right.len(), "{same} of {}", right.len());
    }

    #[test]
    fn the_worse_the_state_the_more_boards_are_gone() {
        let area = |state| {
            let mut heap = Heap::default();
            wall(&mut heap, &mut Dice::new("area", 1), &PAINTS[0], state, 2.0);
            let part = heap.on(PAINTS[0].body(state)).clone();
            let all = part.triangles.iter().map(|three| {
                let [a, b, c] = three.map(|n| part.at[n as usize]);
                // Without the narrow strips that lie below the next board.
                let high = [a, b, c].map(|at| at[1]);
                let tall = high.into_iter().fold(f32::MIN, f32::max)
                    - high.into_iter().fold(f32::MAX, f32::min);
                let faces = super::super::timber::cross(less(b, a), less(c, a));
                let area = dot(faces, [0.0, 0.0, -1.0]).max(0.0) / 2.0;
                if tall > 0.05 { area } else { 0.0 }
            });
            all.sum::<f32>()
        };
        let all = State::ALL.map(area);
        assert!(all[0] > 0.86 * 2.0 * MODULE * STOREY, "{all:?}");
        // A board that hangs shows a little of what the one above it hid.
        assert!(1.03 * all[0] > all[1], "{all:?}");
        assert!(all[1] > all[2] && all[2] > all[3], "{all:?}");
        assert!(all[3] < 0.85 * all[0], "{all:?}");
    }
}
