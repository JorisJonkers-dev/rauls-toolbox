// SPDX-License-Identifier: GPL-3.0-only

//! What people hung on their houses and put on their roofs: the canopy and the upright sign of the cinema, letters on a
//! frame, stairs of iron, and the lamps along the avenue.

use super::ground::strut;
use super::look;
use super::sign::{flat, lamp, on_a_frame, reads, sideways, trays, tube};
use super::upper::weathered;
use crate::form::{Build, Plane, Tint, WHITE, count, face, places, solid};
use crate::kit::State::Worn;
use crate::kit::{MODULE, Name, Piece, State};
use crate::letters::text;

/// The canopy over the doors of the cinema, 12 modules wide: two boards with movable letters look along the street both ways,
/// and one looks across it.
pub(super) fn marquee(name: Name) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let [wide, deep, low, high] = [12.0 * MODULE, 3.1 * MODULE, 3.7, 5.3];
    let red = (look::enamel(state), look::RED);
    let front = [2.2, wide - 2.2];
    // The outline: the sides go aslant to the front.
    let outline = [
        [0.0, 0.0],
        [front[0], -deep],
        [front[1], -deep],
        [wide, 0.0],
    ];
    for pair in outline.windows(2) {
        let [a, c] = [pair[0], pair[1]];
        let toward = [a[1] - c[1], 0.0, c[0] - a[0]].map(|n| -n);
        let toward = if toward[2] > 0.0 {
            toward.map(|n| -n)
        } else {
            toward
        };
        let at = |t: f32, y: f32, out: f32| {
            let n = crate::form::unit(toward);
            [
                a[0] + (c[0] - a[0]) * t + n[0] * out,
                y,
                a[1] + (c[1] - a[1]) * t + n[2] * out,
            ]
        };
        let sheet = |b: &mut Build, of: (crate::kit::Surface, Tint), y: [f32; 2], out: f32| {
            b.on(of.0, of.1, |part| {
                face(
                    part,
                    &[
                        at(0.0, y[0], out),
                        at(1.0, y[0], out),
                        at(1.0, y[1], out),
                        at(0.0, y[1], out),
                    ],
                    toward,
                );
            });
        };
        sheet(
            &mut b,
            (look::enamel(state), look::CREAM),
            [low + 0.22, high - 0.22],
            0.0,
        );
        for y in [[low, low + 0.22], [high - 0.22, high]] {
            sheet(&mut b, red, y, 0.12);
            b.on(red.0, red.1, |part| {
                for y in y {
                    face(
                        part,
                        &[
                            at(0.0, y, 0.0),
                            at(1.0, y, 0.0),
                            at(1.0, y, 0.12),
                            at(0.0, y, 0.12),
                        ],
                        [
                            0.0,
                            if y <= low || (y - high + 0.22).abs() < 0.01 {
                                -1.0
                            } else {
                                1.0
                            },
                            0.0,
                        ],
                    );
                }
            });
        }
        // Bulbs along both edges. Most are broken.
        let long = ((c[0] - a[0]).powi(2) + (c[1] - a[1]).powi(2)).sqrt();
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a canopy is small"
        )]
        let bulbs = (long / 0.42) as usize;
        for n in 0..bulbs {
            for y in [low + 0.11, high - 0.11] {
                if b.gone([0.0, 0.35, 0.75, 1.0]) {
                    continue;
                }
                let t = (count(n) + 0.5) / count(bulbs);
                b.on(look::enamel(state), look::AMBER, |part| {
                    part.tube(
                        &[
                            (at(t, y, 0.12), 0.035),
                            (at(t, y, 0.19), 0.045),
                            (at(t, y, 0.22), 0.0),
                        ],
                        5,
                    );
                });
            }
        }
        // Rails for the letters.
        b.on(look::steel(), WHITE, |part| {
            for y in [low + 0.38, low + 0.76, low + 1.14] {
                part.tube(&[(at(0.03, y, 0.03), 0.014), (at(0.97, y, 0.03), 0.014)], 4);
            }
        });
    }
    let black = (look::enamel(state), look::BLACK);
    flat(
        &mut b,
        &text("TONIGHT", 0.3, 0.3),
        &reads([wide / 2.0, low + 0.80, -deep - 0.03]),
        [0.055, 0.015],
        black,
    );
    flat(
        &mut b,
        &text("THE LAST ORCHARD", 0.3, 0.3),
        &reads([wide / 2.0, low + 0.42, -deep - 0.03]),
        [0.055, 0.015],
        black,
    );
    // The ceiling below, with round lights, and the roof.
    b.on(look::enamel(state), look::CREAM, |part| {
        for (y, up) in [(low, -1.0), (high - 0.1, 1.0)] {
            face(part, &outline.map(|[x, z]| [x, y, z]), [0.0, up, 0.0]);
        }
    });
    for n in 0..5 {
        for z in [-1.0, -2.6] {
            let x = 2.4 + count(n) * (wide - 4.8) / 4.0;
            b.on(look::steel(), WHITE, |part| {
                super::crown::drum(
                    part,
                    [x, low, z],
                    &[[0.0, -0.01], [0.2, -0.05], [0.26, 0.0]],
                    12,
                );
            });
        }
    }
    b.on(look::rust(), WHITE, |part| {
        for x in [front[0] + 0.6, wide / 2.0, front[1] - 0.6] {
            part.tube(
                &[
                    ([x, high - 0.1, -deep + 0.4], 0.03),
                    ([x, high + 3.2, 0.0], 0.03),
                ],
                5,
            );
        }
    });
    weathered(&mut b, 9.0, 6);
    let mut far = crate::kit::Part::new(look::enamel(State::Kept));
    far.block(
        [wide / 2.0, f32::midpoint(low, high), -deep / 2.0],
        [wide / 2.0 - 1.0, (high - low) / 2.0, deep / 2.0],
        0.0,
    );
    let piece = Piece {
        far: vec![far],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// The upright sign of the cinema, and of whoever else wants to be seen from afar: up to seven letters. It stands out from the wall, which is at Z 0, and has its name on both sides.
pub(super) fn blade(name: Name, says: &'static str, body: Tint) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let [low, high, near, far] = [0.0, 11.5, -0.5, -2.7];
    let half = 0.24;
    let body = (look::enamel(state), body);
    b.on(body.0, body.1, |part| {
        part.block(
            [0.0, f32::midpoint(low, high), f32::midpoint(near, far)],
            [half, (high - low) / 2.0, (near - far) / 2.0],
            0.03,
        );
    });
    b.on(look::enamel(state), look::CREAM, |part| {
        for z in [near, far] {
            part.block(
                [0.0, high / 2.0, z],
                [half + 0.05, high / 2.0 + 0.2, 0.09],
                0.02,
            );
        }
        // Three fins at the top, and a point.
        for (n, long) in [(0.0, 2.6), (1.0, 1.9), (2.0, 1.2)] {
            part.block(
                [0.0, high + long / 2.0, far + 0.3 + n * 0.55],
                [0.09, long / 2.0, 0.16],
                0.02,
            );
        }
    });
    let mut kind = lamp(state, look::ROSE, 14.0);
    for west in [false, true] {
        let x = if west { -half - 0.02 } else { half + 0.02 };
        for n in 0..says.len() {
            let y = high - 1.75 - count(n) * (high - 1.0) / count(says.len()).max(6.0);
            let mut one = text(says, 1.3, 0.0);
            // One letter of the name at a time, in the middle of the sign.
            one.strokes.retain(|stroke| stroke.letter == n);
            let [least, most] = one
                .strokes
                .iter()
                .flat_map(|stroke| &stroke.points)
                .fold([f32::MAX, f32::MIN], |[a, c], p| [a.min(p[0]), c.max(p[0])]);
            for point in one.strokes.iter_mut().flat_map(|stroke| &mut stroke.points) {
                point[0] -= f32::midpoint(least, most);
            }
            for stroke in &mut one.strokes {
                stroke.letter = 1;
            }
            let plane = sideways([x, y, f32::midpoint(near, far)], west);
            trays(&mut b, &one, &plane, [0.26, 0.09], look::CREAM, look::ROSE);
        }
        // Two lines of blue tube run round it.
        let plane = Plane {
            from: [x, 0.0, 0.0],
            ..sideways([0.0; 3], west)
        };
        let (surface, tint) = tube(state, look::SEA, true);
        b.on(surface, tint, |part| {
            let side = if west { 1.0 } else { -1.0 };
            for z in [near - 0.14, far + 0.14] {
                part.tube(
                    &[
                        (plane.point([z * side, 0.3], 0.03), 0.018),
                        (plane.point([z * side, high - 0.1], 0.03), 0.018),
                    ],
                    4,
                );
            }
        });
    }
    b.on(look::rust(), WHITE, |part| {
        for y in [0.8, 4.0, 7.4, 10.6] {
            part.tube(&[([0.0, y, 0.05], 0.07), ([0.0, y, near], 0.07)], 6);
        }
    });
    weathered(&mut b, 14.0, 8);
    if state == State::Ruined {
        kind = crate::kit::Kind::Static;
    }
    let mut from_afar = crate::kit::Part::new(look::enamel(State::Kept));
    from_afar.block(
        [0.0, high / 2.0, f32::midpoint(near, far)],
        [half, high / 2.0, 1.1],
        0.0,
    );
    let piece = Piece {
        far: vec![from_afar],
        kind,
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// The name of the hotel on its roof. The middle of its foot is at 0.
pub(super) fn letters(name: Name) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    for (says, high, foot, colour) in [
        ("PERIHELION", 2.4, 1.3, look::RED),
        ("HOTEL", 1.5, 4.3, look::CREAM),
    ] {
        let words = text(says, high, 0.26);
        let plane = reads([0.0, foot, 0.0]);
        on_a_frame(
            &mut b,
            &words,
            &plane,
            high,
            if foot > 2.0 { foot - 3.4 } else { foot },
        );
        trays(
            &mut b,
            &words,
            &plane,
            [high * 0.17, 0.2],
            colour,
            look::ROSE,
        );
    }
    weathered(&mut b, 9.0, 4);
    let mut far = crate::kit::Part::new(look::enamel(State::Kept));
    for (says, high, foot) in [("PERIHELION", 2.4, 1.3), ("HOTEL", 1.5, 4.3)] {
        for stroke in &text(says, high, 0.26).strokes {
            let few: Vec<_> = stroke
                .points
                .iter()
                .step_by(3)
                .chain(stroke.points.last())
                .copied()
                .collect();
            for pair in few.windows(2) {
                let [a, c] = [pair[0], pair[1]];
                far.tube(
                    &[
                        ([-a[0], foot + a[1], -0.1], high * 0.08),
                        ([-c[0], foot + c[1], -0.1], high * 0.08),
                    ],
                    3,
                );
            }
        }
    }
    far.tint = vec![[196, 92, 74, 255]; far.at.len()];
    let piece = Piece {
        far: vec![far],
        kind: lamp(state, look::ROSE, 12.0),
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// Stairs of iron down the side of a house: a landing at each floor and a flight to the next one. They begin at the first upper
/// floor, and the ladder below hangs over the street.
pub(super) fn escape(name: Name, floors: usize, each: f32) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let iron = (look::rust(), [214, 200, 190]);
    let [wide, deep] = [4.6, 1.15];
    let rail = |b: &mut Build, from: [f32; 3], to: [f32; 3]| {
        b.on(iron.0, iron.1, |part| {
            for y in [0.5, 1.0] {
                part.tube(
                    &[
                        ([from[0], from[1] + y, from[2]], 0.018),
                        ([to[0], to[1] + y, to[2]], 0.018),
                    ],
                    4,
                );
            }
            for t in places(0.0, 1.0, 6) {
                let at = [0, 1, 2].map(|n| from[n] + (to[n] - from[n]) * t);
                part.tube(&[(at, 0.012), ([at[0], at[1] + 1.0, at[2]], 0.012)], 4);
            }
        });
    };
    for level in 0..floors {
        let y = each * count(level) + 0.35;
        if b.gone([0.0, 0.0, 0.18, 0.5]) && level > 0 {
            continue;
        }
        // Bars of the landing with gaps, and the hole for the flight.
        for n in 0..9 {
            let z = -0.1 - count(n) * (deep - 0.1) / 8.0;
            let from = if n > 4 && level > 0 { 1.4 } else { 0.0 };
            strut(&mut b, iron, [from, y, z], [wide, y, z], [0.05, 0.03]);
        }
        for x in [0.02, wide / 2.0, wide - 0.02] {
            strut(
                &mut b,
                iron,
                [x, y - 0.03, 0.0],
                [x, y - 0.03, -deep],
                [0.05, 0.05],
            );
            strut(
                &mut b,
                iron,
                [x, y - 0.05, -deep + 0.1],
                [x, y - 1.0, 0.0],
                [0.035, 0.035],
            );
        }
        rail(&mut b, [0.0, y, -deep], [wide, y, -deep]);
        rail(&mut b, [0.0, y, 0.0], [0.0, y, -deep]);
        rail(&mut b, [wide, y, 0.0], [wide, y, -deep]);
        if level + 1 < floors && !b.gone([0.0, 0.0, 0.15, 0.4]) {
            let steps = 12;
            let [from, to] = [[wide - 0.5, y], [0.5, y + each]];
            for z in [-0.62, -deep + 0.03] {
                strut(
                    &mut b,
                    iron,
                    [from[0], from[1], z],
                    [to[0], to[1], z],
                    [0.03, 0.14],
                );
            }
            for n in 1..steps {
                let t = count(n) / count(steps);
                let at = [
                    from[0] + (to[0] - from[0]) * t,
                    from[1] + (to[1] - from[1]) * t,
                ];
                strut(
                    &mut b,
                    iron,
                    [at[0], at[1], -0.62],
                    [at[0], at[1], -deep + 0.03],
                    [0.2, 0.02],
                );
            }
        }
    }
    let hangs = b.by([0.0, 0.0, 0.12, 0.3]);
    b.on(iron.0, iron.1, |part| {
        for x in [0.4, 0.85] {
            part.tube(
                &[
                    ([x, 1.3, -deep - 0.04], 0.02),
                    ([x + hangs * 2.0, -2.4, -deep - 0.04 - hangs], 0.02),
                ],
                4,
            );
        }
        for n in 0..12 {
            let t = (count(n) + 0.5) / 12.0;
            let at = |x: f32| [x + hangs * 2.0 * t, 1.3 - 3.7 * t, -deep - 0.04 - hangs * t];
            part.tube(&[(at(0.4), 0.014), (at(0.85), 0.014)], 4);
        }
    });
    b.into_piece(Piece::new(name))
}

/// A lamp of the avenue: a mast that gets thin, with two wings and a saucer below each.
pub(super) fn standard(name: Name) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let paint = (look::enamel(state), look::TEAL);
    b.on(paint.0, paint.1, |part| {
        super::crown::drum(
            part,
            [0.0; 3],
            &[
                [0.34, 0.0],
                [0.34, 0.12],
                [0.22, 0.24],
                [0.17, 0.9],
                [0.12, 0.98],
            ],
            10,
        );
        part.tube(
            &[
                ([0.0, 0.9, 0.0], 0.105),
                ([0.0, 6.2, 0.0], 0.06),
                ([0.0, 8.0, 0.0], 0.0),
            ],
            8,
        );
        for y in [2.4, 2.7, 3.0] {
            super::crown::drum(
                part,
                [0.0, y, 0.0],
                &[[0.09, -0.05], [0.16, 0.0], [0.09, 0.05]],
                10,
            );
        }
    });
    for side in [-1.0, 1.0] {
        if side > 0.0 && b.gone([0.0, 0.1, 0.5, 0.9]) {
            continue;
        }
        let droop = b.by([0.0, 0.0, 0.25, 0.8]) * b.dice.roll();
        let end = [side * 1.75, 6.75 - droop, 0.0];
        b.on(paint.0, paint.1, |part| {
            part.tube(
                &[
                    ([0.0, 5.7, 0.0], 0.05),
                    ([side * 0.8, 6.55 - droop * 0.3, 0.0], 0.045),
                    (end, 0.035),
                ],
                6,
            );
            super::crown::drum(
                part,
                end,
                &[
                    [0.42, -0.10],
                    [0.40, -0.04],
                    [0.2, 0.08],
                    [0.06, 0.2],
                    [0.0, 0.22],
                ],
                14,
            );
        });
        b.on(look::enamel(state), [206, 200, 182], |part| {
            super::crown::drum(
                part,
                [end[0], end[1] - 0.1, 0.0],
                &[[0.0, -0.14], [0.18, -0.11], [0.32, -0.02], [0.41, 0.0]],
                14,
            );
        });
    }
    let lean = b.by([0.0, 0.01, 0.05, 0.2]);
    b.bend(|[_, y, _]| [y * lean, 0.0, y * lean * 0.4]);
    weathered(&mut b, 12.0, 2);
    let piece = Piece {
        solid: vec![solid([-0.2, 0.0, -0.2], [0.2, 6.0, 0.2])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// The light of a [`standard`] that still burns. Its middle, between the two lamps, is at 0.
pub(super) fn standard_light(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    b.on(look::glow(look::WARM), WHITE, |part| {
        for side in [-1.0, 1.0] {
            let end = [side * 1.75, 0.0, 0.0];
            super::crown::drum(part, end, &[[0.0, -0.15], [0.19, -0.12], [0.33, -0.03]], 12);
        }
    });
    // From afar it is the same.
    let far = b.parts().to_vec();
    let kind = lamp(name.state, look::WARM, 13.0);
    b.into_piece(Piece {
        kind,
        far,
        ..Piece::new(name)
    })
}

/// A board that hangs over the walk, with a word on both sides.
pub(super) fn board(name: Name, says: &'static str, body: Tint, letters: Tint) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let [near, far, high] = [-0.45, -2.15, 0.78];
    let lean = b.by([0.0, 0.0, 0.10, 0.3]);
    b.put([0.0; 3], [lean, 0.0, 0.0], |b| {
        b.on(look::enamel(state), body, |part| {
            part.block(
                [0.0, 0.0, f32::midpoint(near, far)],
                [0.06, high / 2.0, (near - far) / 2.0],
                0.02,
            );
        });
        b.on(look::steel(), WHITE, |part| {
            for y in [-high / 2.0, high / 2.0] {
                part.block(
                    [0.0, y, f32::midpoint(near, far)],
                    [0.075, 0.03, (near - far) / 2.0 + 0.03],
                    0.01,
                );
            }
        });
        let mut words = text(says, 0.42, 0.26);
        if words.wide > 1.5 {
            words = text(says, 0.42 * 1.5 / words.wide, 0.26);
        }
        for west in [false, true] {
            let plane = sideways(
                [
                    if west { -0.062 } else { 0.062 },
                    -0.2,
                    f32::midpoint(near, far),
                ],
                west,
            );
            flat(
                b,
                &words,
                &plane,
                [0.075, 0.015],
                (look::enamel(Worn), letters),
            );
        }
    });
    b.on(look::rust(), WHITE, |part| {
        part.tube(
            &[([0.0, 0.62, 0.05], 0.028), ([0.0, 0.62, far - 0.1], 0.022)],
            6,
        );
        part.tube(
            &[([0.0, 1.4, 0.0], 0.01), ([0.0, 0.64, far + 0.3], 0.01)],
            4,
        );
        for z in [near - 0.2, far + 0.2] {
            part.tube(
                &[
                    ([0.0, 0.62, z], 0.01),
                    ([0.0, high / 2.0 - lean * 0.6, z], 0.01),
                ],
                4,
            );
        }
    });
    weathered(&mut b, 5.0, 3);
    b.into_piece(Piece::new(name))
}

/// Wires from one side of the street to the other, 16 modules along X, with a lantern in the middle. Some of them hang down.
pub(super) fn wires(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let long = 16.0 * MODULE;
    let sag = |t: f32, deep: f32| -deep * 4.0 * t * (1.0 - t);
    let black = (look::enamel(Worn), look::BLACK);
    for (z, deep, y) in [(0.0, 0.9, 0.0), (0.22, 1.05, 0.05), (-0.25, 1.3, -0.3)] {
        let cut = z < 0.0 && b.is(State::Broken);
        let ends = if cut { [0.0, 0.34] } else { [0.0, 1.0] };
        let mut path: Vec<_> = places(ends[0], ends[1], 12)
            .map(|t| ([long * t, y + sag(t, deep), z], 0.012))
            .collect();
        if cut {
            let ([x, y, z], _) = path[12];
            path.extend([
                ([x + 0.2, y - 1.4, z + 0.1], 0.012),
                ([x + 0.15, y - 3.6, z + 0.25], 0.012),
            ]);
        }
        b.on(black.0, black.1, |part| part.tube(&path, 3));
    }
    let foot = sag(0.5, 0.9);
    b.on(look::enamel(name.state), look::TEAL, |part| {
        part.tube(
            &[
                ([long / 2.0, foot, 0.0], 0.02),
                ([long / 2.0, foot - 0.3, 0.0], 0.02),
            ],
            5,
        );
        super::crown::drum(
            part,
            [long / 2.0, foot - 0.55, 0.0],
            &[
                [0.36, 0.0],
                [0.33, 0.05],
                [0.12, 0.18],
                [0.05, 0.28],
                [0.0, 0.29],
            ],
            12,
        );
    });
    b.on(look::enamel(name.state), look::CREAM, |part| {
        super::crown::drum(
            part,
            [long / 2.0, foot - 0.66, 0.0],
            &[[0.0, 0.0], [0.13, 0.04], [0.14, 0.12]],
            10,
        );
    });
    b.into_piece(Piece::new(name))
}

/// Letters that stand on a ledge, with their middle at 0.
pub(super) fn standing(name: Name, says: &'static str, high: f32, tint: Tint) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    flat(
        &mut b,
        &text(says, high, 0.26),
        &reads([0.0; 3]),
        [high * 0.17, 0.12],
        (look::enamel(name.state), tint),
    );
    weathered(&mut b, 3.0, 3);
    b.into_piece(Piece::new(name))
}
