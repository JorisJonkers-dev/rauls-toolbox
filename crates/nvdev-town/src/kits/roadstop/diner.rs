// SPDX-License-Identifier: GPL-3.0-only

//! The diner from outside: a long low car of ribbed steel with round corners of glass blocks, a band of windows between them,
//! a skirt of concrete, and a roof in two steps. It is 12 modules long and 4 deep.

use std::f32::consts::{FRAC_PI_2, PI};

use super::dirt::{drift, rust_below, splashes, water_below};
use super::form::{
    Build, Flat, GROUND, OUT, Point, Step, UP, WHITE, band, bar, bend, between, boxed, count,
    crate_of, face, grid, joined, lengths, places, plus, quad, ribs, straight,
};
use super::look;
use super::panes::{blind, pane, rail, shade, window};
use crate::kit::{Frame, Kind, MODULE, Name, Piece, Socket, Solid, State, sine_and_cosine};

/// How long and how deep it is, in modules.
pub(super) const LONG: f32 = 12.0;
pub(super) const DEEP: f32 = 4.0;
/// The floor lies three steps above the ground.
pub(super) const FLOOR: f32 = 0.46;
/// The band of windows. Its head is level with the door, which is 6 feet and 8 inches high.
pub(super) const SILL: f32 = 1.32;
pub(super) const HEAD: f32 = 2.5;
/// The upper edge of the wall.
pub(super) const TOP: f32 = 2.9;
/// How far the face of the inner lining is behind the outside.
pub(super) const THICK: f32 = 0.14;
/// Where the leaf of the door hangs on its piece.
pub(super) const DOOR: [f32; 3] = [MODULE - 0.47, FLOOR + 0.015, 0.03];
/// The corners are round with this radius.
pub(super) const ROUND: f32 = MODULE;

fn piece(name: &str, state: State) -> Piece {
    Piece::new(Name::new("roadstop", name, state))
}

/// The line round an outer corner, from the front to the side.
fn corner(steps: usize) -> Vec<Step> {
    bend([ROUND, ROUND], ROUND, [-FRAC_PI_2, -PI], steps)
}

/// The foot and the head of a wall along a line. The ribbed sheets are apart, because they come off one by one.
fn trim(b: &mut Build, line: &[Step]) {
    let [steel, teal, enamel] = [
        look::steel(b.state),
        look::teal(b.state),
        look::enamel(b.state),
    ];
    b.on(look::concrete(b.state), WHITE, |part| {
        band(
            part,
            &GROUND,
            line,
            &[
                [-0.03, 0.0],
                [-0.03, 0.12],
                [-0.03, 0.25],
                [-0.055, 0.28],
                [-0.11, 0.285],
            ],
        );
    });
    b.on(enamel, look::DARK, |part| {
        band(part, &GROUND, line, &[[-0.1, 0.27], [-0.1, 0.36]]);
    });
    for some in lengths(line, 4) {
        b.patch(steel, WHITE, |part| {
            band(
                part,
                &GROUND,
                some,
                &[
                    [-0.1, 0.35],
                    [-0.01, 0.35],
                    [-0.002, 0.358],
                    [-0.002, 0.45],
                    [-0.016, 0.46],
                ],
            );
            band(
                part,
                &GROUND,
                some,
                &[
                    [0.0, 1.27],
                    [0.03, 1.274],
                    [0.046, 1.292],
                    [0.036, 1.314],
                    [0.0, SILL],
                    [-THICK, SILL + 0.012],
                ],
            );
            band(
                part,
                &GROUND,
                some,
                &[
                    [-0.05, HEAD],
                    [0.018, HEAD],
                    [0.027, HEAD + 0.014],
                    [0.018, HEAD + 0.028],
                    [0.0, HEAD + 0.03],
                ],
            );
            for y in [2.6, 2.7, 2.8] {
                band(
                    part,
                    &GROUND,
                    some,
                    &ribs([y - 0.017, y + 0.017], 1, 0.02, -0.002),
                );
            }
        });
    }
    for some in lengths(line, 2) {
        let light = b.dice.from(0.88, 1.0);
        b.patch(teal, shade(light), |part| {
            band(
                part,
                &GROUND,
                some,
                &[[-0.016, 1.2], [0.0, 1.204], [0.0, 1.27]],
            );
            band(
                part,
                &GROUND,
                some,
                &[[0.0, HEAD + 0.03], [0.0, 2.7], [0.0, TOP]],
            );
        });
        // A strip over the join.
        let step = some[0];
        let at = |y: f32| {
            [
                step.at[0] + step.out[0] * 0.001,
                y,
                step.at[1] + step.out[1] * 0.001,
            ]
        };
        b.on(steel, WHITE, |part| {
            bar(
                part,
                &boxed(0.022, 0.008, 0.003),
                at(HEAD + 0.03),
                at(TOP),
                [step.out[0], 0.0, step.out[1]],
            );
        });
    }
    b.on(enamel, [214, 206, 188], |part| {
        // The lining inside, seen through the windows.
        band(
            part,
            &GROUND,
            line,
            &[[-THICK, SILL + 0.012], [-THICK, 0.9], [-THICK, FLOOR]],
        );
        band(part, &GROUND, line, &[[-THICK, TOP + 0.28], [-THICK, HEAD]]);
        band(part, &GROUND, line, &[[-THICK, HEAD], [-0.05, HEAD]]);
    });
}

/// A sheet of ribbed steel along a line, or the boards behind it where it is gone.
fn sheet(b: &mut Build, line: &[Step], may_go: [f32; 4]) {
    let steel = look::steel(b.state);
    if !b.gone(may_go) {
        // A dent or a loose edge: the sheet stands out a little.
        let loose = b.by([0.0, 0.004, 0.012, 0.03]) * b.dice.roll();
        let light = b.dice.from(0.9, 1.0);
        b.patch(steel, shade(light), |part| {
            band(
                part,
                &GROUND,
                line,
                &ribs([0.46, 1.2], 13, 0.016, loose - 0.016),
            );
        });
        return;
    }
    let timber = look::timber(State::Broken);
    b.on(timber, [96, 88, 80], |part| {
        band(
            part,
            &GROUND,
            line,
            &[[-0.075, 0.44], [-0.075, 0.8], [-0.075, 1.22]],
        );
    });
    // The battens on which it was nailed, and a strip of it that still hangs on them.
    b.on(timber, [168, 156, 140], |part| {
        for y in [0.52, 0.83, 1.14] {
            band(
                part,
                &GROUND,
                line,
                &[
                    [-0.075, y - 0.03],
                    [-0.04, y - 0.03],
                    [-0.04, y + 0.03],
                    [-0.075, y + 0.03],
                ],
            );
        }
    });
    if b.dice.chance(0.6) {
        let from = b.dice.from(0.0, 0.5);
        let rest = |step: &Step| Step {
            at: [0, 1].map(|n| step.at[n] + step.out[n] * 0.02),
            ..*step
        };
        let some: Vec<Step> = line.iter().map(rest).collect();
        let low = between(0.46, 0.9, from);
        b.on(steel, [200, 176, 156], |part| {
            band(
                part,
                &GROUND,
                &some,
                &ribs([low, low + 0.171], 3, 0.016, -0.03),
            );
        });
    }
}

/// The frame of the windows between two uprights, with two rows of panes.
fn frame(b: &mut Build, [left, right]: Flat, panes: usize) {
    let plane = window(0.03);
    let wide = (right - left) / count(panes);
    for y in [SILL + 0.025, 2.17, HEAD - 0.02] {
        rail(b, &plane, [left, y], [right, y], [0.045, 0.05]);
    }
    for n in 0..=panes {
        let x = (left + count(n) * wide).clamp(left + 0.022, right - 0.022);
        rail(b, &plane, [x, SILL], [x, HEAD], [0.045, 0.062]);
    }
    for n in 0..panes {
        let [from, to] = [n, n + 1].map(|n| left + count(n) * wide);
        let glass = window(0.032);
        pane(b, &glass, [from + 0.02, SILL + 0.04], [to - 0.02, 2.155]);
        pane(b, &glass, [from + 0.02, 2.19], [to - 0.02, HEAD - 0.04]);
        if b.dice.chance(0.6) {
            blind(
                b,
                &window(0.1),
                [from + 0.05, to - 0.05],
                [SILL + 0.03, HEAD - 0.03],
            );
        }
    }
}

/// Two modules of the front with two windows.
fn band_2(state: State, name: &str) -> Piece {
    let mut b = Build::new(name, state);
    let wide = 2.0 * MODULE;
    let line = straight(0.0, wide, 0.0, 4);
    trim(&mut b, &line);
    for n in 0..2 {
        let [from, to] = [n, n + 1].map(|n| count(n) * MODULE);
        sheet(&mut b, &straight(from, to, 0.0, 2), [0.0, 0.05, 0.3, 0.6]);
        seam(&mut b, from + 0.012);
    }
    frame(&mut b, [0.0, wide], 2);
    age(&mut b, &line);
    b.dirt_of_the_open();
    shade_below_the_eave(&mut b);
    let solid = Solid::Box {
        centre: [wide / 2.0, TOP / 2.0, 0.07],
        half: [wide / 2.0, TOP / 2.0, 0.07],
        yaw: 0.0,
    };
    b.into_piece(Piece {
        far: far_wall(state, wide),
        solid: vec![solid],
        ..piece(name, state)
    })
}

/// Rust below the sill and the band, water below the head, splashes at the foot and sand against it.
fn age(b: &mut Build, line: &[Step]) {
    splashes(b, line, 0.022, 0.8);
    rust_below(b, line, 0.024, 1.27, 0.62);
    rust_below(b, line, 0.024, TOP - 0.02, 0.34);
    water_below(b, line, 0.026, 1.2, 0.7);
    drift(b, line, 0.75, 0.24);
}

/// A strip of steel with screws over the join of two sheets.
fn seam(b: &mut Build, x: f32) {
    b.on(look::steel(b.state), WHITE, |part| {
        let ends = [[x, 0.46, -0.001], [x, 1.2, -0.001]];
        bar(part, &boxed(0.03, 0.012, 0.004), ends[0], ends[1], OUT);
    });
}

/// It is darker below the roof, and above the sill dirt gathers.
fn shade_below_the_eave(b: &mut Build) {
    b.weather(|at, _| {
        let near = ((at[1] - 2.3) / (TOP - 2.3)).clamp(0.0, 1.0);
        [1.0 - 0.3 * near * near; 3]
    });
}

/// What is seen of a wall from afar: the ribs, the windows and the band above.
fn far_wall(state: State, wide: f32) -> Vec<crate::kit::Part> {
    let mut b = Build::new("far", state);
    far_along(&mut b, &straight(0.0, wide, 0.0, 1));
    b.into_parts()
}

fn far_along(b: &mut Build, line: &[Step]) {
    b.on(look::steel(b.state), WHITE, |part| {
        band(part, &GROUND, line, &[[0.0, 0.0], [0.0, SILL]]);
    });
    b.on(look::enamel(b.state), [70, 76, 76], |part| {
        band(part, &GROUND, line, &[[-0.03, SILL], [-0.03, HEAD]]);
    });
    b.on(look::teal(b.state), WHITE, |part| {
        band(part, &GROUND, line, &[[0.0, HEAD], [0.0, TOP]]);
    });
}

/// A round corner. Its window is of glass blocks.
fn round(state: State) -> Piece {
    let name = "diner_round";
    let mut b = Build::new(name, state);
    let line = corner(8);
    trim(&mut b, &line);
    for half in line.chunks(4) {
        // A sheet goes to the first step of the next one.
        let from = half[0].long;
        let steps: Vec<Step> = line
            .iter()
            .filter(|step| step.long <= from + 1e-4 && step.long >= from - PI / 4.0 * ROUND - 1e-4)
            .copied()
            .collect();
        if steps.len() > 1 {
            sheet(&mut b, &steps, [0.0, 0.04, 0.25, 0.55]);
        }
    }
    blocks(&mut b, &line);
    age(&mut b, &line);
    b.dirt_of_the_open();
    shade_below_the_eave(&mut b);
    let shape = corner(4).into_iter().flat_map(|step| {
        let inner = [0, 1].map(|n| step.at[n] - step.out[n] * THICK);
        [step.at, inner].map(|[x, z]| [[x, 0.0, z], [x, TOP, z]])
    });
    let mut far = Build::new("far", state);
    far_along(&mut far, &corner(4));
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: vec![Solid::Hull(shape.flatten().collect())],
        ..piece(name, state)
    })
}

/// Blocks of glass, each a little pillow, with joints between them.
fn blocks(b: &mut Build, line: &[Step]) {
    const ROWS: usize = 5;
    b.on(look::enamel(b.state), [120, 116, 106], |part| {
        band(part, &GROUND, line, &[[-0.03, SILL], [-0.03, HEAD]]);
    });
    b.on(look::steel(State::Kept), [206, 232, 220], |part| {
        band(part, &GROUND, line, &[[-0.09, HEAD], [-0.09, SILL]]);
    });
    for pair in line.windows(2) {
        for row in 0..ROWS {
            if b.gone([0.0, 0.02, 0.12, 0.3]) {
                let dark = look::enamel(b.state);
                b.on(dark, look::BLACK, |part| {
                    block_at(part, pair, [row, ROWS], -0.028, 0.0);
                });
                continue;
            }
            let green = b.dice.from(0.82, 1.0);
            let glass = look::steel(State::Kept);
            let tint = [0.84, 1.0, 0.93].map(|part| shade(part * green)[0]);
            b.patch(glass, tint, |part| {
                block_at(part, pair, [row, ROWS], -0.012, 0.022);
            });
        }
    }
}

/// One block of a round wall between two steps: a face that stands out and four sides that lean back.
fn block_at(
    part: &mut crate::kit::Part,
    pair: &[Step],
    [row, rows]: [usize; 2],
    out: f32,
    lean: f32,
) {
    let high = (HEAD - SILL) / count(rows);
    let low = SILL + count(row) * high;
    let joint = 0.008;
    let point = |side: f32, y: f32, out: f32| -> Point {
        let at = |n: usize| between(pair[0].at[n], pair[1].at[n], side);
        let way = |n: usize| between(pair[0].out[n], pair[1].out[n], side);
        [at(0) + way(0) * out, y, at(1) + way(1) * out]
    };
    let across = 0.24;
    let edge = joint / across;
    let outer = [
        [edge, low + joint],
        [1.0 - edge, low + joint],
        [1.0 - edge, low + high - joint],
        [edge, low + high - joint],
    ];
    let inset = lean / across;
    let inner = [
        [edge + inset, low + joint + lean],
        [1.0 - edge - inset, low + joint + lean],
        [1.0 - edge - inset, low + high - joint - lean],
        [edge + inset, low + high - joint - lean],
    ];
    let front = inner.map(|[side, y]| point(side, y, out));
    let faces = [
        between(pair[0].out[0], pair[1].out[0], 0.5),
        0.0,
        between(pair[0].out[1], pair[1].out[1], 0.5),
    ];
    quad(
        part,
        front,
        [faces; 4],
        inner.map(|[side, y]| [side * across, -y]),
    );
    if lean <= 0.0 {
        return;
    }
    let back = outer.map(|[side, y]| point(side, y, out - 0.02));
    let middle = point(0.5, low + high / 2.0, out - 0.03);
    for n in 0..4 {
        let next = (n + 1) % 4;
        let side = [back[n], back[next], front[next], front[n]];
        let toward = side.iter().fold([0.0; 3], |sum, one| {
            plus(sum, plus(*one, middle, -1.0), 1.0)
        });
        quad(
            part,
            side,
            [toward, toward, faces, faces],
            [n, next, next, n].map(|n| [outer[n][0] * across, -outer[n][1]]),
        );
    }
}

/// Two modules of the front with the door: glass beside it, a hood above, and steps before it.
fn door_2(state: State) -> Piece {
    let name = "diner_band_2_door";
    let mut b = Build::new(name, state);
    let wide = 2.0 * MODULE;
    let middle = MODULE;
    let half = 0.53;
    for (from, to) in [(0.0, middle - half), (middle + half, wide)] {
        let line = straight(from, to, 0.0, 2);
        trim(&mut b, &line);
        sheet(&mut b, &line, [0.0, 0.0, 0.2, 0.5]);
        frame(&mut b, [from, to], 1);
        // The wall ends at the door.
        let x = if from > 0.0 { from } else { to };
        let toward = if from > 0.0 {
            [-1.0, 0.0, 0.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        b.on(look::steel(state), WHITE, |part| {
            face(
                part,
                &[
                    [x, 0.28, -0.002],
                    [x, SILL, -0.002],
                    [x, SILL, THICK],
                    [x, 0.28, THICK],
                ],
                toward,
            );
        });
    }
    let plane = window(0.05);
    for x in [middle - half + 0.03, middle + half - 0.03] {
        rail(&mut b, &plane, [x, FLOOR], [x, HEAD], [0.06, 0.1]);
    }
    rail(
        &mut b,
        &plane,
        [middle - half, HEAD - 0.012],
        [middle + half, HEAD - 0.012],
        [0.04, 0.1],
    );
    let above = straight(middle - half, middle + half, 0.0, 2);
    b.on(look::teal(state), WHITE, |part| {
        band(
            part,
            &GROUND,
            &above,
            &[[0.0, HEAD], [0.0, 2.7], [0.0, TOP]],
        );
        band(
            part,
            &GROUND,
            &above,
            &[[-THICK, TOP], [-THICK, HEAD], [0.0, HEAD]],
        );
    });
    b.on(look::steel(state), WHITE, |part| {
        // The threshold.
        crate_of(
            part,
            [middle - half, FLOOR - 0.04, -0.04],
            [middle + half, FLOOR + 0.012, THICK],
            0.006,
        );
    });
    steps(&mut b, middle);
    hood(&mut b, middle);
    b.dirt_of_the_open();
    shade_below_the_eave(&mut b);
    let side = |x: f32| Solid::Box {
        centre: [x, TOP / 2.0, 0.07],
        half: [(middle - half) / 2.0, TOP / 2.0, 0.07],
        yaw: 0.0,
    };
    let stairs = (0..3).map(|n| {
        let [high, deep] = [FLOOR / 3.0 * count(n + 1), 1.55 - 0.3 * count(n)];
        Solid::Box {
            centre: [middle, high / 2.0, -deep / 2.0],
            half: [0.8, high / 2.0, deep / 2.0],
            yaw: 0.0,
        }
    });
    b.into_piece(Piece {
        far: far_wall(state, wide),
        solid: [
            side((middle - half) / 2.0),
            side(wide - (middle - half) / 2.0),
        ]
        .into_iter()
        .chain(stairs)
        .collect(),
        sockets: vec![
            Socket {
                name: "door",
                at: Frame { at: DOOR, yaw: 0.0 },
            },
            Socket {
                name: "before",
                at: Frame::at(middle, 0.0, -2.2).yaw(PI),
            },
        ],
        ..piece(name, state)
    })
}

/// Three steps of concrete with worn noses, and a rail of pipe on both sides.
fn steps(b: &mut Build, middle: f32) {
    let rise = FLOOR / 3.0;
    let concrete = look::concrete(b.state);
    b.on(concrete, WHITE, |part| {
        for n in 0..3 {
            let deep = 1.55 - 0.3 * count(n);
            let high = rise * count(n + 1) - if n == 2 { 0.02 } else { 0.0 };
            let low = if n == 0 { 0.0 } else { rise * count(n) - 0.03 };
            crate_of(
                part,
                [middle - 0.8, low, -deep],
                [middle + 0.8, high, 0.04],
                0.018,
            );
        }
    });
    let lean = b.by([0.0, 0.03, 0.09, 0.2]) * b.dice.from(-1.0, 1.0);
    for (side, gone) in [(-0.74, [0.0; 4]), (0.74, [0.0, 0.0, 0.4, 0.8])] {
        if b.gone(gone) {
            continue;
        }
        let x = middle + side;
        let top = [x + lean, FLOOR + 0.86, -0.06];
        let pipe = [
            ([x, 0.14, -1.42], 0.021),
            ([x + lean, 0.98, -1.42], 0.021),
            ([x + lean, 1.06, -1.36], 0.021),
            ([x + lean, FLOOR + 0.84, -0.7], 0.021),
            (top, 0.021),
        ];
        b.on(look::steel(b.state), WHITE, |part| {
            part.tube(&pipe, 7);
            part.tube(
                &[
                    ([x, FLOOR - 0.04, -0.66], 0.018),
                    ([x + lean, FLOOR + 0.83, -0.66], 0.018),
                ],
                7,
            );
            for z in [-1.42, -0.66] {
                let y = if z < -1.0 { 0.153 } else { FLOOR - 0.02 };
                part.tube(&[([x, y, z], 0.05), ([x, y + 0.012, z], 0.05)], 8);
            }
        });
    }
}

/// A hood over the door, round in front, with a line of steel round it.
fn hood(b: &mut Build, middle: f32) {
    let [wide, deep] = [0.98, 0.82];
    let line: Vec<Step> = places(PI, 0.0, 12)
        .map(|angle| {
            let [sine, cosine] = sine_and_cosine(angle);
            // Wider in front than a circle is.
            let out = [cosine * deep, -sine * wide];
            let long = (out[0] * out[0] + out[1] * out[1]).sqrt();
            Step {
                at: [middle + cosine * wide, -sine * deep],
                out: out.map(|n| n / long),
                long: (PI - angle) * wide,
            }
        })
        .collect();
    let [low, high] = [HEAD + 0.07, HEAD + 0.27];
    b.on(look::teal(b.state), WHITE, |part| {
        band(
            part,
            &GROUND,
            &line,
            &[
                [0.0, low + 0.03],
                [0.012, f32::midpoint(low, high)],
                [0.0, high - 0.03],
            ],
        );
    });
    b.on(look::steel(b.state), WHITE, |part| {
        for y in [low, high - 0.03] {
            band(part, &GROUND, &line, &ribs([y, y + 0.03], 1, 0.022, 0.0));
        }
    });
    let edge = |y: f32| -> Vec<Point> {
        line.iter()
            .map(|step| [step.at[0], y, step.at[1]])
            .collect()
    };
    b.on(look::enamel(b.state), WHITE, |part| {
        face(part, &edge(low + 0.002), [0.0, -1.0, 0.0]);
    });
    b.on(look::zinc(b.state), WHITE, |part| {
        face(part, &edge(high), UP);
    });
    // Two rods hold it.
    b.on(look::steel(b.state), WHITE, |part| {
        for side in [-0.6, 0.6] {
            part.tube(
                &[
                    ([middle + side, high, -0.5], 0.009),
                    ([middle + side * 0.8, TOP + 0.02, 0.0], 0.009),
                ],
                5,
            );
        }
    });
}

/// The door leaf: a frame of steel with a large pane, a kick plate and a long handle. It hangs on its left side.
fn leaf(state: State) -> Piece {
    let name = "diner_door_leaf";
    let mut b = Build::new(name, state);
    let [wide, high] = [0.94, HEAD - FLOOR - 0.04];
    let plane = window(0.02);
    for (from, to, size) in [
        ([0.045, 0.0], [0.045, high], [0.09, 0.044]),
        ([wide - 0.045, 0.0], [wide - 0.045, high], [0.09, 0.044]),
        (
            [0.09, high - 0.05],
            [wide - 0.09, high - 0.05],
            [0.1, 0.044],
        ),
        ([0.09, 0.62], [wide - 0.09, 0.62], [0.08, 0.044]),
        ([0.09, 0.12], [wide - 0.09, 0.12], [0.24, 0.044]),
    ] {
        rail(&mut b, &plane, from, to, size);
    }
    pane(
        &mut b,
        &window(0.018),
        [0.085, 0.655],
        [wide - 0.085, high - 0.095],
    );
    b.on(look::teal(state), WHITE, |part| {
        for (z, toward) in [(0.012, OUT), (0.03, [0.0, 0.0, 1.0])] {
            grid(
                part,
                [0.085, 0.235, z],
                [[wide - 0.17, 0.0, 0.0], [0.0, 0.35, 0.0]],
                [3, 2],
                toward,
            );
        }
    });
    b.on(look::steel(state), WHITE, |part| {
        for z in [-0.05, 0.09] {
            let near = if z < 0.0 { -0.002 } else { 0.042 };
            let grip = [
                ([wide - 0.045, 0.78, near], 0.012),
                ([wide - 0.045, 0.8, z], 0.012),
                ([wide - 0.045, 1.24, z], 0.012),
                ([wide - 0.045, 1.26, near], 0.012),
            ];
            part.tube(&grip, 7);
        }
        for y in [0.2, 1.0, 1.8] {
            part.tube(&[([0.0, y, 0.0], 0.012), ([0.0, y + 0.1, 0.0], 0.012)], 7);
        }
    });
    b.dirt_of_the_open();
    let solid = Solid::Box {
        centre: [wide / 2.0, high / 2.0, 0.02],
        half: [wide / 2.0, high / 2.0, 0.022],
        yaw: 0.0,
    };
    b.into_piece(Piece {
        kind: Kind::Door,
        solid: vec![solid],
        ..piece(name, state)
    })
}

/// Two modules of the back, which nobody was meant to see: flat sheets with seams, and a fan in one of them.
fn back_2(state: State, name: &str, fan: bool, pass: bool) -> Piece {
    let mut b = Build::new(name, state);
    let wide = 2.0 * MODULE;
    let line = straight(0.0, wide, 0.0, 4);
    trim(&mut b, &line);
    let into = [0.0, 0.0, 1.0];
    let [low, high] = [SILL, HEAD].map(|y| y + 0.012);
    b.on(super::room::tiles(state), WHITE, |part| {
        let fields: &[[f32; 4]] = if pass {
            &[
                [0.0, 0.4, low, high],
                [2.0, wide, low, high],
                [0.4, 2.0, 2.33, high],
                [0.4, 2.0, low, 1.52],
            ]
        } else {
            &[[0.0, wide, low, high]]
        };
        for [left, right, low, high] in fields {
            grid(
                part,
                [*left, *low, THICK + 0.002],
                [[right - left, 0.0, 0.0], [0.0, high - low, 0.0]],
                [3, 2],
                into,
            );
        }
    });
    if pass {
        kitchen_pass(&mut b);
    }
    for n in 0..4 {
        let [from, to] = [n, n + 1].map(|n| count(n) * MODULE / 2.0);
        let light = b.dice.from(0.84, 1.0);
        let off = b.by([0.0, 0.004, 0.014, 0.03]) * b.dice.from(-1.0, 1.0);
        let enamel = look::enamel(state);
        if b.gone([0.0, 0.03, 0.2, 0.45]) {
            b.on(look::timber(State::Broken), [104, 96, 86], |part| {
                grid(
                    part,
                    [from, 0.44, 0.05],
                    [[to - from, 0.0, 0.0], [0.0, HEAD - 0.42, 0.0]],
                    [1, 3],
                    OUT,
                );
            });
            continue;
        }
        b.patch(enamel, shade(light), |part| {
            crate_of(
                part,
                [from + 0.003, 0.44, off - 0.004],
                [to - 0.003, HEAD + 0.01, 0.04],
                0.008,
            );
        });
    }
    if fan {
        extractor(&mut b, [0.7, 1.75]);
    }
    age(&mut b, &line);
    b.dirt_of_the_open();
    shade_below_the_eave(&mut b);
    let solid = Solid::Box {
        centre: [wide / 2.0, TOP / 2.0, 0.07],
        half: [wide / 2.0, TOP / 2.0, 0.07],
        yaw: 0.0,
    };
    b.into_piece(Piece {
        far: far_wall(state, wide),
        solid: vec![solid],
        ..piece(name, state)
    })
}

/// The opening through which plates came out of the kitchen: a frame and a shelf of steel, and the dark behind.
fn kitchen_pass(b: &mut Build) {
    let [left, right, low, high] = [0.4, 2.0, 1.52, 2.33];
    b.on(look::steel(b.state), WHITE, |part| {
        crate_of(
            part,
            [left - 0.04, low - 0.03, 0.03],
            [right + 0.04, low, THICK + 0.2],
            0.006,
        );
        crate_of(
            part,
            [left - 0.03, high, 0.04],
            [right + 0.03, high + 0.03, THICK + 0.02],
            0.005,
        );
        for x in [left - 0.03, right] {
            crate_of(part, [x, low, 0.04], [x + 0.03, high, THICK + 0.02], 0.005);
        }
        // A rail for the orders.
        part.tube(
            &[
                ([left, high - 0.04, THICK + 0.05], 0.006),
                ([right, high - 0.04, THICK + 0.05], 0.006),
            ],
            5,
        );
    });
    b.on(look::enamel(b.state), look::BLACK, |part| {
        grid(
            part,
            [left, low, 0.045],
            [[right - left, 0.0, 0.0], [0.0, high - low, 0.0]],
            [2, 2],
            [0.0, 0.0, 1.0],
        );
    });
}

/// A box with slats over a fan, and the grease that ran out of it.
fn extractor(b: &mut Build, [x, y]: Flat) {
    b.on(look::zinc(b.state), WHITE, |part| {
        crate_of(
            part,
            [x - 0.3, y - 0.3, -0.13],
            [x + 0.3, y + 0.3, 0.0],
            0.012,
        );
        for n in 0..6 {
            let low = y - 0.25 + 0.085 * count(n);
            let slat = [
                [x - 0.27, low, -0.17],
                [x + 0.27, low, -0.17],
                [x + 0.27, low + 0.08, -0.128],
                [x - 0.27, low + 0.08, -0.128],
            ];
            face(part, &slat, [0.0, 0.5, -1.0]);
        }
    });
    b.on(look::enamel(b.state), [70, 58, 44], |part| {
        let run = [
            [x - 0.22, y - 0.3],
            [x + 0.16, y - 0.3],
            [x + 0.05, 0.75],
            [x - 0.12, 0.9],
        ];
        face(part, &run.map(|[x, y]| [x, y, -0.012]), OUT);
    });
}

/// The section of the edge of the roof, from the wall over the round edge up to where the second step begins.
struct Roof;

impl Roof {
    const SOFFIT: [Flat; 2] = [[-0.02, TOP], [0.3, 2.93]];
    const LOWER: [Flat; 5] = [
        [0.3, 2.93],
        [0.332, 2.938],
        [0.344, 2.958],
        [0.332, 2.978],
        [0.312, 2.985],
    ];
    const FACE: [Flat; 5] = [
        [0.312, 2.985],
        [0.348, 3.03],
        [0.36, 3.09],
        [0.348, 3.15],
        [0.312, 3.195],
    ];
    const UPPER: [Flat; 5] = [
        [0.312, 3.195],
        [0.334, 3.202],
        [0.34, 3.216],
        [0.33, 3.232],
        [0.29, 3.238],
    ];
    const SKIRT: [Flat; 4] = [[0.29, 3.238], [-0.2, 3.31], [-0.7, 3.37], [-1.08, 3.4]];
    const STEP: [Flat; 2] = [[-1.08, 3.39], [-1.08, 3.62]];
    const CAP: [Flat; 4] = [[-1.05, 3.6], [-1.035, 3.62], [-1.045, 3.645], [-1.1, 3.652]];
    /// Where the second step ends, counted from the outside.
    const INNER: f32 = 1.08;
}

/// The edge of the roof along a line.
fn eave(b: &mut Build, line: &[Step]) {
    for some in lengths(line, 2) {
        let light = b.dice.from(0.8, 0.92);
        b.patch(look::enamel(b.state), shade(light), |part| {
            band(part, &GROUND, some, &Roof::SOFFIT);
            band(part, &GROUND, some, &Roof::STEP);
        });
        let light = b.dice.from(0.88, 1.0);
        b.patch(look::teal(b.state), shade(light), |part| {
            band(part, &GROUND, some, &Roof::FACE);
        });
        let step = some[0];
        let at = |[out, up]: Flat| {
            [
                step.at[0] + step.out[0] * out,
                up,
                step.at[1] + step.out[1] * out,
            ]
        };
        b.on(look::steel(b.state), WHITE, |part| {
            for pair in Roof::FACE.windows(2) {
                bar(
                    part,
                    &boxed(0.03, 0.008, 0.0),
                    at(pair[0]),
                    at(pair[1]),
                    [step.out[0], 0.0, step.out[1]],
                );
            }
        });
    }
    b.on(look::steel(b.state), WHITE, |part| {
        for section in [&Roof::LOWER[..], &Roof::UPPER, &Roof::CAP] {
            band(part, &GROUND, line, section);
        }
    });
    // The skirt is of sheets with a fold between them.
    for pair in line.windows(2) {
        let light = b.dice.from(0.82, 1.0);
        let zinc = look::zinc(b.state);
        if b.gone([0.0, 0.0, 0.1, 0.3]) {
            let low = Roof::SKIRT.map(|[out, up]| [out, up - 0.03]);
            b.on(look::timber(State::Broken), [88, 80, 72], |part| {
                band(part, &GROUND, pair, &low);
            });
            continue;
        }
        b.patch(zinc, shade(light), |part| {
            band(part, &GROUND, pair, &Roof::SKIRT);
            let [low, high] = [Roof::SKIRT[0], Roof::SKIRT[3]].map(|[out, up]| {
                let step = &pair[1];
                [
                    step.at[0] + step.out[0] * out,
                    up + 0.012,
                    step.at[1] + step.out[1] * out,
                ]
            });
            bar(part, &boxed(0.02, 0.036, 0.004), low, high, UP);
        });
    }
}

/// The top of the second step: nearly flat, a little higher in the middle. `end` says that it slopes down to the west too.
fn crown(b: &mut Build, long: f32, end: bool) {
    let deep = DEEP * MODULE;
    let [north, south] = [Roof::INNER, deep - Roof::INNER];
    let west = if end { Roof::INNER } else { 0.0 };
    let [columns, rows] = [6_usize, 6_usize];
    let height = |x: f32, z: f32| {
        let mut near = (z - north).min(south - z);
        if end {
            near = near.min(x - west);
        }
        let part = (near / 0.9).clamp(0.0, 1.0);
        3.65 + 0.13 * part * (2.0 - part)
    };
    b.on(look::tar(State::Worn), [232, 226, 214], |part| {
        for column in 0..columns {
            for row in 0..rows {
                let [x0, x1] =
                    [column, column + 1].map(|n| between(west, long, count(n) / count(columns)));
                let [z0, z1] =
                    [row, row + 1].map(|n| between(north, south, count(n) / count(rows)));
                let ends = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]];
                let corners = ends.map(|[x, z]| [x, height(x, z), z]);
                let normals = ends.map(|[x, z]| {
                    let slope = |a: f32, b: f32| (a - b) / 0.1;
                    [
                        slope(height(x - 0.05, z), height(x + 0.05, z)),
                        1.0,
                        slope(height(x, z - 0.05), height(x, z + 0.05)),
                    ]
                });
                quad(part, corners, normals, ends);
            }
        }
    });
}

/// The roof over two modules in the middle.
fn roof_2(state: State, name: &str, top: impl FnOnce(&mut Build)) -> Piece {
    let mut b = Build::new(name, state);
    let [wide, deep] = [2.0 * MODULE, DEEP * MODULE];
    eave(&mut b, &straight(0.0, wide, 0.0, 4));
    b.put([wide, 0.0, deep], [0.0, PI, 0.0], |b| {
        eave(b, &straight(0.0, wide, 0.0, 4));
    });
    crown(&mut b, wide, false);
    top(&mut b);
    b.weather(|at, faces| {
        if faces[1] < -0.5 {
            [0.74; 3]
        } else {
            let n = 0.8 + 0.2 * super::form::cloud(at, 0.7, 5);
            [n, n * 0.98, n * 0.95]
        }
    });
    sag(&mut b, [wide, deep]);
    let solid = Solid::Box {
        centre: [wide / 2.0, 3.25, deep / 2.0],
        half: [wide / 2.0, 0.35, deep / 2.0 + 0.3],
        yaw: 0.0,
    };
    b.into_piece(Piece {
        far: far_roof(state, false),
        solid: vec![solid],
        ..piece(name, state)
    })
}

/// A roof that nobody mends hangs down in the middle of a piece, and not at its ends, where the next one begins.
fn sag(b: &mut Build, [wide, deep]: Flat) {
    let much = b.by([0.0, 0.02, 0.12, 0.34]);
    b.bend(|at| {
        let hump = |part: f32| {
            let t = part.clamp(0.0, 1.0);
            16.0 * t * t * (1.0 - t) * (1.0 - t)
        };
        [0.0, -much * hump(at[0] / wide) * hump(at[2] / deep), 0.0]
    });
}

/// The line round the end of the building, from the front over the end to the back.
fn round_the_end(long: f32, [bends, straights]: [usize; 2]) -> Vec<Step> {
    let deep = DEEP * MODULE;
    let to = |at: Flat, out: Flat| Step { at, out, long: 0.0 };
    let end = places(ROUND, deep - ROUND, 2 * straights);
    let back = places(ROUND, long, straights);
    joined(&[
        straight(long, ROUND, 0.0, straights),
        corner(bends).split_off(1),
        end.skip(1).map(|z| to([0.0, z], [-1.0, 0.0])).collect(),
        bend([ROUND, deep - ROUND], ROUND, [PI, FRAC_PI_2], bends).split_off(1),
        back.skip(1).map(|x| to([x, deep], [0.0, 1.0])).collect(),
    ])
}

/// The roof over the two modules at an end.
fn roof_round(state: State) -> Piece {
    let name = "diner_roof_2_round";
    let mut b = Build::new(name, state);
    let [wide, deep] = [2.0 * MODULE, DEEP * MODULE];
    let line = round_the_end(wide, [6, 2]);
    eave(&mut b, &line);
    crown(&mut b, wide, true);
    b.weather(|at, faces| {
        if faces[1] < -0.5 {
            [0.74; 3]
        } else {
            let n = 0.8 + 0.2 * super::form::cloud(at, 0.7, 6);
            [n, n * 0.98, n * 0.95]
        }
    });
    let solid = Solid::Box {
        centre: [wide / 2.0, 3.25, deep / 2.0],
        half: [wide / 2.0 + 0.15, 0.35, deep / 2.0 + 0.3],
        yaw: 0.0,
    };
    b.into_piece(Piece {
        far: far_roof(state, true),
        solid: vec![solid],
        ..piece(name, state)
    })
}

fn far_roof(state: State, end: bool) -> Vec<crate::kit::Part> {
    let mut b = Build::new("far", state);
    let [wide, deep] = [2.0 * MODULE, DEEP * MODULE];
    let section = [[0.33, 2.93], [0.33, 3.22]];
    let top = [[0.33, 3.22], [-1.08, 3.42], [-1.08, 3.65]];
    if end {
        let line = round_the_end(wide, [2, 1]);
        b.on(look::teal(state), WHITE, |part| {
            band(part, &GROUND, &line, &section);
        });
        b.on(look::zinc(state), WHITE, |part| {
            band(part, &GROUND, &line, &top);
        });
    } else {
        let line = straight(0.0, wide, 0.0, 1);
        for turn in [0.0, PI] {
            let at = if turn > 0.0 {
                [wide, 0.0, deep]
            } else {
                [0.0; 3]
            };
            b.put(at, [0.0, turn, 0.0], |b| {
                b.on(look::teal(state), WHITE, |part| {
                    band(part, &GROUND, &line, &section);
                });
                b.on(look::zinc(state), WHITE, |part| {
                    band(part, &GROUND, &line, &top);
                });
            });
        }
    }
    let west = if end { Roof::INNER } else { 0.0 };
    b.on(look::zinc(state), WHITE, |part| {
        let corners = [
            [west, Roof::INNER],
            [wide, Roof::INNER],
            [wide, deep - Roof::INNER],
            [west, deep - Roof::INNER],
        ];
        face(part, &corners.map(|[x, z]| [x, 3.65, z]), UP);
    });
    b.into_parts()
}

/// Two fans under round hats, and a pipe.
fn vents(b: &mut Build) {
    b.on(look::zinc(b.state), WHITE, |part| {
        for ([x, z], size) in [([0.6, 2.1], 1.0), ([1.7, 2.75], 0.8)] {
            let at = |y: f32| [x, 3.74 + y * size, z];
            let round = [
                (0.0, 0.2),
                (0.06, 0.2),
                (0.06, 0.15),
                (0.34, 0.15),
                (0.34, 0.3),
                (0.4, 0.3),
                (0.5, 0.2),
                (0.55, 0.05),
                (0.56, 0.0),
            ];
            let path: Vec<(Point, f32)> = round.iter().map(|(y, r)| (at(*y), r * size)).collect();
            part.tube(&path, 14);
        }
        part.tube(
            &[
                ([2.1, 3.7, 1.7], 0.035),
                ([2.1, 4.2, 1.7], 0.035),
                ([2.1, 4.28, 1.62], 0.035),
                ([2.1, 4.24, 1.54], 0.035),
            ],
            8,
        );
    });
}

/// Every piece of the shell, in this state.
pub(super) fn pieces(state: State) -> Vec<Piece> {
    vec![
        band_2(state, "diner_band_2"),
        band_2(state, "diner_band_2_b"),
        door_2(state),
        leaf(state),
        round(state),
        back_2(state, "diner_back_2", false, false),
        back_2(state, "diner_back_2_fan", true, false),
        back_2(state, "diner_back_2_pass", false, true),
        roof_2(state, "diner_roof_2", |_| {}),
        roof_2(state, "diner_roof_2_vents", vents),
        roof_round(state),
    ]
}
