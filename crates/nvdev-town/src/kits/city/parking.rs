// SPDX-License-Identifier: GPL-3.0-only

//! The house for cars: open decks of concrete with a round shaft at its corner in which one drove up.

use super::crown::drum;
use super::look;
use super::upper::weathered;
use super::wall::{Way, end, field, fine, floor, slab};
use super::window::run;
use crate::form::{Build, WHITE, cloud, count, places, solid};
use crate::kit::{MODULE, Name, Part, Piece, State, sine_and_cosine};

const WAY: Way = Way::Straight;
/// How high a deck is.
pub(super) const DECK: f32 = 2.5 * MODULE;

/// 6 modules of the front, all decks: a parapet in front of each, columns, and the dark between them.
pub(super) fn bay(name: Name, decks: usize, seed: u32) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let wide = 6.0 * MODULE;
    let deep = 7.0;
    let stone = look::concrete();
    for level in 0..=decks {
        let y = DECK * count(level);
        if level > 0 {
            b.on(stone, WHITE, |part| {
                field(part, WAY, [0.0, wide], [y - 0.32, y], 0.0, false);
                for pair in places(0.0, wide, 3).collect::<Vec<_>>().windows(2) {
                    floor(part, WAY, [pair[0], pair[1]], y - 0.32, [0.0, deep], false);
                    floor(part, WAY, [pair[0], pair[1]], y, [0.0, deep], true);
                }
            });
            // The parapet leans out, and has three grooves.
            for n in 0..3 {
                let u = [count(n) * 2.0 * MODULE, count(n + 1) * 2.0 * MODULE];
                if b.gone([0.0, 0.0, 0.10, 0.35]) {
                    for x in places(u[0] + 0.2, u[1] - 0.2, 7) {
                        let [bend, out] = [b.dice.from(-0.2, 0.2), b.dice.from(0.0, 0.5)];
                        b.on(look::rust(), WHITE, |part| {
                            part.tube(
                                &[
                                    ([x, y - 0.1, 0.0], 0.014),
                                    ([x + bend * 0.3, y + 0.4, -0.1], 0.013),
                                    ([x + bend, y + 0.75, -out], 0.011),
                                ],
                                3,
                            );
                        });
                    }
                    continue;
                }
                b.on(stone, WHITE, |part| {
                    for [low, high] in [[-0.38, -0.02], [0.0, 0.33], [0.35, 0.68], [0.70, 1.02]] {
                        fine(
                            part,
                            WAY,
                            [u[0] + 0.006, u[1] - 0.006],
                            [y + low, y + high],
                            [-0.34, -0.12],
                            0.012,
                        );
                    }
                    field(part, WAY, u, [y - 0.3, y + 1.0], -0.13, true);
                });
                if b.gone([0.4, 0.7, 0.9, 0.9]) {
                    let shift = b.dice.from(0.0, 2.0);
                    let long = b.dice.from(0.6, 1.3);
                    b.put([0.0, 0.0, -0.345], [0.0; 3], |b| {
                        run(b, WAY, u, [y + 1.02, long], shift);
                    });
                }
            }
        }
        if level < decks {
            b.on(stone, [226, 220, 212], |part| {
                for x in [0.3, wide - 0.3] {
                    for z in [0.35, 5.2] {
                        part.block([x, y + DECK / 2.0 - 0.1, z], [0.24, DECK / 2.0, 0.3], 0.03);
                    }
                }
            });
        }
    }
    b.on(stone, [120, 114, 106], |part| {
        field(
            part,
            WAY,
            [0.0, wide],
            [0.0, DECK * count(decks)],
            deep,
            false,
        );
    });
    weathered(&mut b, DECK * count(decks) + 3.0, seed);
    b.weather(|[_, y, z], faces| {
        let away = (z / deep).clamp(0.0, 1.0);
        let under = if y < DECK * count(decks) - 0.01 {
            1.0
        } else {
            0.0
        };
        let below = if faces[1] < -0.5 { 0.8 } else { 1.0 };
        let light = (1.0 - 0.78 * away * under) * below;
        [light, light * 0.98, light * 0.95]
    });
    let mut far = Part::new(stone);
    let mut dark = Part::new(look::enamel(State::Kept));
    for level in 0..=decks {
        let y = DECK * count(level);
        field(&mut far, WAY, [0.0, wide], [y - 0.35, y + 1.0], -0.3, false);
        if level < decks {
            field(&mut dark, WAY, [0.0, wide], [y, y + DECK], 0.0, false);
        }
    }
    dark.tint = vec![[44, 42, 40, 255]; dark.at.len()];
    let piece = Piece {
        far: vec![far, dark],
        solid: vec![solid([0.0, 0.0, 0.0], [0.6, 3.0, 0.7])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// The round shaft: a band of concrete that winds up. Its middle is at 0.
pub(super) fn ramp(name: Name, decks: usize) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let stone = look::concrete();
    let radius = 3.4 * MODULE;
    let turns = decks;
    let steps = 24;
    let high = DECK * count(decks) + 2.2;
    b.on(stone, [150, 144, 136], |part| {
        drum(part, [0.0; 3], &[[1.3, 0.0], [1.3, high + 1.5]], 14);
    });
    let at = |n: usize, r: f32, y: f32| {
        let [s, c] = sine_and_cosine(count(n % steps) / count(steps) * std::f32::consts::TAU);
        [c * r, y + DECK * count(n) / count(steps), s * r]
    };
    b.on(stone, WHITE, |part| {
        for n in 0..turns * steps {
            let normal = |n: usize, side: f32| at(n % steps, side, 0.0).map(|v| v).to_owned();
            let out = [normal(n, 1.0), normal(n + 1, 1.0)].map(|[x, _, z]| [x, 0.0, z]);
            for (r, side) in [(radius, 1.0), (radius - 0.2, -1.0)] {
                let four = [
                    at(n, r, -0.3),
                    at(n + 1, r, -0.3),
                    at(n + 1, r, 1.0),
                    at(n, r, 1.0),
                ];
                let normals = [out[0], out[1], out[1], out[0]].map(|v| v.map(|k| k * side));
                let u = [count(n), count(n + 1)].map(|k| k * 1.09);
                crate::form::quad(
                    part,
                    four,
                    normals,
                    [[u[0], 1.3], [u[1], 1.3], [u[1], 0.0], [u[0], 0.0]],
                );
            }
            crate::form::face(
                part,
                &[
                    at(n, radius - 0.2, 1.0),
                    at(n + 1, radius - 0.2, 1.0),
                    at(n + 1, radius, 1.0),
                    at(n, radius, 1.0),
                ],
                [0.0, 1.0, 0.0],
            );
            for (y, up) in [(-0.3, -1.0), (0.0, 1.0)] {
                crate::form::face(
                    part,
                    &[
                        at(n, 1.3, y),
                        at(n + 1, 1.3, y),
                        at(n + 1, radius, y),
                        at(n, radius, y),
                    ],
                    [0.0, up, 0.0],
                );
            }
        }
    });
    b.on(stone, WHITE, |part| {
        drum(
            part,
            [0.0, high - 0.4, 0.0],
            &[
                [0.0, 0.0],
                [radius + 0.4, 0.05],
                [radius + 0.4, 0.4],
                [radius - 0.6, 0.62],
                [0.0, 1.1],
            ],
            28,
        );
    });
    b.on(look::rust(), WHITE, |part| {
        for n in 0..8 {
            let [s, c] = sine_and_cosine((count(n) + 0.5) / 8.0 * std::f32::consts::TAU);
            part.tube(
                &[
                    ([c * (radius - 0.1), 0.0, s * (radius - 0.1)], 0.09),
                    ([c * (radius - 0.1), high - 0.4, s * (radius - 0.1)], 0.09),
                ],
                6,
            );
        }
    });
    b.weather(|at, faces| {
        let light = 1.0 - 0.3 * cloud(at, 2.4, 4) - if faces[1] < -0.5 { 0.42 } else { 0.0 };
        [light, light * 0.98, light * 0.95]
    });
    let mut far = Part::new(stone);
    drum(&mut far, [0.0; 3], &[[radius, 0.0], [radius, high]], 10);
    drum(
        &mut far,
        [0.0, high - 0.4, 0.0],
        &[[radius + 0.4, 0.0], [radius + 0.4, 0.4], [0.0, 1.1]],
        10,
    );
    let piece = Piece {
        far: vec![far],
        solid: vec![solid([-2.4, 0.0, -2.4], [2.4, high, 2.4])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// A low wall along Z 0 for the sides that nobody looks at, all decks high.
pub(super) fn side(name: Name, decks: usize, seed: u32) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let wide = 6.0 * MODULE;
    let high = DECK * count(decks) + 1.0;
    b.on(look::concrete(), WHITE, |part| {
        for level in 0..decks {
            let y = [DECK * count(level), DECK * count(level + 1)];
            for pair in places(0.0, wide, 3).collect::<Vec<_>>().windows(2) {
                field(part, WAY, [pair[0], pair[1]], y, 0.0, false);
            }
            slab(
                part,
                WAY,
                [0.0, wide],
                [y[1] - 0.1, y[1] + 0.05],
                [-0.05, 0.0],
            );
        }
        field(part, WAY, [0.0, wide], [high - 1.0, high], 0.0, false);
        field(part, WAY, [0.0, wide], [high - 1.0, high], 0.2, true);
        floor(part, WAY, [0.0, wide], high, [0.0, 0.2], true);
        end(part, WAY, 0.0, [0.0, high], [0.0, 0.2], false);
        end(part, WAY, wide, [0.0, high], [0.0, 0.2], true);
    });
    for level in 1..=decks {
        let shift = b.dice.from(0.0, 2.0);
        run(&mut b, WAY, [0.0, wide], [DECK * count(level), 1.7], shift);
    }
    weathered(&mut b, high, seed);
    let mut far = Part::new(look::concrete());
    field(&mut far, WAY, [0.0, wide], [0.0, high], 0.0, false);
    let piece = Piece {
        far: vec![far],
        solid: vec![solid([0.0; 3], [wide, high, 0.2])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}
