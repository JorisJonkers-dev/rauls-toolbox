// SPDX-License-Identifier: GPL-3.0-only

//! What stands in the streets: a bus as round as a loaf, the shelter it stops at, a box for telephone calls, a kiosk, and the
//! bridge of glass that goes over the avenue.

use super::crown::{drum, hoop};
use super::ground::strut;
use super::look;
use super::sign::{flat, reads};
use super::upper::weathered;
use crate::form::{
    Build, Flat, GROUND, Point, Step, UP, WHITE, band, bend, count, face, joined, places, quad,
    solid,
};
use crate::kit::{MODULE, Name, Part, Piece, State, sine_and_cosine};
use crate::letters::text;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// The outline of something with round corners, seen from above, about 0: how long and how wide, and the radius.
fn outline([long, wide]: Flat, radius: f32) -> Vec<Step> {
    let [x, z] = [long / 2.0 - radius, wide / 2.0 - radius];
    let corner = |at: Flat, from: f32| bend(at, radius, [from, from + FRAC_PI_2], 5);
    let mut line = joined(&[
        corner([x, z], 0.0),
        corner([-x, z], FRAC_PI_2),
        corner([-x, -z], PI),
        corner([x, -z], 1.5 * PI),
    ]);
    let first = line[0];
    let last = line[line.len() - 1];
    let [dx, dz] = [first.at[0] - last.at[0], first.at[1] - last.at[1]];
    line.push(Step {
        long: last.long + (dx * dx + dz * dz).sqrt(),
        ..first
    });
    line
}

/// Closes an outline at a height, this far inside of it.
fn lid(part: &mut Part, line: &[Step], inside: f32, y: f32, up: bool) {
    let corners: Vec<Point> = line[..line.len() - 1]
        .iter()
        .map(|step| {
            [
                step.at[0] - step.out[0] * inside,
                y,
                step.at[1] - step.out[1] * inside,
            ]
        })
        .collect();
    face(part, &corners, [0.0, if up { 1.0 } else { -1.0 }, 0.0]);
}

/// A bus of the city, 10 metres long. Its front looks along X, and its middle is at 0.
pub(super) fn bus(name: Name) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let line = outline([10.4, 2.5], 1.05);
    let paint = look::enamel(state);
    let flat_tyres = b.by([0.0, 0.03, 0.10, 0.16]);
    b.on(paint, look::TEAL, |part| {
        band(
            part,
            &GROUND,
            &line,
            &[[-0.10, 0.34], [0.0, 0.46], [0.02, 1.22]],
        );
    });
    b.on(paint, look::CREAM, |part| {
        band(
            part,
            &GROUND,
            &line,
            &[[0.02, 1.22], [0.05, 1.25], [0.05, 1.36], [0.0, 1.40]],
        );
        band(
            part,
            &GROUND,
            &line,
            &[
                [0.0, 2.24],
                [0.03, 2.30],
                [-0.03, 2.56],
                [-0.22, 2.80],
                [-0.55, 2.94],
                [-0.98, 3.0],
            ],
        );
        lid(part, &line, 0.98, 3.0, true);
    });
    b.on(paint, [148, 144, 134], |part| {
        lid(part, &line, 0.12, 2.26, false);
        lid(part, &line, 0.12, 0.5, true);
        lid(part, &line, 0.1, 0.36, false);
        band(part, &GROUND, &line, &[[-0.06, 1.38], [-0.06, 0.5]]);
    });
    // Three fins of steel on the skirt and one on the roof, because it was to look fast.
    b.on(look::steel(), WHITE, |part| {
        for y in [0.62, 0.78, 0.94] {
            band(
                part,
                &GROUND,
                &line,
                &[[0.01, y - 0.02], [0.045, y], [0.01, y + 0.02]],
            );
        }
        let fin = [[-4.4, 2.9], [-1.2, 2.98], [-3.6, 3.5], [-4.5, 3.56]];
        for z in [-0.03, 0.03] {
            face(part, &fin.map(|[x, y]| [x, y, z]), [0.0, 0.0, z]);
        }
    });
    // Windows between posts, all the way round. The two in front are larger.
    let all = line[line.len() - 1].long;
    let at = |long: f32| {
        let n = line
            .windows(2)
            .position(|pair| pair[1].long >= long)
            .unwrap_or(line.len() - 2);
        let [a, c] = [line[n], line[n + 1]];
        let t = (long - a.long) / (c.long - a.long).max(1e-6);
        let mix = |a: Flat, c: Flat| [0, 1].map(|n| a[n] + (c[n] - a[n]) * t);
        (mix(a.at, c.at), mix(a.out, c.out))
    };
    let windows = 24;
    let up = [1.40, 2.24];
    for n in 0..windows {
        let ends = [count(n), count(n + 1)].map(|n| at((n / count(windows) * all).min(all - 1e-3)));
        let point =
            |(p, out): (Flat, Flat), y: f32, d: f32| [p[0] - out[0] * d, y, p[1] - out[1] * d];
        b.on(paint, look::CREAM, |part| {
            part.tube(
                &[
                    (point(ends[0], up[0], 0.03), 0.045),
                    (point(ends[0], up[1], 0.03), 0.045),
                ],
                5,
            );
        });
        if b.gone([0.0, 0.16, 0.5, 0.95]) {
            continue;
        }
        b.patch(look::glass(), WHITE, |part| {
            let four = [
                point(ends[0], up[0], 0.03),
                point(ends[1], up[0], 0.03),
                point(ends[1], up[1], 0.03),
                point(ends[0], up[1], 0.03),
            ];
            let normals = [ends[0].1, ends[1].1, ends[1].1, ends[0].1].map(|[x, z]| [x, 0.0, z]);
            quad(
                part,
                four,
                normals,
                [[0.0, 0.8], [1.2, 0.8], [1.2, 0.0], [0.0, 0.0]],
            );
        });
    }
    for x in places(-3.6, 3.0, 7) {
        for z in [-0.72, 0.72] {
            b.on(look::cloth(), [150, 96, 78], |part| {
                part.block([x, 0.86, z], [0.24, 0.09, 0.42], 0.03);
                part.block([x - 0.24, 1.2, z], [0.06, 0.38, 0.42], 0.03);
            });
        }
    }
    for (x, z) in [(3.1, -1.08), (3.1, 1.08), (-2.9, -1.08), (-2.9, 1.08)] {
        let gone = b.gone([0.0, 0.0, 0.2, 0.6]);
        b.put([x, 0.62 - flat_tyres, z], [FRAC_PI_2, 0.0, 0.0], |b| {
            b.on(look::enamel(state), look::BLACK, |part| {
                drum(
                    part,
                    [0.0, -0.20, 0.0],
                    &[[0.62, 0.0], [0.62, 0.40], [0.0, 0.40]],
                    14,
                );
            });
            if !gone {
                b.on(look::rust(), WHITE, |part| {
                    for y in [-0.24, 0.10] {
                        drum(
                            part,
                            [0.0, y, 0.0],
                            &[[0.0, 0.0], [0.3, 0.01], [0.3, 0.13], [0.0, 0.14]],
                            12,
                        );
                    }
                });
            }
        });
    }
    // Two round lamps and a grille in front.
    b.on(look::steel(), WHITE, |part| {
        for z in [-0.72, 0.72] {
            part.tube(
                &[
                    ([4.9, 0.94, z], 0.17),
                    ([5.16, 0.94, z], 0.19),
                    ([5.2, 0.94, z], 0.12),
                    ([5.2, 0.94, z], 0.0),
                ],
                12,
            );
        }
        for y in [0.66, 0.76, 0.86, 0.96, 1.06] {
            part.block([5.23, y, 0.0], [0.03, 0.02, 0.42], 0.0);
        }
    });
    flat(
        &mut b,
        &text("MERIDIAN AVENUE", 0.18, 0.26),
        &reads([0.6, 2.36, -1.285]),
        [0.03, 0.01],
        (paint, look::DARK),
    );
    b.bend(|[x, y, _]| {
        [
            0.0,
            -flat_tyres * (x / 5.2).max(0.0) * (y / 3.0).min(1.0),
            0.0,
        ]
    });
    b.dirt_of_the_open();
    weathered(&mut b, 5.0, 3);
    let mut far = Part::new(look::enamel(State::Kept));
    far.block([0.0, 1.6, 0.0], [5.0, 1.25, 1.2], 0.0);
    let piece = Piece {
        far: vec![far],
        solid: vec![solid([-5.0, 0.0, -1.2], [5.0, 2.9, 1.2])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// The shelter at its stop: a wing of concrete on two legs, with a wall of glass behind the bench. One waits looking along -Z.
pub(super) fn shelter(name: Name) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let wide = 4.6;
    let wing = |t: f32| {
        [
            -1.5 + 2.5 * t,
            2.5 + 0.55 * (1.0 - t) * (1.0 - t) + 0.12 * t,
        ]
    };
    b.on(look::concrete(), WHITE, |part| {
        for pair in places(0.0, 1.0, 6).collect::<Vec<_>>().windows(2) {
            let [a, c] = [wing(pair[0]), wing(pair[1])];
            let thick = 0.14;
            for (lift, up) in [(thick, 1.0), (0.0, -1.0)] {
                face(
                    part,
                    &[
                        [0.0, a[1] + lift, a[0]],
                        [wide, a[1] + lift, a[0]],
                        [wide, c[1] + lift, c[0]],
                        [0.0, c[1] + lift, c[0]],
                    ],
                    [0.0, up, 0.0],
                );
            }
            for (x, side) in [(0.0, -1.0), (wide, 1.0)] {
                face(
                    part,
                    &[
                        [x, a[1], a[0]],
                        [x, c[1], c[0]],
                        [x, c[1] + thick, c[0]],
                        [x, a[1] + thick, a[0]],
                    ],
                    [side, 0.0, 0.0],
                );
            }
        }
        for (z, side) in [(-1.5, -1.0), (1.0, 1.0)] {
            let y = wing(if side < 0.0 { 0.0 } else { 1.0 })[1];
            face(
                part,
                &[
                    [0.0, y, z],
                    [wide, y, z],
                    [wide, y + 0.14, z],
                    [0.0, y + 0.14, z],
                ],
                [0.0, 0.0, side],
            );
        }
        for x in [0.6, wide - 0.6] {
            part.block([x, 1.3, 0.62], [0.12, 1.32, 0.2], 0.03);
        }
        part.block([wide / 2.0, 0.44, 0.35], [1.5, 0.05, 0.24], 0.02);
        for x in [1.2, wide - 1.2] {
            part.block([x, 0.2, 0.35], [0.06, 0.2, 0.2], 0.01);
        }
    });
    for pair in places(0.75, wide - 0.75, 3).collect::<Vec<_>>().windows(2) {
        b.on(look::steel(), WHITE, |part| {
            part.tube(
                &[([pair[0], 0.3, 0.7], 0.025), ([pair[0], 2.5, 0.7], 0.025)],
                5,
            );
        });
        super::window::pane(
            &mut b,
            super::wall::Way::Straight,
            [pair[0] + 0.03, pair[1] - 0.03],
            [0.3, 2.4],
            0.7,
        );
    }
    b.on(look::enamel(state), look::TEAL, |part| {
        part.tube(&[([-0.7, 0.0, -1.2], 0.045), ([-0.7, 3.3, -1.2], 0.04)], 6);
        drum(part, [-0.7, 3.1, -1.2], &[[0.0, -0.02], [0.0, 0.0]], 4);
    });
    b.put([-0.7, 3.0, -1.2], [FRAC_PI_2, 0.0, 0.0], |b| {
        b.on(look::enamel(state), look::RED, |part| {
            drum(
                part,
                [0.0, -0.03, 0.0],
                &[[0.0, 0.0], [0.42, 0.0], [0.42, 0.06], [0.0, 0.06]],
                18,
            );
        });
    });
    flat(
        &mut b,
        &text("BUS", 0.24, 0.24),
        &reads([-0.7, 2.88, -1.235]),
        [0.045, 0.012],
        (look::enamel(state), look::CREAM),
    );
    weathered(&mut b, 5.0, 5);
    let piece = Piece {
        solid: vec![solid([0.4, 0.0, 0.4], [wide - 0.4, 2.4, 0.8])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// A box of glass with round corners and a hat, in which one telephoned.
pub(super) fn booth(name: Name) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let line = outline([1.1, 1.1], 0.3);
    let paint = look::enamel(state);
    b.on(paint, look::RED, |part| {
        band(
            part,
            &GROUND,
            &line,
            &[[0.0, 0.0], [0.0, 0.55], [-0.04, 0.58]],
        );
        band(
            part,
            &GROUND,
            &line,
            &[
                [-0.04, 2.12],
                [0.05, 2.16],
                [0.05, 2.40],
                [-0.12, 2.52],
                [-0.3, 2.56],
            ],
        );
        lid(part, &line, 0.3, 2.56, true);
        lid(part, &line, 0.04, 2.14, false);
        lid(part, &line, 0.04, 0.06, true);
    });
    for n in 0..4 {
        let [s, c] = sine_and_cosine(count(n) * FRAC_PI_2 + FRAC_PI_2 / 2.0);
        b.on(look::steel(), WHITE, |part| {
            part.tube(
                &[
                    ([c * 0.6, 0.55, s * 0.6], 0.03),
                    ([c * 0.6, 2.15, s * 0.6], 0.03),
                ],
                6,
            );
        });
    }
    for n in 1..4 {
        let yaw = count(n) * FRAC_PI_2;
        b.put([0.0; 3], [0.0, yaw, 0.0], |b| {
            super::window::pane(
                b,
                super::wall::Way::Straight,
                [-0.28, 0.28],
                [0.6, 2.12],
                -0.53,
            );
        });
    }
    b.on(look::enamel(state), look::BLACK, |part| {
        part.block([0.0, 1.35, 0.40], [0.13, 0.2, 0.08], 0.02);
        part.tube(
            &[
                ([0.1, 1.2, 0.33], 0.012),
                ([0.16, 0.8, 0.2], 0.012),
                ([0.05, 0.62, 0.1], 0.012),
            ],
            4,
        );
    });
    let lean = b.by([0.0, 0.0, 0.05, 0.2]);
    b.bend(|[_, y, _]| [y * lean, 0.0, y * lean * 0.5]);
    b.dirt_of_the_open();
    let piece = Piece {
        solid: vec![solid([-0.55, 0.0, -0.55], [0.55, 2.4, 0.55])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// A round kiosk with a broad hat, for papers and tobacco. Its counter looks along -Z.
pub(super) fn kiosk(name: Name) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let paint = look::enamel(state);
    let radius = 1.35;
    let round = 20;
    b.on(paint, look::GREEN, |part| {
        drum(
            part,
            [0.0; 3],
            &[
                [radius + 0.05, 0.0],
                [radius + 0.05, 0.15],
                [radius, 0.18],
                [radius, 1.0],
            ],
            round,
        );
        // The back is closed, and the front is open above the counter.
        for n in 0..round {
            let angles = [count(n), count(n + 1)].map(|n| n / count(round) * TAU);
            let middle = f32::midpoint(angles[0], angles[1]);
            if (middle - 1.5 * PI).abs() < 1.0 {
                continue;
            }
            let [p, q] = angles.map(|angle| {
                let [s, c] = sine_and_cosine(angle);
                [c, s]
            });
            for (r, side) in [(radius, 1.0), (radius - 0.05, -1.0)] {
                let at = |[c, s]: Flat, y: f32| [c * r, y, s * r];
                face(
                    part,
                    &[at(p, 1.0), at(q, 1.0), at(q, 2.35), at(p, 2.35)],
                    [(p[0] + q[0]) * side, 0.0, (p[1] + q[1]) * side],
                );
            }
        }
    });
    b.on(paint, look::CREAM, |part| {
        drum(
            part,
            [0.0, 2.35, 0.0],
            &[
                [0.0, 0.0],
                [radius + 0.62, 0.02],
                [radius + 0.66, 0.10],
                [radius + 0.5, 0.2],
                [radius * 0.6, 0.48],
                [0.3, 0.62],
                [0.12, 1.2],
                [0.0, 1.9],
            ],
            24,
        );
        drum(
            part,
            [0.0, 1.0, 0.0],
            &[
                [radius - 0.3, 0.0],
                [radius + 0.16, 0.0],
                [radius + 0.16, 0.06],
                [radius - 0.3, 0.06],
            ],
            round,
        );
    });
    b.on(paint, look::AMBER, |part| {
        hoop(part, [0.0, 3.5, 0.0], 0.55, 0.035, [0.2, 0.1], 5);
    });
    b.on(look::boards(), [120, 106, 90], |part| {
        for y in [1.3, 1.7, 2.05] {
            for x in [-0.5, 0.0, 0.5] {
                part.block([x, y, radius - 0.3], [0.24, 0.015, 0.14], 0.0);
            }
        }
    });
    weathered(&mut b, 5.0, 6);
    b.dirt_of_the_open();
    let piece = Piece {
        solid: vec![solid([-1.0, 0.0, -1.0], [1.0, 2.4, 1.0])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// A bridge of glass from house to house, high over the avenue: ribs like hoops, a floor, and panes between them. It goes
/// along X from 0, and what of it still hangs is this long. The rest lies in the street.
pub(super) fn bridge(name: Name, long: f32) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let radius = 1.75;
    let step = 1.05 * MODULE;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a bridge is short"
    )]
    let ribs = (long / step) as usize;
    let round = 14;
    let point = |x: f32, n: usize, r: f32| {
        let [s, c] = sine_and_cosine(count(n) / count(round) * TAU - FRAC_PI_2);
        [x, radius + s * r, c * r]
    };
    for rib in 0..=ribs {
        let x = count(rib) * step;
        let bent = if rib == ribs { 0.35 } else { 0.0 };
        b.on(look::enamel(name.state), look::TEAL, |part| {
            let path: Vec<(Point, f32)> = (0..=round)
                .map(|n| {
                    let [x, y, z] = point(x, n, radius);
                    ([x + bent * (1.0 - z / radius) * 0.5, y, z], 0.07)
                })
                .collect();
            part.tube(&path, 5);
        });
        if rib == ribs {
            break;
        }
        for n in 0..round {
            let four = [
                point(x, n, radius - 0.03),
                point(x + step, n, radius - 0.03),
                point(x + step, n + 1, radius - 0.03),
                point(x, n + 1, radius - 0.03),
            ];
            let normals = four.map(|p| [0.0, (p[1] - radius) / radius, p[2] / radius]);
            let low = !(5..round - 5).contains(&n);
            let near_end = rib + 2 >= ribs;
            let places = [[0.0, 0.7], [1.3, 0.7], [1.3, 0.0], [0.0, 0.0]];
            if low {
                if !(near_end && b.gone([0.4; 4])) {
                    // A panel has two sides, and the inner one is as dirty.
                    b.on(look::enamel(name.state), look::CREAM, |part| {
                        quad(part, four, normals, places);
                    });
                    let inner = four.map(|[x, y, z]| [x, radius + (y - radius) * 0.96, z * 0.96]);
                    b.on(look::enamel(name.state), [150, 144, 132], |part| {
                        quad(part, inner, normals.map(|n| n.map(|n| -n)), places);
                    });
                }
            } else if !b.gone(if near_end {
                [0.6; 4]
            } else {
                [0.02, 0.1, 0.22, 0.6]
            }) {
                b.patch(look::glass(), WHITE, |part| {
                    quad(part, four, normals, places);
                });
            }
        }
    }
    // Bars along it hold the ribs apart: the ridge, the shoulders, and one at the hip on both sides.
    b.on(look::enamel(name.state), look::TEAL, |part| {
        for n in [5, 7, 9, 3, 11] {
            let short = if n == 7 { 0.0 } else { 0.4 };
            part.tube(
                &[
                    (point(-0.1, n, radius), 0.045),
                    (point(count(ribs) * step - short, n, radius), 0.045),
                ],
                5,
            );
        }
    });
    b.on(look::concrete(), [190, 184, 174], |part| {
        let end = count(ribs) * step + 0.3;
        for (y, up) in [(0.62, 1.0), (0.42, -1.0)] {
            face(
                part,
                &[
                    [0.0, y, -1.3],
                    [end, y, -1.3],
                    [end - 0.7, y, 1.3],
                    [0.0, y, 1.3],
                ],
                [0.0, up, 0.0],
            );
        }
        face(
            part,
            &[
                [end, 0.62, -1.3],
                [end - 0.7, 0.62, 1.3],
                [end - 0.7, 0.42, 1.3],
                [end, 0.42, -1.3],
            ],
            [1.0, 0.0, 0.3],
        );
    });
    for z in [-1.0, 1.0] {
        strut(
            &mut b,
            (look::rust(), WHITE),
            [-0.3, 0.2, z],
            [count(ribs) * step + 0.9, 0.2 - 0.1, z],
            [0.16, 0.3],
        );
    }
    // It gives way to its end.
    b.bend(|[x, _, _]| UP.map(|n| -n * 0.0035 * x * x));
    weathered(&mut b, 7.0, 7);
    let mut far = Part::new(look::enamel(State::Kept));
    far.block(
        [long / 2.0, radius, 0.0],
        [long / 2.0, radius * 0.8, radius * 0.8],
        0.0,
    );
    let piece = Piece {
        far: vec![far],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}
