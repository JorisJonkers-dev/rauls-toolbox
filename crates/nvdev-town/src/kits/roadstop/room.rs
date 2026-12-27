// SPDX-License-Identifier: GPL-3.0-only

//! What is in the diner: a counter with stools before it, booths at the windows, shelves with an urn behind, a floor of tiles
//! and a ceiling. Every height here counts from the floor. The same furniture stands in the inner room and, as one piece, in
//! the shell in the open, where one sees it through the windows.

use std::f32::consts::{FRAC_PI_2, PI};

use super::panes::shade;
use super::{diner, look};
use crate::form::{
    Build, Flat, GROUND, OUT, Point, Step, UP, WHITE, band, bar, bend, between, boxed, cloud,
    count, crate_of, face, grid, places, plus, quad, ribs, straight,
};
use crate::kit::{Frame, Kind, Lamp, MODULE, Material, Name, Piece, Socket, Solid, State, Surface};

/// The counter is 42 inches high and its stools 30, a booth's table 30 and its seat 18. A choice: no page gave the first two.
const COUNTER: f32 = 1.067;
const STOOL: f32 = 0.762;
const TABLE: f32 = 0.75;
const SEAT: f32 = 0.45;
/// How long a booth is along the wall, and how deep.
pub(super) const BOOTH: Flat = [1.6, 1.16];

fn piece(name: &str, state: State) -> Piece {
    Piece::new(Name::new("roadstop", name, state))
}

pub(super) const fn floor_of(state: State) -> Surface {
    Surface::new(Material::CheckedFloor, state).colour([150, 58, 48])
}

pub(super) const fn tiles(state: State) -> Surface {
    // Tiles do not wear: they crack or fall.
    let state = match state {
        State::Kept => State::Worn,
        state => state,
    };
    Surface::new(Material::WallTiles, state).colour([196, 208, 192])
}

const fn vinyl(state: State) -> Surface {
    Surface::new(Material::Leather, state).colour([150, 38, 34])
}

/// Turned on a lathe: rings of a height and a radius above a place.
pub(super) fn lathe(part: &mut crate::kit::Part, at: Point, rings: &[Flat], sides: u32) {
    let path: Vec<(Point, f32)> = rings.iter().map(|[y, r]| (plus(at, UP, *y), *r)).collect();
    part.tube(&path, sides);
}

/// So many modules of the counter, from its stools' side (Z 0) to the aisle behind.
fn counter(b: &mut Build, long: f32) {
    let line = straight(0.0, long, 0.0, 4);
    let state = b.state;
    b.on(look::steel(state), WHITE, |part| {
        band(
            part,
            &GROUND,
            &line,
            &[[-0.12, 0.0], [-0.12, 0.1], [-0.06, 0.1]],
        );
        band(
            part,
            &GROUND,
            &line,
            &ribs([COUNTER - 0.05, COUNTER], 3, 0.007, 0.0),
        );
        // The rail for the feet, on brackets.
        part.tube(
            &[([0.0, 0.2, -0.13], 0.019), ([long, 0.2, -0.13], 0.019)],
            8,
        );
        for x in places(0.3, long - 0.3, 2) {
            part.tube(&[([x, 0.2, -0.13], 0.011), ([x, 0.15, 0.06], 0.011)], 5);
        }
        // The top edge at the back, and the shelves there.
        crate_of(
            part,
            [0.0, COUNTER - 0.04, 0.6],
            [long, COUNTER - 0.001, 0.615],
            0.004,
        );
        for y in [0.12, 0.5] {
            crate_of(part, [0.0, y, 0.12], [long, y + 0.02, 0.58], 0.004);
        }
    });
    for n in 0..4 {
        let [from, to] = [n, n + 1].map(|n| long * count(n) / 4.0);
        let light = b.dice.from(0.86, 1.0);
        if b.gone([0.0, 0.0, 0.15, 0.35]) {
            b.on(look::timber(State::Broken), [110, 100, 88], |part| {
                grid(
                    part,
                    [from, 0.1, 0.1],
                    [[to - from, 0.0, 0.0], [0.0, 0.92, 0.0]],
                    [1, 2],
                    OUT,
                );
            });
            continue;
        }
        b.on(look::teal(state), shade(light), |part| {
            crate_of(
                part,
                [from + 0.004, 0.1, 0.06],
                [to - 0.004, COUNTER - 0.05, 0.1],
                0.008,
            );
        });
    }
    b.patch(look::laminate(), look::RED, |part| {
        grid(
            part,
            [0.0, COUNTER, 0.6],
            [[long, 0.0, 0.0], [0.0, 0.0, -0.6]],
            [6, 2],
            UP,
        );
    });
}

/// A stool: a foot, a column, a ring for the feet and a round cushion in a rim of steel.
fn stool(b: &mut Build, at: Point) {
    let state = b.state;
    let tip = b.by([0.0, 0.01, 0.05, 0.1]) * b.dice.from(-1.0, 1.0);
    let turn = b.dice.from(0.0, 6.0);
    let torn = b.gone([0.0, 0.1, 0.4, 0.8]);
    b.put(at, [tip, turn, 0.0], |b| {
        b.on(look::steel(state), WHITE, |part| {
            lathe(
                part,
                [0.0; 3],
                &[
                    [0.0, 0.19],
                    [0.012, 0.19],
                    [0.03, 0.12],
                    [0.06, 0.045],
                    [0.6, 0.04],
                    [0.62, 0.07],
                    [STOOL - 0.09, 0.15],
                ],
                12,
            );
            lathe(
                part,
                [0.0, STOOL - 0.095, 0.0],
                &[
                    [0.0, 0.17],
                    [0.0, 0.185],
                    [0.012, 0.19],
                    [0.024, 0.185],
                    [0.036, 0.19],
                    [0.048, 0.185],
                ],
                16,
            );
        });
        let cushion: &[Flat] = if torn {
            &[
                [0.0, 0.183],
                [0.02, 0.18],
                [0.03, 0.12],
                [0.012, 0.05],
                [0.014, 0.0],
            ]
        } else {
            &[
                [0.0, 0.185],
                [0.024, 0.188],
                [0.04, 0.165],
                [0.048, 0.09],
                [0.046, 0.0],
            ]
        };
        let tint = if torn { [214, 176, 130] } else { WHITE };
        b.on(vinyl(state), tint, |part| {
            lathe(part, [0.0, STOOL - 0.048, 0.0], cushion, 16);
        });
    });
}

/// A bench of a booth along Z, whose seat is on its +X side: a high back with rolls, and a cushion.
fn bench(b: &mut Build, deep: f32) {
    let state = b.state;
    b.on(look::teal(state), WHITE, |part| {
        crate_of(part, [0.04, 0.0, 0.03], [0.44, 0.3, deep - 0.03], 0.01);
    });
    b.on(look::steel(state), WHITE, |part| {
        crate_of(part, [0.0, 0.98, 0.0], [0.09, 1.0, deep], 0.006);
        crate_of(part, [0.0, 0.0, deep - 0.02], [0.09, 0.98, deep], 0.006);
    });
    let torn = b.gone([0.0, 0.12, 0.45, 0.85]);
    // Along Z a section of the back: the way out of the plane is +X.
    let plane = crate::form::Plane {
        from: [0.0; 3],
        right: [0.0, 0.0, 1.0],
        on: [1.0, 0.0, 0.0],
        up: UP,
    };
    let run = |x: f32| -> Vec<Step> {
        places(0.0, deep - 0.02, 4)
            .map(|z| Step {
                at: [z, x],
                out: [0.0, 1.0],
                long: z,
            })
            .collect()
    };
    b.on(vinyl(state), WHITE, |part| {
        crate_of(part, [0.0, 0.3, 0.0], [0.07, 0.98, deep - 0.02], 0.01);
        band(part, &plane, &run(0.07), &ribs([0.46, 0.98], 4, 0.03, 0.0));
        let front = [
            [0.0, 0.3],
            [0.022, 0.33],
            [0.03, 0.38],
            [0.02, SEAT - 0.02],
            [-0.02, SEAT],
            [-0.2, SEAT + 0.012],
            [-0.4, SEAT - 0.004],
        ];
        band(part, &plane, &run(0.47), &front);
        for (z, toward) in [(0.0, OUT), (deep - 0.02, [0.0, 0.0, 1.0])] {
            let side: Vec<Point> = front
                .iter()
                .chain(&[[-0.4, 0.3]])
                .map(|[out, y]| [0.47 + out, *y, z])
                .collect();
            crate::form::fill(part, &side, toward);
        }
    });
    if torn {
        // The filling comes out of a long tear.
        let z = b.dice.from(0.2, deep - 0.5);
        b.on(look::enamel(State::Broken), [214, 188, 132], |part| {
            let tear = [
                [0.18, z],
                [0.26, z + 0.03],
                [0.3, z + 0.3],
                [0.21, z + 0.34],
                [0.15, z + 0.14],
            ];
            let tear = tear.map(|[x, z]| [x, SEAT + 0.016, z]);
            face(part, &tear, UP);
        });
    }
}

/// A booth at a window: two benches and a table with a rim of steel on one leg.
fn booth(b: &mut Build) {
    let [long, deep] = BOOTH;
    bench(b, deep);
    b.put([long, 0.0, deep], [0.0, PI, 0.0], |b| bench(b, deep));
    let state = b.state;
    let middle = long / 2.0;
    let [left, right] = [middle - 0.31, middle + 0.31];
    b.patch(look::laminate(), [236, 228, 204], |part| {
        grid(
            part,
            [left, TABLE, deep - 0.06],
            [[right - left, 0.0, 0.0], [0.0, 0.0, 0.06 - deep]],
            [2, 3],
            UP,
        );
        face(
            part,
            &[
                [left, TABLE - 0.034, 0.0],
                [right, TABLE - 0.034, 0.0],
                [right, TABLE - 0.034, deep - 0.06],
                [left, TABLE - 0.034, deep - 0.06],
            ],
            [0.0, -1.0, 0.0],
        );
    });
    b.on(look::steel(state), WHITE, |part| {
        let front = straight(left, right, 0.0, 1);
        let turned = crate::form::Plane {
            from: [0.0, 0.0, deep - 0.06],
            right: [1.0, 0.0, 0.0],
            on: [0.0, 0.0, -1.0],
            up: UP,
        };
        band(
            part,
            &turned,
            &front,
            &ribs([TABLE - 0.034, TABLE], 2, 0.006, 0.0),
        );
        for (x, out) in [(left, -1.0), (right, 1.0)] {
            let line: Vec<Step> = [0.0, deep - 0.06]
                .map(|z| Step {
                    at: [x, z],
                    out: [out, 0.0],
                    long: z,
                })
                .to_vec();
            band(
                part,
                &GROUND,
                &line,
                &ribs([TABLE - 0.034, TABLE], 2, 0.006, 0.0),
            );
        }
        lathe(
            part,
            [middle, 0.0, deep - 0.32],
            &[
                [0.0, 0.2],
                [0.015, 0.19],
                [0.05, 0.05],
                [TABLE - 0.08, 0.04],
                [TABLE - 0.034, 0.12],
            ],
            10,
        );
    });
    laid(b, [middle, TABLE, 0.16]);
}

/// What stands on a table: a box of napkins, sugar, a bottle of sauce, and sometimes a cup and a plate.
fn laid(b: &mut Build, [x, y, z]: Point) {
    let state = b.state;
    if !b.gone([0.0, 0.2, 0.5, 0.8]) {
        b.on(look::steel(state), WHITE, |part| {
            crate_of(part, [x - 0.05, y, z], [x + 0.05, y + 0.12, z + 0.09], 0.01);
        });
    }
    let [side, away] = [b.dice.from(0.1, 0.16), b.dice.from(0.0, 0.06)];
    if !b.gone([0.0, 0.3, 0.6, 0.9]) {
        b.on(look::red(State::Worn), WHITE, |part| {
            lathe(
                part,
                [x - side, y, z + away],
                &[[0.0, 0.026], [0.1, 0.028], [0.13, 0.014], [0.17, 0.004]],
                9,
            );
        });
    }
    if !b.gone([0.0, 0.3, 0.6, 0.9]) {
        b.on(look::enamel(State::Kept), WHITE, |part| {
            lathe(
                part,
                [x + side, y, z + away],
                &[[0.0, 0.032], [0.1, 0.034], [0.11, 0.03]],
                9,
            );
        });
        b.on(look::steel(state), WHITE, |part| {
            lathe(
                part,
                [x + side, y + 0.11, z + away],
                &[[0.0, 0.034], [0.02, 0.028], [0.05, 0.008]],
                9,
            );
        });
    }
    if b.dice.chance(0.55) {
        let [dx, dz] = [b.dice.from(-0.18, 0.18), b.dice.from(0.3, 0.6)];
        cup(b, [x + dx, y, z + dz]);
    }
}

/// A cup on a saucer.
fn cup(b: &mut Build, at: Point) {
    b.on(look::enamel(State::Kept), [250, 246, 236], |part| {
        lathe(
            part,
            at,
            &[
                [0.0, 0.035],
                [0.004, 0.05],
                [0.016, 0.074],
                [0.013, 0.05],
                [0.014, 0.024],
            ],
            12,
        );
        lathe(
            part,
            plus(at, UP, 0.014),
            &[
                [0.0, 0.024],
                [0.02, 0.036],
                [0.06, 0.041],
                [0.062, 0.037],
                [0.025, 0.032],
                [0.022, 0.0],
            ],
            12,
        );
        part.tube(
            &[
                (plus(at, [0.04, 0.062, 0.0], 1.0), 0.005),
                (plus(at, [0.066, 0.052, 0.0], 1.0), 0.005),
                (plus(at, [0.062, 0.034, 0.0], 1.0), 0.005),
                (plus(at, [0.036, 0.03, 0.0], 1.0), 0.005),
            ],
            5,
        );
    });
}

/// Two modules of the bench behind the counter: doors of steel below, a splash wall of tiles is the wall itself, and a shelf
/// above with glasses. It stands with its back to Z 0 and looks to -Z.
fn back_bar(b: &mut Build, long: f32, with: Back) {
    let state = b.state;
    let deep = 0.6;
    b.on(look::steel(state), WHITE, |part| {
        crate_of(part, [0.0, 0.1, -deep + 0.03], [long, 0.86, -0.01], 0.005);
        crate_of(part, [0.0, 0.86, -deep], [long, 0.9, 0.0], 0.008);
        crate_of(part, [0.0, 0.0, -deep + 0.09], [long, 0.1, -0.02], 0.0);
    });
    for n in 0..4 {
        let [from, to] = [n, n + 1].map(|n| long * count(n) / 4.0);
        if b.gone([0.0, 0.05, 0.25, 0.5]) {
            b.on(look::enamel(state), look::BLACK, |part| {
                grid(
                    part,
                    [from + 0.02, 0.14, -deep + 0.028],
                    [[to - from - 0.04, 0.0, 0.0], [0.0, 0.68, 0.0]],
                    [1, 1],
                    OUT,
                );
            });
            continue;
        }
        let light = b.dice.from(0.88, 1.0);
        b.on(look::steel(state), shade(light), |part| {
            crate_of(
                part,
                [from + 0.012, 0.13, -deep + 0.01],
                [to - 0.012, 0.83, -deep + 0.034],
                0.006,
            );
            part.tube(
                &[
                    ([to - 0.06, 0.6, -deep], 0.007),
                    ([to - 0.06, 0.74, -deep], 0.007),
                ],
                5,
            );
        });
    }
    // The shelf with what is left on it.
    b.on(look::steel(state), WHITE, |part| {
        crate_of(part, [0.05, 1.42, -0.26], [long - 0.05, 1.44, 0.0], 0.004);
        for x in [0.3, long - 0.3] {
            bar(
                part,
                &boxed(0.02, 0.012, 0.0),
                [x, 1.42, -0.24],
                [x, 1.22, -0.005],
                [1.0, 0.0, 0.0],
            );
        }
    });
    let mut x = 0.14;
    while x < long - 0.12 {
        if !b.gone([0.1, 0.4, 0.75, 0.95]) {
            let at = [x, 1.44, b.dice.from(-0.17, -0.1)];
            let high = b.dice.from(0.8, 1.2);
            if b.dice.chance(0.5) {
                let glass = look::glass(State::Worn);
                b.on(glass, [230, 240, 236], |part| {
                    lathe(part, at, &[[0.0, 0.028], [0.12 * high, 0.036]], 9);
                });
            } else {
                let tint = [look::AMBER, look::CREAM, look::GREEN, look::RED]
                    [usize::from(b.dice.chance(0.5)) + 2 * usize::from(b.dice.chance(0.5))];
                b.on(look::enamel(State::Worn), tint, |part| {
                    lathe(
                        part,
                        at,
                        &[[0.0, 0.045], [0.13 * high, 0.045], [0.135 * high, 0.04]],
                        10,
                    );
                });
            }
        }
        x += b.dice.from(0.09, 0.17);
    }
    match with {
        Back::Plain => {}
        Back::Urn => {
            for (x, high) in [(0.55, 0.62), (0.98, 0.5)] {
                urn(b, [x, 0.9, -0.32], high);
            }
        }
        Back::Grill => grill(b, long),
    }
}

/// What stands on the bench behind the counter.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Back {
    Plain,
    Urn,
    Grill,
}

fn urn(b: &mut Build, at: Point, high: f32) {
    b.on(look::steel(b.state), WHITE, |part| {
        lathe(
            part,
            at,
            &[
                [0.0, 0.16],
                [0.03, 0.16],
                [0.05, 0.14],
                [0.06, 0.15],
                [high, 0.15],
                [high + 0.015, 0.155],
                [high + 0.05, 0.11],
                [high + 0.07, 0.03],
                [high + 0.1, 0.02],
            ],
            16,
        );
        let tap = plus(at, [0.0, 0.14, -0.14], 1.0);
        part.tube(
            &[
                (tap, 0.012),
                (plus(tap, OUT, 0.07), 0.012),
                (plus(tap, [0.0, -0.03, -0.075], 1.0), 0.009),
            ],
            6,
        );
        let glass = plus(at, [0.0, 0.2, -0.16], 1.0);
        part.tube(&[(glass, 0.007), (plus(glass, UP, high - 0.28), 0.007)], 6);
    });
    b.on(look::red(State::Worn), WHITE, |part| {
        let knob = plus(at, [0.0, 0.155, -0.2], 1.0);
        part.tube(&[(knob, 0.012), (plus(knob, UP, 0.035), 0.016)], 7);
    });
}

fn grill(b: &mut Build, long: f32) {
    b.on(look::rubber(), WHITE, |part| {
        crate_of(part, [0.25, 0.9, -0.55], [long - 0.7, 0.97, -0.08], 0.008);
    });
    b.on(look::steel(b.state), WHITE, |part| {
        crate_of(part, [0.22, 0.88, -0.6], [long - 0.67, 0.93, -0.55], 0.006);
        crate_of(part, [0.22, 0.95, -0.08], [long - 0.67, 1.16, -0.05], 0.004);
        // The hood above.
        let hood = [
            [0.0, 0.0],
            [0.62, 0.0],
            [0.62, 0.08],
            [0.2, 0.42],
            [0.0, 0.42],
        ];
        bar(part, &hood, [long - 0.6, 1.72, 0.0], [0.15, 1.72, 0.0], UP);
    });
    for n in 0..5 {
        let x = 0.4 + 0.24 * count(n);
        b.on(look::rubber(), WHITE, |part| {
            part.tube(&[([x, 0.905, -0.6], 0.02), ([x, 0.905, -0.63], 0.017)], 8);
        });
    }
}

/// The floor over two modules, from the front to the back.
fn floor(b: &mut Build, long: f32) {
    let deep = diner::DEEP * MODULE;
    let much = b.by([0.25, 0.45, 0.7, 0.9]);
    b.on(floor_of(b.state), WHITE, |part| {
        grid(
            part,
            [0.0, 0.0, deep - 0.06],
            [[long, 0.0, 0.0], [0.0, 0.0, 0.12 - deep]],
            [5, 10],
            UP,
        );
    });
    b.weather(|at, _| {
        // Clean where people walked, and dirty along the walls and in the corners.
        let wall = (1.0 - at[2].min(deep - at[2]) / 0.8).clamp(0.0, 1.0);
        let dirt = (0.6 * wall + 0.7 * cloud(at, 0.9, 11)) * much;
        [0.45, 0.52, 0.62].map(|away| 1.0 - away * dirt.min(1.0))
    });
    for _ in 0..b.by([0, 1, 4, 8]) {
        let [x, z] = [b.dice.from(0.2, long - 0.5), b.dice.from(1.2, deep - 1.0)];
        let size = 0.2286;
        let [x, z] = [x, z].map(|n| (n / size).floor() * size);
        b.on(look::concrete(State::Broken), [150, 132, 108], |part| {
            face(
                part,
                &[
                    [x, 0.003, z],
                    [x + size, 0.003, z],
                    [x + size, 0.003, z + size],
                    [x, 0.003, z + size],
                ],
                UP,
            );
        });
    }
}

/// The ceiling over two modules: sheets of cream enamel with strips between them, a little higher in the middle.
fn ceiling(b: &mut Build, long: f32) {
    let deep = diner::DEEP * MODULE;
    let low = diner::TOP - diner::FLOOR - 0.02;
    let height = |z: f32| {
        let t = z / deep;
        low + 0.9 * t * (1.0 - t)
    };
    let rows = 8;
    for row in 0..rows {
        let [from, to] = [row, row + 1].map(|n| deep * count(n) / count(rows));
        let line = [from, to].map(|z| [height(z), z]);
        for n in 0..2 {
            let [left, right] = [n, n + 1].map(|n| long * count(n) / 2.0);
            if b.gone([0.0, 0.01, 0.12, 0.35]) {
                continue;
            }
            let light = b.dice.from(0.86, 1.0);
            b.patch(look::enamel(b.state), shade(light), |part| {
                let [[y0, z0], [y1, z1]] = line;
                let normal = |z: f32| [0.0, -1.0, 0.9 * (1.0 - 2.0 * z / deep) / deep * 1.0];
                quad(
                    part,
                    [
                        [left, y0, z0],
                        [right, y0, z0],
                        [right, y1, z1],
                        [left, y1, z1],
                    ],
                    [normal(z0), normal(z0), normal(z1), normal(z1)],
                    [[left, z0], [right, z0], [right, z1], [left, z1]],
                );
            });
        }
        b.on(look::steel(b.state), WHITE, |part| {
            let y = height(to) - 0.002;
            bar(
                part,
                &boxed(0.035, 0.01, 0.003),
                [0.0, y, to],
                [long, y, to],
                UP,
            );
        });
    }
    // What is above where a sheet has come down.
    b.on(look::enamel(State::Broken), look::BLACK, |part| {
        face(
            part,
            &[
                [0.0, low + 0.3, 0.0],
                [long, low + 0.3, 0.0],
                [long, low + 0.3, deep],
                [0.0, low + 0.3, deep],
            ],
            [0.0, -1.0, 0.0],
        );
    });
}

/// A box that plays records: an arch with glowing tubes, a window, and a grille below.
fn jukebox(b: &mut Build) {
    let state = b.state;
    let lit = super::tubes::burns(state);
    let arch = |half: f32, high: f32| -> Vec<Flat> {
        let round = bend([0.0, high - half], half, [0.0, PI], 10);
        let mut all = vec![[half, 0.0]];
        all.extend(round.iter().map(|step| step.at));
        all.push([-half, 0.0]);
        all
    };
    let body: Vec<Flat> = arch(0.4, 1.42);
    b.on(look::red(state), WHITE, |part| {
        bar(part, &body, [0.0, 0.0, 0.0], [0.0, 0.0, -0.5], UP);
    });
    let plane = crate::form::Plane {
        from: [0.0, 0.0, -0.5],
        right: [1.0, 0.0, 0.0],
        on: UP,
        up: OUT,
    };
    let line = |half: f32, high: f32| crate::letters::Stroke {
        points: arch(half, high),
        closed: false,
        letter: 0,
    };
    for (half, high, colour) in [(0.345, 1.365, look::ROSE), (0.285, 1.305, look::SEA)] {
        let (surface, tint) = super::tubes::glass(state, colour, lit);
        b.on(surface, tint, |part| {
            line(half, high).tube(part, &plane, 0.018, 0.016, 6);
        });
        b.on(look::steel(state), WHITE, |part| {
            line(half - 0.03, high - 0.03).solid(
                part,
                &plane,
                &crate::letters::plate(0.012, 0.02, 0.004),
            );
        });
    }
    b.on(look::enamel(state), [96, 84, 66], |part| {
        let inner: Vec<Point> = arch(0.23, 1.25)
            .iter()
            .map(|[x, y]| [*x, y.max(0.66), -0.502])
            .collect();
        crate::form::fill(part, &inner, OUT);
    });
    b.on(look::steel(state), WHITE, |part| {
        for n in 0..9 {
            let x = -0.2 + 0.05 * count(n);
            crate_of(
                part,
                [x - 0.012, 0.1, -0.52],
                [x + 0.012, 0.56, -0.5],
                0.004,
            );
        }
        crate_of(part, [-0.24, 0.58, -0.57], [0.24, 0.66, -0.49], 0.012);
    });
    b.on(look::enamel(State::Kept), WHITE, |part| {
        for n in 0..10 {
            let x = -0.2 + 0.044 * count(n);
            crate_of(part, [x, 0.655, -0.56], [x + 0.034, 0.668, -0.53], 0.003);
        }
    });
}

/// The furniture of the whole diner as one piece, which stands in the shell in the open.
fn seen(state: State) -> Piece {
    let name = "diner_furniture";
    let mut b = Build::new(name, state);
    let floor_at = diner::FLOOR;
    let [long, deep] = [diner::LONG * MODULE, diner::DEEP * MODULE];
    b.put([0.0, floor_at, 0.0], [0.0; 3], |b| {
        b.on(floor_of(state), [196, 186, 172], |part| {
            grid(
                part,
                [0.3, 0.0, deep - 0.14],
                [[long - 0.6, 0.0, 0.0], [0.0, 0.0, 0.28 - deep]],
                [8, 4],
                UP,
            );
        });
        b.on(look::enamel(state), [190, 182, 164], |part| {
            let y = diner::TOP - floor_at;
            face(
                part,
                &[
                    [0.3, y, 0.14],
                    [long - 0.3, y, 0.14],
                    [long - 0.3, y, deep - 0.14],
                    [0.3, y, deep - 0.14],
                ],
                [0.0, -1.0, 0.0],
            );
        });
        for (n, x) in booths().enumerate() {
            if n != 4 {
                b.put([x, 0.0, 0.17], [0.0; 3], booth_seen);
            }
        }
        b.put([2.0 * MODULE, 0.0, 2.55], [0.0; 3], |b| {
            counter_seen(b, 8.0 * MODULE);
        });
        for x in stools().step_by(2) {
            stool_seen(b, [x, 0.0, 2.2]);
        }
    });
    b.into_piece(piece(name, state))
}

fn booth_seen(b: &mut Build) {
    let [long, deep] = BOOTH;
    let state = b.state;
    b.on(vinyl(state), WHITE, |part| {
        for x in [0.0, long - 0.1] {
            crate_of(part, [x, 0.3, 0.0], [x + 0.1, 0.99, deep], 0.02);
        }
        for x in [0.1, long - 0.47] {
            crate_of(part, [x, 0.3, 0.0], [x + 0.37, SEAT, deep], 0.03);
        }
    });
    b.on(look::enamel(state), WHITE, |part| {
        crate_of(
            part,
            [long / 2.0 - 0.31, TABLE - 0.03, 0.0],
            [long / 2.0 + 0.31, TABLE, deep - 0.06],
            0.004,
        );
    });
    laid(b, [long / 2.0, TABLE, 0.16]);
}

fn counter_seen(b: &mut Build, long: f32) {
    let state = b.state;
    b.on(look::teal(state), WHITE, |part| {
        crate_of(part, [0.0, 0.0, 0.06], [long, COUNTER - 0.05, 0.5], 0.0);
    });
    b.on(look::steel(state), WHITE, |part| {
        crate_of(
            part,
            [0.0, COUNTER - 0.05, 0.0],
            [long, COUNTER, 0.6],
            0.008,
        );
    });
}

fn stool_seen(b: &mut Build, at: Point) {
    let state = b.state;
    b.on(look::steel(state), WHITE, |part| {
        lathe(
            part,
            at,
            &[[0.0, 0.18], [0.03, 0.05], [0.66, 0.04], [0.7, 0.18]],
            7,
        );
    });
    b.on(vinyl(state), WHITE, |part| {
        lathe(part, at, &[[0.7, 0.185], [0.74, 0.18], [0.76, 0.0]], 8);
    });
}

/// Where the booths begin, three on each side of the door.
pub(super) fn booths() -> impl Iterator<Item = f32> {
    let side = |from: f32| (0..3).map(move |n| from + count(n) * (BOOTH[0] + 0.02));
    side(1.22).chain(side(8.55))
}

/// Where the stools stand along the counter.
pub(super) fn stools() -> impl Iterator<Item = f32> {
    (0..14).map(|n| 2.0 * MODULE + 0.45 + 0.68 * count(n))
}

/// The day outside, for an inner room that has no sky: a light sheet before the windows, which is also a lamp.
fn daylight(state: State) -> Piece {
    let name = "diner_daylight_2";
    let long = 2.0 * MODULE;
    let mut b = Build::new(name, state);
    let colour = [236, 226, 204];
    b.on(look::glow(colour), WHITE, |part| {
        grid(
            part,
            [0.0, 0.6, -0.7],
            [[long, 0.0, 0.0], [0.0, 1.8, 0.0]],
            [2, 4],
            [0.0, 0.0, 1.0],
        );
    });
    // The ground out there is darker than the sky.
    b.shade_all(|at| between(0.35, 1.0, ((at[1] - 0.8) / 0.7).clamp(0.0, 1.0)));
    b.into_piece(Piece {
        kind: Kind::Lamp(Lamp {
            colour,
            radius: 6.0,
            flickers: false,
            burns: true,
        }),
        sockets: vec![Socket {
            name: "lamp",
            at: Frame::at(long / 2.0, 1.7, -0.2),
        }],
        ..piece(name, state)
    })
}

/// Every piece of furniture, in this state.
pub(super) fn pieces(state: State) -> Vec<Piece> {
    let long = 2.0 * MODULE;
    let block = |low: Point, high: Point| Solid::Box {
        centre: [0, 1, 2].map(|n| f32::midpoint(low[n], high[n])),
        half: [0, 1, 2].map(|n| (high[n] - low[n]) / 2.0),
        yaw: 0.0,
    };
    let made = |name: &str,
                kind: Kind,
                solid: Vec<Solid>,
                sockets: Vec<Socket>,
                draw: &dyn Fn(&mut Build)| {
        let mut b = Build::new(name, state);
        draw(&mut b);
        let much = b.by([0.15, 0.3, 0.5, 0.7]);
        b.weather(|at, _| {
            let foot = (1.0 - at[1] / 0.3).clamp(0.0, 1.0);
            let dirt = (0.5 * foot + 0.5 * cloud(at, 0.4, 9)) * much;
            [0.4, 0.46, 0.55].map(|away| 1.0 - away * dirt)
        });
        b.into_piece(Piece {
            kind,
            solid,
            sockets,
            ..piece(name, state)
        })
    };
    let seat = |at: Frame| Socket { name: "seat", at };
    let [wide, deep] = BOOTH;
    let bar_solid = vec![block([0.0, 0.0, 0.0], [long, COUNTER, 0.6])];
    let back_solid = vec![block([0.0, 0.0, -0.6], [long, 0.9, 0.0])];
    vec![
        made("counter_2", Kind::Static, bar_solid, vec![], &|b| {
            counter(b, long);
        }),
        made(
            "counter_end",
            Kind::Static,
            vec![block([0.0, 0.0, 0.0], [0.3, COUNTER, 0.6])],
            vec![],
            &counter_end,
        ),
        made(
            "stool",
            Kind::Seat,
            vec![block([-0.18, 0.0, -0.18], [0.18, STOOL, 0.18])],
            vec![seat(Frame::at(0.0, STOOL, 0.0).yaw(PI))],
            &|b| stool(b, [0.0; 3]),
        ),
        made(
            "booth",
            Kind::Seat,
            vec![
                block([0.0, 0.0, 0.0], [0.47, SEAT, deep]),
                block([0.0, SEAT, 0.0], [0.09, 1.0, deep]),
                block([wide - 0.47, 0.0, 0.0], [wide, SEAT, deep]),
                block([wide - 0.09, SEAT, 0.0], [wide, 1.0, deep]),
                block(
                    [wide / 2.0 - 0.31, TABLE - 0.03, 0.0],
                    [wide / 2.0 + 0.31, TABLE, deep - 0.06],
                ),
            ],
            vec![
                seat(Frame::at(0.3, SEAT, 0.7).yaw(-FRAC_PI_2)),
                seat(Frame::at(wide - 0.3, SEAT, 0.7).yaw(FRAC_PI_2)),
            ],
            &booth,
        ),
        made(
            "back_bar_2",
            Kind::Static,
            back_solid.clone(),
            vec![],
            &|b| back_bar(b, long, Back::Plain),
        ),
        made(
            "back_bar_2_urn",
            Kind::Static,
            back_solid.clone(),
            vec![],
            &|b| back_bar(b, long, Back::Urn),
        ),
        made("back_bar_2_grill", Kind::Static, back_solid, vec![], &|b| {
            back_bar(b, long, Back::Grill);
        }),
        made(
            "diner_floor_2",
            Kind::Static,
            vec![block([0.0, -0.1, 0.0], [long, 0.0, diner::DEEP * MODULE])],
            vec![],
            &|b| floor(b, long),
        ),
        made(
            "diner_ceiling_2",
            Kind::Static,
            vec![],
            vec![Socket {
                name: "lamp",
                at: Frame::at(MODULE, 2.62, diner::DEEP * MODULE / 2.0),
            }],
            &|b| ceiling(b, long),
        ),
        made(
            "jukebox",
            if super::tubes::burns(state) {
                Kind::Lamp(Lamp {
                    colour: look::ROSE,
                    radius: 2.5,
                    flickers: state == State::Worn,
                    burns: true,
                })
            } else {
                super::tubes::lamp(state, look::ROSE, 2.5)
            },
            vec![block([-0.4, 0.0, -0.5], [0.4, 1.42, 0.0])],
            vec![Socket {
                name: "lamp",
                at: Frame::at(0.0, 1.0, -0.75),
            }],
            &jukebox,
        ),
        seen(state),
        daylight(state),
    ]
}

/// The round end of the counter.
fn counter_end(b: &mut Build) {
    let state = b.state;
    let line = bend([0.0, 0.3], 0.3, [-FRAC_PI_2, FRAC_PI_2], 8);
    b.on(look::steel(state), WHITE, |part| {
        band(
            part,
            &GROUND,
            &line,
            &[[-0.12, 0.0], [-0.12, 0.1], [-0.06, 0.1]],
        );
        band(
            part,
            &GROUND,
            &line,
            &ribs([COUNTER - 0.05, COUNTER], 3, 0.007, 0.0),
        );
    });
    b.on(look::teal(state), WHITE, |part| {
        band(
            part,
            &GROUND,
            &line,
            &[[-0.06, 0.1], [-0.06, COUNTER - 0.05], [0.0, COUNTER - 0.05]],
        );
    });
    b.on(look::laminate(), look::RED, |part| {
        let edge: Vec<Point> = line
            .iter()
            .map(|step| [step.at[0], COUNTER, step.at[1]])
            .collect();
        face(part, &edge, UP);
    });
}
