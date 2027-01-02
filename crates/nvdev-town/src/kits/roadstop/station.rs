// SPDX-License-Identifier: GPL-3.0-only

//! The filling station: an oblong box of enamel panels with an office behind a large window and two bays for cars, whose
//! doors hang as time left them. Each part is 4 modules wide and the whole 7 deep.

use std::f32::consts::FRAC_PI_2;

use super::dirt::{chips, drift, rust_below, splashes, water_below};
use super::panes::{pane, rail, shade, window};
use super::room::lathe;
use super::{look, room};
use crate::form::{
    Build, Flat, GROUND, OUT, Plane, Point, Step, Tint, UP, WHITE, band, bar, between, boxed,
    channel, cloud, count, crate_of, face, grid, places, plus, quad, ribs, solid, straight,
};
use crate::kit::{Frame, Kind, MODULE, Name, Part, Piece, Socket, State, Surface};
use crate::letters::on_a_wall;

pub(super) const WIDE: f32 = 4.0 * MODULE;
pub(super) const DEEP: f32 = 7.0 * MODULE;
/// The ceiling, the upper edge of the wall, and the floor, which lies a hand above the ground.
const CEILING: f32 = 3.3;
pub(super) const TOP: f32 = 3.5 * MODULE;
const FLOOR: f32 = 0.12;
/// The opening of a bay: 10 feet wide and high. A choice: no page gave it.
const GATE: [Flat; 2] = [[0.914, 3.963], [FLOOR, 3.1]];

fn piece(name: &str, state: State) -> Piece {
    Piece::new(Name::new("roadstop", name, state))
}

/// A panel with leaning edges on a plane.
fn pillow(part: &mut Part, plane: &Plane, low: Flat, high: Flat, out: f32) {
    let ends = [low, [high[0], low[1]], high, [low[0], high[1]]];
    let lean = 0.007;
    let signs = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]];
    let inner = [0, 1, 2, 3].map(|n| [0, 1].map(|axis| ends[n][axis] + signs[n][axis] * lean));
    let front = inner.map(|at| plane.point(at, out));
    let flat = inner.map(|[x, y]| [x, -y]);
    quad(part, front, [plane.up; 4], flat);
    for n in 0..4 {
        let next = (n + 1) % 4;
        let side = [
            plane.point(ends[n], out - 0.012),
            plane.point(ends[next], out - 0.012),
            front[next],
            front[n],
        ];
        let away = [signs[n][0] + signs[next][0], signs[n][1] + signs[next][1]];
        let away = plus(plane.right.map(|n| -n * away[0]), plane.on, -away[1]);
        let edge = [away, away, plane.up, plane.up];
        quad(
            part,
            side,
            edge,
            [ends[n], ends[next], inner[next], inner[n]].map(|[x, y]| [x, -y]),
        );
    }
}

/// Enamel panels over a field, 4 feet wide and 2 high, but for the holes in it. Some have come off and show the boards.
fn cladding(
    b: &mut Build,
    plane: &Plane,
    [left, right]: Flat,
    [low, high]: Flat,
    holes: &[[Flat; 2]],
) {
    let cuts = |from: f32, to: f32, every: f32, axis: usize| {
        let mut all = vec![from, to];
        let steps = (0..24).map(|n| from + every * count(n));
        all.extend(
            steps
                .chain(holes.iter().flat_map(|hole| hole[axis]))
                .filter(|n| *n > from + 0.09 && *n < to - 0.09),
        );
        all.sort_by(f32::total_cmp);
        all.dedup_by(|a, b| (*a - *b).abs() < 0.09);
        all
    };
    let [columns, rows] = [
        cuts(left, right, MODULE, 0),
        cuts(low, high, MODULE / 2.0, 1),
    ];
    for x in columns.windows(2) {
        for y in rows.windows(2) {
            let middle = [f32::midpoint(x[0], x[1]), f32::midpoint(y[0], y[1])];
            let open = holes.iter().any(|[across, up]| {
                middle[0] > across[0]
                    && middle[0] < across[1]
                    && middle[1] > up[0]
                    && middle[1] < up[1]
            });
            if open {
                continue;
            }
            let corners = [[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]];
            // The lower ones are bumped into, and fall first.
            let low_down = if y[0] < 1.0 { 1.6 } else { 0.8 };
            let off = b.gone([0.0, 0.035, 0.16, 0.4].map(|part| part * low_down));
            let backing = look::timber(State::Broken);
            let tint: Tint = if off { [112, 100, 88] } else { look::BLACK };
            b.patch(backing, tint, |part| {
                quad(
                    part,
                    corners.map(|at| plane.point(at, -0.03)),
                    [plane.up; 4],
                    corners.map(|[x, y]| [x, -y]),
                );
            });
            if off {
                b.on(look::rust(), [190, 170, 150], |part| {
                    for x in [x[0] + 0.05, x[1] - 0.05] {
                        let ends = [y[0] + 0.02, y[1] - 0.02].map(|y| plane.point([x, y], -0.02));
                        bar(part, &boxed(0.03, 0.02, 0.0), ends[0], ends[1], plane.up);
                    }
                });
                continue;
            }
            let loose = b.by([0.0, 0.003, 0.01, 0.022]) * b.dice.roll();
            let light = b.dice.from(0.87, 1.0);
            b.patch(look::enamel(b.state), shade(light), |part| {
                pillow(
                    part,
                    plane,
                    [x[0] + 0.003, y[0] + 0.003],
                    [x[1] - 0.003, y[1] - 0.003],
                    loose,
                );
            });
            chips(
                b,
                &Plane {
                    from: plane.point([0.0; 2], loose),
                    ..*plane
                },
                [x[0], x[1]],
                [y[0], y[1]],
            );
        }
    }
}

/// The three green lines and the green edge along the top of a wall.
fn crown(b: &mut Build, line: &[Step]) {
    for some in crate::form::lengths(line, 2) {
        let light = b.dice.from(0.88, 1.0);
        b.patch(look::green(b.state), shade(light), |part| {
            for y in [3.46, 3.6, 3.74] {
                band(part, &GROUND, some, &ribs([y, y + 0.07], 1, 0.024, 0.0));
            }
        });
        b.patch(look::steel(b.state), WHITE, |part| {
            band(
                part,
                &GROUND,
                some,
                &[
                    [0.0, TOP - 0.05],
                    [0.035, TOP - 0.05],
                    [0.042, TOP - 0.03],
                    [0.035, TOP],
                    [-0.2, TOP + 0.01],
                    [-0.2, TOP - 0.3],
                ],
            );
        });
    }
}

/// A line down the side of the building, from the back to the front.
fn along_the_side(from: f32, to: f32, steps: usize) -> Vec<Step> {
    places(from, to, steps)
        .map(|z| Step {
            at: [0.0, z],
            out: [-1.0, 0.0],
            long: z,
        })
        .collect()
}

/// Splashes and sand at the foot of these walls, and rust and water below their crown.
fn age(b: &mut Build, lines: &[Vec<Step>]) {
    for line in lines {
        splashes(b, line, 0.016, 0.7);
        rust_below(b, line, 0.03, 3.44, 0.8);
        water_below(b, line, 0.028, 3.42, 1.2);
        drift(b, line, 0.8, 0.2);
    }
}

/// The plane of the wall at X 0: to the right is to the front.
fn side_wall() -> Plane {
    Plane {
        from: [0.0, 0.0, DEEP],
        right: [0.0, 0.0, -1.0],
        on: UP,
        up: [-1.0, 0.0, 0.0],
    }
}

/// The roof, the ceiling and the floor of one part.
fn box_of(b: &mut Build, floor: Surface, tint: Tint) {
    let state = b.state;
    b.on(look::tar(State::Worn), [214, 206, 194], |part| {
        grid(
            part,
            [0.0, TOP - 0.28, DEEP - 0.1],
            [[WIDE, 0.0, 0.0], [0.0, 0.0, 0.3 - DEEP]],
            [4, 6],
            UP,
        );
    });
    b.on(look::enamel(state), [196, 188, 170], |part| {
        grid(
            part,
            [0.0, CEILING, 0.1],
            [[WIDE, 0.0, 0.0], [0.0, 0.0, DEEP - 0.2]],
            [3, 5],
            [0.0, -1.0, 0.0],
        );
    });
    b.on(floor, tint, |part| {
        grid(
            part,
            [0.0, FLOOR, DEEP - 0.1],
            [[WIDE, 0.0, 0.0], [0.0, 0.0, 0.1 - DEEP]],
            [6, 8],
            UP,
        );
    });
    b.on(look::concrete(state), WHITE, |part| {
        crate_of(part, [0.0, -0.05, -0.06], [WIDE, FLOOR - 0.002, 0.14], 0.02);
    });
    // The back wall, of plaster on blocks.
    let line = straight(0.0, WIDE, 0.0, 3);
    b.put([WIDE, 0.0, DEEP], [0.0, std::f32::consts::PI, 0.0], |b| {
        b.on(look::stucco(state), WHITE, |part| {
            band(
                part,
                &GROUND,
                &line,
                &[[0.0, 0.0], [0.0, 0.6], [0.0, 1.8], [0.0, TOP - 0.04]],
            );
        });
        b.on(look::zinc(state), WHITE, |part| {
            band(
                part,
                &GROUND,
                &line,
                &[
                    [0.0, TOP - 0.05],
                    [0.03, TOP - 0.05],
                    [0.03, TOP],
                    [-0.2, TOP + 0.01],
                    [-0.2, TOP - 0.3],
                ],
            );
        });
    });
}

/// The office: glass round its corner, a door, and what somebody sold there.
fn office(state: State) -> Piece {
    let name = "station_office_4";
    let mut b = Build::new(name, state);
    box_of(&mut b, room::floor_of(state), [214, 206, 190]);
    let front = window(0.0);
    let [glass, door] = [[[0.0, 3.15], [0.62, 2.9]], [[3.45, 4.45], [FLOOR, 2.9]]];
    cladding(
        &mut b,
        &front,
        [0.0, WIDE],
        [FLOOR, TOP - 0.05],
        &[glass, door, [[3.15, 3.45], [0.0, 0.0]]],
    );
    let side = side_wall();
    let [show, rest] = [
        [[DEEP - 2.44, DEEP], [0.62, 2.9]],
        [[1.3, 2.2], [FLOOR, 2.2]],
    ];
    cladding(
        &mut b,
        &side,
        [0.0, DEEP],
        [FLOOR, TOP - 0.05],
        &[show, rest],
    );
    let foot = [[0.02, 0.0], [0.02, 0.1], [0.0, FLOOR + 0.01]];
    b.on(look::concrete(state), WHITE, |part| {
        band(part, &GROUND, &along_the_side(DEEP, 0.0, 6), &foot);
    });
    crown(&mut b, &straight(0.0, WIDE, 0.0, 8));
    crown(&mut b, &along_the_side(DEEP, 0.0, 12));
    age(
        &mut b,
        &[straight(0.0, 3.4, 0.0, 3), along_the_side(DEEP, 0.0, 6)],
    );
    // The large window, which goes round the corner.
    let frame = window(0.045);
    show_window(&mut b, &frame, [0.0, 3.15], 3);
    let round = Plane {
        from: [0.045, 0.0, DEEP],
        ..side
    };
    show_window(&mut b, &round, [DEEP - 2.44, DEEP], 2);
    b.on(look::steel(state), WHITE, |part| {
        crate_of(part, [-0.01, 0.6, -0.01], [0.075, 2.92, 0.075], 0.012);
        // Sills.
        crate_of(part, [-0.04, 0.585, -0.045], [3.17, 0.625, 0.12], 0.008);
        crate_of(part, [-0.045, 0.585, -0.04], [0.12, 0.625, 2.46], 0.008);
    });
    office_door(&mut b, &frame);
    // The door at the side, of plain steel.
    b.patch(look::green(state), WHITE, |part| {
        pillow(
            part,
            &Plane {
                from: [0.03, 0.0, DEEP],
                ..side
            },
            [1.33, FLOOR + 0.02],
            [2.17, 2.17],
            0.0,
        );
    });
    b.on(look::steel(state), WHITE, |part| {
        let knob = side.point([2.08, 1.05], 0.0);
        part.tube(
            &[
                (knob, 0.012),
                (plus(knob, side.up, 0.03), 0.012),
                (plus(knob, side.up, 0.03), 0.03),
                (plus(knob, side.up, 0.055), 0.026),
            ],
            8,
        );
    });
    inside_the_office(&mut b);
    b.dirt_of_the_open();
    let wall = |low: Point, high: Point| solid(low, high);
    b.into_piece(Piece {
        far: far_box(state, true),
        solid: vec![
            wall([0.0, 0.0, 0.0], [3.45, TOP, 0.12]),
            wall([4.45, 0.0, 0.0], [WIDE, TOP, 0.12]),
            wall([0.0, 0.0, 0.0], [0.12, TOP, DEEP]),
            wall([0.0, 0.0, DEEP - 0.12], [WIDE, TOP, DEEP]),
            wall([0.0, 0.0, 0.0], [WIDE, FLOOR, DEEP]),
            wall([0.0, CEILING, 0.0], [WIDE, TOP - 0.28, DEEP]),
            wall([1.2, 0.0, 2.0], [3.0, 1.1, 2.6]),
            wall([0.1, 0.0, 4.3], [WIDE, CEILING, 4.42]),
        ],
        sockets: vec![Socket {
            name: "lamp",
            at: Frame::at(WIDE / 2.0, CEILING - 0.02, 2.2),
        }],
        ..piece(name, state)
    })
}

/// A window from the sill to the head in a frame of steel, in so many panes.
fn show_window(b: &mut Build, plane: &Plane, [left, right]: Flat, panes: usize) {
    let [low, high] = [0.62, 2.9];
    let wide = (right - left) / count(panes);
    for y in [low + 0.02, 2.36, high - 0.02] {
        rail(b, plane, [left, y], [right, y], [0.04, 0.06]);
    }
    for n in 0..=panes {
        let x = (left + wide * count(n)).clamp(left + 0.02, right - 0.02);
        rail(b, plane, [x, low], [x, high], [0.04, 0.07]);
    }
    for n in 0..panes {
        let [from, to] = [n, n + 1].map(|n| left + wide * count(n));
        pane(b, plane, [from + 0.02, low + 0.04], [to - 0.02, 2.34]);
        pane(b, plane, [from + 0.02, 2.38], [to - 0.02, high - 0.04]);
    }
}

/// The door of the office with a pane above it. It stands open where nobody shuts it.
fn office_door(b: &mut Build, plane: &Plane) {
    let state = b.state;
    for (from, to) in [
        ([3.47, FLOOR], [3.47, 2.9]),
        ([4.43, FLOOR], [4.43, 2.9]),
        ([3.45, 2.2], [4.45, 2.2]),
        ([3.45, 2.88], [4.45, 2.88]),
    ] {
        rail(b, plane, from, to, [0.05, 0.08]);
    }
    pane(b, plane, [3.5, 2.23], [4.4, 2.85]);
    let open = b.by([0.15, 0.7, 1.2, 1.5]);
    b.put([3.5, FLOOR + 0.02, 0.05], [0.0, -open, 0.0], |b| {
        let leaf = window(0.0);
        let [wide, high] = [0.9, 2.02];
        for (from, to, size) in [
            ([0.05, 0.0], [0.05, high], [0.1, 0.04]),
            ([wide - 0.05, 0.0], [wide - 0.05, high], [0.1, 0.04]),
            ([0.1, high - 0.05], [wide - 0.1, high - 0.05], [0.1, 0.04]),
            ([0.1, 0.14], [wide - 0.1, 0.14], [0.28, 0.04]),
        ] {
            rail(b, &leaf, from, to, size);
        }
        pane(b, &leaf, [0.1, 0.28], [wide - 0.1, high - 0.1]);
        b.on(look::steel(state), WHITE, |part| {
            for z in [-0.05, 0.05] {
                part.tube(
                    &[
                        ([wide - 0.05, 0.9, 0.0], 0.01),
                        ([wide - 0.05, 0.92, z], 0.01),
                        ([wide - 0.05, 1.2, z], 0.01),
                        ([wide - 0.05, 1.22, 0.0], 0.01),
                    ],
                    6,
                );
            }
        });
    });
}

/// A partition with a shelf of cans, a desk, and a stool behind it.
fn inside_the_office(b: &mut Build) {
    let state = b.state;
    b.on(look::stucco(state), [214, 220, 204], |part| {
        grid(
            part,
            [0.1, FLOOR, 4.3],
            [[WIDE - 0.1, 0.0, 0.0], [0.0, CEILING - FLOOR, 0.0]],
            [4, 4],
            OUT,
        );
        grid(
            part,
            [WIDE - 0.06, FLOOR, 0.1],
            [[0.0, 0.0, 4.2], [0.0, CEILING - FLOOR, 0.0]],
            [3, 4],
            [-1.0, 0.0, 0.0],
        );
        grid(
            part,
            [0.1, FLOOR, 2.44],
            [[0.0, 0.0, 1.9], [0.0, CEILING - FLOOR, 0.0]],
            [2, 4],
            [1.0, 0.0, 0.0],
        );
    });
    b.on(look::green(state), WHITE, |part| {
        crate_of(part, [1.2, FLOOR, 2.0], [3.0, 1.06, 2.58], 0.012);
    });
    b.on(look::steel(state), WHITE, |part| {
        crate_of(part, [1.17, 1.06, 1.97], [3.03, 1.09, 2.61], 0.006);
        // The till: a body, a slope with keys, and a window on top.
        crate_of(part, [2.35, 1.09, 2.1], [2.8, 1.27, 2.5], 0.02);
        crate_of(part, [2.4, 1.27, 2.32], [2.75, 1.5, 2.48], 0.03);
    });
    for y in [0.9, 1.35, 1.8, 2.25] {
        b.on(look::timber(State::Worn), WHITE, |part| {
            crate_of(part, [0.6, y, 3.98], [4.3, y + 0.025, 4.3], 0.003);
        });
        let mut x = 0.68;
        while x < 4.2 {
            if !b.gone([0.15, 0.55, 0.8, 0.95]) {
                let at = [x, y + 0.025, b.dice.from(4.06, 4.2)];
                can(b, at);
            }
            x += 0.13;
        }
    }
    b.put([0.75, FLOOR, 1.3], [0.0, 0.7, 0.0], chair);
}

/// A can of oil, of paper with lids of steel, in one of the colours of the station.
fn can(b: &mut Build, at: Point) {
    let which = usize::from(b.dice.chance(0.5)) + 2 * usize::from(b.dice.chance(0.4));
    let tint = [look::GREEN, look::CREAM, look::RED, look::AMBER][which];
    b.on(look::enamel(State::Worn), tint, |part| {
        lathe(part, at, &[[0.0, 0.05], [0.14, 0.05]], 8);
    });
}

/// A chair of bent pipe with a seat of sheet steel.
fn chair(b: &mut Build) {
    b.on(look::steel(b.state), WHITE, |part| {
        for x in [-0.22, 0.22] {
            let path = [
                [x, 0.86, 0.26],
                [x, 0.44, 0.2],
                [x, 0.42, -0.2],
                [x, 0.38, -0.23],
                [x, 0.03, -0.2],
                [x, 0.012, -0.16],
                [x, 0.012, 0.24],
            ];
            part.tube(&path.map(|at| (at, 0.012)), 6);
        }
    });
    b.on(look::red(b.state), WHITE, |part| {
        crate_of(part, [-0.22, 0.43, -0.2], [0.22, 0.45, 0.2], 0.008);
        crate_of(part, [-0.22, 0.62, 0.21], [0.22, 0.85, 0.235], 0.008);
    });
}

/// A bay for a car. With a pit it has a dark hole in its floor, half of it below planks.
fn bay(state: State, name: &str, pit: bool) -> Piece {
    let mut b = Build::new(name, state);
    box_of(&mut b, look::concrete(state), [186, 180, 170]);
    cladding(
        &mut b,
        &window(0.0),
        [0.0, WIDE],
        [FLOOR, TOP - 0.05],
        &[GATE],
    );
    crown(&mut b, &straight(0.0, WIDE, 0.0, 8));
    let [[left, right], [low, high]] = GATE;
    age(
        &mut b,
        &[straight(0.0, left, 0.0, 1), straight(right, WIDE, 0.0, 1)],
    );
    // The jambs, with an iron at their foot that every bumper has met.
    b.on(look::enamel(state), [208, 200, 182], |part| {
        for (x, toward) in [(left, 1.0), (right, -1.0)] {
            grid(
                part,
                [x, low, -0.01],
                [[0.0, 0.0, 0.3], [0.0, high - low, 0.0]],
                [1, 3],
                [toward, 0.0, 0.0],
            );
        }
        grid(
            part,
            [left, high, -0.01],
            [[right - left, 0.0, 0.0], [0.0, 0.0, 0.3]],
            [2, 1],
            [0.0, -1.0, 0.0],
        );
        for (from, to) in [(0.0, left), (right, WIDE)] {
            grid(
                part,
                [from, low, 0.29],
                [[to - from, 0.0, 0.0], [0.0, CEILING - low, 0.0]],
                [1, 3],
                [0.0, 0.0, 1.0],
            );
        }
        grid(
            part,
            [left, high, 0.29],
            [[right - left, 0.0, 0.0], [0.0, CEILING - high, 0.0]],
            [2, 1],
            [0.0, 0.0, 1.0],
        );
    });
    b.on(look::rust(), WHITE, |part| {
        for x in [left, right] {
            crate_of(
                part,
                [x - 0.03, FLOOR, -0.03],
                [x + 0.03, 0.95, 0.05],
                0.004,
            );
        }
    });
    workshop(&mut b, pit);
    b.dirt_of_the_open();
    let mut solids = vec![
        solid([0.0, 0.0, 0.0], [left, TOP, 0.3]),
        solid([right, 0.0, 0.0], [WIDE, TOP, 0.3]),
        solid([left, high, 0.0], [right, TOP, 0.3]),
        solid([0.0, 0.0, DEEP - 0.12], [WIDE, TOP, DEEP]),
        solid([0.0, 0.0, 0.0], [WIDE, FLOOR, DEEP]),
        solid([0.0, CEILING, 0.0], [WIDE, TOP - 0.28, DEEP]),
    ];
    if !pit {
        solids.push(solid([0.6, FLOOR, DEEP - 0.8], [3.2, 0.95, DEEP - 0.1]));
    }
    b.into_piece(Piece {
        far: far_box(state, false),
        solid: solids,
        sockets: vec![
            Socket {
                name: "door",
                at: Frame::at(left, low, 0.12),
            },
            Socket {
                name: "lamp",
                at: Frame::at(WIDE / 2.0, CEILING - 0.02, DEEP / 2.0),
            },
        ],
        ..piece(name, state)
    })
}

/// What is in a bay: a bench with a vice, a board of tools, tyres, a window at the back, and stains of oil.
fn workshop(b: &mut Build, pit: bool) {
    let state = b.state;
    b.on(look::stucco(state), [188, 186, 172], |part| {
        grid(
            part,
            [0.0, FLOOR, DEEP - 0.12],
            [[WIDE, 0.0, 0.0], [0.0, CEILING - FLOOR, 0.0]],
            [4, 4],
            OUT,
        );
    });
    // A window of small panes, with light behind it.
    let back = window(DEEP - 0.14);
    b.on(look::enamel(state), [206, 212, 206], |part| {
        face(
            part,
            &[[1.2, 1.35], [3.6, 1.35], [3.6, 2.55], [1.2, 2.55]].map(|at| back.point(at, 0.0)),
            OUT,
        );
    });
    b.on(look::zinc(state), [120, 116, 108], |part| {
        for n in 0..=6 {
            let x = 1.2 + 0.4 * count(n);
            bar(
                part,
                &boxed(0.03, 0.03, 0.0),
                back.point([x, 1.35], 0.01),
                back.point([x, 2.55], 0.01),
                OUT,
            );
        }
        for y in [1.35, 1.75, 2.15, 2.55] {
            bar(
                part,
                &boxed(0.03, 0.03, 0.0),
                back.point([1.2, y], 0.01),
                back.point([3.6, y], 0.01),
                OUT,
            );
        }
    });
    for n in 0..5 {
        let [x, z] = [b.dice.from(1.0, 3.8), b.dice.from(1.2, 6.6)];
        let size = b.dice.from(0.2, 0.6);
        let seed = 40 + n;
        b.on(look::tar(State::Worn), [46, 42, 38], |part| {
            let edge = crate::letters::ring([x, z], [size, size * 0.8], 14);
            let centre = x;
            let edge = edge.iter().map(|[x, z]| {
                let part = 0.7 + 0.5 * cloud([*x, 0.0, *z], 0.25, seed);
                [
                    between(f32::midpoint(centre, *x), *x, part),
                    FLOOR + 0.004,
                    *z,
                ]
            });
            crate::form::fill(part, &edge.collect::<Vec<_>>(), UP);
        });
    }
    if pit {
        the_pit(b);
    } else {
        bench(b);
    }
    // Tyres, on a pile and against the wall.
    for n in 0..b.by([4, 4, 3, 2]) {
        let [dx, dz] = [b.dice.from(-0.04, 0.04), b.dice.from(-0.04, 0.04)];
        tyre(
            b,
            [0.55 + dx, FLOOR + 0.1 + 0.19 * count(n), 5.6 + dz],
            [FRAC_PI_2, 0.0, 0.0],
        );
    }
    tyre(b, [0.3, FLOOR + 0.36, 4.3], [0.0, FRAC_PI_2, 0.22]);
    // A lamp on a wire.
    b.on(look::zinc(state), WHITE, |part| {
        part.tube(
            &[
                ([2.44, CEILING, 4.2], 0.006),
                ([2.44, 2.75, 4.2], 0.006),
                ([2.44, 2.74, 4.2], 0.03),
                ([2.44, 2.66, 4.2], 0.04),
                ([2.44, 2.58, 4.2], 0.2),
            ],
            12,
        );
    });
}

fn bench(b: &mut Build) {
    let state = b.state;
    let [back, front] = [DEEP - 0.14, DEEP - 0.8];
    b.on(look::timber(state), WHITE, |part| {
        for n in 0..4 {
            let z = between(front, back, count(n) / 4.0);
            crate_of(part, [0.6, 0.9, z], [3.2, 0.95, z + 0.16], 0.005);
        }
        for x in [0.66, 1.9, 3.06] {
            crate_of(
                part,
                [x, FLOOR, front + 0.04],
                [x + 0.09, 0.9, front + 0.13],
                0.005,
            );
        }
        crate_of(part, [0.62, 0.42, front + 0.05], [3.18, 0.45, back], 0.004);
    });
    b.on(look::rust(), [150, 146, 140], |part| {
        // A vice.
        crate_of(part, [1.0, 0.95, front], [1.16, 1.04, front + 0.2], 0.01);
        crate_of(
            part,
            [1.0, 1.02, front - 0.06],
            [1.16, 1.12, front - 0.02],
            0.006,
        );
        crate_of(
            part,
            [1.0, 1.02, front + 0.03],
            [1.16, 1.12, front + 0.07],
            0.006,
        );
        part.tube(
            &[
                ([1.08, 1.0, front - 0.17], 0.012),
                ([1.08, 1.0, front], 0.012),
            ],
            6,
        );
        part.tube(
            &[
                ([0.98, 1.0, front - 0.16], 0.006),
                ([1.18, 1.0, front - 0.16], 0.006),
            ],
            5,
        );
    });
    // Boxes and cans under and on it.
    b.on(look::red(state), WHITE, |part| {
        crate_of(
            part,
            [2.2, 0.95, front + 0.15],
            [2.75, 1.2, front + 0.45],
            0.012,
        );
        crate_of(
            part,
            [0.9, 0.45, front + 0.12],
            [1.3, 0.72, front + 0.5],
            0.01,
        );
    });
    for x in [1.45, 1.62, 1.74, 2.0, 2.95] {
        if !b.gone([0.2, 0.3, 0.6, 0.8]) {
            can(b, [x, 0.95, back - 0.14]);
        }
    }
}

/// A hole in the floor for whoever works below a car. The land lies under the slab, so the hole is a hand deep and black.
fn the_pit(b: &mut Build) {
    let [left, right, front, back] = [1.95, 2.93, 1.3, 6.4];
    b.on(look::rubber(), look::BLACK, |part| {
        face(
            part,
            &[
                [left, FLOOR + 0.006, front],
                [right, FLOOR + 0.006, front],
                [right, FLOOR + 0.006, back],
                [left, FLOOR + 0.006, back],
            ],
            UP,
        );
    });
    b.on(look::rust(), WHITE, |part| {
        let iron = boxed(0.07, 0.05, 0.006);
        for x in [left, right] {
            bar(
                part,
                &iron,
                [x, FLOOR + 0.02, front],
                [x, FLOOR + 0.02, back],
                UP,
            );
        }
        for z in [front, back] {
            bar(
                part,
                &iron,
                [left - 0.035, FLOOR + 0.02, z],
                [right + 0.035, FLOOR + 0.02, z],
                UP,
            );
        }
    });
    let mut z = 3.1;
    while z < back - 0.1 {
        if !b.gone([0.0, 0.08, 0.35, 0.6]) {
            let [skew, light] = [b.dice.from(-0.05, 0.05), b.dice.from(0.7, 1.0)];
            b.on(look::timber(State::Broken), shade(light), |part| {
                bar(
                    part,
                    &boxed(0.19, 0.045, 0.005),
                    [left - 0.12, FLOOR + 0.07, z - skew],
                    [right + 0.12, FLOOR + 0.07, z + skew],
                    UP,
                );
            });
        }
        z += 0.21;
    }
}

/// A tyre about its middle, whose axle is along Z before it is turned.
pub(super) fn tyre(b: &mut Build, at: Point, turn: Point) {
    let rings = [
        (-0.085, 0.2),
        (-0.095, 0.25),
        (-0.09, 0.32),
        (-0.06, 0.35),
        (0.06, 0.35),
        (0.09, 0.32),
        (0.095, 0.25),
        (0.085, 0.2),
        (0.0, 0.19),
        (-0.085, 0.2),
    ];
    b.put(at, turn, |b| {
        b.on(look::rubber(), WHITE, |part| {
            let path: Vec<(Point, f32)> = rings.iter().map(|(z, r)| ([0.0, 0.0, *z], *r)).collect();
            let whole = part.triangles.len();
            part.tube(&path, 14);
            // The tube closes both its ends, and a tyre is open there.
            let ends = part.triangles.len() - 2 * 12;
            part.triangles.truncate(ends.max(whole));
        });
    });
}

/// The wall that closes the last bay, of plaster, with the crown on it.
fn end(state: State) -> Piece {
    let name = "station_end_7";
    let mut b = Build::new(name, state);
    let line = along_the_side(DEEP, 0.0, 6);
    b.on(look::stucco(state), WHITE, |part| {
        band(
            part,
            &GROUND,
            &line,
            &[[0.0, 0.0], [0.0, 0.5], [0.0, 1.5], [0.0, TOP - 0.04]],
        );
    });
    b.on(look::stucco(state), [188, 186, 172], |part| {
        band(
            part,
            &GROUND,
            &line,
            &[[-0.12, CEILING], [-0.12, 1.5], [-0.12, FLOOR]],
        );
    });
    crown(&mut b, &along_the_side(DEEP, 0.0, 12));
    // An old notice of the store, painted on the wall for those who come from the west.
    let paint = look::stucco(state);
    b.on(paint, [96, 112, 128], |part| {
        grid(
            part,
            [-0.003, 1.0, DEEP - 1.4],
            [[0.0, 0.0, 2.8 - DEEP], [0.0, 2.1, 0.0]],
            [6, 4],
            [-1.0, 0.0, 0.0],
        );
    });
    // Who reads it looks to the east, so the south is to the right.
    let wall = |y: f32| Plane {
        from: [-0.004, y, DEEP / 2.0],
        right: [0.0, 0.0, 1.0],
        ..side_wall()
    };
    on_a_wall(
        &mut b,
        &wall(2.3),
        paint,
        "ORRIN & SONS",
        [0.5, 0.1],
        [255, 250, 236],
    );
    on_a_wall(
        &mut b,
        &wall(1.32),
        paint,
        "HARDWARE",
        [0.62, 0.13],
        [236, 196, 128],
    );
    age(&mut b, &[line]);
    // A downpipe and a meter.
    b.on(look::zinc(state), WHITE, |part| {
        part.tube(
            &[
                ([-0.06, TOP - 0.2, DEEP - 0.3], 0.045),
                ([-0.06, 0.3, DEEP - 0.3], 0.045),
                ([-0.16, 0.16, DEEP - 0.3], 0.045),
            ],
            8,
        );
        for y in [0.9, 2.2, 3.3] {
            crate_of(
                part,
                [-0.115, y, DEEP - 0.37],
                [0.0, y + 0.03, DEEP - 0.23],
                0.002,
            );
        }
        crate_of(
            part,
            [-0.12, 1.3, DEEP - 1.1],
            [0.0, 1.75, DEEP - 0.82],
            0.012,
        );
        part.tube(
            &[
                ([-0.06, 1.75, DEEP - 0.96], 0.02),
                ([-0.06, TOP + 0.5, DEEP - 0.96], 0.02),
            ],
            7,
        );
    });
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    far.on(look::stucco(state), WHITE, |part| {
        band(
            part,
            &GROUND,
            &along_the_side(DEEP, 0.0, 1),
            &[[0.0, 0.0], [0.0, TOP]],
        );
    });
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: vec![solid([0.0, 0.0, 0.0], [0.12, TOP, DEEP])],
        ..piece(name, state)
    })
}

/// The door of a bay: five sections that run up in rails, the second and third with panes. Kept it is shut, worn it stands half
/// open, and later one wheel is out of its rail and it hangs.
fn bay_door(state: State) -> Piece {
    let name = "station_bay_door";
    let mut b = Build::new(name, state);
    let [[left, right], [low, high]] = GATE;
    let [wide, tall] = [right - left, high - low];
    let section = tall / 5.0;
    let up = b.by([0.0, 1.15, 1.3, 0.55]);
    let slant = b.by([0.0, 0.006, 0.11, 0.2]);
    b.on(look::zinc(state), WHITE, |part| {
        for x in [0.02, wide - 0.02] {
            let rail = channel(0.05, 0.06, 0.004);
            bar(
                part,
                &rail,
                [x, 0.0, 0.05],
                [x, tall - 0.25, 0.05],
                [0.0, 0.0, 1.0],
            );
            bar(
                part,
                &rail,
                [x, tall - 0.02, 0.3],
                [x, tall - 0.02, 2.6],
                UP,
            );
        }
        // The spring above.
        part.tube(
            &[
                ([0.05, tall + 0.08, 0.25], 0.016),
                ([wide - 0.05, tall + 0.08, 0.25], 0.016),
            ],
            6,
        );
        part.tube(
            &[
                ([0.6, tall + 0.08, 0.25], 0.035),
                ([1.5, tall + 0.08, 0.25], 0.035),
            ],
            9,
        );
    });
    for n in 0..5 {
        let from = up + section * count(n);
        // What has gone over the bend lies along the ceiling.
        let (at, turn) = if from + section * 0.5 < tall {
            ([wide / 2.0, from + section / 2.0, 0.05], 0.0)
        } else {
            (
                [
                    wide / 2.0,
                    tall - 0.02,
                    0.35 + (from - tall) + section / 2.0,
                ],
                FRAC_PI_2,
            )
        };
        if turn == 0.0 && b.gone([0.0, 0.0, 0.0, 0.25]) {
            continue;
        }
        b.put(at, [turn, 0.0, slant * (1.0 - 0.12 * count(n))], |b| {
            leaf(b, [wide - 0.05, section - 0.006], n == 1 || n == 2);
        });
    }
    b.dirt_of_the_open();
    let solids = vec![solid([0.0, up, 0.03], [wide, tall, 0.08])];
    b.into_piece(Piece {
        solid: solids,
        ..piece(name, state)
    })
}

/// One section of the door about its middle.
fn leaf(b: &mut Build, [wide, high]: Flat, panes: bool) {
    let state = b.state;
    let plane = window(0.0);
    let [x, y] = [wide / 2.0, high / 2.0];
    b.patch(look::green(state), WHITE, |part| {
        for [low, top] in [[-y, 0.07 - y], [y - 0.07, y]] {
            crate_of(part, [-x, low, -0.02], [x, top, 0.02], 0.006);
        }
        for n in 0..=4 {
            let at = -x + 0.035 + (wide - 0.07) * count(n) / 4.0;
            crate_of(
                part,
                [at - 0.035, -y + 0.07, -0.02],
                [at + 0.035, y - 0.07, 0.02],
                0.004,
            );
        }
        if !panes {
            for (z, toward) in [(-0.004, OUT), (0.004, [0.0, 0.0, 1.0])] {
                grid(
                    part,
                    [-x, -y + 0.05, z],
                    [[wide, 0.0, 0.0], [0.0, high - 0.1, 0.0]],
                    [4, 1],
                    toward,
                );
            }
        }
    });
    if panes {
        for n in 0..4 {
            let from = -x + 0.07 + (wide - 0.07) * count(n) / 4.0;
            pane(
                b,
                &plane,
                [from, -y + 0.07],
                [from + (wide - 0.07) / 4.0 - 0.07, y - 0.07],
            );
        }
    }
}

/// What is seen of a part of the building from afar.
fn far_box(state: State, office: bool) -> Vec<Part> {
    let mut b = Build::new("far", state);
    let line = straight(0.0, WIDE, 0.0, 1);
    b.on(look::enamel(state), WHITE, |part| {
        band(part, &GROUND, &line, &[[0.0, 0.0], [0.0, TOP]]);
        band(
            part,
            &GROUND,
            &along_the_side(DEEP, 0.0, 1),
            &[[0.0, 0.0], [0.0, TOP]],
        );
        b_back(part);
    });
    b.on(look::enamel(state), look::BLACK, |part| {
        let [x, y] = if office {
            [[0.1, 4.4], [0.62, 2.9]]
        } else {
            GATE
        };
        face(
            part,
            &[[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]].map(|[x, y]| [x, y, -0.03]),
            OUT,
        );
    });
    b.on(look::green(state), WHITE, |part| {
        crate_of(part, [0.0, 3.46, -0.04], [WIDE, 3.81, -0.02], 0.0);
    });
    b.on(look::tar(State::Worn), [214, 206, 194], |part| {
        face(
            part,
            &[
                [0.0, TOP, 0.0],
                [WIDE, TOP, 0.0],
                [WIDE, TOP, DEEP],
                [0.0, TOP, DEEP],
            ],
            UP,
        );
    });
    b.into_parts()
}

fn b_back(part: &mut Part) {
    face(
        part,
        &[
            [0.0, 0.0, DEEP],
            [WIDE, 0.0, DEEP],
            [WIDE, TOP, DEEP],
            [0.0, TOP, DEEP],
        ],
        [0.0, 0.0, 1.0],
    );
}

/// Every piece of the building, in this state.
pub(super) fn pieces(state: State) -> Vec<Piece> {
    let _ = Kind::Static;
    vec![
        office(state),
        bay(state, "station_bay_4", false),
        bay(state, "station_bay_4_pit", true),
        bay_door(state),
        end(state),
    ]
}
