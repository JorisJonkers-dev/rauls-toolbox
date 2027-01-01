// SPDX-License-Identifier: GPL-3.0-only

//! The inside of a house: papered walls that come down to the laths, floors with loose boards, ceilings with holes, and the
//! sun that falls through what somebody nailed over a window.
//!
//! A wall looks into its room along -Z, as an outer wall looks to the street. Its thickness is behind it.

use super::openings::{DOOR, Glass, WINDOW, boards, sash};
use super::timber::{
    Board, Dice, End, Heap, LAP, Point, cross, dot, facing, grey, less, mix, plane, planed, plus,
    quad, unit,
};
use super::walls::Hole;
use super::{Paint, bare_wood, brass, whitewash};
use crate::kit::{Lamp, MODULE, Material, Part, State, Surface};
use crate::map::noise::{noise, smooth};

/// From the floor to the ceiling: 8 feet.
pub(super) const CEILING: f32 = 2.4384;
/// How thick an outer wall is, and half of an inner one.
pub(super) const OUTER: f32 = 0.12;
pub(super) const HALF: f32 = 0.055;
/// The opening of an inner door in the middle of one module: 2 feet 6 by 6 feet 8.
pub(super) const INNER: Hole = Hole {
    x: [0.2286, 0.9906],
    y: [0.0, 2.032],
};
/// Where the rail is that keeps the chairs from the wall.
const RAIL: f32 = 0.86;

const FRONT: Point = [0.0, 0.0, -1.0];
const UP: Point = [0.0, 1.0, 0.0];
const DOWN: Point = [0.0, -1.0, 0.0];

/// What a room has on its walls and its floor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Finish {
    /// Paper above boards, on a floor of oak.
    Parlour,
    /// Tiles and paint, on a checked floor.
    Kitchen,
    /// Plain plaster, on a floor of oak.
    Bedroom,
}

impl Finish {
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::Parlour => "parlour",
            Self::Kitchen => "kitchen",
            Self::Bedroom => "bedroom",
        }
    }

    const fn upper(self, state: State) -> Surface {
        match self {
            Self::Parlour => Surface::new(Material::Wallpaper, state).colour([186, 172, 128]),
            Self::Kitchen => whitewash(state),
            Self::Bedroom => Surface::new(Material::Plaster, state).colour([158, 172, 168]),
        }
    }

    const fn floor(self, state: State) -> Surface {
        match self {
            Self::Kitchen => Surface::new(Material::CheckedFloor, state).colour([132, 62, 50]),
            // Dust took the red out of it.
            _ => Surface::new(Material::WoodenFloor, state).colour([124, 106, 84]),
        }
    }
}

/// How much plaster has come down.
const fn lost(state: State) -> f32 {
    match state {
        State::Kept => 0.0,
        State::Worn => 0.055,
        State::Broken => 0.15,
        State::Ruined => 0.36,
    }
}

/// Plaster on laths from one corner to another, with holes whose edges are ragged. The function says where a place of the
/// sheet is: how far to the right, how far up, and how far behind its face.
struct Sheet<'a> {
    surface: Surface,
    across: [f32; 2],
    along: [f32; 2],
    holes: &'a [Hole],
    lost: f32,
    seed: u32,
    /// Whether another sheet of the same kind begins at its sides, and at its foot and its head. In a ruin every sheet has the
    /// same holes there, so a hole goes on from one into the next. Elsewhere it is whole: the same hole at every edge of every
    /// piece would be seen.
    joins: [bool; 2],
    place: &'a dyn Fn(f32, f32, f32) -> Point,
    looks: Point,
}

/// The lines of a sheet, and how far each of their crossings is from whole plaster.
struct Grid {
    across: Vec<f32>,
    along: Vec<f32>,
    /// Row by row. Above 0 the plaster has come down.
    gone: Vec<f32>,
}

impl Grid {
    fn at(&self, [column, row]: [usize; 2]) -> [f32; 2] {
        [self.across[column], self.along[row]]
    }

    fn gone(&self, [column, row]: [usize; 2]) -> f32 {
        self.gone[row * self.across.len() + column]
    }
}

/// What a sheet has between four crossings.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    Whole,
    /// Some or all of the plaster has come down.
    Broken,
    /// A window or a door is there.
    Open,
}

/// How far the laths are apart, from middle to middle.
const LATHS: f32 = 0.0508;

impl Sheet<'_> {
    /// How far a place is from whole plaster.
    fn gone(&self, at: [f32; 2]) -> f32 {
        const WHOLE: f32 = -0.3;
        if self.lost <= 0.0 {
            return WHOLE;
        }
        let own = |[x, y]: [f32; 2], seed: u32| {
            noise([x * 1.4 + 3.0, y * 1.2], seed)
                + 0.22 * (noise([x * 6.0, y * 6.0], seed + 1) - 0.5)
                - 0.70
                + self.lost
        };
        let mut gone = own(at, self.seed);
        let ends = [self.across, self.along];
        for axis in [1, 0] {
            if !self.joins[axis] {
                continue;
            }
            let near = |axis: usize| (at[axis] - ends[axis][0]).min(ends[axis][1] - at[axis]);
            // A corner belongs to four sheets, so it is whole.
            let other = 1 - axis;
            let along = at[other] - ends[other][0];
            let shared = if self.lost < 0.2 {
                WHOLE
            } else {
                let seam = own([7.0, along], 97) - 0.05;
                mix(WHOLE, seam, smooth(near(other), 0.0, 0.35))
            };
            gone = mix(shared, gone, smooth(near(axis), 0.0, 0.45));
        }
        gone
    }

    /// The lines from one end to the other. One goes along each side of an opening.
    fn lines(&self, [from, to]: [f32; 2], sides: impl Iterator<Item = [f32; 2]>) -> Vec<f32> {
        let cell = if self.lost > 0.0 { 0.1016 } else { 0.2032 };
        let inside = |at: &f32| *at > from + 0.01 && *at < to - 0.01;
        let mut stops: Vec<f32> = sides.flatten().filter(inside).collect();
        stops.extend([from, to]);
        stops.sort_by(f32::total_cmp);
        let mut all = vec![from];
        for pair in stops.windows(2) {
            let long = pair[1] - pair[0];
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a sheet has some cells"
            )]
            let count = (long / cell).round().max(1.0) as u16;
            let parts = (1..=count).map(|n| f32::from(n) / f32::from(count));
            all.extend(parts.map(|part| mix(pair[0], pair[1], part)));
        }
        all
    }

    fn grid(&self) -> Grid {
        let across = self.lines(self.across, self.holes.iter().map(|hole| hole.x));
        let along = self.lines(self.along, self.holes.iter().map(|hole| hole.y));
        let places = along.iter().flat_map(|y| across.iter().map(|x| [*x, *y]));
        let gone = places.map(|at| self.gone(at)).collect();
        Grid {
            across,
            along,
            gone,
        }
    }

    fn cell(&self, grid: &Grid, [column, row]: [usize; 2]) -> Cell {
        let middle =
            [&grid.across[column..], &grid.along[row..]].map(|at| f32::midpoint(at[0], at[1]));
        let open = self.holes.iter().any(|hole| {
            (hole.x[0]..hole.x[1]).contains(&middle[0])
                && (hole.y[0]..hole.y[1]).contains(&middle[1])
        });
        let corners = [[0, 0], [1, 0], [1, 1], [0, 1]];
        if open {
            Cell::Open
        } else if corners
            .iter()
            .any(|[a, b]| grid.gone([column + a, row + b]) > 0.0)
        {
            Cell::Broken
        } else {
            Cell::Whole
        }
    }

    fn add(&self, heap: &mut Heap, dice: &mut Dice) {
        let grid = self.grid();
        let columns = grid.across.len() - 1;
        for row in 0..grid.along.len() - 1 {
            let mut from = None;
            for column in 0..=columns {
                let cell = if column < columns {
                    self.cell(&grid, [column, row])
                } else {
                    Cell::Open
                };
                if cell == Cell::Whole {
                    from.get_or_insert(column);
                    continue;
                }
                if let Some(first) = from.take() {
                    let four = [
                        [first, row],
                        [column, row],
                        [column, row + 1],
                        [first, row + 1],
                    ];
                    self.face(heap, &four.map(|at| grid.at(at)));
                }
                if cell == Cell::Broken {
                    self.broken(heap, &grid, [column, row]);
                }
            }
            self.laths(heap, dice, &grid, row);
        }
    }

    /// The plaster between some places, against the clock when X goes to the right and Y up.
    fn face(&self, heap: &mut Heap, corners: &[[f32; 2]]) {
        let mut corners: Vec<Point> = corners
            .iter()
            .map(|[x, y]| (self.place)(*x, *y, 0.0))
            .collect();
        if dot(
            cross(less(corners[1], corners[0]), less(corners[2], corners[0])),
            self.looks,
        ) < 0.0
        {
            corners.reverse();
        }
        let part = heap.on(self.surface);
        part.flat(&corners);
        part.tint.resize(part.at.len(), grey(1.0));
    }

    /// What is left of the plaster between four crossings, and its broken edge.
    fn broken(&self, heap: &mut Heap, grid: &Grid, [column, row]: [usize; 2]) {
        let corners = [[0, 0], [1, 0], [1, 1], [0, 1]].map(|[a, b]| [column + a, row + b]);
        // Each place, and whether it is where the plaster ends on a side of the cell.
        let mut left: Vec<([f32; 2], bool)> = Vec::new();
        for n in 0..4 {
            let [a, b] = [corners[n], corners[(n + 1) % 4]];
            let [gone, next] = [a, b].map(|at| grid.gone(at));
            if gone <= 0.0 {
                left.push((grid.at(a), false));
            }
            if (gone <= 0.0) != (next <= 0.0) {
                let part = (gone / (gone - next)).clamp(0.08, 0.92);
                let [from, to] = [a, b].map(|at| grid.at(at));
                left.push(([mix(from[0], to[0], part), mix(from[1], to[1], part)], true));
            }
        }
        if left.is_empty() {
            return;
        }
        let places: Vec<[f32; 2]> = left.iter().map(|(at, _)| *at).collect();
        self.face(heap, &places);
        for (n, (a, ends)) in left.iter().enumerate() {
            let (b, begins) = left[(n + 1) % left.len()];
            if !(*ends && begins) {
                continue;
            }
            let at = |[x, y]: [f32; 2], behind: f32| (self.place)(x, y, behind);
            // The hole is to the right of the way from one to the other.
            let into = [a[0] + b[1] - a[1], a[1] + a[0] - b[0]];
            let edge = Surface::new(Material::Stucco, State::Broken).colour([188, 178, 156]);
            facing(
                heap.on(edge),
                [at(*a, 0.0), at(b, 0.0), at(b, 0.016), at(*a, 0.016)],
                less(at(into, 0.0), at(*a, 0.0)),
                0.8,
            );
        }
    }

    /// The laths behind the holes of a row, and the dark behind them. They go on a little behind the plaster.
    fn laths(&self, heap: &mut Heap, dice: &mut Dice, grid: &Grid, row: usize) {
        let columns = grid.across.len() - 1;
        let mut runs: Vec<[usize; 2]> = Vec::new();
        let mut free = 0;
        for column in 0..columns {
            match self.cell(grid, [column, row]) {
                Cell::Open => free = column + 1,
                Cell::Whole => {}
                Cell::Broken => {
                    let from = column.saturating_sub(1).max(free);
                    match runs
                        .last_mut()
                        .filter(|run| run[1] >= from && run[0] >= free)
                    {
                        Some(run) => run[1] = column + 1,
                        None => runs.push([from, column + 1]),
                    }
                }
            }
        }
        for [from, to] in runs {
            let on = to < columns && self.cell(grid, [to, row]) == Cell::Whole;
            let [x, y] = grid.at([from, row]);
            let [end, top] = grid.at([to + usize::from(on), row + 1]);
            let dark = heap.on(bare_wood(State::Worn));
            let four =
                [[x, y], [end, y], [end, top], [x, top]].map(|[x, y]| (self.place)(x, y, 0.05));
            facing(dark, four, self.looks, 0.10);
            let mut lath = ((y - self.along[0]) / LATHS - 0.5).ceil();
            loop {
                let middle = self.along[0] + (lath + 0.5) * LATHS;
                if middle >= top {
                    break;
                }
                lath += 1.0;
                if dice.hits(0.12) {
                    continue;
                }
                self.lath(heap, dice, [x, end], middle);
            }
        }
    }

    fn lath(&self, heap: &mut Heap, dice: &mut Dice, [x, end]: [f32; 2], y: f32) {
        let light = dice.of(0.55, 0.85);
        let sag = dice.off(0.004);
        let four = [
            [x, y - 0.019],
            [end, y - 0.019 + sag],
            [end, y + 0.019 + sag],
            [x, y + 0.019],
        ];
        let wood = heap.on(bare_wood(State::Worn));
        let from = wood.at.len();
        let four = four.map(|[x, y]| (self.place)(x, y, 0.017));
        facing(wood, four, self.looks, light);
        // Each lath has its own place in the picture.
        let row = dice.of(0.0, 8.0).floor() * 2.0 * LAP + 0.05;
        for number in from..wood.at.len() {
            let across = wood.at[number][0] + wood.at[number][2];
            let up = f32::from(u8::from(number % 4 > 1)) * 0.034;
            wood.uv[number] = [across / 2.032, (row + up) / 2.032];
        }
    }
}

/// The places of a wall below a height that are not in an opening, each with how high it goes there.
fn free(width: f32, holes: &[Hole], high: f32) -> Vec<([f32; 2], f32)> {
    let mut all = Vec::new();
    let mut from = 0.0;
    for hole in holes.iter().filter(|hole| hole.y[0] < high) {
        all.push(([from, hole.x[0]], high));
        all.push((hole.x, hole.y[0]));
        from = hole.x[1];
    }
    all.push(([from, width], high));
    all.retain(|([a, b], high)| b - a > 0.01 && *high > 0.05);
    all
}

/// The plaster, the paper, the boards below the rail and the mouldings of a wall that is so wide.
fn face(
    heap: &mut Heap,
    dice: &mut Dice,
    paint: &Paint,
    finish: Finish,
    state: State,
    width: f32,
    holes: &[Hole],
) {
    let seed = 200 + dice.one(1000);
    let place = |x: f32, y: f32, behind: f32| [x, y, behind];
    let foot = if finish == Finish::Bedroom { 0.0 } else { RAIL };
    Sheet {
        surface: finish.upper(state),
        across: [0.0, width],
        along: [foot, CEILING],
        holes,
        lost: lost(state),
        seed,
        joins: [true, false],
        place: &place,
        looks: FRONT,
    }
    .add(heap, dice);
    let trim = paint.trim(state);
    // Mouldings end at the boards around an opening.
    let spans = |low: f32, high: f32| -> Vec<[f32; 2]> {
        let mut rest = vec![[0.0, width]];
        for hole in holes {
            if hole.y[0] < high && hole.y[1] > low {
                let [left, right] = [hole.x[0] - 0.09, hole.x[1] + 0.09];
                rest = rest
                    .into_iter()
                    .flat_map(|[a, b]| [[a, b.min(left)], [a.max(right), b]])
                    .filter(|[a, b]| b - a > 0.01)
                    .collect();
            }
        }
        rest
    };
    match finish {
        Finish::Parlour => {
            // Narrow upright boards below the rail.
            for ([from, to], high) in free(width, holes, RAIL) {
                let count = ((to - from) / 0.127).round().max(1.0);
                let each = (to - from) / count;
                let mut x = from;
                while x < to - 0.01 {
                    if !dice.hits(lost(state) * 0.5) {
                        let out = dice.of(0.0, 0.0015);
                        Board::new(
                            [x + each / 2.0, 0.08, 0.012 - out],
                            [x + each / 2.0, high, 0.012 - out],
                            FRONT,
                            each - 0.0035,
                            0.013,
                        )
                        .ends([End::Hidden; 2])
                        .light(dice.of(0.86, 1.0))
                        .add(heap.on(trim), dice);
                    }
                    x += each;
                }
                let dark = heap.on(bare_wood(State::Worn));
                plane(
                    dark,
                    [
                        [to, 0.0, 0.0125],
                        [from, 0.0, 0.0125],
                        [from, high, 0.0125],
                        [to, high, 0.0125],
                    ],
                    0.22,
                );
            }
        }
        Finish::Kitchen => {
            let tiles = Surface::new(Material::WallTiles, state);
            let place = |x: f32, y: f32, behind: f32| [x, y, behind - 0.006];
            Sheet {
                surface: tiles,
                across: [0.0, width],
                along: [0.0, RAIL],
                holes,
                lost: lost(state) * 0.8,
                seed: seed + 9,
                joins: [true, false],
                place: &place,
                looks: FRONT,
            }
            .add(heap, dice);
        }
        Finish::Bedroom => {}
    }
    for [from, to] in spans(0.0, 0.14) {
        if dice.hits(lost(state) * 0.6) {
            continue;
        }
        Board::new([from, 0.066, 0.0], [to, 0.066, 0.0], FRONT, 0.132, 0.017)
            .ends([End::Hidden; 2])
            .add(heap.on(trim), dice);
        Board::new(
            [from, 0.009, -0.016],
            [to, 0.009, -0.016],
            FRONT,
            0.018,
            0.012,
        )
        .ends([End::Hidden; 2])
        .light(0.8)
        .add(heap.on(trim), dice);
    }
    if finish != Finish::Bedroom {
        for [from, to] in spans(RAIL, RAIL + 0.05) {
            Board::new(
                [from, RAIL + 0.012, 0.0],
                [to, RAIL + 0.012, 0.0],
                FRONT,
                0.056,
                0.026,
            )
            .ends([End::Hidden; 2])
            .add(heap.on(trim), dice);
        }
    }
    Board::new(
        [0.0, CEILING - 0.045, 0.0],
        [width, CEILING - 0.045, 0.0],
        unit([0.0, -0.45, -1.0]),
        0.088,
        0.018,
    )
    .ends([End::Hidden; 2])
    .light(0.9)
    .add(heap.on(trim), dice);
    dirty(heap, seed);
}

/// Smoke below the ceiling, hands at the rail, dust at the foot.
fn dirty(heap: &mut Heap, seed: u32) {
    heap.soiled(|[x, y, z], _| {
        let patch = noise([x * 0.8 + z * 0.8, y * 0.7], seed + 5) - 0.5;
        let above = smooth(y + 0.5 * patch, CEILING - 0.65, CEILING + 0.05) * 0.30;
        let below = smooth(0.30 + 0.3 * patch - y, 0.0, 0.32) * 0.34;
        let light = 1.0 + 0.12 * patch - above;
        [
            light * (1.0 - 0.8 * below),
            light * (1.0 - below),
            light * (1.0 - 1.2 * below),
        ]
    });
}

/// A plain piece of wall.
pub(super) fn wall(
    heap: &mut Heap,
    dice: &mut Dice,
    paint: &Paint,
    finish: Finish,
    state: State,
    modules: u8,
) {
    let width = f32::from(modules) * MODULE;
    face(heap, dice, paint, finish, state, width, &[]);
    // What an electrician left.
    if modules == 1 && finish != Finish::Kitchen {
        let plate = heap.on(brass(state));
        plate.block([0.30, 1.22, -0.003], [0.035, 0.057, 0.004], 0.002);
        plate.block([0.30, 1.22, -0.010], [0.005, 0.010, 0.008], 0.001);
    } else {
        let plate = heap.on(brass(state));
        plate.block([width * 0.62, 0.32, -0.017], [0.035, 0.057, 0.004], 0.002);
    }
    heap.holds([0.0, 0.0, 0.0], [width, CEILING, 0.1]);
}

/// A window from inside, with the bright day behind it.
pub(super) fn window(
    heap: &mut Heap,
    dice: &mut Dice,
    paint: &Paint,
    finish: Finish,
    state: State,
    glass: Glass,
) {
    let width = 2.0 * MODULE;
    face(heap, dice, paint, finish, state, width, &[WINDOW]);
    let [[left, right], [low, high]] = [WINDOW.x, WINDOW.y];
    let trim = heap.on(paint.trim(state));
    for (x, looks) in [(left, 1.0), (right, -1.0)] {
        planed(
            trim,
            [
                [x, low, 0.0],
                [x, low, OUTER],
                [x, high, OUTER],
                [x, high, 0.0],
            ],
            [looks, 0.0, 0.0],
            0.9,
        );
    }
    planed(
        trim,
        [
            [left, high, 0.0],
            [left, high, OUTER],
            [right, high, OUTER],
            [right, high, 0.0],
        ],
        DOWN,
        0.75,
    );
    for x in [left - 0.05, right + 0.05] {
        Board::new([x, low, 0.0], [x, high + 0.002, 0.0], FRONT, 0.10, 0.020)
            .ends([End::Hidden; 2])
            .add(trim, dice);
    }
    Board::new(
        [left - 0.115, high + 0.055, 0.0],
        [right + 0.115, high + 0.055, 0.0],
        FRONT,
        0.11,
        0.024,
    )
    .add(trim, dice);
    // A board to put flowers on, and one below it.
    Board::new(
        [left - 0.13, low - 0.013, -0.012],
        [right + 0.13, low - 0.013, -0.012],
        UP,
        0.115,
        0.026,
    )
    .beam()
    .add(trim, dice);
    Board::new(
        [left - 0.10, low - 0.062, 0.0],
        [right + 0.10, low - 0.062, 0.0],
        FRONT,
        0.075,
        0.018,
    )
    .add(trim, dice);
    let half = f32::midpoint(low, high);
    sash(
        heap,
        dice,
        paint,
        state,
        [left, right],
        [low, half + 0.018],
        0.022,
        glass,
        1,
    );
    sash(
        heap,
        dice,
        paint,
        state,
        [left, right],
        [half - 0.018, high],
        0.060,
        glass,
        0,
    );
    if glass == Glass::Boarded {
        let from: Vec<usize> = heap.parts.iter().map(|part| part.at.len()).collect();
        boards(heap, dice, state, WINDOW);
        // They were nailed to the outside.
        for (number, part) in heap.parts.iter_mut().enumerate() {
            for at in &mut part.at[from.get(number).copied().unwrap_or(0)..] {
                at[2] += 0.165;
            }
        }
    }
    let day = heap.on(Surface::new(Material::Cotton, State::Kept)
        .colour([255, 246, 226])
        .glows());
    let [a, b, c, d] = [left - 0.5, right + 0.5, low - 0.5, high + 0.5];
    plane(
        day,
        [[b, c, 0.42], [a, c, 0.42], [a, d, 0.42], [b, d, 0.42]],
        1.0,
    );
    heap.holds([0.0, 0.0, 0.0], [width, CEILING, 0.1]);
}

/// The opening to a door: an outer one, or one to the next room, of which this is one half.
pub(super) fn doorway(
    heap: &mut Heap,
    dice: &mut Dice,
    paint: &Paint,
    finish: Finish,
    state: State,
    outer: bool,
) {
    let (hole, deep) = if outer { (DOOR, OUTER) } else { (INNER, HALF) };
    face(heap, dice, paint, finish, state, MODULE, &[hole]);
    let [[left, right], [_, high]] = [hole.x, hole.y];
    let trim = heap.on(paint.trim(state));
    for (x, looks) in [(left, 1.0), (right, -1.0)] {
        planed(
            trim,
            [
                [x, 0.0, 0.0],
                [x, 0.0, deep],
                [x, high, deep],
                [x, high, 0.0],
            ],
            [looks, 0.0, 0.0],
            0.85,
        );
    }
    planed(
        trim,
        [
            [left, high, 0.0],
            [left, high, deep],
            [right, high, deep],
            [right, high, 0.0],
        ],
        DOWN,
        0.7,
    );
    for x in [left - 0.045, right + 0.045] {
        Board::new([x, 0.0, 0.0], [x, high + 0.002, 0.0], FRONT, 0.09, 0.021).add(trim, dice);
    }
    Board::new(
        [left - 0.105, high + 0.050, 0.0],
        [right + 0.105, high + 0.050, 0.0],
        FRONT,
        0.10,
        0.025,
    )
    .add(trim, dice);
    if outer {
        let dark = heap.on(bare_wood(State::Worn));
        let z = OUTER + 0.01;
        plane(
            dark,
            [
                [right, 0.0, z],
                [left, 0.0, z],
                [left, high, z],
                [right, high, z],
            ],
            0.08,
        );
    }
    heap.holds([0.0, 0.0, 0.0], [left, CEILING, 0.1]);
    heap.holds([right, 0.0, 0.0], [MODULE, CEILING, 0.1]);
    heap.holds([left, high, 0.0], [right, CEILING, 0.1]);
}

/// A piece of a floor from X 0 and Z 0 on, so many modules wide and two deep. Boards have come up, and dust lies where nobody
/// walks.
pub(super) fn floor(heap: &mut Heap, dice: &mut Dice, finish: Finish, state: State, modules: u8) {
    const CELLS: u8 = 6;
    let wide = f32::from(modules) * MODULE;
    let deep = 2.0 * MODULE;
    let surface = finish.floor(state);
    let seed = 300 + dice.one(1000);
    let bump = |n: u8, m: u8| {
        // The edges fit the next piece.
        let edge = n == 0 || m == 0 || n == CELLS || m == CELLS;
        let [x, z] = [n, m].map(f32::from);
        if edge {
            0.0
        } else {
            -0.007 * noise([x * 0.9, z * 0.9], seed)
        }
    };
    let part = heap.on(surface);
    for n in 0..CELLS {
        for m in 0..CELLS {
            let corner = |n: u8, m: u8| {
                let [x, z] = [n, m].map(|n| f32::from(n) / f32::from(CELLS));
                let [x, z] = [x * wide, z * deep];
                [x, bump(n, m), z]
            };
            facing(
                part,
                [
                    corner(n, m),
                    corner(n, m + 1),
                    corner(n + 1, m + 1),
                    corner(n + 1, m),
                ],
                UP,
                1.0,
            );
        }
    }
    if finish != Finish::Kitchen && state >= State::Worn {
        for _ in 0..if state == State::Worn { 2 } else { 6 } {
            let [x, z] = [dice.of(0.1, wide - 0.9), dice.of(0.1, deep - 0.1)];
            let long = dice.of(0.35, 0.8);
            let up = [0.004, dice.of(0.010, 0.045)];
            let turn = dice.off(0.03);
            Board::new([x, up[0], z], [x + long, up[1], z + turn], UP, 0.057, 0.013)
                .beam()
                .ends([End::Broken, End::Sawn])
                .light(dice.of(0.7, 1.0))
                .add(heap.on(surface), dice);
        }
    }
    heap.soiled(|[x, y, z], _| {
        let dust = smooth(noise([x * 1.1 + 7.0, z * 1.1], seed + 1), 0.35, 0.85);
        let foot = 1.0 - 0.18 * noise([x * 4.0, z * 4.0 + y], seed + 2);
        [
            foot,
            foot * mix(1.0, 0.95, dust),
            foot * mix(1.0, 0.84, dust),
        ]
    });
    heap.holds([0.0, -0.1, 0.0], [wide, 0.0, deep]);
}

/// A piece of a ceiling over a floor of the same size.
pub(super) fn ceiling(heap: &mut Heap, dice: &mut Dice, state: State, modules: u8) {
    let wide = f32::from(modules) * MODULE;
    let deep = 2.0 * MODULE;
    let seed = 400 + dice.one(1000);
    let place = |x: f32, z: f32, behind: f32| [x, CEILING + behind, z];
    Sheet {
        surface: whitewash(state),
        across: [0.0, wide],
        along: [0.0, deep],
        holes: &[],
        lost: lost(state) * 1.2,
        seed,
        joins: [true, true],
        place: &place,
        looks: DOWN,
    }
    .add(heap, dice);
    heap.soiled(|[x, _, z], _| {
        let damp = smooth(noise([x * 0.9 + 2.0, z * 0.9], seed + 5), 0.45, 0.75);
        let ring = 1.0 - 0.25 * damp;
        [
            ring,
            ring * mix(1.0, 0.93, damp),
            ring * mix(1.0, 0.80, damp),
        ]
    });
    heap.holds([0.0, CEILING, 0.0], [wide, CEILING + 0.1, deep]);
}

/// What came down from the ceiling and the walls: pieces of plaster, laths, dust, leaves of paper. It lies in a square of two
/// metres around X 0 and Z 0.
pub(super) fn rubble(heap: &mut Heap, dice: &mut Dice, state: State) {
    let count = if state == State::Worn { 34 } else { 70 };
    for number in 0..count {
        // More of it lies in the middle.
        let far = dice.roll() * dice.of(0.2, 1.0);
        let [sine, cosine] = crate::kit::sine_and_cosine(dice.of(0.0, 6.2));
        let [x, z] = [far * cosine, far * sine];
        let size = dice.of(0.012, 0.075) * (1.2 - far * 0.6);
        let turn = crate::write::Turn::new([dice.off(0.35), dice.off(3.0), dice.off(0.35)]);
        let surface = if number % 5 == 0 {
            Surface::new(Material::Stucco, State::Broken).colour([188, 178, 156])
        } else {
            whitewash(State::Broken)
        };
        let half = [size, 0.007, size * dice.of(0.5, 1.0)];
        heap.on(surface).block_turned(
            [x, 0.010 + 0.05 * (0.35 - far).max(0.0), z],
            half,
            0.0,
            &turn,
        );
    }
    for _ in 0..5 {
        let [x, z] = [dice.off(0.7), dice.off(0.7)];
        let [sine, cosine] = crate::kit::sine_and_cosine(dice.of(0.0, 6.2));
        let long = dice.of(0.2, 0.7);
        let wood = heap.on(bare_wood(State::Broken));
        Board::new(
            [x, 0.004, z],
            [x + long * cosine, dice.of(0.006, 0.05), z + long * sine],
            UP,
            0.036,
            0.007,
        )
        .beam()
        .ends([End::Broken; 2])
        .light(dice.of(0.7, 1.0))
        .add(wood, dice);
    }
    let paper = Surface::new(Material::Cotton, State::Broken).colour([206, 196, 168]);
    for _ in 0..4 {
        let [x, z] = [dice.off(1.0), dice.off(1.0)];
        let [sine, cosine] = crate::kit::sine_and_cosine(dice.of(0.0, 6.2));
        let at =
            |a: f32, b: f32, up: f32| [x + a * cosine - b * sine, up, z + a * sine + b * cosine];
        let up = dice.of(0.006, 0.03);
        let part = heap.on(paper);
        facing(
            part,
            [
                at(0.0, 0.0, 0.004),
                at(0.108, 0.0, 0.004),
                at(0.108, 0.279, 0.005),
                at(0.0, 0.279, 0.005),
            ],
            UP,
            1.0,
        );
        facing(
            part,
            [
                at(0.108, 0.0, 0.004),
                at(0.216, 0.0, up),
                at(0.216, 0.279, up * 0.5),
                at(0.108, 0.279, 0.005),
            ],
            UP,
            0.92,
        );
    }
    heap.parts
        .iter_mut()
        .for_each(|part| part.tint.resize(part.at.len(), grey(1.0)));
}

/// A fireplace before a wall, two modules wide: brick around a black hole, a shelf above it, a slab before it.
pub(super) fn fireplace(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State) {
    let middle = MODULE;
    let brick = heap.on(Surface::new(Material::Brick, state).seed(2));
    let [deep, half, opening, high] = [0.20, 0.72, 0.42, 0.78];
    for side in [-1.0_f32, 1.0] {
        let x = middle + side * f32::midpoint(half, opening);
        brick.block(
            [x, 0.59, -deep / 2.0],
            [(half - opening) / 2.0, 0.59, deep / 2.0],
            0.006,
        );
    }
    brick.block(
        [middle, f32::midpoint(high, 1.18), -deep / 2.0],
        [opening, (1.18 - high) / 2.0, deep / 2.0],
        0.006,
    );
    // Inside it is black with soot.
    let soot = Surface::new(Material::Brick, State::Ruined)
        .seed(2)
        .colour([54, 46, 42]);
    let part = heap.on(soot);
    // The wall is right behind it.
    let [a, b, z] = [middle - opening, middle + opening, -0.026];
    facing(
        part,
        [[a, 0.0, z], [b, 0.0, z], [b, high, z], [a, high, z]],
        FRONT,
        0.35,
    );
    facing(
        part,
        [[a, 0.0, -deep], [a, 0.0, z], [a, high, z], [a, high, -deep]],
        [1.0, 0.0, 0.0],
        0.45,
    );
    facing(
        part,
        [[b, 0.0, -deep], [b, 0.0, z], [b, high, z], [b, high, -deep]],
        [-1.0, 0.0, 0.0],
        0.45,
    );
    facing(
        part,
        [
            [a, 0.012, -deep],
            [b, 0.012, -deep],
            [b, 0.012, z],
            [a, 0.012, z],
        ],
        UP,
        0.35,
    );
    facing(
        part,
        [
            [a, high, -deep],
            [b, high, -deep],
            [b, high, z],
            [a, high, z],
        ],
        DOWN,
        0.2,
    );
    let slab = heap.on(Surface::new(Material::Concrete, state)
        .seed(2)
        .colour([128, 112, 98]));
    slab.block(
        [middle, 0.018, -deep - 0.20],
        [half + 0.05, 0.022, 0.20],
        0.006,
    );
    let shelf = heap.on(paint.door(state));
    Board::new(
        [middle - 0.86, 1.26, -0.145],
        [middle + 0.86, 1.26 - dice.of(0.0, 0.012), -0.145],
        UP,
        0.29,
        0.042,
    )
    .beam()
    .add(shelf, dice);
    Board::new(
        [middle - 0.78, 1.205, -deep + 0.005],
        [middle + 0.78, 1.205, -deep + 0.005],
        unit([0.0, -0.4, -1.0]),
        0.075,
        0.022,
    )
    .add(shelf, dice);
    // Two logs that nobody burnt, and ash.
    let wood = heap.on(Surface::new(Material::PoleWood, State::Ruined).colour([64, 52, 44]));
    wood.tube(
        &[
            ([middle - 0.26, 0.07, -0.08], 0.052),
            ([middle + 0.22, 0.075, -0.07], 0.046),
        ],
        9,
    );
    wood.tube(
        &[
            ([middle - 0.18, 0.15, -0.06], 0.043),
            ([middle + 0.28, 0.12, -0.10], 0.040),
        ],
        9,
    );
    heap.soiled(|[x, y, z], _| {
        let near = 1.0 - smooth((x - middle).abs(), 0.35, 0.62);
        let soot = near
            * smooth(y, 0.5, 0.95)
            * (1.0 - smooth(y, 1.0, 1.2))
            * if z < 0.0 { 0.55 } else { 0.0 };
        [1.0 - soot; 3]
    });
    heap.holds([middle - half, 0.0, -deep], [middle + half, 1.28, 0.0]);
}

/// The light of the day that comes in at a window.
pub(super) const DAY: Lamp = Lamp {
    colour: [255, 232, 198],
    radius: 4.6,
    flickers: false,
    burns: true,
};
/// Where the light of the day is, seen from the middle of the foot of a window: in the room, at the height of the eyes.
const AT: Point = [MODULE, 1.4, -0.5];

/// The light of the day at a window: sheets of light in the dust, from between the boards to the floor. `way` is where the
/// light of the sun goes, seen from the wall; the sun does not come in at every window, and there it is only pale.
pub(super) fn daylight(heap: &mut Heap, dice: &mut Dice, way: Point) {
    let shines = way[2] < -0.1;
    let (way, strength) = if shines {
        (unit(way), 0.05)
    } else {
        (unit([0.0, -0.7, -0.7]), 0.025)
    };
    let [[left, right], [low, high]] = [WINDOW.x, WINDOW.y];
    let light = Surface::new(Material::Glass, State::Kept)
        .colour([255, 236, 196])
        .glows();
    let mut y = low + 0.10;
    while y < high - 0.05 {
        let tall = dice.of(0.012, 0.05);
        let [a, b] = [left + dice.of(0.03, 0.15), right - dice.of(0.03, 0.15)];
        let reach = (y / -way[1]).min(4.5);
        beam(
            heap.on(light),
            [[a, y, -0.02], [b, y, -0.02]],
            tall,
            way,
            reach,
            strength,
        );
        y += dice.of(0.14, 0.30);
    }
    for part in &mut heap.parts {
        for at in &mut part.at {
            *at = less(*at, AT);
        }
    }
}

/// One sheet of light, seen from both sides. It fades on its way.
fn beam(part: &mut Part, [a, b]: [Point; 2], tall: f32, way: Point, reach: f32, strength: f32) {
    const STEPS: u8 = 4;
    for sheet in 0..3_u8 {
        let up = tall * (f32::from(sheet) / 2.0 - 0.5);
        for step in 0..STEPS {
            let at = |part: f32| [a, b].map(|at| plus(plus(at, UP, up), way, reach * part));
            let [from, to] = [step, step + 1].map(|n| f32::from(n) / f32::from(STEPS));
            let [p, q] = at(from);
            let [r, s] = at(to);
            let normal = unit(cross(less(q, p), less(r, p)));
            for (four, normal) in [([p, q, s, r], normal), ([q, p, r, s], normal.map(|n| -n))] {
                let first = part.at.len();
                quad(
                    part,
                    four,
                    [normal; 4],
                    [[0.45, 0.45], [0.55, 0.45], [0.55, 0.55], [0.45, 0.55]],
                    [1.0; 4],
                );
                for number in first..first + 4 {
                    let place = part.at[number];
                    let is_far = dot(less(place, p), way) > reach / f32::from(STEPS) / 2.0;
                    let along = if is_far { to } else { from };
                    #[allow(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "from 0 to 1"
                    )]
                    let solid = (255.0 * (strength * (1.0 - 0.75 * along)).clamp(0.0, 1.0)) as u8;
                    part.tint[number][3] = solid;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet<'a>(
        lost: f32,
        seed: u32,
        holes: &'a [Hole],
        place: &'a dyn Fn(f32, f32, f32) -> Point,
    ) -> Sheet<'a> {
        Sheet {
            surface: whitewash(State::Ruined),
            across: [0.0, 2.0 * MODULE],
            along: [0.0, CEILING],
            holes,
            lost,
            seed,
            joins: [true, false],
            place,
            looks: FRONT,
        }
    }

    fn flat(x: f32, y: f32, behind: f32) -> Point {
        [x, y, behind]
    }

    /// The area of what looks into the room at the depth of the plaster.
    fn area(heap: &Heap) -> f32 {
        let parts = heap.parts.iter();
        let parts = parts.filter(|part| part.surface.kind == Material::Plaster);
        parts
            .flat_map(|part| {
                part.triangles.iter().map(|three| {
                    let [a, b, c] = three.map(|n| part.at[n as usize]);
                    let faces = cross(less(b, a), less(c, a));
                    assert!(faces[2] < 1e-6, "a face looks into the wall");
                    dot(faces, faces).sqrt() / 2.0
                })
            })
            .sum()
    }

    #[test]
    fn a_hole_goes_on_into_the_next_sheet_only_in_a_ruin() {
        let width = 2.0 * MODULE;
        let rows = || (1..24_u8).map(|n| f32::from(n) * 0.1);
        let edges = |lost: f32| {
            let [one, two] = [3, 4].map(|seed| sheet(lost, seed, &[], &flat));
            rows()
                .map(|y| [one.gone([width, y]), two.gone([0.0, y])])
                .collect::<Vec<_>>()
        };
        let ruin = edges(0.36);
        assert!(ruin.iter().all(|[one, two]| (one - two).abs() < 1e-6));
        assert!(ruin.iter().any(|[one, _]| *one > 0.0));
        assert!(edges(0.15).iter().all(|[one, _]| *one < 0.0));
    }

    #[test]
    fn plaster_covers_all_but_its_holes_and_the_openings() {
        let all = 2.0 * MODULE * CEILING;
        let window = (WINDOW.x[1] - WINDOW.x[0]) * (WINDOW.y[1] - WINDOW.y[0]);
        let of = |lost: f32, holes: &[Hole]| {
            let mut heap = Heap::default();
            sheet(lost, 3, holes, &flat).add(&mut heap, &mut Dice::new("sheet", 1));
            area(&heap)
        };
        assert!((of(0.0, &[]) - all).abs() < 1e-3);
        assert!((of(0.0, &[WINDOW]) - (all - window)).abs() < 1e-3);
        let [worn, ruined] = [0.055, 0.36].map(|lost| of(lost, &[]));
        assert!(
            ruined < 0.75 * all && ruined > 0.2 * all,
            "{ruined} of {all}"
        );
        assert!(worn > ruined && worn < all + 1e-3, "{worn} of {all}");
    }

    #[test]
    fn a_wall_goes_on_below_a_window_and_not_below_a_door() {
        let width = 2.0 * MODULE;
        let [[left, right], [low, _]] = [WINDOW.x, WINDOW.y];
        assert_eq!(
            free(width, &[WINDOW], RAIL),
            [
                ([0.0, left], RAIL),
                ([left, right], low),
                ([right, width], RAIL)
            ]
        );
        let [left, right] = DOOR.x;
        assert_eq!(
            free(MODULE, &[DOOR], RAIL),
            [([0.0, left], RAIL), ([right, MODULE], RAIL)]
        );
    }
}
