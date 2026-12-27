// SPDX-License-Identifier: GPL-3.0-only

//! Before the filling station: a canopy that rises towards the road on two slim posts, an island with its pumps, an air post
//! and a rack of oil in bottles.

use std::f32::consts::{FRAC_PI_2, PI};

use super::dirt::{chips_above, rust_below};
use super::form::{
    Build, Flat, GROUND, OUT, Plane, Point, Step, UP, WHITE, band, bar, beam, bend, between, boxed,
    count, crate_of, face, fill, grid, joined, lengths, places, plus, quad, ribs, solid, unit,
};
use super::letters::{Stroke, plate, ring, text};
use super::look;
use super::panes::shade;
use super::room::lathe;
use super::station::TOP;
use super::tubes::{lamp, owl, owl_lines, sheet, trays};
use crate::kit::{Frame, Kind, MODULE, Name, Part, Piece, Socket, Solid, State, sine_and_cosine};

/// How wide the canopy is, and how far it reaches from the building to the road.
pub(super) const WIDE: f32 = 7.0 * MODULE;
pub(super) const LONG: f32 = 9.0 * MODULE;
/// Its lower side, 11 feet and a half above the ground. A choice: no page gave it.
pub(super) const UNDER: f32 = 3.5;
/// How high the edge is at the building and at the road.
const EDGE: Flat = [0.34, 0.62];
const ROUND: f32 = 0.9;
/// The island is 4 feet wide and 6 inches high, as a kerb is.
pub(super) const ISLAND: [f32; 3] = [MODULE, 0.152, 6.0 * MODULE];

fn piece(name: &str, state: State) -> Piece {
    Piece::new(Name::new("roadstop", name, state))
}

/// The line round the three free sides, from the building along the west, the road and back along the east.
fn edge(bends: usize, straights: usize) -> Vec<Step> {
    let to = |at: Flat, out: Flat| Step { at, out, long: 0.0 };
    let far = ROUND - LONG;
    let sides = places(0.0, far, straights);
    let front = places(ROUND, WIDE - ROUND, straights);
    let back = places(far, 0.0, straights);
    joined(&[
        sides.map(|z| to([0.0, z], [-1.0, 0.0])).collect(),
        bend([ROUND, far], ROUND, [PI, 1.5 * PI], bends).split_off(1),
        front.skip(1).map(|x| to([x, -LONG], [0.0, -1.0])).collect(),
        bend([WIDE - ROUND, far], ROUND, [1.5 * PI, 2.0 * PI], bends).split_off(1),
        back.skip(1).map(|z| to([WIDE, z], [1.0, 0.0])).collect(),
    ])
}

/// Lifts the upper edge towards the road.
fn rise(b: &mut Build) {
    let sag = b.by([0.0, 0.02, 0.09, 0.3]);
    b.bend(|[x, y, z]| {
        let part = (-z / LONG).clamp(0.0, 1.0);
        let lift = ((y - UNDER) / EDGE[0]).clamp(0.0, 1.0) * (EDGE[1] - EDGE[0]) * part;
        // The corner that no post holds comes down.
        let loose = (x / WIDE) * (x / WIDE) * part * part;
        [
            0.0,
            if y > UNDER - 0.3 {
                lift - sag * loose
            } else {
                0.0
            },
            0.0,
        ]
    });
}

/// The roof inside the edge, so high up. It is round where the edge is.
fn roof(line: &[Step], y: f32) -> Vec<Point> {
    let inside = |step: &Step| {
        [
            step.at[0] - 0.05 * step.out[0],
            y,
            step.at[1] - 0.05 * step.out[1],
        ]
    };
    line.iter().map(inside).collect()
}

/// The canopy: an edge of enamel with a green band, a lower side of panels with joints, and a roof of tar.
fn canopy(state: State) -> Piece {
    let name = "station_canopy";
    let mut b = Build::new(name, state);
    let line = edge(6, 6);
    let y = |up: f32| UNDER + up;
    for some in lengths(&line, 2) {
        let light = b.dice.from(0.88, 1.0);
        if b.gone([0.0, 0.0, 0.14, 0.4]) {
            b.on(look::timber(State::Broken), [120, 108, 96], |part| {
                band(part, &GROUND, some, &[[-0.05, y(0.0)], [-0.05, y(0.34)]]);
            });
        } else {
            b.patch(look::enamel(state), shade(light), |part| {
                band(part, &GROUND, some, &[[0.0, y(0.03)], [0.0, y(0.11)]]);
                band(part, &GROUND, some, &[[0.0, y(0.2)], [0.0, y(0.32)]]);
            });
            b.patch(look::green(state), shade(light), |part| {
                band(
                    part,
                    &GROUND,
                    some,
                    &[
                        [0.0, y(0.11)],
                        [0.014, y(0.115)],
                        [0.014, y(0.195)],
                        [0.0, y(0.2)],
                    ],
                );
            });
            let step = some[0];
            let at = |up: f32| {
                [
                    step.at[0] + step.out[0] * 0.001,
                    y(up),
                    step.at[1] + step.out[1] * 0.001,
                ]
            };
            b.on(look::steel(state), WHITE, |part| {
                bar(
                    part,
                    &boxed(0.03, 0.01, 0.003),
                    at(0.03),
                    at(0.32),
                    [step.out[0], 0.0, step.out[1]],
                );
            });
        }
        b.patch(look::steel(state), WHITE, |part| {
            band(
                part,
                &GROUND,
                some,
                &[
                    [-0.12, y(0.0)],
                    [0.012, y(0.0)],
                    [0.024, y(0.014)],
                    [0.012, y(0.03)],
                    [0.0, y(0.032)],
                ],
            );
            band(
                part,
                &GROUND,
                some,
                &[
                    [0.0, y(0.316)],
                    [0.018, y(0.32)],
                    [0.022, y(0.335)],
                    [0.0, y(0.348)],
                    [-0.1, y(0.35)],
                ],
            );
        });
    }
    rust_below(&mut b, &line, 0.016, y(0.32), 0.26);
    under(&mut b);
    b.on(look::tar(State::Worn), [214, 206, 194], |part| {
        fill(part, &roof(&line, y(0.26)), UP);
    });
    // The ledger on the wall of the building.
    b.on(look::green(state), WHITE, |part| {
        crate_of(part, [0.0, y(-0.06), -0.08], [WIDE, y(0.0), 0.0], 0.006);
    });
    b.weather(|at, faces| {
        let light = 1.0 - 0.16 * super::form::cloud(at, 1.1, 8);
        if faces[1] < -0.5 {
            [light * 0.92, light * 0.9, light * 0.86]
        } else {
            [light; 3]
        }
    });
    rise(&mut b);
    let mut far = Build::new("far", state);
    let line = edge(1, 1);
    far.on(look::enamel(state), WHITE, |part| {
        band(part, &GROUND, &line, &[[0.0, y(0.0)], [0.0, y(0.34)]]);
    });
    far.on(look::enamel(state), [150, 146, 136], |part| {
        fill(part, &roof(&line, y(0.0)), [0.0, -1.0, 0.0]);
    });
    far.on(look::tar(State::Worn), WHITE, |part| {
        fill(part, &roof(&line, y(0.3)), UP);
    });
    rise(&mut far);
    let lamps = LAMPS.map(|[x, z]| Socket {
        name: "lamp",
        at: Frame::at(x, UNDER, z),
    });
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: vec![Solid::Box {
            centre: [WIDE / 2.0, UNDER + 0.17, -LONG / 2.0],
            half: [WIDE / 2.0, 0.17, LONG / 2.0],
            yaw: 0.0,
        }],
        sockets: lamps.to_vec(),
        ..piece(name, state)
    })
}

/// Where lamps belong below it.
pub(super) const LAMPS: [Flat; 4] = [
    [1.6 * MODULE, -2.4 * MODULE],
    [5.4 * MODULE, -2.4 * MODULE],
    [1.6 * MODULE, -6.6 * MODULE],
    [5.4 * MODULE, -6.6 * MODULE],
];

/// The lower side: panels of 4 by 4 feet with joints. Where one has come down one sees the beams, and one hangs by an edge.
fn under(b: &mut Build) {
    let [columns, rows] = [7_usize, 9_usize];
    b.on(look::enamel(b.state), look::BLACK, |part| {
        fill(part, &roof(&edge(6, 1), UNDER + 0.24), [0.0, -1.0, 0.0]);
    });
    b.on(look::rust(), [190, 180, 170], |part| {
        for x in [1.75, 3.5, 5.25] {
            let x = x * MODULE;
            bar(
                part,
                &beam(0.1, 0.16, 0.01),
                [x, UNDER + 0.12, -0.05],
                [x, UNDER + 0.12, 0.1 - LONG],
                UP,
            );
        }
    });
    for column in 0..columns {
        for row in 0..rows {
            let [left, right] =
                [column, column + 1].map(|n| (count(n) * MODULE).clamp(0.03, WIDE - 0.03));
            let [near, far] =
                [row, row + 1].map(|n| (-count(n) * MODULE).clamp(0.03 - LONG, -0.03));
            let corner = row + 1 == rows && (column == 0 || column + 1 == columns);
            let gap = 0.004;
            if !corner && b.gone([0.0, 0.015, 0.14, 0.36]) {
                if b.dice.chance(0.4) {
                    let hang = b.dice.from(0.5, 1.4);
                    let light = b.dice.from(0.8, 0.95);
                    b.put([left, UNDER + 0.005, near], [0.0, 0.0, -hang], |b| {
                        b.patch(look::enamel(b.state), shade(light), |part| {
                            crate_of(
                                part,
                                [0.0, -0.004, far - near],
                                [right - left, 0.004, 0.0],
                                0.0,
                            );
                        });
                    });
                }
                continue;
            }
            let light = b.dice.from(0.86, 1.0);
            let drop = b.by([0.0, 0.002, 0.008, 0.02]) * b.dice.roll();
            // The panels at the corners follow the round edge.
            let corners: Vec<Flat> = if corner {
                let west = column == 0;
                let turn = if west {
                    [PI, 1.5 * PI]
                } else {
                    [2.0 * PI, 1.5 * PI]
                };
                let middle = [if west { ROUND } else { WIDE - ROUND }, ROUND - LONG];
                let round = bend(middle, ROUND - 0.03, turn, 5);
                let [outer, inner] = if west { [left, right] } else { [right, left] };
                let mut all = vec![[inner, far], [inner, near], [outer, near]];
                all.extend(round.iter().map(|step| step.at));
                all
            } else {
                vec![
                    [left + gap, near - gap],
                    [right - gap, near - gap],
                    [right - gap, far + gap],
                    [left + gap, far + gap],
                ]
            };
            b.patch(look::enamel(b.state), shade(light), |part| {
                let flat: Vec<Point> = corners
                    .iter()
                    .map(|[x, z]| [*x, UNDER - drop, *z])
                    .collect();
                fill(part, &flat, [0.0, -1.0, 0.0]);
            });
            let ceiling = Plane {
                from: [0.0, UNDER - drop, 0.0],
                right: [1.0, 0.0, 0.0],
                on: [0.0, 0.0, 1.0],
                up: [0.0, -1.0, 0.0],
            };
            if !corner {
                chips_above(b, &ceiling, [left, right], [far, near]);
            }
        }
    }
}

/// A slim post of pipe with a foot of steel and rings of green, up to the canopy.
fn post(state: State) -> Piece {
    let name = "station_post";
    let mut b = Build::new(name, state);
    let high = UNDER - ISLAND[1] + 0.02;
    b.patch(look::enamel(state), WHITE, |part| {
        lathe(
            part,
            [0.0; 3],
            &[[0.03, 0.057], [0.8, 0.057], [1.6, 0.057], [high, 0.057]],
            14,
        );
    });
    b.patch(look::green(state), WHITE, |part| {
        for y in [1.1, 1.25, 1.4] {
            lathe(
                part,
                [0.0, y, 0.0],
                &[[0.0, 0.058], [0.0, 0.0625], [0.07, 0.0625], [0.07, 0.058]],
                14,
            );
        }
    });
    // It rusts at its foot, where water stands.
    b.on(look::rust(), WHITE, |part| {
        lathe(
            part,
            [0.0; 3],
            &[[0.018, 0.0585], [0.07, 0.0585], [0.085, 0.057]],
            14,
        );
    });
    b.on(look::zinc(state), [190, 178, 164], |part| {
        crate_of(part, [-0.15, 0.0, -0.15], [0.15, 0.018, 0.15], 0.004);
        crate_of(part, [-0.13, high - 0.03, -0.13], [0.13, high, 0.13], 0.004);
        for (x, z) in [(-0.11, -0.11), (0.11, -0.11), (-0.11, 0.11), (0.11, 0.11)] {
            lathe(
                part,
                [x, 0.018, z],
                &[[0.0, 0.015], [0.014, 0.015], [0.014, 0.008], [0.032, 0.008]],
                6,
            );
        }
    });
    b.dirt_of_the_open();
    b.into_piece(Piece {
        solid: vec![solid([-0.07, 0.0, -0.07], [0.07, high, 0.07])],
        ..piece(name, state)
    })
}

/// The island: concrete with round ends and an iron round its edge, and a bent pipe before each end.
fn island(state: State) -> Piece {
    let name = "station_island";
    let mut b = Build::new(name, state);
    let [wide, high, long] = ISLAND;
    let round = wide / 2.0;
    let to = |at: Flat, out: Flat| Step { at, out, long: 0.0 };
    let line = joined(&[
        bend([round, round], round, [PI, 2.0 * PI], 10),
        places(round, long - round, 6)
            .skip(1)
            .map(|z| to([wide, z], [1.0, 0.0]))
            .collect(),
        bend([round, long - round], round, [0.0, PI], 10).split_off(1),
        places(long - round, round, 6)
            .skip(1)
            .map(|z| to([0.0, z], [-1.0, 0.0]))
            .collect(),
    ]);
    b.on(look::concrete(state), WHITE, |part| {
        band(
            part,
            &GROUND,
            &line,
            &[[0.0, -0.05], [0.0, 0.04], [-0.004, high - 0.05]],
        );
        let edge: Vec<Point> = line
            .iter()
            .skip(1)
            .map(|step| {
                [
                    step.at[0] - step.out[0] * 0.03,
                    high,
                    step.at[1] - step.out[1] * 0.03,
                ]
            })
            .collect();
        fill(part, &edge, UP);
    });
    // An iron keeps the edge, painted once, and lost here and there.
    for some in lengths(&line, 2) {
        let bent = b.by([0.0, 0.003, 0.012, 0.03]) * b.dice.roll();
        if b.gone([0.0, 0.05, 0.25, 0.5]) {
            b.on(look::concrete(state), [214, 206, 192], |part| {
                band(
                    part,
                    &GROUND,
                    some,
                    &[[-0.004, high - 0.05], [-0.014, high - 0.02], [-0.032, high]],
                );
            });
            continue;
        }
        b.patch(look::red(state), WHITE, |part| {
            band(
                part,
                &GROUND,
                some,
                &[
                    [-0.002, high - 0.055],
                    [0.004 + bent, high - 0.055],
                    [0.006 + bent, high - 0.008],
                    [0.0, high + 0.003],
                    [-0.045, high + 0.004],
                ],
            );
        });
    }
    for z in [0.42, long - 0.42] {
        if b.gone([0.0, 0.0, 0.3, 0.6]) {
            continue;
        }
        let tip = b.by([0.0, 0.02, 0.12, 0.3]) * b.dice.from(-1.0, 1.0);
        b.put([round, high - 0.01, z], [tip, 0.0, tip * 0.4], |b| {
            let [x, y] = [0.36, 0.74];
            let path = [
                [-x, 0.0, 0.0],
                [-x, y - 0.12, 0.0],
                [-x + 0.035, y - 0.035, 0.0],
                [-x + 0.12, y, 0.0],
                [x - 0.12, y, 0.0],
                [x - 0.035, y - 0.035, 0.0],
                [x, y - 0.12, 0.0],
                [x, 0.0, 0.0],
            ];
            b.patch(look::enamel(b.state), look::AMBER, |part| {
                part.tube(&path.map(|at| (at, 0.042)), 10);
            });
        });
    }
    b.dirt_of_the_open();
    b.into_piece(Piece {
        solid: vec![
            solid([0.0, 0.0, round * 0.4], [wide, high, long - round * 0.4]),
            solid([0.2, 0.0, 0.36], [1.02, 0.9, 0.48]),
            solid([0.2, 0.0, long - 0.48], [1.02, 0.9, long - 0.36]),
        ],
        ..piece(name, state)
    })
}

/// A ring round the body of a pump, a rectangle with round corners.
fn rounded(half: Flat, corner: f32) -> Vec<Flat> {
    let mut all = Vec::new();
    for (n, [x, y]) in [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]]
        .into_iter()
        .enumerate()
    {
        let from = FRAC_PI_2 * count(n);
        all.extend(places(from, from + FRAC_PI_2, 3).map(|angle| {
            let [sine, cosine] = sine_and_cosine(angle);
            [
                x * (half[0] - corner) + cosine * corner,
                y * (half[1] - corner) + sine * corner,
            ]
        }));
    }
    all
}

/// A skin through rings that lie one above the other.
fn skin(part: &mut Part, rings: &[(f32, Vec<Flat>)]) {
    for pair in rings.windows(2) {
        let [(low, under), (high, over)] = [&pair[0], &pair[1]];
        let size = under.len();
        let mut long = 0.0;
        for n in 0..size {
            let next = (n + 1) % size;
            let corners = [
                (under[n], *low),
                (under[next], *low),
                (over[next], *high),
                (over[n], *high),
            ]
            .map(|([x, z], y)| [x, y, z]);
            let lean = |a: Flat, b: Flat| {
                let [x, z] = [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])];
                // Out from the middle, as far as the ring gets smaller up.
                let shrink =
                    (a[0].abs() + a[1].abs() - b[0].abs() - b[1].abs()) / (high - low).max(1e-3);
                (x, z, shrink)
            };
            let edge = |n: usize| {
                let [before, after] = [under[(n + size - 1) % size], under[(n + 1) % size]];
                let way = [after[0] - before[0], after[1] - before[1]];
                let (_, _, shrink) = lean(under[n], over[n]);
                unit([
                    way[1],
                    0.7 * shrink * (way[0] * way[0] + way[1] * way[1]).sqrt(),
                    -way[0],
                ])
            };
            let wide = {
                let d = [under[next][0] - under[n][0], under[next][1] - under[n][1]];
                (d[0] * d[0] + d[1] * d[1]).sqrt()
            };
            let [a, c] = [edge(n), edge(next)];
            quad(
                part,
                corners,
                [a, c, c, a],
                [
                    [long, -low],
                    [long + wide, -low],
                    [long + wide, -high],
                    [long, -high],
                ],
            );
            long += wide;
        }
    }
    if let Some((high, last)) = rings.last() {
        let top: Vec<Point> = last.iter().map(|[x, z]| [*x, *high, *z]).collect();
        face(part, &top, UP);
    }
}

/// A pump that reckons the price: 58 inches high without its globe, 24 wide and 18 deep, as one in the collection of The
/// Henry Ford (its number 2015.0.11.1: 58.25 by 24 by 18.5). It looks to both sides, and its hose hangs on its right.
fn pump(state: State) -> Piece {
    let name = "pump";
    let mut b = Build::new(name, state);
    let [x, z] = [0.3, 0.23];
    let lean = b.by([0.0, 0.01, 0.05, 0.13]);
    b.put([0.0; 3], [lean * 0.4, 0.0, lean], |b| {
        b.on(look::steel(state), WHITE, |part| {
            skin(
                part,
                &[
                    (0.0, rounded([x - 0.01, z - 0.01], 0.05)),
                    (0.1, rounded([x - 0.01, z - 0.01], 0.05)),
                ],
            );
        });
        b.patch(look::red(state), WHITE, |part| {
            skin(
                part,
                &[
                    (0.1, rounded([x, z], 0.06)),
                    (0.5, rounded([x, z], 0.06)),
                    (0.92, rounded([x, z], 0.06)),
                ],
            );
        });
        b.patch(look::enamel(state), WHITE, |part| {
            skin(
                part,
                &[
                    (0.94, rounded([x, z], 0.06)),
                    (1.3, rounded([x, z], 0.06)),
                    (1.4, rounded([x - 0.02, z - 0.02], 0.06)),
                    (1.45, rounded([x - 0.07, z - 0.06], 0.06)),
                    (1.48, rounded([x - 0.16, z - 0.12], 0.05)),
                ],
            );
        });
        b.on(look::steel(state), WHITE, |part| {
            for y in [0.92, 1.3] {
                skin(
                    part,
                    &[
                        (y, rounded([x + 0.004, z + 0.004], 0.062)),
                        (y + 0.004, rounded([x + 0.01, z + 0.01], 0.065)),
                        (y + 0.018, rounded([x + 0.01, z + 0.01], 0.065)),
                        (y + 0.022, rounded([x + 0.004, z + 0.004], 0.062)),
                    ],
                );
            }
        });
        for turned in [false, true] {
            b.put([0.0; 3], [0.0, if turned { PI } else { 0.0 }, 0.0], |b| {
                pump_face(b, z);
            });
        }
        hose(b, x);
        globe(b);
    });
    b.dirt_of_the_open();
    b.into_piece(Piece {
        solid: vec![solid([-x, 0.0, -z], [x, 1.48, z])],
        ..piece(name, state)
    })
}

/// One side of a pump: the dial with its three rows of digits behind glass, a door below with a lock, and the mark.
fn pump_face(b: &mut Build, z: f32) {
    let state = b.state;
    let plane = sheet([0.0, 0.0, -z], false);
    let frame = |low: Flat, high: Flat| Stroke {
        points: vec![low, [high[0], low[1]], high, [low[0], high[1]]],
        closed: true,
        letter: 0,
    };
    // The well of the dial.
    b.on(look::steel(state), WHITE, |part| {
        frame([-0.225, 0.985], [0.225, 1.265]).solid(part, &plane, &plate(0.022, 0.016, 0.005));
    });
    b.on(look::enamel(state), [84, 82, 76], |part| {
        grid(
            part,
            [-0.215, 0.995, -z - 0.002],
            [[0.43, 0.0, 0.0], [0.0, 0.26, 0.0]],
            [1, 1],
            OUT,
        );
    });
    for (n, digits) in ["0317", "0109", "29"].into_iter().enumerate() {
        let y = 1.185 - 0.085 * count(n);
        let number = digits.len();
        b.on(look::enamel(State::Kept), WHITE, |part| {
            for k in 0..number {
                let x = (count(k) - count(number - 1) / 2.0) * 0.062;
                crate_of(
                    part,
                    [x - 0.026, y - 0.008, -z - 0.007],
                    [x + 0.026, y + 0.058, -z - 0.001],
                    0.004,
                );
            }
        });
        for (k, digit) in digits.char_indices() {
            let x = (count(k) - count(number - 1) / 2.0) * 0.062;
            // A wheel that stopped between two digits.
            let slip = if b.dice.chance(0.3) {
                b.dice.from(-0.008, 0.008)
            } else {
                0.0
            };
            let says = text(&digit.to_string(), 0.04, 0.0);
            let at = Plane {
                from: [-x, y + 0.005 + slip, -z - 0.0072],
                ..plane
            };
            b.on(look::enamel(State::Kept), look::BLACK, |part| {
                for stroke in &says.strokes {
                    band(part, &at, &stroke.steps(), &[[0.0035, 0.0], [-0.0035, 0.0]]);
                }
            });
        }
    }
    if !b.gone([0.0, 0.3, 0.7, 1.0]) {
        let glass = look::glass(state);
        b.patch(glass, WHITE, |part| {
            grid(
                part,
                [-0.215, 0.995, -z - 0.013],
                [[0.43, 0.0, 0.0], [0.0, 0.26, 0.0]],
                [1, 1],
                OUT,
            );
        });
    }
    // The door of the lower part.
    b.on(look::steel(state), WHITE, |part| {
        for y in [0.24, 0.28, 0.32] {
            crate_of(
                part,
                [-0.22, y, -z - 0.008],
                [0.22, y + 0.014, -z + 0.002],
                0.004,
            );
        }
        let lock = plane.point([-0.2, 0.62], 0.0);
        part.tube(&[(lock, 0.018), (plus(lock, OUT, 0.012), 0.016)], 9);
        for y in [0.3, 0.75] {
            crate_of(
                part,
                [-0.262, y, -z - 0.006],
                [-0.247, y + 0.07, -z + 0.01],
                0.002,
            );
        }
    });
    b.on(look::red(state), [150, 150, 150], |part| {
        frame([-0.245, 0.14], [0.245, 0.89]).solid(part, &plane, &plate(0.006, 0.003, 0.001));
    });
    owl(b, &sheet([0.0, 0.6, -z - 0.001], false), 0.15, false);
}

/// The hose from the head of the pump down in a bend to the nozzle in its holder.
fn hose(b: &mut Build, x: f32) {
    let state = b.state;
    let down = b.gone([0.0, 0.1, 0.5, 0.8]);
    let hang: Vec<Flat> = if down {
        // The nozzle lies on the ground.
        vec![
            [0.0, 1.22],
            [0.08, 1.2],
            [0.13, 0.95],
            [0.12, 0.5],
            [0.15, 0.12],
            [0.24, 0.02],
            [0.38, 0.0],
        ]
    } else {
        vec![
            [0.0, 1.22],
            [0.08, 1.2],
            [0.13, 0.9],
            [0.13, 0.5],
            [0.1, 0.3],
            [0.08, 0.26],
            [0.08, 0.32],
            [0.09, 0.6],
            [0.075, 0.82],
        ]
    };
    let soft = super::letters::curve(&hang, 3);
    let last = count(soft.len() - 1);
    let path: Vec<(Point, f32)> = soft
        .iter()
        .enumerate()
        .map(|(n, [out, y])| {
            let part = count(n) / last;
            let z = if down {
                0.3 * part * part
            } else {
                between(0.1, -0.1, part)
            };
            ([x + out, y + 0.02, z], 0.0155)
        })
        .collect();
    b.on(look::rubber(), WHITE, |part| part.tube(&path, 7));
    let (end, _) = path[path.len() - 1];
    b.on(look::steel(state), WHITE, |part| {
        crate_of(part, [x - 0.005, 1.2, 0.06], [x + 0.03, 1.28, 0.14], 0.006);
        // The holder, and the nozzle with its lever.
        crate_of(part, [x - 0.005, 0.8, -0.14], [x + 0.05, 0.9, -0.06], 0.01);
        let up = if down {
            [0.7, 0.05, 0.7]
        } else {
            [0.0, 1.0, 0.0]
        };
        let on = if down {
            [0.7, -0.1, 0.7]
        } else {
            [-0.35, 0.8, -0.4]
        };
        let grip = plus(end, unit(up), 0.13);
        let spout = plus(grip, unit(on), 0.17);
        part.tube(
            &[
                (end, 0.02),
                (plus(end, unit(up), 0.02), 0.022),
                (grip, 0.02),
                (plus(grip, unit(on), 0.03), 0.013),
                (spout, 0.011),
            ],
            8,
        );
        let lever = plus(end, [0.035, 0.03, 0.0], 1.0);
        part.tube(
            &[
                (plus(end, unit(up), 0.015), 0.005),
                (lever, 0.005),
                (plus(grip, [0.03, -0.01, 0.0], 1.0), 0.005),
            ],
            5,
        );
    });
}

/// The globe on top: a disc of milk glass between two rims, with the mark on both sides.
fn globe(b: &mut Build) {
    let state = b.state;
    b.on(look::steel(state), WHITE, |part| {
        lathe(
            part,
            [0.0, 1.475, 0.0],
            &[[0.0, 0.09], [0.02, 0.08], [0.03, 0.07], [0.05, 0.07]],
            12,
        );
    });
    if b.gone([0.0, 0.0, 0.5, 1.0]) {
        return;
    }
    let middle = [0.0, 1.72, 0.0];
    b.patch(look::laminate(), WHITE, |part| {
        let path = [
            (-0.075, 0.0),
            (-0.072, 0.1),
            (-0.06, 0.165),
            (-0.045, 0.19),
            (0.045, 0.19),
            (0.06, 0.165),
            (0.072, 0.1),
            (0.075, 0.0),
        ];
        part.tube(
            &path.map(|(z, r)| (plus(middle, [0.0, 0.0, z], 1.0), r)),
            20,
        );
    });
    b.on(look::steel(state), WHITE, |part| {
        for z in [-0.05, 0.05] {
            part.tube(
                &[
                    (plus(middle, [0.0, 0.0, z - 0.006], 1.0), 0.196),
                    (plus(middle, [0.0, 0.0, z + 0.006], 1.0), 0.196),
                ],
                20,
            );
        }
    });
    for turned in [false, true] {
        let plane = sheet(
            plus(middle, [0.0, 0.0, if turned { 0.07 } else { -0.07 }], 1.0),
            turned,
        );
        let line = |points: &[Flat], closed: bool| Stroke {
            points: points.iter().map(|at| at.map(|n| n * 0.2)).collect(),
            closed,
            letter: 0,
        };
        b.on(look::laminate(), look::GREEN, |part| {
            for x in [-0.3, 0.3] {
                line(&ring([x, 0.08], [0.16, 0.16], 12), true).solid(
                    part,
                    &plane,
                    &plate(0.014, 0.007, 0.002),
                );
            }
            for points in owl_lines() {
                line(&points, false).solid(part, &plane, &plate(0.018, 0.007, 0.002));
            }
        });
    }
}

/// The post with air for tyres: a round head with a dial, and a hose in a coil on its hook.
fn air_post(state: State) -> Piece {
    let name = "air_post";
    let mut b = Build::new(name, state);
    let lean = b.by([0.0, 0.02, 0.07, 0.2]);
    b.put([0.0; 3], [lean, 0.0, -lean * 0.5], |b| {
        b.on(look::concrete(state), WHITE, |part| {
            lathe(
                part,
                [0.0, -0.05, 0.0],
                &[[0.0, 0.24], [0.14, 0.24], [0.17, 0.2]],
                14,
            );
        });
        b.patch(look::green(state), WHITE, |part| {
            lathe(
                part,
                [0.0; 3],
                &[
                    [0.1, 0.12],
                    [0.16, 0.11],
                    [0.2, 0.07],
                    [1.0, 0.06],
                    [1.05, 0.08],
                ],
                12,
            );
        });
        let head = [0.0, 1.22, 0.0];
        b.patch(look::red(state), WHITE, |part| {
            let path = [
                (-0.09, 0.15),
                (-0.08, 0.17),
                (0.08, 0.17),
                (0.09, 0.15),
                (0.095, 0.0),
            ];
            part.tube(&path.map(|(z, r)| (plus(head, [0.0, 0.0, z], 1.0), r)), 18);
        });
        b.on(look::steel(state), WHITE, |part| {
            part.tube(
                &[
                    (plus(head, OUT, 0.085), 0.158),
                    (plus(head, OUT, 0.1), 0.15),
                    (plus(head, OUT, 0.1), 0.13),
                    (plus(head, OUT, 0.088), 0.128),
                    (plus(head, OUT, 0.088), 0.0),
                ],
                18,
            );
        });
        b.on(look::laminate(), WHITE, |part| {
            let dial: Vec<Point> = ring([0.0, 0.0], [0.13, 0.13], 18)
                .iter()
                .map(|[x, y]| [head[0] + x, head[1] + y, -0.0885])
                .collect();
            face(part, &dial, OUT);
        });
        b.on(look::laminate(), look::BLACK, |part| {
            for n in 0..11 {
                let [sine, cosine] = sine_and_cosine(between(-0.7, 3.84, count(n) / 10.0));
                let at = |r: f32| [head[0] + cosine * r, head[1] + sine * r, -0.0905];
                bar(part, &boxed(0.007, 0.002, 0.0), at(0.095), at(0.12), OUT);
            }
            bar(
                part,
                &boxed(0.009, 0.003, 0.0),
                plus(head, [0.02, -0.012, -0.093], 1.0),
                plus(head, [-0.085, 0.045, -0.093], 1.0),
                OUT,
            );
        });
        // The coil.
        b.on(look::rubber(), WHITE, |part| {
            let path: Vec<(Point, f32)> = (0..34)
                .map(|n| {
                    let [sine, cosine] = sine_and_cosine(FRAC_PI_2 + 0.6 * count(n));
                    let r = 0.17 + 0.004 * cosine;
                    (
                        [cosine * r, 0.72 + sine * r, -0.1 - 0.003 * count(n)],
                        0.0115,
                    )
                })
                .collect();
            part.tube(&path, 6);
        });
        b.on(look::steel(state), WHITE, |part| {
            part.tube(
                &[
                    ([0.0, 0.89, -0.05], 0.012),
                    ([0.0, 0.875, -0.2], 0.012),
                    ([0.0, 0.92, -0.23], 0.012),
                ],
                6,
            );
        });
    });
    b.dirt_of_the_open();
    b.into_piece(Piece {
        solid: vec![solid([-0.17, 0.0, -0.12], [0.17, 1.4, 0.12])],
        ..piece(name, state)
    })
}

/// A rack of wire with bottles of oil, each with a spout.
fn oil_rack(state: State) -> Piece {
    let name = "oil_rack";
    let mut b = Build::new(name, state);
    let [x, z] = [0.3, 0.16];
    b.on(look::zinc(state), WHITE, |part| {
        for y in [0.06, 0.3] {
            for z in [-z, 0.0, z] {
                part.tube(&[([-x, y, z], 0.005), ([x, y, z], 0.005)], 5);
            }
            for n in 0..=4 {
                let at = -x + 0.15 * count(n);
                part.tube(&[([at, y, -z], 0.004), ([at, y, z], 0.004)], 5);
            }
        }
        for x in [-x, x] {
            let path = [
                [x, 0.0, -z],
                [x, 0.3, -z],
                [x, 0.62, 0.0],
                [x, 0.3, z],
                [x, 0.0, z],
            ];
            part.tube(&path.map(|at| (at, 0.006)), 5);
        }
        part.tube(&[([-x, 0.62, 0.0], 0.008), ([x, 0.62, 0.0], 0.008)], 6);
    });
    for column in 0..4 {
        for row in 0..2 {
            if b.gone([0.1, 0.35, 0.7, 0.95]) {
                continue;
            }
            let at = [
                -x + 0.075 + 0.15 * count(column),
                0.065,
                -z / 2.0 + z * count(row),
            ];
            let full = b.dice.from(0.3, 0.9);
            b.on(look::laminate(), [84, 52, 24], |part| {
                lathe(part, at, &[[0.004, 0.036], [0.17 * full, 0.036]], 8);
            });
            b.on(look::glass(State::Worn), WHITE, |part| {
                lathe(
                    part,
                    at,
                    &[[0.0, 0.041], [0.16, 0.041], [0.2, 0.022], [0.22, 0.022]],
                    9,
                );
            });
            b.on(look::steel(state), WHITE, |part| {
                lathe(
                    part,
                    at,
                    &[[0.215, 0.025], [0.235, 0.025], [0.3, 0.007], [0.34, 0.005]],
                    8,
                );
            });
        }
    }
    b.dirt_of_the_open();
    b.into_piece(Piece {
        solid: vec![solid([-x, 0.0, -z], [x, 0.4, z])],
        ..piece(name, state)
    })
}

/// The name of the station on the edge of its canopy, in trays that stand on small feet.
fn canopy_letters(state: State) -> Piece {
    let name = "sign_canopy";
    let mut b = Build::new(name, state);
    let says = text("PALLAS", 0.62, 0.3);
    let plane = sheet([0.0, 0.1, 0.0], false);
    trays(
        &mut b,
        &says.strokes,
        &plane,
        [0.11, 0.08],
        (look::red(state), WHITE),
        look::ROSE,
    );
    b.on(look::zinc(state), WHITE, |part| {
        for y in [0.03, 0.5] {
            bar(
                part,
                &boxed(0.03, 0.03, 0.0),
                [-says.wide / 2.0 - 0.05, y, 0.03],
                [says.wide / 2.0 + 0.05, y, 0.03],
                UP,
            );
        }
        for n in 0..5 {
            let x = (count(n) / 4.0 - 0.5) * says.wide;
            bar(
                part,
                &boxed(0.03, 0.03, 0.0),
                [x, -0.1, 0.03],
                [x, 0.55, 0.03],
                OUT,
            );
            bar(
                part,
                &boxed(0.02, 0.02, 0.0),
                [x, 0.5, 0.04],
                [x, -0.1, 0.5],
                [1.0, 0.0, 0.0],
            );
        }
    });
    b.into_piece(Piece {
        kind: lamp(state, look::ROSE, 7.0),
        solid: vec![solid(
            [-says.wide / 2.0, 0.0, -0.05],
            [says.wide / 2.0, 0.75, 0.05],
        )],
        sockets: vec![Socket {
            name: "lamp",
            at: Frame::at(0.0, 0.5, -0.8),
        }],
        ..piece(name, state)
    })
}

/// Everything before the station, in this state.
pub(super) fn pieces(state: State) -> Vec<Piece> {
    let _ = (TOP, Kind::Static, ribs([0.0, 1.0], 1, 0.0, 0.0));
    vec![
        canopy(state),
        canopy_letters(state),
        post(state),
        island(state),
        pump(state),
        air_post(state),
        oil_rack(state),
    ]
}
