// SPDX-License-Identifier: GPL-3.0-only

//! What the people of the city believed in: fins that point up, globes with rings, and spires. The crown of the tower, and the
//! statue in the fountain.

use super::look;
use super::upper::weathered;
use crate::form::{
    Build, GROUND, Point, Tint, WHITE, band, bend, count, face, fade, places, quad, solid,
};
use crate::kit::{MODULE, Name, Part, Piece, State, Surface, sine_and_cosine};

/// A fin that stands on a circle: its outline as pairs of how far it is from the middle and how high, inside and outside.
struct Fin<'a> {
    outer: &'a [[f32; 2]],
    inner: &'a [[f32; 2]],
    thick: f32,
}

/// Draws a fin at an angle round the middle.
fn fin(part: &mut Part, one: &Fin<'_>, angle: f32) {
    let [sine, cosine] = sine_and_cosine(angle);
    let at = |[r, y]: [f32; 2], side: f32| -> Point {
        let w = one.thick / 2.0 * side;
        [cosine * r - sine * w, y, sine * r + cosine * w]
    };
    let across = [-sine, 0.0, cosine];
    for n in 0..one.outer.len() - 1 {
        let [a, b, c, d] = [
            one.outer[n],
            one.outer[n + 1],
            one.inner[n + 1],
            one.inner[n],
        ];
        for side in [-1.0, 1.0] {
            face(
                part,
                &[a, b, c, d].map(|p| at(p, side)),
                across.map(|n| n * side),
            );
        }
        face(
            part,
            &[at(a, -1.0), at(b, -1.0), at(b, 1.0), at(a, 1.0)],
            [cosine, 0.2, sine],
        );
        face(
            part,
            &[at(d, -1.0), at(c, -1.0), at(c, 1.0), at(d, 1.0)],
            [-cosine, -0.2, -sine],
        );
    }
    let last = one.outer.len() - 1;
    face(
        part,
        &[
            at(one.outer[last], -1.0),
            at(one.outer[last], 1.0),
            at(one.inner[last], 1.0),
            at(one.inner[last], -1.0),
        ],
        [0.0, 1.0, 0.0],
    );
}

/// A hoop about a place, leaning.
pub(super) fn hoop(
    part: &mut Part,
    at: Point,
    radius: f32,
    thick: f32,
    lean: [f32; 2],
    sides: u32,
) {
    let path: Vec<(Point, f32)> = places(0.0, std::f32::consts::TAU, 28)
        .map(|angle| {
            let [sine, cosine] = sine_and_cosine(angle);
            let [x, z] = [cosine * radius, sine * radius];
            (
                [at[0] + x, at[1] + x * lean[0] + z * lean[1], at[2] + z],
                thick,
            )
        })
        .collect();
    part.tube(&path, sides);
}

/// A globe of ribs with sheets between them, some of which fell.
fn globe(b: &mut Build, at: Point, radius: f32, sheets: (Surface, Tint), ribs: (Surface, Tint)) {
    let [round, high] = [12, 6];
    let point = |n: usize, m: usize, r: f32| {
        let [s, c] = sine_and_cosine(count(n) / count(round) * std::f32::consts::TAU);
        let [t, u] = sine_and_cosine((count(m) / count(high) - 0.5) * std::f32::consts::PI);
        [at[0] + c * u * r, at[1] + t * r, at[2] + s * u * r]
    };
    for n in 0..round {
        for m in 0..high {
            if b.gone([0.0, 0.08, 0.28, 0.6]) {
                continue;
            }
            let four = [
                point(n, m, radius),
                point(n + 1, m, radius),
                point(n + 1, m + 1, radius),
                point(n, m + 1, radius),
            ];
            let normal = |p: Point| crate::form::unit([0, 1, 2].map(|n| p[n] - at[n]));
            b.on(sheets.0, sheets.1, |part| {
                let uv = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]
                    .map(|[u, v]| [u + count(n), v + count(m)]);
                quad(part, four, four.map(normal), uv);
            });
        }
    }
    b.on(ribs.0, ribs.1, |part| {
        for n in 0..round {
            let path: Vec<_> = (0..=high)
                .map(|m| (point(n, m, radius * 1.01), radius * 0.028))
                .collect();
            part.tube(&path, 4);
        }
        for m in 1..high {
            let path: Vec<_> = (0..=round)
                .map(|n| (point(n, m, radius * 1.01), radius * 0.022))
                .collect();
            part.tube(&path, 4);
        }
    });
}

/// A drum with eight sides or more, from its foot to its head.
pub(super) fn drum(part: &mut Part, at: Point, section: &[[f32; 2]], sides: usize) {
    // The line has no width of its own, so that the section says how far everything is from the middle.
    let line = bend([at[0], at[2]], 0.001, [0.0, std::f32::consts::TAU], sides);
    let lifted: Vec<_> = section.iter().map(|[r, y]| [*r, y + at[1]]).collect();
    let line: Vec<_> = line
        .into_iter()
        .map(|step| crate::form::Step {
            long: step.long * 1000.0 * section[0][0],
            ..step
        })
        .collect();
    band(part, &GROUND, &line, &lifted);
}

/// The crown of the tower. Its middle is at 0.
pub(super) fn crown(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let stone = (look::stone(), WHITE);
    let bronze = (look::enamel(name.state), look::VERDIGRIS);
    // Three steps with ribs.
    let mut foot = 0.0;
    for (half, high) in [
        (4.6 * MODULE, 1.6),
        (3.7 * MODULE, 2.6),
        (2.8 * MODULE, 3.4),
    ] {
        b.on(stone.0, stone.1, |part| {
            part.block(
                [0.0, foot + high / 2.0, 0.0],
                [half, high / 2.0, half],
                0.05,
            );
            part.block(
                [0.0, foot + high + 0.1, 0.0],
                [half + 0.12, 0.12, half + 0.12],
                0.03,
            );
            for side in 0..4 {
                let angle = count(side) * std::f32::consts::FRAC_PI_2;
                let [s, c] = sine_and_cosine(angle);
                for x in places(-half + 0.5, half - 0.5, 6) {
                    let at = [c * x + s * half, foot + high / 2.0 + 0.15, c * half - s * x];
                    let half = if side % 2 == 0 {
                        [0.16, high / 2.0 + 0.1, 0.14]
                    } else {
                        [0.14, high / 2.0 + 0.1, 0.16]
                    };
                    part.block(at, half, 0.0);
                }
            }
        });
        foot += high + 0.2;
    }
    // Four fins of green bronze, one of which broke in its middle.
    let outer = [
        [5.6, 0.0],
        [4.9, 3.0],
        [3.9, 7.0],
        [2.7, 11.0],
        [1.55, 14.2],
    ];
    let inner = [
        [3.6, 0.0],
        [3.2, 3.0],
        [2.6, 7.0],
        [1.9, 11.0],
        [1.25, 14.2],
    ];
    for n in 0..4_u8 {
        let all = if n == 1 && b.is(State::Broken) { 3 } else { 5 };
        let angle = (f32::from(n) + 0.5) * std::f32::consts::FRAC_PI_2;
        b.on(bronze.0, bronze.1, |part| {
            fin(
                part,
                &Fin {
                    outer: &outer[..all],
                    inner: &inner[..all],
                    thick: 0.42,
                },
                angle,
            );
        });
        b.on(look::enamel(name.state), look::BRONZE, |part| {
            fin(
                part,
                &Fin {
                    outer: &outer[..all]
                        .iter()
                        .map(|[r, y]| [r + 0.1, *y])
                        .collect::<Vec<_>>(),
                    inner: &outer[..all]
                        .iter()
                        .map(|[r, y]| [r - 0.25, *y])
                        .collect::<Vec<_>>(),
                    thick: 0.62,
                },
                angle,
            );
        });
    }
    // The lantern between them.
    b.on(look::glass(), WHITE, |part| {
        drum(part, [0.0, foot, 0.0], &[[1.5, 0.0], [1.5, 3.4]], 12);
    });
    b.on(bronze.0, bronze.1, |part| {
        for n in 0..12 {
            let [s, c] = sine_and_cosine(count(n) / 12.0 * std::f32::consts::TAU);
            part.tube(
                &[
                    ([c * 1.52, foot, s * 1.52], 0.06),
                    ([c * 1.52, foot + 3.4, s * 1.52], 0.06),
                ],
                4,
            );
        }
        drum(
            part,
            [0.0, foot + 3.4, 0.0],
            &[[1.5, 0.0], [2.0, 0.05], [2.0, 0.3], [1.4, 0.7], [0.5, 1.3]],
            16,
        );
    });
    let top = 15.6;
    globe(
        &mut b,
        [0.0, top, 0.0],
        1.75,
        (look::enamel(name.state), look::VERDIGRIS),
        (look::enamel(name.state), look::BRONZE),
    );
    b.on(look::enamel(name.state), look::AMBER, |part| {
        hoop(part, [0.0, top, 0.0], 3.3, 0.13, [0.22, 0.1], 6);
        hoop(part, [0.0, top, 0.0], 2.7, 0.07, [0.22, 0.1], 5);
    });
    let lean = b.by([0.0, 0.0, 0.05, 0.3]);
    b.on(look::steel(), WHITE, |part| {
        let from = top + 1.7;
        part.tube(
            &[
                ([0.0, from, 0.0], 0.22),
                ([lean * 3.0, from + 4.0, 0.0], 0.13),
                ([lean * 8.0, from + 9.0, 0.0], 0.03),
            ],
            7,
        );
        for (y, r) in [(1.0, 0.75), (2.2, 0.55), (3.3, 0.38)] {
            drum(
                part,
                [lean * y * 0.75, from + y, 0.0],
                &[[0.1, -0.12], [r, 0.0], [0.1, 0.12]],
                12,
            );
        }
    });
    weathered(&mut b, 30.0, 17);
    let mut far = Part::new(look::stone());
    far.block([0.0, 4.0, 0.0], [3.6 * MODULE, 4.0, 3.6 * MODULE], 0.0);
    let mut green = Part::new(look::enamel(State::Kept));
    for n in 0..4_u8 {
        fin(
            &mut green,
            &Fin {
                outer: &outer,
                inner: &inner,
                thick: 0.42,
            },
            (f32::from(n) + 0.5) * std::f32::consts::FRAC_PI_2,
        );
    }
    green.tube(
        &[
            ([0.0, top - 1.7, 0.0], 0.4),
            ([0.0, top, 0.0], 1.75),
            ([0.0, top + 1.7, 0.0], 0.3),
            ([0.0, top + 10.0, 0.0], 0.05),
        ],
        6,
    );
    green.tint = vec![[128, 170, 152, 255]; green.at.len()];
    let piece = Piece {
        far: vec![far, green],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// The statue in the fountain: three blades of bronze that rise round a globe with its ring. One of them broke off.
pub(super) fn statue(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    b.on(look::stone(), WHITE, |part| {
        drum(
            part,
            [0.0; 3],
            &[
                [1.7, 0.0],
                [1.7, 0.42],
                [1.62, 0.5],
                [1.25, 0.5],
                [1.15, 1.35],
                [1.25, 1.45],
                [1.25, 1.6],
                [0.0, 1.62],
            ],
            12,
        );
    });
    let steps = 9;
    let line = |t: f32| {
        [
            1.0 + 1.5 * (t * std::f32::consts::PI * 0.82).min(1.6) * (1.0 - t * 0.55),
            1.55 + 6.4 * t,
        ]
    };
    let outer: Vec<[f32; 2]> = places(0.0, 1.0, steps).map(line).collect();
    let inner: Vec<[f32; 2]> = places(0.0, 1.0, steps)
        .map(|t| {
            let [r, y] = line(t);
            [r - 0.72 * (1.0 - t) - 0.05, y + 0.12]
        })
        .collect();
    for n in 0..3_u8 {
        let all = if n == 1 && b.is(State::Worn) {
            5
        } else {
            steps + 1
        };
        let angle = f32::from(n) * std::f32::consts::TAU / 3.0 + 0.4;
        b.on(look::enamel(name.state), look::VERDIGRIS, |part| {
            fin(
                part,
                &Fin {
                    outer: &outer[..all],
                    inner: &inner[..all],
                    thick: 0.16,
                },
                angle,
            );
        });
    }
    let middle = [0.0, 4.6, 0.0];
    b.on(look::enamel(name.state), look::BRONZE, |part| {
        part.tube(&[([0.0, 1.6, 0.0], 0.16), ([0.0, 3.5, 0.0], 0.09)], 8);
    });
    globe(
        &mut b,
        middle,
        1.05,
        (look::enamel(name.state), [176, 142, 86]),
        (look::enamel(name.state), look::BRONZE),
    );
    b.on(look::enamel(name.state), look::VERDIGRIS, |part| {
        hoop(part, middle, 1.75, 0.07, [0.35, -0.12], 6);
    });
    weathered(&mut b, 12.0, 3);
    // Rain has drawn green lines from the bronze down the stone.
    let piece = Piece {
        solid: vec![solid([-1.2, 0.0, -1.2], [1.2, 1.6, 1.2])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// The basin round it, dry, with what the wind and the people left in it.
pub(super) fn fountain(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let stone = look::stone();
    let radius = 4.6 * MODULE;
    b.on(stone, WHITE, |part| {
        // Two steps, the wall with its rim, and the inside of it.
        drum(
            part,
            [0.0; 3],
            &[
                [radius + 0.75, -0.1],
                [radius + 0.75, 0.15],
                [radius + 0.35, 0.15],
                [radius + 0.35, 0.30],
                [radius, 0.30],
                [radius, 0.72],
                [radius + 0.08, 0.74],
                [radius + 0.08, 0.86],
                [radius - 0.42, 0.86],
                [radius - 0.42, 0.74],
                [radius - 0.34, 0.72],
                [radius - 0.34, 0.10],
            ],
            36,
        );
        drum(
            part,
            [0.0, 0.05, 0.0],
            &[[2.9, 0.0], [2.9, 0.4], [2.8, 0.45], [1.6, 0.45]],
            24,
        );
    });
    b.on(look::stone(), look::TEAL, |part| {
        drum(
            part,
            [0.0, 0.06, 0.0],
            &[[radius - 0.3, 0.0], [2.0, 0.02]],
            24,
        );
    });
    b.film(look::sand(), |part| {
        for n in 0..24 {
            let at = |n: usize, r: f32| {
                let [s, c] = sine_and_cosine(count(n) / 24.0 * std::f32::consts::TAU);
                [c * r, s * r]
            };
            for [from, to] in [[2.8, 3.6], [3.6, 4.5], [4.5, radius - 0.36]] {
                let four = [at(n, from), at(n, to), at(n + 1, to), at(n + 1, from)];
                let high = |[x, z]: [f32; 2]| {
                    0.09 + 0.24
                        * (crate::form::cloud([x, 0.0, z], 2.4, 5) - 0.35).max(0.0)
                        * (1.0 + (x + z) * 0.13).max(0.2)
                };
                quad(
                    part,
                    four.map(|p| [p[0], high(p), p[1]]),
                    [[0.0, 1.0, 0.0]; 4],
                    four,
                );
                fade(
                    part,
                    four.map(|[x, z]| {
                        ((crate::form::cloud([x, 0.0, z], 2.4, 5) - 0.3) * 3.5).clamp(0.0, 1.0)
                    }),
                );
            }
        }
    });
    b.on(look::rust(), WHITE, |part| {
        for n in 0..12 {
            let [s, c] = sine_and_cosine((count(n) + 0.3) / 12.0 * std::f32::consts::TAU);
            part.tube(
                &[
                    ([c * 3.5, 0.05, s * 3.5], 0.035),
                    ([c * 3.42, 0.5, s * 3.42], 0.03),
                ],
                5,
            );
        }
    });
    weathered(&mut b, 6.0, 9);
    let piece = Piece {
        solid: vec![solid([-radius, 0.0, -radius], [radius, 0.3, radius])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}
