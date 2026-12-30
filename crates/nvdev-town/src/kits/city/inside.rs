// SPDX-License-Identifier: GPL-3.0-only

//! The two rooms one can enter: the lobby of the hotel and the grocery. Their places count from the corner in the north-west and
//! from the floor, and the street is in the south.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::crown::{drum, hoop};
use super::ground::{self, Middle, strut};
use super::look;
use super::plan::Plan;
use super::sign::{flat, lamp, trays};
use super::wall::{Way, field, fine, slab};
use crate::form::{
    Build, Flat, GROUND, Plane, Point, Tint, UP, WHITE, band, bend, cloud, count, face, grey, grid,
    joined, places, solid, straight,
};
use crate::kit::State::{Broken, Kept, Ruined, Worn};
use crate::kit::{Frame, MODULE, Material, Name, Piece, State, Surface, sine_and_cosine};
use crate::letters::text;

const WAY: Way = Way::Straight;
/// The size of the lobby and of the grocery in modules, and how high they are in metres.
const LOBBY: Flat = [18.0, 13.0];
const GROCERY: Flat = [12.0, 12.0];
const HIGH: f32 = ground::HIGH - 0.12;

/// The tiles that the diner has too.
const fn checked(state: State) -> Surface {
    Surface::new(Material::CheckedFloor, state).colour([150, 58, 48])
}

/// Somebody who stands in the room and looks north, at something in front of the wall there.
const fn north(from: Point) -> Plane {
    Plane {
        from,
        right: [1.0, 0.0, 0.0],
        on: UP,
        up: [0.0, 0.0, 1.0],
    }
}

/// The floor, the ceiling with the places where it came down, and the wall on three sides: a panel below, paint above.
fn shell(b: &mut Build, [wide, deep]: Flat, paint: Tint, panel: Tint, seed: u32) {
    let [x, z] = [wide * MODULE, deep * MODULE];
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a room is small"
    )]
    let cells = [wide as usize, deep as usize];
    b.on(checked(b.state), [214, 206, 196], |part| {
        grid(
            part,
            [0.0; 3],
            [[x, 0.0, 0.0], [0.0, 0.0, z]],
            cells,
            [0.0, 1.0, 0.0],
        );
    });
    let gap = |n: usize, m: usize| {
        n < cells[0] && m < cells[1] && cloud([count(n), 3.0, count(m)], 2.7, seed) > 0.70
    };
    for n in 0..cells[0] {
        for m in 0..cells[1] {
            let from = [count(n) * MODULE, HIGH, count(m) * MODULE];
            let two = [[MODULE, 0.0, 0.0], [0.0, 0.0, MODULE]];
            if gap(n, m) {
                b.on(look::boards(), [92, 80, 70], |part| {
                    grid(
                        part,
                        [from[0], HIGH + 0.24, from[2]],
                        two,
                        [1, 1],
                        [0.0, -1.0, 0.0],
                    );
                });
                // The edge of the plaster, and what is above it.
                b.on(look::plaster(), [120, 108, 94], |part| {
                    let [[x0, z0], [x1, z1]] =
                        [[from[0], from[2]], [from[0] + MODULE, from[2] + MODULE]];
                    let [low, top] = [HIGH, HIGH + 0.24];
                    for (is_edge, a, c, toward) in [
                        (
                            n == 0 || !gap(n - 1, m),
                            [x0, z0],
                            [x0, z1],
                            [1.0, 0.0, 0.0],
                        ),
                        (!gap(n + 1, m), [x1, z0], [x1, z1], [-1.0, 0.0, 0.0]),
                        (
                            m == 0 || !gap(n, m - 1),
                            [x0, z0],
                            [x1, z0],
                            [0.0, 0.0, 1.0],
                        ),
                        (!gap(n, m + 1), [x0, z1], [x1, z1], [0.0, 0.0, -1.0]),
                    ] {
                        if is_edge {
                            face(
                                part,
                                &[
                                    [a[0], low, a[1]],
                                    [c[0], low, c[1]],
                                    [c[0], top, c[1]],
                                    [a[0], top, a[1]],
                                ],
                                toward,
                            );
                        }
                    }
                });
                for k in 0..3 {
                    let at = from[0] + (count(k) + 0.5) * MODULE / 3.0;
                    strut(
                        b,
                        (look::boards(), [120, 104, 90]),
                        [at, HIGH + 0.12, from[2]],
                        [at, HIGH + 0.12, from[2] + MODULE],
                        [0.05, 0.2],
                    );
                }
            } else {
                b.on(look::plaster(), [226, 218, 200], |part| {
                    grid(part, from, two, [1, 1], [0.0, -1.0, 0.0]);
                });
            }
        }
    }
    for (from, right, toward, steps) in [
        ([0.0, 0.0, 0.0], [x, 0.0, 0.0], [0.0, 0.0, 1.0], cells[0]),
        ([0.0, 0.0, 0.0], [0.0, 0.0, z], [1.0, 0.0, 0.0], cells[1]),
        ([x, 0.0, 0.0], [0.0, 0.0, z], [-1.0, 0.0, 0.0], cells[1]),
    ] {
        b.on(look::plaster(), paint, |part| {
            grid(
                part,
                crate::form::plus(from, UP, 1.15),
                [right, [0.0, HIGH - 1.15, 0.0]],
                [steps, 3],
                toward,
            );
        });
        b.on(look::enamel(b.state), panel, |part| {
            let near = crate::form::plus(from, toward, 0.03);
            grid(part, near, [right, [0.0, 1.1, 0.0]], [steps, 1], toward);
            let ledge = crate::form::plus(from, UP, 1.12);
            let [end, out] = [
                crate::form::plus(ledge, right, 1.0),
                toward.map(|n| n * 0.03),
            ];
            let middle = [0, 1, 2].map(|n| f32::midpoint(ledge[n], end[n]) + out[n]);
            part.block(
                middle,
                [right[0] / 2.0 + 0.04, 0.05, right[2] / 2.0 + 0.04],
                0.0,
            );
        });
    }
    // Dirt in the corners, and dark where the light does not reach.
    b.weather(|at, faces| {
        let side = at[0].min(x - at[0]).min(at[2]).max(0.0);
        let corner = 0.22 * (1.0 - (side / 1.4).min(1.0));
        let north = 0.10 * (1.0 - at[2] / z);
        let above = if faces[1] < -0.5 { 0.12 } else { 0.0 };
        let light = 1.0 - corner - north - above - 0.20 * cloud(at, 1.7, seed + 3);
        [light, light * 0.98, light * 0.94]
    });
}

/// The shell of the lobby with two rows of round columns.
fn lobby(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let [x, z] = LOBBY.map(|n| n * MODULE);
    shell(&mut b, LOBBY, [214, 190, 146], [70, 92, 82], 3);
    for (cx, cz) in columns() {
        b.on(look::stone(), WHITE, |part| {
            drum(
                part,
                [cx, 0.0, cz],
                &[
                    [0.46, 0.0],
                    [0.46, 0.22],
                    [0.36, 0.28],
                    [0.34, 3.6],
                    [0.44, 3.75],
                    [0.58, 4.05],
                    [0.86, HIGH],
                ],
                16,
            );
        });
        b.on(look::enamel(name.state), look::BRONZE, |part| {
            for y in [0.42, 3.42, 3.56] {
                drum(
                    part,
                    [cx, y, cz],
                    &[[0.34, -0.03], [0.385, 0.0], [0.34, 0.03]],
                    16,
                );
            }
        });
    }
    let mut stops = vec![
        solid([-0.2, 0.0, -0.2], [x + 0.2, HIGH, 0.03]),
        solid([-0.2, 0.0, 0.0], [0.03, HIGH, z]),
        solid([x - 0.03, 0.0, 0.0], [x + 0.2, HIGH, z]),
    ];
    stops.push(solid([-0.2, -0.3, -0.2], [x + 0.2, 0.0, z + 1.0]));
    stops.extend(
        columns().map(|(cx, cz)| solid([cx - 0.36, 0.0, cz - 0.36], [cx + 0.36, HIGH, cz + 0.36])),
    );
    b.into_piece(Piece {
        solid: stops,
        ..Piece::new(name)
    })
}

fn columns() -> impl Iterator<Item = (f32, f32)> {
    [4.0, 8.5]
        .into_iter()
        .flat_map(|z| [5.0, 13.0].map(|x| (x * MODULE, z * MODULE)))
}

/// The desk of the porter, which goes round at both ends, and the wall behind it with a box for each key.
fn desk(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let long = 5.0 * MODULE;
    let line = joined(&[
        bend([0.6, -0.1], 0.6, [PI, 1.5 * PI], 6)
            .into_iter()
            .map(|step| crate::form::Step {
                at: [step.at[0], -step.at[1] - 0.2],
                out: [step.out[0], -step.out[1]],
                ..step
            })
            .collect(),
        straight(0.6, long - 0.6, 0.5, 6)
            .into_iter()
            .map(|step| crate::form::Step {
                out: [0.0, 1.0],
                ..step
            })
            .collect(),
    ]);
    // Seen from the room it goes from the right to the left.
    let line: Vec<_> = {
        let last = line[line.len() - 1].long;
        line.into_iter()
            .rev()
            .map(|step| crate::form::Step {
                long: last - step.long,
                ..step
            })
            .collect()
    };
    b.on(look::boards(), [150, 104, 76], |part| {
        band(
            part,
            &GROUND,
            &line,
            &[[-0.04, 0.0], [-0.04, 0.12], [0.0, 0.12], [0.0, 1.02]],
        );
    });
    b.on(look::enamel(name.state), look::BRONZE, |part| {
        for y in [0.24, 0.32, 0.40] {
            band(
                part,
                &GROUND,
                &line,
                &[[0.0, y - 0.02], [0.03, y], [0.0, y + 0.02]],
            );
        }
    });
    b.on(look::stone(), [206, 200, 190], |part| {
        band(
            part,
            &GROUND,
            &line,
            &[
                [0.0, 1.02],
                [0.08, 1.04],
                [0.08, 1.10],
                [-0.5, 1.11],
                [-0.5, 1.04],
            ],
        );
        part.block([long - 0.3, 0.55, 0.0], [0.05, 0.55, 0.5], 0.01);
    });
    // The boxes: a grid of boards with a hook in each.
    let [back, foot, high] = [-1.75, 1.15, 1.9];
    b.on(look::boards(), [112, 84, 66], |part| {
        field(
            part,
            WAY,
            [0.4, long - 0.4],
            [foot, foot + high],
            back,
            false,
        );
        part.block(
            [long / 2.0, foot / 2.0, back - 0.02],
            [long / 2.0 - 0.4, foot / 2.0, 0.24],
            0.01,
        );
    });
    b.on(look::boards(), [158, 122, 96], |part| {
        for x in places(0.4, long - 0.4, 12) {
            part.block(
                [x, foot + high / 2.0, back + 0.1],
                [0.012, high / 2.0, 0.12],
                0.0,
            );
        }
        for y in places(foot, foot + high, 7) {
            part.block(
                [long / 2.0, y, back + 0.1],
                [long / 2.0 - 0.4, 0.012, 0.12],
                0.0,
            );
        }
    });
    for x in places(0.4, long - 0.4, 12).take(12) {
        for y in places(foot, foot + high, 7).take(7) {
            let what = b.dice.roll();
            if what < 0.35 {
                b.on(look::steel(), [214, 176, 110], |part| {
                    part.tube(
                        &[
                            ([x + 0.2, y + 0.2, back + 0.04], 0.008),
                            ([x + 0.2, y + 0.12, back + 0.05], 0.008),
                        ],
                        4,
                    );
                    part.block([x + 0.2, y + 0.09, back + 0.05], [0.025, 0.035, 0.006], 0.0);
                });
            } else if what < 0.5 {
                let tint = grey(b.dice.from(0.7, 0.95));
                b.on(look::cloth(), tint, |part| {
                    part.block([x + 0.2, y + 0.06, back + 0.12], [0.07, 0.045, 0.08], 0.0);
                });
            }
        }
    }
    // A bell and a lamp with a shade of enamel.
    b.on(look::steel(), WHITE, |part| {
        drum(
            part,
            [long * 0.55, 1.11, 0.25],
            &[[0.05, 0.0], [0.045, 0.03], [0.012, 0.045], [0.0, 0.055]],
            10,
        );
        part.tube(
            &[
                ([1.1, 1.11, 0.1], 0.07),
                ([1.1, 1.13, 0.1], 0.012),
                ([1.1, 1.42, 0.1], 0.012),
                ([1.2, 1.5, 0.16], 0.012),
            ],
            7,
        );
    });
    b.on(look::enamel(name.state), look::GREEN, |part| {
        drum(
            part,
            [1.22, 1.44, 0.18],
            &[[0.13, 0.0], [0.05, 0.1], [0.0, 0.11]],
            12,
        );
    });
    flat(
        &mut b,
        &text("HOTEL PERIHELION", 0.34, 0.26),
        &north([long / 2.0, foot + high + 0.32, back]),
        [0.055, 0.05],
        (look::enamel(Worn), [190, 148, 88]),
    );
    let stops = vec![
        solid([0.0, 0.0, -0.5], [long, 1.1, 0.5]),
        solid([0.4, 0.0, back - 0.3], [long - 0.4, 2.0, back + 0.25]),
    ];
    b.into_piece(Piece {
        solid: stops,
        ..Piece::new(name)
    })
}

/// Two lifts in a front of bronze. One stands open, and there is no cabin in it.
fn lifts(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    for n in 0..2 {
        let x = count(n) * 2.2;
        let open = if n == 1 { 0.42 } else { 0.0 };
        b.on(look::enamel(name.state), [22, 20, 20], |part| {
            field(
                part,
                Way::Straight,
                [x + 0.3, x + 1.7],
                [0.0, 2.3],
                0.0,
                true,
            );
        });
        b.on(look::stone(), WHITE, |part| {
            for u in [[x + 0.08, x + 0.3], [x + 1.7, x + 1.92]] {
                part.block(
                    [f32::midpoint(u[0], u[1]), 1.2, 0.05],
                    [0.11, 1.2, 0.09],
                    0.02,
                );
            }
            part.block([x + 1.0, 2.42, 0.06], [1.0, 0.13, 0.11], 0.02);
            // Three steps over it, and the hand that said where the cabin was.
            part.block([x + 1.0, 2.68, 0.05], [0.62, 0.13, 0.07], 0.02);
            part.block([x + 1.0, 2.92, 0.05], [0.34, 0.11, 0.07], 0.02);
        });
        b.on(look::enamel(name.state), look::BRONZE, |part| {
            for (side, at) in [
                (-1.0, x + 0.65 - open * 0.75),
                (1.0, x + 1.35 + open * 0.75),
            ] {
                let half = 0.35 - open * 0.36;
                part.block([at, 1.15, 0.05], [half, 1.15, 0.025], 0.01);
                // Rays that rise from the middle, on both leaves.
                for (lean, top) in [(0.05, 2.1), (0.15, 1.8), (0.25, 1.4), (0.31, 0.9)] {
                    let foot = [at - side * half * 0.86, 0.12, 0.085];
                    part.tube(
                        &[
                            (foot, 0.012),
                            ([foot[0] + side * lean * half * 5.0, top, 0.085], 0.012),
                        ],
                        4,
                    );
                }
            }
            part.tube(
                &[
                    ([x + 1.0, 2.62, 0.13], 0.012),
                    ([x + 1.12, 2.8, 0.13], 0.006),
                ],
                4,
            );
        });
    }
    b.dirt_of_the_open();
    b.into_piece(Piece::new(name))
}

/// Stairs along a wall: they rise to the north and end at a dark door. The rail ends below in a curl.
fn stairs(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let steps = 14;
    let [wide, up, on] = [1.9, 0.17, 0.30];
    b.on(look::stone(), [222, 214, 204], |part| {
        for n in 0..steps {
            let [y, z] = [count(n) * up, -count(n) * on];
            part.block(
                [wide / 2.0, y / 2.0 + up / 2.0, z - on / 2.0],
                [wide / 2.0, f32::midpoint(y, up), on / 2.0 + 0.012],
                0.01,
            );
        }
        let [top, far] = [count(steps) * up, -count(steps) * on];
        part.block(
            [wide / 2.0, top / 2.0, far - 0.8],
            [wide / 2.0, top / 2.0, 0.8],
            0.0,
        );
    });
    // The carpet that was once red.
    b.on(look::cloth(), [150, 62, 52], |part| {
        for n in 0..steps {
            if n == 4 || n == 9 {
                continue;
            }
            let [y, z] = [count(n) * up, -count(n) * on];
            face(
                part,
                &[
                    [0.4, y, z + 0.006],
                    [1.5, y, z + 0.006],
                    [1.5, y + up + 0.006, z + 0.006],
                    [0.4, y + up + 0.006, z + 0.006],
                ],
                [0.0, 0.0, 1.0],
            );
            face(
                part,
                &[
                    [0.4, y + up + 0.006, z],
                    [1.5, y + up + 0.006, z],
                    [1.5, y + up + 0.006, z - on],
                    [0.4, y + up + 0.006, z - on],
                ],
                [0.0, 1.0, 0.0],
            );
        }
    });
    b.on(look::enamel(name.state), look::BRONZE, |part| {
        let at = |n: f32| [0.06, n * up + up, -n * on - on / 2.0];
        let rail: Vec<(Point, f32)> = [[0.35, 0.62, 0.55], [0.12, 0.86, 0.62], [0.02, 1.02, 0.35]]
            .into_iter()
            .chain([at(0.0), at(count(steps - 1))].map(|p| [p[0], p[1] + 0.92, p[2]]))
            .map(|p| (p, 0.03))
            .collect();
        part.tube(&rail, 7);
        for n in 0..steps {
            let foot = at(count(n));
            part.tube(
                &[(foot, 0.012), ([foot[0], foot[1] + 0.9, foot[2]], 0.012)],
                5,
            );
        }
    });
    let [top, far] = [count(steps) * up, -count(steps) * on - 1.58];
    b.on(look::enamel(name.state), [24, 22, 21], |part| {
        face(
            part,
            &[
                [0.4, top, far],
                [1.5, top, far],
                [1.5, top + 1.95, far],
                [0.4, top + 1.95, far],
            ],
            [0.0, 0.0, 1.0],
        );
    });
    b.dirt_of_the_open();
    let stops = (0..steps)
        .map(|n| {
            solid(
                [0.0, 0.0, -count(n + 1) * on],
                [wide, count(n + 1) * up, -count(n) * on],
            )
        })
        .collect();
    b.into_piece(Piece {
        solid: stops,
        ..Piece::new(name)
    })
}

/// Three hoops of bulbs one below the other. A chain gave way, so they hang aslant.
fn chandelier(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let colour = look::WARM;
    let lean = [0.10, 0.05];
    for (radius, y) in [(1.35, -0.9), (0.95, -1.35), (0.5, -1.75)] {
        b.on(look::enamel(name.state), look::BRONZE, |part| {
            hoop(part, [0.0, y, 0.0], radius, 0.045, lean, 6);
            for n in 0..3 {
                let [s, c] = sine_and_cosine(count(n) / 3.0 * TAU);
                let [x, z] = [c * radius, s * radius];
                part.tube(
                    &[
                        ([0.0, -0.1, 0.0], 0.01),
                        ([x, y + x * lean[0] + z * lean[1], z], 0.01),
                    ],
                    4,
                );
            }
        });
        for n in 0..12 {
            let [s, c] = sine_and_cosine((count(n) + 0.5) / 12.0 * TAU);
            let [x, z] = [c * radius, s * radius];
            let at = [x, y + x * lean[0] + z * lean[1] - 0.03, z];
            let burns = b.dice.chance(0.45);
            let of = if burns {
                (look::glow(colour), WHITE)
            } else {
                (look::enamel(name.state), [120, 112, 102])
            };
            b.on(of.0, of.1, |part| {
                part.tube(
                    &[
                        (at, 0.02),
                        ([x, at[1] - 0.05, z], 0.038),
                        ([x, at[1] - 0.09, z], 0.0),
                    ],
                    6,
                );
            });
        }
    }
    b.on(look::enamel(name.state), look::BRONZE, |part| {
        drum(
            part,
            [0.0, -0.14, 0.0],
            &[[0.0, 0.0], [0.2, 0.02], [0.26, 0.14]],
            12,
        );
    });
    b.into_piece(Piece {
        kind: lamp(name.state, colour, 15.0),
        ..Piece::new(name)
    })
}

/// A lamp on a wall: a fan of glass between bars of bronze. The wall is at Z 0 and behind it.
fn sconce(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let burns = matches!(name.state, Kept | Worn);
    let glass = if burns {
        (look::glow(look::WARM), WHITE)
    } else {
        (look::enamel(name.state), [126, 118, 106])
    };
    let at = |n: usize, y: f32, out: f32| -> Point {
        let [s, c] = sine_and_cosine(count(n) / 6.0 * PI);
        [c * out, y, s * out * 0.7]
    };
    for n in 0..6 {
        b.on(glass.0, glass.1, |part| {
            face(
                part,
                &[
                    at(n, 0.0, 0.07),
                    at(n + 1, 0.0, 0.07),
                    at(n + 1, 0.42, 0.21),
                    at(n, 0.42, 0.21),
                ],
                at(n, 0.0, 1.0),
            );
        });
    }
    b.on(look::enamel(name.state), look::BRONZE, |part| {
        for n in 0..=6 {
            part.tube(
                &[(at(n, -0.04, 0.075), 0.012), (at(n, 0.5, 0.235), 0.009)],
                5,
            );
        }
        drum(
            part,
            [0.0, -0.05, 0.02],
            &[[0.0, -0.16], [0.05, -0.06], [0.1, 0.0], [0.09, 0.06]],
            10,
        );
    });
    b.into_piece(Piece {
        kind: lamp(name.state, look::WARM, 7.0),
        ..Piece::new(name)
    })
}

/// The day in the street, as somebody in the room sees it through the panes: 6 modules of light with the houses over there.
fn daylight(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let colour = [226, 214, 190];
    b.on(look::glow(colour), WHITE, |part| {
        for pair in places(0.0, 6.0 * MODULE, 6).collect::<Vec<_>>().windows(2) {
            for y in [[0.0, 0.5], [0.5, 1.6], [1.6, 3.2], [3.2, HIGH]] {
                field(part, WAY, [pair[0], pair[1]], y, 0.9, false);
            }
        }
    });
    b.shade_all(|at| {
        if at[1] < 0.6 {
            0.34
        } else {
            (0.42 + 0.16 * (at[1] - 0.6)).min(0.8)
        }
    });
    let kind = lamp(Kept, colour, 11.0);
    b.into_piece(Piece {
        kind,
        ..Piece::new(name)
    })
}

/// Shelves back to back, 3 modules long, with what is left on them.
fn shelves(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let long = 3.0 * MODULE;
    let paint = (look::enamel(name.state), look::CREAM);
    b.on(paint.0, paint.1, |part| {
        part.block([long / 2.0, 0.09, 0.0], [long / 2.0, 0.09, 0.42], 0.01);
        part.block([long / 2.0, 0.9, 0.0], [long / 2.0, 0.82, 0.02], 0.0);
        for x in [0.02, long - 0.02] {
            part.block([x, 0.9, 0.0], [0.02, 0.86, 0.40], 0.01);
        }
    });
    for side in [-1.0, 1.0] {
        for y in [0.2, 0.62, 1.04, 1.42] {
            let fell = b.gone([0.0, 0.08, 0.3, 0.6]);
            let drop = if fell { 0.22 } else { 0.0 };
            b.on(paint.0, paint.1, |part| {
                let four = [
                    [0.04, y, side * 0.03],
                    [long - 0.04, y - drop, side * 0.03],
                    [long - 0.04, y - drop, side * 0.39],
                    [0.04, y, side * 0.39],
                ];
                face(part, &four, [0.0, 1.0, 0.0]);
                face(
                    part,
                    &four.map(|[x, y, z]| [x, y - 0.03, z]),
                    [0.0, -1.0, 0.0],
                );
                face(
                    part,
                    &[
                        four[3],
                        four[2],
                        [four[2][0], four[2][1] - 0.05, four[2][2]],
                        [four[3][0], four[3][1] - 0.05, four[3][2]],
                    ],
                    [0.0, 0.0, side],
                );
            });
            // Few tins and boxes are left, mostly at the back.
            let mut x = 0.12;
            while x < long - 0.15 {
                x += b.dice.from(0.08, 0.7);
                let [z, what] = [side * b.dice.from(0.09, 0.30), b.dice.roll()];
                let foot = y - drop * x / long;
                let tint: Tint = [
                    [176, 70, 52],
                    [92, 128, 110],
                    [206, 166, 88],
                    [120, 132, 150],
                    [190, 180, 160],
                ][b.dice.below(5)];
                if x > long - 0.12 {
                    break;
                }
                b.on(look::enamel(Broken), tint, |part| {
                    if what < 0.6 {
                        part.tube(
                            &[
                                ([x, foot, z], 0.045),
                                ([x, foot + 0.12, z], 0.045),
                                ([x, foot + 0.12, z], 0.0),
                            ],
                            8,
                        );
                    } else {
                        part.block([x, foot + 0.11, z], [0.075, 0.11, 0.035], 0.004);
                    }
                });
            }
        }
    }
    b.dirt_of_the_open();
    let stops = vec![solid([0.0, 0.0, -0.42], [long, 1.75, 0.42])];
    b.into_piece(Piece {
        solid: stops,
        ..Piece::new(name)
    })
}

/// The counter with its till, scales and a glass front.
fn counter(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let long = 3.0 * MODULE;
    b.on(look::enamel(name.state), look::GREEN, |part| {
        part.block([long / 2.0, 0.45, 0.0], [long / 2.0, 0.45, 0.36], 0.02);
    });
    b.on(look::steel(), WHITE, |part| {
        for y in [0.2, 0.32, 0.44] {
            slab(
                part,
                WAY,
                [0.05, long - 0.05],
                [y, y + 0.03],
                [-0.385, -0.35],
            );
        }
        fine(
            part,
            WAY,
            [-0.04, long + 0.04],
            [0.9, 0.95],
            [-0.42, 0.40],
            0.012,
        );
    });
    // The till: round shoulders, a window for the price, and its drawer out and empty.
    b.on(look::enamel(Worn), look::RED, |part| {
        let line = straight(0.8, 1.3, 0.0, 1);
        band(
            part,
            &GROUND,
            &line,
            &[
                [0.22, 0.95],
                [0.22, 1.06],
                [0.02, 1.16],
                [-0.04, 1.36],
                [-0.12, 1.42],
                [-0.24, 1.36],
                [-0.24, 0.95],
            ],
        );
        for x in [0.8, 1.3] {
            let side = if x < 1.0 { -1.0 } else { 1.0 };
            face(
                part,
                &[
                    [x, 0.95, -0.22],
                    [x, 1.06, -0.22],
                    [x, 1.16, -0.02],
                    [x, 1.36, 0.04],
                    [x, 1.42, 0.12],
                    [x, 1.36, 0.24],
                    [x, 0.95, 0.24],
                ],
                [side, 0.0, 0.0],
            );
        }
        part.block([1.05, 1.0, 0.34], [0.22, 0.04, 0.14], 0.01);
    });
    b.on(look::enamel(Worn), look::CREAM, |part| {
        for n in 0..5 {
            for m in 0..3 {
                let t = 0.25 + 0.25 * count(m);
                part.tube(
                    &[
                        (
                            [0.87 + 0.09 * count(n), 1.06 + 0.1 * t, -0.22 + 0.2 * t],
                            0.014,
                        ),
                        (
                            [0.87 + 0.09 * count(n), 1.09 + 0.1 * t, -0.24 + 0.2 * t],
                            0.016,
                        ),
                    ],
                    6,
                );
            }
        }
    });
    b.on(look::steel(), WHITE, |part| {
        drum(
            part,
            [2.6, 0.95, 0.0],
            &[
                [0.16, 0.0],
                [0.14, 0.08],
                [0.05, 0.12],
                [0.04, 0.24],
                [0.17, 0.26],
                [0.2, 0.31],
            ],
            14,
        );
    });
    b.dirt_of_the_open();
    let stops = vec![solid([0.0, 0.0, -0.4], [long, 0.95, 0.4])];
    b.into_piece(Piece {
        solid: stops,
        ..Piece::new(name)
    })
}

/// The shell of the grocery. Its front is panes between thin posts, and the shelves go to the ceiling on the other sides.
fn grocery(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let [x, z] = GROCERY.map(|n| n * MODULE);
    shell(&mut b, GROCERY, [192, 204, 178], [206, 200, 180], 8);
    trays(
        &mut b,
        &text("GROCERY", 0.55, 0.3),
        &north([x / 2.0, 3.1, 0.05]),
        [0.12, 0.07],
        look::GREEN,
        look::ROSE,
    );
    // Shelves of boards along the north and the east.
    b.on(look::boards(), [138, 112, 92], |part| {
        for y in [0.3, 0.85, 1.4, 1.95, 2.5] {
            part.block([x / 2.0, y, 0.24], [x / 2.0 - 0.1, 0.016, 0.2], 0.0);
        }
        for at in places(0.1, x - 0.1, 7) {
            part.block([at, 1.3, 0.24], [0.02, 1.3, 0.2], 0.0);
        }
    });
    for y in [0.316, 0.866, 1.416, 1.966] {
        for at in places(0.4, x - 0.4, 34) {
            if b.dice.chance(0.62) {
                continue;
            }
            let [size, high] = [b.dice.from(0.05, 0.13), b.dice.from(0.1, 0.36)];
            let tint: Tint = [
                [170, 74, 56],
                [96, 126, 112],
                [200, 164, 92],
                [126, 134, 146],
                [186, 176, 156],
            ][b.dice.below(5)];
            b.on(look::enamel(Broken), tint, |part| {
                part.block([at, y + high / 2.0, 0.22], [size, high / 2.0, 0.09], 0.006);
            });
        }
    }
    let stops = vec![
        solid([-0.2, 0.0, -0.2], [x + 0.2, HIGH, 0.44]),
        solid([-0.2, 0.0, 0.0], [0.03, HIGH, z]),
        solid([x - 0.03, 0.0, 0.0], [x + 0.2, HIGH, z]),
        solid([-0.2, -0.3, -0.2], [x + 0.2, 0.0, z + 1.0]),
    ];
    b.into_piece(Piece {
        solid: stops,
        ..Piece::new(name)
    })
}

/// Puts the lobby behind the door that was put last.
pub(super) fn the_lobby(p: &mut Plan) {
    let [w, d] = LOBBY.map(|n| n * MODULE);
    let six = 6.0 * MODULE;
    p.room("hotel", |p| {
        p.add(
            "leaves_teal",
            Worn,
            Frame::at(six + 2.0 * MODULE + 0.51, 0.0, d + 0.36),
            |name| ground::leaves(name, look::TEAL),
        );
        p.add("lobby", Broken, Frame::default(), lobby);
        for n in 0..3 {
            let middle_is = if n == 1 { Middle::Way } else { Middle::Panes };
            let what = if n == 1 {
                "portal_6_teal_door_within"
            } else {
                "portal_6_teal_within"
            };
            let at = Frame::at(six * count(n), 0.0, d);
            p.add(what, Worn, at, move |name| {
                ground::grand(name, middle_is, look::TEAL, false)
            });
            p.add("daylight_6", Kept, at, daylight);
        }
        p.add(
            "lobby_desk",
            Worn,
            Frame::at(0.6, 0.0, 6.6 * MODULE).yaw(FRAC_PI_2),
            desk,
        );
        p.add(
            "lobby_lifts",
            Broken,
            Frame::at(6.6 * MODULE, 0.0, 0.04),
            lifts,
        );
        p.add("lobby_stairs", Broken, Frame::at(w - 2.0, 0.0, 6.2), stairs);
        p.add(
            "lobby_chandelier",
            Worn,
            Frame::at(w / 2.0, HIGH, 6.2 * MODULE),
            chandelier,
        );
        for (at, yaw, state) in [
            ([4.4, 0.03], 0.0, Worn),
            ([14.6, 0.03], 0.0, Broken),
            ([0.03, 13.4], FRAC_PI_2, Broken),
            ([w - 0.03, 9.4], -FRAC_PI_2, Worn),
        ] {
            p.add(
                "sconce",
                state,
                Frame::at(at[0], 2.3, at[1]).yaw(yaw),
                sconce,
            );
        }
        for (piece, state, [x, z], yaw) in [
            ("sofa", Worn, [8.0, 11.4], 0.25),
            ("armchair", Broken, [5.6, 10.0], -1.3),
            ("armchair", Worn, [11.6, 12.9], 0.5),
            ("table", Broken, [8.3, 9.9], 0.1),
            ("rug", Worn, [8.4, 10.6], 0.1),
            ("sofa", Broken, [17.6, 11.6], 2.0),
            ("suitcase", Broken, [4.6, 7.4], 0.8),
            ("suitcase", Worn, [5.2, 6.8], 2.1),
            ("lamp_floor", Broken, [6.2, 13.4], 0.0),
            ("heap_house", Broken, [15.4, 8.6], 0.7),
            ("heap_boards", Ruined, [12.4, 5.4], 1.0),
            ("books", Broken, [8.4, 12.6], 0.4),
        ] {
            p.other("things", piece, state, Frame::at(x, 0.0, z).yaw(yaw));
        }
    });
}

/// Puts the grocery behind the door that was put last.
pub(super) fn the_grocery(p: &mut Plan) {
    let [w, d] = GROCERY.map(|n| n * MODULE);
    let six = 6.0 * MODULE;
    p.room("grocery", |p| {
        p.add(
            "leaves_green",
            Worn,
            Frame::at(2.0 * MODULE + 0.51, 0.0, d + 0.36),
            |name| ground::leaves(name, look::GREEN),
        );
        p.add("grocery", Broken, Frame::default(), grocery);
        for n in 0..2 {
            let middle_is = if n == 0 { Middle::Way } else { Middle::Panes };
            let what = if n == 0 {
                "portal_6_green_door_within"
            } else {
                "portal_6_green_within"
            };
            let at = Frame::at(six * count(n), 0.0, d);
            p.add(what, Worn, at, move |name| {
                ground::grand(name, middle_is, look::GREEN, false)
            });
            p.add("daylight_6", Kept, at, daylight);
        }
        p.add("shelves_3", Worn, Frame::at(3.2, 0.0, 5.2), shelves);
        p.add(
            "shelves_3",
            Broken,
            Frame::at(7.4, 0.0, 5.5).yaw(0.06),
            shelves,
        );
        p.add("shelves_3", Broken, Frame::at(3.0, 0.0, 8.0), shelves);
        p.add("shelves_3", Worn, Frame::at(7.2, 0.0, 7.9), shelves);
        p.add("counter_3", Worn, Frame::at(8.6, 0.0, 11.6), counter);
        for (x, z) in [(4.4, 4.0), (9.6, 9.4)] {
            let state = if x < 5.0 { Worn } else { Broken };
            p.other(
                "poles",
                if x < 5.0 {
                    "lamp_canopy_flickers"
                } else {
                    "lamp_canopy_dead"
                },
                state,
                Frame::at(x, HIGH, z),
            );
        }
        for (piece, state, [x, z], yaw) in [
            ("fridge", Broken, [w - 0.5, 4.2], -FRAC_PI_2),
            ("fridge", Worn, [w - 0.5, 5.3], -FRAC_PI_2),
            ("heap_boards", Broken, [2.0, 11.0], 0.7),
            ("shelves", Broken, [0.4, 5.0], FRAC_PI_2),
            ("shelves", Worn, [0.4, 7.2], FRAC_PI_2),
            ("litter_1", Worn, [6.4, 10.2], 0.4),
            ("litter_2", Worn, [5.8, 3.0], 1.4),
        ] {
            p.other("things", piece, state, Frame::at(x, 0.0, z).yaw(yaw));
        }
    });
}
