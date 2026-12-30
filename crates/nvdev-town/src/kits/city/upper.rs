// SPDX-License-Identifier: GPL-3.0-only

//! The upper walls: one piece from the ground floor to the roof, 6 modules wide. The style says how high a floor is, of what
//! the wall is and where its windows are; the state and the seed say what is left of them.

use super::look;
use super::wall::{CELL, Hole, Masonry, THICK, Way, end, field, floor, slab};
use super::window::{Dress, Kind, glazed, pane, rooms, run, slab_edge, soot, up, window};
use crate::form::{Build, Flat, Tint, WHITE, cloud, count, solid};
use crate::kit::{MODULE, Name, Part, Piece, State, Surface};

/// How many cells a wall of 6 modules has.
pub(super) const ACROSS: usize = 36;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Style {
    /// Red brick with sashes, sills and lintels of stone.
    Brick,
    /// Light brick with piers that rise to the roof, and steel windows.
    Hotel,
    /// Light brick with a large and a small window.
    Flat,
    /// Concrete with bands of glass. The height of its storeys follows the Prudential Building in Buffalo, HABS NY-5487.
    Office,
    /// The tower: fins of stone, and between them strips of glass and bronze. A foot with two steps back and piers that go
    /// through are known from the Richfield Oil Building in Los Angeles, HABS CA-1987; nothing was measured from its drawings.
    Shaft,
}

impl Style {
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::Brick => "brick",
            Self::Hotel => "hotel",
            Self::Flat => "flat",
            Self::Office => "office",
            Self::Shaft => "shaft",
        }
    }

    /// How many cells one floor is high: 9 or 12 feet.
    pub(super) const fn floor(self) -> usize {
        match self {
            Self::Hotel | Self::Flat => 9,
            Self::Brick | Self::Office | Self::Shaft => 12,
        }
    }

    pub(super) const fn wall(self, state: State) -> Surface {
        match self {
            Self::Brick => look::brick(state),
            Self::Hotel | Self::Flat => look::buff(state),
            Self::Office => look::concrete(),
            Self::Shaft => look::stone(),
        }
    }

    /// What is behind the outer bricks.
    const fn behind(self, state: State) -> (Surface, Tint) {
        match self {
            Self::Office => (look::concrete(), [150, 134, 118]),
            _ => (look::brick(state), [170, 160, 150]),
        }
    }

    const fn paint(self) -> Tint {
        match self {
            Self::Brick => [208, 202, 182],
            Self::Hotel => look::TEAL,
            Self::Flat => look::GREEN,
            Self::Office => [150, 152, 146],
            Self::Shaft => look::BRONZE,
        }
    }

    /// The windows of a floor in cells: from the left to the right, and from the sill to the head.
    const fn windows(self) -> &'static [([usize; 2], [usize; 2], Kind)] {
        match self {
            Self::Brick => &[
                ([3, 9], [3, 10], Kind::Sash),
                ([15, 21], [3, 10], Kind::Sash),
                ([27, 33], [3, 10], Kind::Sash),
            ],
            Self::Hotel => &[
                ([5, 13], [2, 8], Kind::Leaves),
                ([23, 31], [2, 8], Kind::Leaves),
            ],
            Self::Flat => &[
                ([3, 11], [3, 8], Kind::Steel([3, 2])),
                ([14, 17], [4, 8], Kind::Steel([1, 2])),
                ([19, 22], [4, 8], Kind::Steel([1, 2])),
                ([25, 33], [3, 8], Kind::Steel([3, 2])),
            ],
            Self::Office => &[([1, 35], [4, 10], Kind::Steel([12, 3]))],
            Self::Shaft => &[],
        }
    }
}

/// A corner of the house that fell: how high the wall still is at the corner, how much higher for each metre away from it, and
/// at which end of the wall it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Fell {
    pub(super) keeps: f32,
    pub(super) rises: f32,
    pub(super) left: bool,
}

/// How much of a wall is gone at a place: see [`Masonry::take`].
fn gone(state: State, seed: u32, [u, y]: Flat, high: f32) -> f32 {
    let at = [u, y, 0.0];
    let large = cloud(at, 2.3, seed);
    let small = cloud(at, 0.7, seed + 1);
    // Water comes in from the roof, so the upper edge goes first.
    let above = (1.0 - (high - y) / 3.0).clamp(0.0, 1.0);
    let much = 0.72 * large + 0.28 * small + 0.16 * above;
    match state {
        State::Kept => -1.0,
        State::Worn => (much - 0.86) * 9.0,
        State::Broken => (much - 0.74) * 6.0,
        State::Ruined => (much - 0.64) * 7.5,
    }
}

/// An upper wall in a state.
pub(super) fn upper(
    name: Name,
    style: Style,
    floors: usize,
    way: Way,
    fell: Option<Fell>,
    seed: u32,
) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let across = match way {
        Way::Straight => ACROSS,
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a corner is small"
        )]
        Way::Round(radius) => (way.long(0.0).max(radius) / CELL[0]).round() as usize,
    };
    let each = style.floor();
    let high = up(each * floors);
    let mut wall = Masonry::new(way, [across, each * floors]);
    let wide = way.long(count(across) * CELL[0]);
    if style != Style::Shaft {
        wall.take(|at| gone(state, seed, at, high));
    }
    if let Some(fell) = fell {
        wall.take(|[u, y]| {
            let from = if fell.left { u } else { wide - u };
            let rough = 1.5 * (cloud([u, y, 3.0], 1.1, seed + 5) - 0.5)
                + 1.2 * (cloud([u, y, 9.0], 0.4, seed + 6) - 0.5);
            let over = y - fell.keeps - from * fell.rises + rough;
            if over > 0.35 { 2.0 } else { over }
        });
    }
    let dress = Dress {
        wall: style.wall(state),
        kind: Kind::Sash,
        paint: style.paint(),
        sill: !matches!(style, Style::Office),
        lintel: matches!(style, Style::Brick),
    };
    let mut holes = Vec::new();
    for level in 0..floors {
        let foot = level * each;
        if style == Style::Shaft {
            continue;
        }
        let whole = [(
            [1, across - 1],
            [4, 10],
            Kind::Steel([(across / 3).max(1), 3]),
        )];
        let windows = if style == Style::Office {
            &whole[..]
        } else {
            style.windows()
        };
        for (u, y, kind) in windows {
            let hole = Hole {
                u: *u,
                y: y.map(|n| n + foot),
            };
            if wall.open(&hole) {
                holes.push((hole, *kind));
            }
        }
    }
    if style == Style::Shaft {
        shaft(&mut b, floors, seed);
    } else {
        wall.draw(&mut b, dress.wall, style.behind(state));
    }
    for (hole, kind) in &holes {
        window(
            &mut b,
            way,
            hole,
            &Dress {
                kind: *kind,
                ..dress
            },
        );
    }
    trim(&mut b, way, style, floors, wide, &wall);
    // What one sees behind the windows. Where a corner fell the floors are a piece of their own.
    let open = b.by([0.0, 0.0, 0.25, 0.9]);
    let deep = match way {
        Way::Straight => b.by([2.6, 2.6, 3.4, 5.0]),
        Way::Round(radius) => radius * 0.8,
    };
    if fell.is_none() {
        for level in 0..floors {
            let y = [up(level * each) + 0.02, up((level + 1) * each) - 0.02];
            let parts: Vec<f32> = match style {
                Style::Office | Style::Shaft => vec![0.0, wide],
                _ => vec![0.0, wide / 2.0, wide],
            };
            rooms(&mut b, way, &parts, y, deep, open);
            if state == State::Ruined && level > 0 {
                slab_edge(&mut b, way, [0.0, wide], up(level * each));
            }
        }
    }
    weathered(&mut b, high, seed);
    let mut piece = Piece::new(name);
    if way == Way::Straight {
        piece.solid = vec![solid(
            [0.0; 3],
            [wide, if fell.is_some() { up(2) } else { high }, THICK],
        )];
    } else {
        piece.solid = vec![solid([0.5, 0.0, 0.5], [4.0 * THICK, high, 4.0 * THICK])];
    }
    if fell.is_none() {
        piece.far = from_afar(style, state, way, wide, floors);
    }
    b.into_piece(piece)
}

/// The strips of the tower between its fins.
fn shaft(b: &mut Build, floors: usize, seed: u32) {
    let way = Way::Straight;
    let each = up(Style::Shaft.floor());
    let high = each * count(floors);
    let stone = look::stone();
    let [pitch, narrow] = [2.0 * MODULE, 0.34 * MODULE];
    for n in 0..=3 {
        let x = count(n) * pitch;
        let half = if n % 3 == 0 { 0.5 } else { 0.42 } * MODULE;
        let u = [(x - half).max(0.0), (x + half).min(6.0 * MODULE)];
        // The fins stand out in two steps, and a floor of it at a time takes dirt of its own.
        for level in 0..floors {
            let y = [each * count(level), each * count(level + 1)];
            b.on(stone, WHITE, |part| {
                field(part, way, u, y, 0.0, false);
                for (at, on) in [(u[0], false), (u[1], true)] {
                    end(part, way, at, y, [0.0, 0.42], on);
                }
                let [low, top] = [
                    (x - narrow / 2.0).max(0.0),
                    (x + narrow / 2.0).min(6.0 * MODULE),
                ];
                field(part, way, [low, top], y, -0.16, false);
                end(part, way, low, y, [-0.16, 0.0], false);
                end(part, way, top, y, [-0.16, 0.0], true);
            });
            if b.gone([0.1, 0.3, 0.45, 0.5]) {
                let [long, shift] = [b.dice.from(1.2, 3.4), b.dice.from(0.0, 2.0)];
                b.put([0.0, 0.0, -0.16], [0.0; 3], |b| {
                    run(
                        b,
                        way,
                        [x - 0.2, x + 0.2].map(|u| u.clamp(0.0, 6.0 * MODULE)),
                        [y[1], long],
                        shift,
                    );
                });
            }
        }
    }
    // The stone goes over the strips above.
    b.on(stone, [196, 190, 182], |part| {
        let top = high;
        floor(
            part,
            way,
            [0.0, 6.0 * MODULE],
            top,
            [-0.16, THICK + 0.1],
            false,
        );
        field(
            part,
            way,
            [0.0, 6.0 * MODULE],
            [top - 0.42, top],
            0.12,
            false,
        );
        floor(
            part,
            way,
            [0.0, 6.0 * MODULE],
            top - 0.42,
            [0.12, THICK + 0.1],
            false,
        );
    });
    for n in 0..3 {
        let step = |n: usize| if n.is_multiple_of(3) { 0.5 } else { 0.42 };
        let u = [
            (count(n) * 2.0 + step(n)) * MODULE,
            (count(n + 1) * 2.0 - step(n + 1)) * MODULE,
        ];
        for level in 0..floors {
            let foot = each * count(level);
            // What happened to a window happened to those beside it: a fire, a storm, or nothing.
            let far = [u[0], foot, 1.0];
            let hurt = cloud(far, 6.5, seed) * 0.75 + cloud(far, 2.2, seed + 1) * 0.25;
            let limit = b.by([9.0, 0.74, 0.60, 0.48]);
            strip(b, u, foot, each, [hurt > limit, hurt > limit - 0.1]);
        }
    }
}

/// One floor between two fins: a panel of bronze with a fan of three ribs, and over it two panes with a small one above each. A
/// fire took all of it and left soot on the stone, or it lost its glass only.
fn strip(b: &mut Build, u: Flat, foot: f32, each: f32, [burnt, broken]: [bool; 2]) {
    let way = Way::Straight;
    let panel = [foot, foot + 1.12];
    let middle = f32::midpoint(u[0], u[1]);
    let bronze = (
        look::enamel(b.state),
        if burnt { [58, 46, 36] } else { look::BRONZE },
    );
    if (burnt && b.gone([0.0, 0.4, 0.5, 0.7])) || b.gone([0.0, 0.015, 0.04, 0.1]) {
        // The panel fell, and one sees the brick behind it.
        b.on(look::brick(State::Broken), [112, 102, 94], |part| {
            field(part, way, u, panel, 0.36, false);
        });
    } else {
        b.on(bronze.0, bronze.1, |part| {
            field(part, way, u, panel, 0.30, false);
            for lean in [-0.34, 0.0, 0.34] {
                let [low, high] = [
                    [middle + lean * 0.3, panel[0] + 0.08],
                    [middle + lean * 1.25, panel[1] - 0.12],
                ];
                part.tube(
                    &[(way.at(low, 0.29), 0.028), (way.at(high, 0.29), 0.045)],
                    4,
                );
            }
            slab(
                part,
                way,
                u,
                [panel[1] - 0.05, panel[1] + 0.03],
                [0.20, 0.36],
            );
        });
        if b.gone([0.2, 0.45, 0.6, 0.6]) {
            let [long, shift] = [b.dice.from(0.6, 1.05), b.dice.from(0.0, 2.0)];
            b.put([0.0, 0.0, 0.30], [0.0; 3], |b| {
                run(b, way, u, [panel[1] - 0.05, long], shift);
            });
        }
    }
    let y = [foot + 1.15, foot + each];
    if !burnt || b.dice.chance(0.4) {
        b.on(bronze.0, bronze.1, |part| {
            field(part, way, [middle - 0.03, middle + 0.03], y, 0.30, false);
            field(part, way, u, [y[1] - 0.72, y[1] - 0.66], 0.305, false);
        });
    }
    if burnt {
        soot(b, way, &[[u[0], 0.9], [u[1], 0.9]], [y[1] - 0.1, 1.9], 0.18);
        soot(
            b,
            way,
            &[[u[0] - 0.5, 0.0], [u[0], 0.9]],
            [y[1] - 1.4, 3.2],
            -0.01,
        );
        soot(
            b,
            way,
            &[[u[1], 0.9], [u[1] + 0.5, 0.0]],
            [y[1] - 1.4, 3.2],
            -0.01,
        );
        return;
    }
    for u in [[u[0], middle - 0.03], [middle + 0.03, u[1]]] {
        if broken {
            pane(b, way, u, [y[0], y[1] - 0.72], 0.33);
        } else {
            glazed(b, way, u, [y[0], y[1] - 0.72], 0.33);
        }
        pane(b, way, u, [y[1] - 0.66, y[1]], 0.33);
    }
}

/// What stands out of a wall: bands of stone, piers, and ledges over the bands of glass.
fn trim(b: &mut Build, way: Way, style: Style, floors: usize, wide: f32, wall: &Masonry) {
    let each = style.floor();
    // Nothing hangs in the air where the wall behind it fell.
    let stands = |u: f32, y: f32| {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a wall is small"
        )]
        let cell = |at: f32, size: f32| (at / size) as usize;
        let most = wide / CELL[0] - 1.0;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a wall is small"
        )]
        let u = cell(u, CELL[0]).min(most.max(0.0) as usize);
        wall.get(u, cell(y, CELL[1]).min(each * floors - 1)) == super::wall::Cell::Wall
    };
    match style {
        Style::Brick => {
            for level in 0..floors {
                let y = up(level * each) + 0.02;
                for n in 0..6 {
                    let u = [wide * count(n) / 6.0, wide * count(n + 1) / 6.0];
                    if stands(f32::midpoint(u[0], u[1]), y + 0.05) && !b.gone([0.0, 0.0, 0.04, 0.2])
                    {
                        b.on(look::stone(), [240, 236, 230], |part| {
                            slab(part, way, u, [y, y + 0.16], [-0.045, 0.02]);
                        });
                    }
                }
            }
        }
        Style::Hotel => {
            // A pier between the windows, in three steps to the outside, and a panel with ribs below each window.
            for n in 0..=2 {
                let x = wide * count(n) / 2.0;
                for (half, d) in [(0.62, -0.06), (0.34, -0.13)] {
                    let u = [(x - half).max(0.0), (x + half).min(wide)];
                    for level in 0..floors {
                        let y = [up(level * each), up((level + 1) * each)];
                        let middle = (x + if n == 2 { -0.2 } else { 0.2 }).clamp(0.05, wide - 0.05);
                        if stands(middle, y[0] + 0.4) && stands(middle, y[1] - 0.4) {
                            b.on(style.wall(b.state), WHITE, |part| {
                                field(part, way, u, y, d, false);
                                end(part, way, u[0], y, [d, 0.0], false);
                                end(part, way, u[1], y, [d, 0.0], true);
                            });
                        }
                    }
                }
            }
            for level in 0..floors {
                let foot = up(level * each);
                for side in [9.0 * CELL[0], 27.0 * CELL[0]] {
                    if !stands(side, foot + 0.2) {
                        continue;
                    }
                    b.on(look::stone(), look::TEAL, |part| {
                        for n in 0..5 {
                            let x = side + (count(n) - 2.0) * 0.27;
                            let top = foot + 0.46 - (count(n) - 2.0).abs() * 0.09;
                            slab(
                                part,
                                way,
                                [x - 0.07, x + 0.07],
                                [foot + 0.04, top],
                                [-0.05, 0.0],
                            );
                        }
                    });
                }
            }
        }
        Style::Office => {
            for level in 0..floors {
                let y = up(level * each + 10);
                for n in 0..6 {
                    let u = [wide * count(n) / 6.0, wide * count(n + 1) / 6.0];
                    if stands(f32::midpoint(u[0], u[1]), y + 0.05)
                        && !b.gone([0.0, 0.0, 0.06, 0.25])
                    {
                        b.on(look::concrete(), [236, 232, 226], |part| {
                            slab(part, way, u, [y + 0.02, y + 0.16], [-0.42, 0.02]);
                        });
                        if b.gone([0.3, 0.6, 0.8, 0.8]) {
                            let long = b.dice.from(0.5, 1.4);
                            let shift = b.dice.from(0.0, 2.0);
                            run(b, way, u, [up(level * each + 4), long], shift);
                        }
                    }
                }
            }
        }
        Style::Flat | Style::Shaft => {}
    }
}

/// The dirt of the years: streaks below, soot in patches, and light where the sun bleached it.
pub(super) fn weathered(b: &mut Build, high: f32, seed: u32) {
    let much = b.by([0.4, 0.55, 0.75, 0.9]);
    b.weather(|at, faces| {
        let patch = cloud(at, 3.1, seed + 11);
        let fine = cloud([at[0], at[1] * 0.35, at[2]], 0.6, seed + 12);
        // Rain washes the upper edge and leaves the soot below it.
        let above = (1.0 - (high - at[1]) / 2.2).clamp(0.0, 1.0);
        let below = if faces[1] < -0.5 { 0.28 } else { 0.0 };
        let dark = much * (0.24 * patch + 0.16 * fine + 0.16 * above) + below;
        [1.0 - dark, 1.0 - dark * 1.04, 1.0 - dark * 1.1]
    });
}

/// A wall from afar: flat, with dark windows a little before it.
fn from_afar(style: Style, state: State, way: Way, wide: f32, floors: usize) -> Vec<Part> {
    let each = style.floor();
    let mut wall = Part::new(style.wall(state));
    field(
        &mut wall,
        way,
        [0.0, wide],
        [0.0, up(each * floors)],
        0.0,
        false,
    );
    wall.tint = vec![[214, 208, 200, 255]; wall.at.len()];
    let mut dark = Part::new(look::enamel(State::Kept));
    for level in 0..floors {
        let foot = up(level * each);
        let windows: Vec<[Flat; 2]> = match style {
            Style::Shaft => (0..3)
                .map(|n| {
                    let x = (2.0 * count(n) + 1.0) * MODULE;
                    [[x - 0.6, x + 0.6], [foot + 1.1, foot + up(each)]]
                })
                .collect(),
            Style::Office => vec![[[0.2, wide - 0.2], [foot + up(4), foot + up(10)]]],
            _ => {
                let all = style.windows().iter();
                all.map(|(u, y, _)| {
                    let [u, y] = Hole { u: *u, y: *y }.metres();
                    [u, y.map(|y| y + foot)]
                })
                .collect()
            }
        };
        for [u, y] in windows {
            field(&mut dark, way, u, y, -0.05, false);
        }
    }
    dark.tint = vec![[40, 42, 44, 255]; dark.at.len()];
    vec![wall, dark]
}

/// A wall that no window looks out of, with what is on it: the side at the next house.
pub(super) fn blind(name: Name, style: Style, floors: usize, seed: u32) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let way = Way::Straight;
    let rows = style.floor() * floors;
    let mut wall = Masonry::new(way, [ACROSS, rows]);
    let high = up(rows);
    wall.take(|at| gone(state, seed, at, high) - 0.15);
    let mut few = Vec::new();
    for level in 0..floors {
        let hole = Hole {
            u: [15, 20],
            y: [level * style.floor() + 4, level * style.floor() + 8],
        };
        if b.dice.chance(0.4) && wall.open(&hole) {
            few.push(hole);
        }
    }
    let surface = style.wall(state);
    wall.draw(&mut b, surface, style.behind(state));
    let dress = Dress {
        wall: surface,
        kind: Kind::Steel([2, 2]),
        paint: look::DARK,
        sill: true,
        lintel: false,
    };
    for hole in &few {
        window(&mut b, way, hole, &dress);
        let [u, y] = hole.metres();
        rooms(
            &mut b,
            way,
            &[u[0] - 0.3, u[1] + 0.3],
            [y[0] - 0.5, y[1] + 0.3],
            1.6,
            0.0,
        );
    }
    if state == State::Ruined {
        let floors = 1..floors;
        for level in floors {
            slab_edge(&mut b, way, [0.0, 6.0 * MODULE], up(level * style.floor()));
        }
    }
    weathered(&mut b, high, seed);
    let mut piece = Piece::new(name);
    piece.solid = vec![solid([0.0; 3], [6.0 * MODULE, high, THICK])];
    let mut far = Part::new(surface);
    field(&mut far, way, [0.0, 6.0 * MODULE], [0.0, high], 0.0, false);
    far.tint = vec![[206, 200, 192, 255]; far.at.len()];
    piece.far = vec![far];
    b.into_piece(piece)
}

/// The light of somebody who is still there, or of a lamp that nobody put out: it fills the first window of a floor of this style
/// from behind, between two curtains. It is put where the wall is, and as many floors higher.
pub(super) fn lit(name: Name, style: Style) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let (u, y, _) = style.windows()[0];
    let [u, y] = Hole { u, y }.metres();
    let colour = look::WARM;
    let glow = |part: &mut Part, d: f32| {
        let us = [0.0, 0.2, 0.36, 0.72, 1.0].map(|t| u[0] + (u[1] - u[0]) * t);
        for (pair, light) in us.windows(2).zip([0.42, 0.72, 0.95, 0.5]) {
            let first = part.at.len();
            field(part, Way::Straight, [pair[0], pair[1]], y, d, false);
            part.tint.resize(part.at.len(), [255; 4]);
            for n in first..part.at.len() {
                // It is brightest in the middle of the room, where the lamp hangs.
                let up = ((part.at[n][1] - y[0]) / (y[1] - y[0])).clamp(0.0, 1.0);
                let grey = crate::form::grey(light * (0.72 + 0.28 * up));
                part.tint[n] = [grey[0], grey[1], grey[2], 255];
            }
        }
    };
    b.on(look::glow(colour), WHITE, |part| glow(part, THICK - 0.09));
    let mut far = Part::new(look::glow(colour));
    glow(&mut far, -0.07);
    let kind = super::sign::lamp(State::Kept, colour, 3.0);
    let piece = Piece {
        kind,
        far: vec![far],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}
