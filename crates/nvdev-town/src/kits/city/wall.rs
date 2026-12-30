// SPDX-License-Identifier: GPL-3.0-only

//! A wall as a mason has it: a sheet of cells of 8 by 12 inches in which there are windows, places where the outer bricks
//! fell, and holes. The sheet goes straight on or round a corner, and everything on it is measured along it: `u` from its
//! left end on the grid, `y` up, and `d` from its outside inwards.

use crate::form::{Build, Flat, Point, Tint, WHITE, count, face, plus, quad, unit};
use crate::kit::{MODULE, Part, Surface, sine_and_cosine};

/// The size of a cell: a sixth of a module along, which is a brick, and a quarter up.
pub(super) const CELL: Flat = [MODULE / 6.0, MODULE / 4.0];
/// How thick a wall is, and how thick its outer bricks are.
pub(super) const THICK: f32 = 0.36;
const SKIN: f32 = 0.11;

/// Which way a wall goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Way {
    /// Along X, with its outside at Z 0.
    Straight,
    /// Round the corner of a square with this side, from its west side to its front.
    Round(f32),
}

impl Way {
    /// How far a wall goes round.
    pub(super) fn long(self, straight: f32) -> f32 {
        match self {
            Self::Straight => straight,
            Self::Round(radius) => radius * std::f32::consts::FRAC_PI_2,
        }
    }

    pub(super) fn at(self, [u, y]: Flat, d: f32) -> Point {
        match self {
            Self::Straight => [u, y, d],
            Self::Round(radius) => {
                let [sine, cosine] = sine_and_cosine(std::f32::consts::PI + u / radius);
                [
                    radius + cosine * (radius - d),
                    y,
                    radius + sine * (radius - d),
                ]
            }
        }
    }

    /// To the outside.
    pub(super) fn out(self, u: f32) -> Point {
        match self {
            Self::Straight => [0.0, 0.0, -1.0],
            Self::Round(radius) => {
                let [sine, cosine] = sine_and_cosine(std::f32::consts::PI + u / radius);
                [cosine, 0.0, sine]
            }
        }
    }

    /// To where `u` grows.
    fn along(self, u: f32) -> Point {
        let [x, _, z] = self.out(u);
        [-z, 0.0, x]
    }

    /// The places at which something from one end to the other has to bend.
    fn steps(self, [from, to]: Flat) -> Vec<f32> {
        let steps = match self {
            Self::Straight => 1,
            Self::Round(_) => {
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "a corner is short"
                )]
                let steps = ((to - from) / 0.62).ceil().max(1.0) as usize;
                steps
            }
        };
        crate::form::places(from, to, steps).collect()
    }
}

/// A field that faces out, or in when `inside`.
pub(super) fn field(part: &mut Part, way: Way, u: Flat, [y0, y1]: Flat, d: f32, inside: bool) {
    let side = if inside { -1.0 } else { 1.0 };
    for pair in way.steps(u).windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let normals = [a, b, b, a].map(|u| way.out(u).map(|n| n * side));
        let corners = [[a, y0], [b, y0], [b, y1], [a, y1]];
        quad(
            part,
            corners.map(|at| way.at(at, d)),
            normals,
            corners.map(|[u, y]| [u, -y]),
        );
    }
}

/// A field that lies: it faces up, or down.
pub(super) fn floor(part: &mut Part, way: Way, u: Flat, y: f32, [d0, d1]: Flat, up: bool) {
    let normal = [0.0, if up { 1.0 } else { -1.0 }, 0.0];
    for pair in way.steps(u).windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let corners = [[a, d0], [b, d0], [b, d1], [a, d1]];
        quad(
            part,
            corners.map(|[u, d]| way.at([u, y], d)),
            [normal; 4],
            corners,
        );
    }
}

/// A field that stands across the wall. It faces where `u` grows, or back.
pub(super) fn end(part: &mut Part, way: Way, u: f32, [y0, y1]: Flat, [d0, d1]: Flat, on: bool) {
    let side = if on { 1.0 } else { -1.0 };
    let corners = [[d0, y0], [d1, y0], [d1, y1], [d0, y1]];
    let normal = way.along(u).map(|n| n * side);
    quad(
        part,
        corners.map(|[d, y]| way.at([u, y], d)),
        [normal; 4],
        corners.map(|[d, y]| [d, -y]),
    );
}

/// A bar on the wall from its nearer side to its farther one, without a back.
pub(super) fn slab(part: &mut Part, way: Way, u: Flat, y: Flat, d: Flat) {
    field(part, way, u, y, d[0], false);
    floor(part, way, u, y[1], d, true);
    floor(part, way, u, y[0], d, false);
    end(part, way, u[0], y, d, false);
    end(part, way, u[1], y, d, true);
}

/// A bar with its edges cut off, for what one has before the eyes.
pub(super) fn fine(part: &mut Part, way: Way, u: Flat, y: Flat, d: Flat, cut: f32) {
    if way != Way::Straight {
        return slab(part, way, u, y, d);
    }
    let middle = [
        f32::midpoint(u[0], u[1]),
        f32::midpoint(y[0], y[1]),
        f32::midpoint(d[0], d[1]),
    ];
    let half = [
        (u[1] - u[0]) / 2.0,
        (y[1] - y[0]) / 2.0,
        (d[1] - d[0]) / 2.0,
    ];
    part.block(middle, half, cut);
}

/// A frame: four bars that are `wide`, of which one sees the front and the inside of the hole.
pub(super) fn frame(
    part: &mut Part,
    way: Way,
    [u0, u1]: Flat,
    [y0, y1]: Flat,
    [d0, d1]: Flat,
    wide: f32,
) {
    let [a, b, low, high] = [u0 + wide, u1 - wide, y0 + wide, y1 - wide];
    field(part, way, [u0, a], [y0, y1], d0, false);
    field(part, way, [b, u1], [y0, y1], d0, false);
    field(part, way, [a, b], [y0, low], d0, false);
    field(part, way, [a, b], [high, y1], d0, false);
    end(part, way, a, [low, high], [d0, d1], true);
    end(part, way, b, [low, high], [d0, d1], false);
    floor(part, way, [a, b], low, [d0, d1], true);
    floor(part, way, [a, b], high, [d0, d1], false);
}

/// What is at a cell of a wall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Cell {
    Wall,
    /// A window or a door, which draws its own sides.
    Open,
    /// The outer bricks fell.
    Bare,
    /// A hole.
    Gone,
}

/// A window: from its left to its right and from its sill to its head, in cells.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Hole {
    pub(super) u: [usize; 2],
    pub(super) y: [usize; 2],
}

impl Hole {
    /// The same in metres.
    pub(super) fn metres(&self) -> [Flat; 2] {
        [
            self.u.map(|n| count(n) * CELL[0]),
            self.y.map(|n| count(n) * CELL[1]),
        ]
    }
}

/// The cells of a wall.
#[derive(Debug, Clone)]
pub(super) struct Masonry {
    pub(super) way: Way,
    size: [usize; 2],
    /// How long one cell is along the wall. Round a corner it is a little less than [`CELL`] has it.
    wide: f32,
    cells: Vec<Cell>,
}

impl Masonry {
    /// A whole wall of so many cells.
    pub(super) fn new(way: Way, size: [usize; 2]) -> Self {
        let wide = way.long(count(size[0]) * CELL[0]) / count(size[0]);
        Self {
            way,
            size,
            wide,
            cells: vec![Cell::Wall; size[0] * size[1]],
        }
    }

    pub(super) fn get(&self, u: usize, y: usize) -> Cell {
        self.cells[y * self.size[0] + u]
    }

    pub(super) fn set(&mut self, u: usize, y: usize, cell: Cell) {
        self.cells[y * self.size[0] + u] = cell;
    }

    /// Opens a window, and says whether all of its place is still wall.
    pub(super) fn open(&mut self, hole: &Hole) -> bool {
        let mut whole = true;
        for y in hole.y[0]..hole.y[1] {
            for u in hole.u[0]..hole.u[1] {
                whole &= self.get(u, y) == Cell::Wall;
            }
        }
        // Where a part of it fell, the rest is a hole in a wall and no window.
        if whole {
            for y in hole.y[0]..hole.y[1] {
                for u in hole.u[0]..hole.u[1] {
                    self.set(u, y, Cell::Open);
                }
            }
        }
        whole
    }

    /// Takes away what this says for the middle of a cell, in metres: a number below 0 stays, one up to 1 loses its outer
    /// bricks, and more is a hole.
    pub(super) fn take(&mut self, much: impl Fn(Flat) -> f32) {
        for y in 0..self.size[1] {
            for u in 0..self.size[0] {
                let at = [(count(u) + 0.5) * self.wide, (count(y) + 0.5) * CELL[1]];
                let cell = match much(at) {
                    n if n < 0.0 => continue,
                    n if n < 1.0 => Cell::Bare,
                    _ => Cell::Gone,
                };
                self.set(u, y, cell);
            }
        }
    }

    /// The cell beside another one. Beyond the wall it goes on as it is there.
    fn beside(&self, u: usize, y: usize, [right, up]: [i8; 2]) -> Cell {
        let to = |n: usize, by: i8, most: usize| match by {
            -1 => n.saturating_sub(1),
            1 => (n + 1).min(most - 1),
            _ => n,
        };
        self.get(to(u, right, self.size[0]), to(y, up, self.size[1]))
    }

    /// A corner of the cells. One where something fell is a little beside its place.
    fn corner(&self, u: usize, y: usize) -> Flat {
        let around = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| {
            let there = u >= a && y >= b && u - a < self.size[0] && y - b < self.size[1];
            there.then(|| self.get(u - a, y - b))
        });
        let fell = around
            .iter()
            .flatten()
            .any(|cell| matches!(cell, Cell::Bare | Cell::Gone));
        let window = around.contains(&Some(Cell::Open));
        let ends = u == 0 || u == self.size[0];
        let at = [count(u) * self.wide, count(y) * CELL[1]];
        if !fell || window {
            return at;
        }
        let noise = |by: u32| crate::form::cloud([at[0] * 7.3, at[1] * 9.1, 0.0], 0.61, by) - 0.5;
        [
            at[0] + if ends { 0.0 } else { noise(41) * 0.26 },
            at[1] + noise(42) * 0.20,
        ]
    }

    /// The lines between which cells of a whole wall go together, so that no edge lies beside a corner of another field.
    fn lines(&self, across: bool, most: usize) -> Vec<usize> {
        let [size, other] = if across {
            [self.size[0], self.size[1]]
        } else {
            [self.size[1], self.size[0]]
        };
        let get = |n: usize, m: usize| {
            if across {
                self.get(n, m)
            } else {
                self.get(m, n)
            }
        };
        let changes = |n: usize| {
            (0..other).any(|m| (get(n - 1, m) == Cell::Open) != (get(n, m) == Cell::Open))
        };
        let mut lines = vec![0];
        for n in 1..size {
            if changes(n) || n - lines[lines.len() - 1] >= most {
                lines.push(n);
            }
        }
        lines.push(size);
        lines
    }

    /// Draws the wall. Where the outer bricks fell one sees what is behind them, a little further in.
    pub(super) fn draw(&self, b: &mut Build, surface: Surface, behind: (Surface, Tint)) {
        let [across, up] = [self.lines(true, 12), self.lines(false, 6)];
        for ys in up.windows(2) {
            for us in across.windows(2) {
                self.area(b, [us[0], us[1]], [ys[0], ys[1]], surface, behind);
            }
        }
    }

    /// Draws a part of the wall: as one field where all of it is whole, and otherwise in halves, down to the single cells where
    /// something fell.
    fn area(
        &self,
        b: &mut Build,
        us: [usize; 2],
        ys: [usize; 2],
        surface: Surface,
        behind: (Surface, Tint),
    ) {
        let whole = |cell: Cell| {
            (us[0]..us[1])
                .all(|u| (ys[0]..ys[1]).all(|y| self.get(u, y) == cell && self.still(u, y)))
        };
        let [wide, high] = [us[1] - us[0], ys[1] - ys[0]];
        if whole(Cell::Open) {
            return;
        }
        if whole(Cell::Wall) {
            let u = us.map(|n| count(n) * self.wide);
            let y = ys.map(|n| count(n) * CELL[1]);
            b.on(surface, WHITE, |part| {
                field(part, self.way, u, y, 0.0, false);
            });
        } else if wide * high <= 1 {
            self.cell(b, us[0], ys[0], surface, behind);
        } else if wide >= high {
            let middle = us[0] + wide / 2;
            for us in [[us[0], middle], [middle, us[1]]] {
                self.area(b, us, ys, surface, behind);
            }
        } else {
            let middle = ys[0] + high / 2;
            for ys in [[ys[0], middle], [middle, ys[1]]] {
                self.area(b, us, ys, surface, behind);
            }
        }
    }

    /// Whether none of its corners has moved.
    fn still(&self, u: usize, y: usize) -> bool {
        let fell =
            |right: i8, up: i8| matches!(self.beside(u, y, [right, up]), Cell::Bare | Cell::Gone);
        !(-1..=1).any(|right| (-1..=1).any(|up| fell(right, up)))
    }

    /// Draws one cell, with the broken edges of the wall around it.
    fn cell(&self, b: &mut Build, u: usize, y: usize, surface: Surface, behind: (Surface, Tint)) {
        let cell = self.get(u, y);
        let (d, on) = match cell {
            Cell::Wall => (0.0, (surface, WHITE)),
            Cell::Bare => (SKIN, behind),
            Cell::Open | Cell::Gone => return,
        };
        let way = self.way;
        let corners = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(a, c)| self.corner(u + a, y + c));
        b.on(on.0, on.1, |part| {
            let normals = corners.map(|[u, _]| way.out(u));
            quad(
                part,
                corners.map(|at| way.at(at, d)),
                normals,
                corners.map(|[u, y]| [u, -y]),
            );
        });
        let sides = [
            ([0, -1], 0, 1),
            ([1, 0], 1, 2),
            ([0, 1], 2, 3),
            ([-1, 0], 3, 0),
        ];
        for (to, from, on_to) in sides {
            let deep = match (cell, self.beside(u, y, to)) {
                (Cell::Wall, Cell::Bare) => SKIN,
                (Cell::Wall | Cell::Bare, Cell::Gone) => THICK,
                _ => continue,
            };
            let [p, q] = [corners[from], corners[on_to]];
            let edge = [way.at(p, d), way.at(q, d), way.at(q, deep), way.at(p, deep)];
            let toward = plus(
                way.along(p[0]).map(|n| n * f32::from(to[0])),
                [0.0, 1.0, 0.0],
                f32::from(to[1]),
            );
            // Fresh breaks are redder than the dirty face of the wall, and it is dark between them.
            b.on(behind.0, [150, 138, 128], |part| {
                face(part, &edge, unit(toward));
            });
        }
    }
}
