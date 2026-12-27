// SPDX-License-Identifier: GPL-3.0-only

//! The upper edge of a house and what stands on its roof: cornices and parapets, tar with puddles of sand, a tank of staves, a
//! little house over the stairs, ventilators.

use super::look;
use super::upper::{Style, weathered};
use super::wall::{THICK, Way, end, field, floor, slab};
use super::window::run;
use crate::form::{Build, Dice, Tint, WHITE, cloud, count, face, grey, grid, places, plus, solid};
use crate::kit::{MODULE, Name, Part, Piece, State, Surface, sine_and_cosine};

const WAY: Way = Way::Straight;
const WIDE: f32 = 6.0 * MODULE;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Edge {
    /// A cornice of pressed steel on brackets, in front of a wall of brick.
    Metal,
    /// A wall in steps with ribs of stone.
    Stepped,
    /// A roof of concrete that stands out.
    Ledge,
    /// A low wall with a stone on it.
    Coping,
    /// The upper edge of the tower and of the bank.
    Stone,
}

/// A step of an edge: from this height to that one, and how far it stands out.
type Step = [f32; 3];

impl Edge {
    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::Metal => "metal",
            Self::Stepped => "stepped",
            Self::Ledge => "ledge",
            Self::Coping => "coping",
            Self::Stone => "stone",
        }
    }

    const fn steps(self) -> &'static [Step] {
        match self {
            Self::Metal => &[
                [0.0, 0.14, 0.07],
                [0.14, 0.56, 0.035],
                [0.56, 0.68, 0.16],
                [0.68, 0.86, 0.46],
                [0.86, 0.98, 0.54],
                [0.98, 1.06, 0.60],
            ],
            Self::Stepped => &[[1.05, 1.18, 0.07]],
            Self::Ledge => &[[-0.02, 0.24, 0.72], [0.24, 0.34, 0.12]],
            Self::Coping => &[[0.72, 0.84, 0.06]],
            Self::Stone => &[
                [0.0, 0.22, 0.12],
                [0.22, 0.60, 0.05],
                [0.60, 0.80, 0.22],
                [0.80, 0.98, 0.30],
                [0.98, 1.30, 0.04],
                [1.30, 1.42, 0.10],
            ],
        }
    }

    fn surface(self, state: State) -> (Surface, Tint) {
        match self {
            Self::Metal => (look::enamel(state), [126, 146, 126]),
            Self::Ledge => (look::concrete(), WHITE),
            _ => (look::stone(), WHITE),
        }
    }

    /// How high the wall is behind it.
    const fn wall(self) -> f32 {
        match self {
            Self::Metal => 1.0,
            Self::Stepped => 1.05,
            Self::Ledge => 0.24,
            Self::Coping => 0.72,
            Self::Stone => 1.30,
        }
    }
}

/// 6 modules of the upper edge of a wall of this style.
pub(super) fn edge(name: Name, edge: Edge, style: Style, seed: u32) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let brick = style.wall(state);
    let steps = edge.steps();
    let out = edge.surface(state);
    let mut missing = [false; 6];
    for (n, gone) in missing.iter_mut().enumerate() {
        *gone = b.gone([0.0, 0.0, 0.14, 0.5]) && n > 0;
    }
    for (n, gone) in missing.iter().enumerate() {
        let u = [count(n) * MODULE, count(n + 1) * MODULE];
        // Bricks fell with what they held.
        let high = if *gone {
            edge.wall() * b.dice.from(0.15, 0.8)
        } else {
            edge.wall()
        };
        b.on(brick, WHITE, |part| {
            field(part, WAY, u, [0.0, high], 0.0, false);
            field(part, WAY, u, [0.0, high], THICK, true);
            floor(part, WAY, u, high, [0.0, THICK], true);
            end(part, WAY, u[0], [0.0, high], [0.0, THICK], false);
            end(part, WAY, u[1], [0.0, high], [0.0, THICK], true);
        });
        if *gone {
            continue;
        }
        b.on(out.0, out.1, |part| {
            for [low, top, far] in steps {
                slab(part, WAY, u, [*low, *top], [-far, 0.0]);
            }
            let [_, top, _] = steps[steps.len() - 1];
            if top > edge.wall() {
                slab(
                    part,
                    WAY,
                    u,
                    [edge.wall() + 0.002, top],
                    [0.0, THICK + 0.04],
                );
                field(part, WAY, u, [edge.wall(), top], THICK + 0.04, true);
            }
        });
        let middle = f32::midpoint(u[0], u[1]);
        match edge {
            Edge::Metal => b.on(out.0, out.1, |part| {
                for x in [middle - 0.3, middle + 0.3] {
                    slab(
                        part,
                        WAY,
                        [x - 0.07, x + 0.07],
                        [0.20, 0.68],
                        [-0.36, -0.03],
                    );
                    slab(
                        part,
                        WAY,
                        [x - 0.05, x + 0.05],
                        [0.10, 0.20],
                        [-0.20, -0.03],
                    );
                }
            }),
            Edge::Stone => b.on(out.0, out.1, |part| {
                for x in places(u[0] + 0.12, u[1] - 0.12, 4) {
                    slab(
                        part,
                        WAY,
                        [x - 0.07, x + 0.07],
                        [0.46, 0.60],
                        [-0.17, -0.04],
                    );
                }
            }),
            Edge::Stepped => {
                // The two in the middle rise above the others.
                let more = [0.0, 0.0, 0.62, 0.62, 0.0, 0.0][n];
                if more > 0.0 {
                    b.on(brick, WHITE, |part| {
                        slab(part, WAY, u, [1.18, 1.18 + more], [0.0, THICK]);
                        field(part, WAY, u, [1.18, 1.18 + more], THICK, true);
                    });
                    b.on(out.0, out.1, |part| {
                        slab(
                            part,
                            WAY,
                            u,
                            [1.18 + more, 1.3 + more],
                            [-0.07, THICK + 0.05],
                        );
                    });
                }
                b.on(out.0, look::TEAL, |part| {
                    for x in [middle - 0.3, middle, middle + 0.3] {
                        slab(
                            part,
                            WAY,
                            [x - 0.06, x + 0.06],
                            [0.2, 0.95 + more],
                            [-0.05, 0.0],
                        );
                    }
                });
            }
            Edge::Ledge | Edge::Coping => {}
        }
        if b.gone([0.3, 0.6, 0.9, 0.9]) {
            let long = b.dice.from(0.6, 1.9);
            let shift = b.dice.from(0.0, 2.0);
            run(&mut b, WAY, u, [0.0, long], shift);
        }
    }
    let high = steps
        .iter()
        .fold(0.0_f32, |most, [_, top, _]| most.max(*top));
    weathered(&mut b, high + 1.0, seed);
    let mut far = Part::new(brick);
    slab(&mut far, WAY, [0.0, WIDE], [0.0, high], [-0.2, THICK]);
    let piece = Piece {
        far: vec![far],
        solid: vec![solid([0.0; 3], [WIDE, edge.wall(), THICK])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// What closes two edges at an outer corner: they meet at 0, 0, with the front along +X and the side along +Z.
pub(super) fn corner(name: Name, edge: Edge) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let out = edge.surface(name.state);
    b.on(out.0, out.1, |part| {
        for [low, top, far] in edge.steps() {
            let [low, top] = [*low, *top];
            let at = |x: f32, z: f32, y: f32| [x, y, z];
            let far = -far;
            face(
                part,
                &[
                    at(far, far, low),
                    at(0.0, far, low),
                    at(0.0, far, top),
                    at(far, far, top),
                ],
                [0.0, 0.0, -1.0],
            );
            face(
                part,
                &[
                    at(far, far, low),
                    at(far, 0.0, low),
                    at(far, 0.0, top),
                    at(far, far, top),
                ],
                [-1.0, 0.0, 0.0],
            );
            for (y, up) in [(top, 1.0), (low, -1.0)] {
                face(
                    part,
                    &[
                        at(far, far, y),
                        at(0.0, far, y),
                        at(0.0, 0.0, y),
                        at(far, 0.0, y),
                    ],
                    [0.0, up, 0.0],
                );
            }
        }
    });
    weathered(&mut b, 2.0, 5);
    b.into_piece(Piece::new(name))
}

/// A flat roof of tar, so many modules wide and deep. Its corner is in the north-west.
pub(super) fn roof(name: Name, [wide, deep]: [f32; 2], seed: u32) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let [x, z] = [wide * MODULE - 0.2, deep * MODULE - 0.2];
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a roof is small"
    )]
    let cells = [(wide / 2.0) as usize, (deep / 2.0) as usize];
    b.on(look::tar(), [196, 190, 180], |part| {
        grid(
            part,
            [0.2, 0.02, 0.2],
            [[x - 0.2, 0.0, 0.0], [0.0, 0.0, z - 0.2]],
            cells,
            [0.0, 1.0, 0.0],
        );
    });
    b.weather(|at, _| {
        let sand = cloud(at, 3.4, seed);
        let light = 0.62 + 0.5 * sand;
        [light * 1.04, light, light * 0.92]
    });
    let mut far = Part::new(look::tar());
    far.flat(&[[0.0, 0.0, 0.0], [0.0, 0.0, z], [x, 0.0, z], [x, 0.0, 0.0]]);
    let piece = Piece {
        far: vec![far],
        solid: vec![solid([0.0, -0.2, 0.0], [x + 0.2, 0.02, z + 0.2])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// A tank of staves on legs of steel, with a roof like a hat. Its middle is at 0.
pub(super) fn tank(name: Name) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let [radius, foot, high] = [1.55, 2.6, 3.1];
    let iron = (look::rust(), WHITE);
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        super::ground::strut(
            &mut b,
            iron,
            [x * 1.15, 0.0, z * 1.15],
            [x, foot, z],
            [0.12, 0.12],
        );
        super::ground::strut(
            &mut b,
            iron,
            [x * 1.13, 0.25, z * 1.13],
            [-z * 1.02, foot - 0.2, x * 1.02],
            [0.03, 0.05],
        );
        super::ground::strut(
            &mut b,
            iron,
            [x * 1.0, foot, z * 1.0],
            [-z, foot, x],
            [0.10, 0.16],
        );
    }
    let round = 14;
    let point = |n: usize, r: f32| {
        let [sine, cosine] =
            sine_and_cosine(count(n % round) / count(round) * std::f32::consts::TAU);
        [cosine * r, sine * r]
    };
    for n in 0..round {
        if b.gone([0.0, 0.0, 0.08, 0.35]) {
            continue;
        }
        let [a, c] = [point(n, radius), point(n + 1, radius)];
        let light = b.dice.from(0.62, 1.0);
        let top = foot + high
            - if b.gone([0.0, 0.05, 0.2, 0.5]) {
                b.dice.from(0.2, 1.4)
            } else {
                0.0
            };
        let four = [
            [a[0], foot + 0.12, a[1]],
            [c[0], foot + 0.12, c[1]],
            [c[0], top, c[1]],
            [a[0], top, a[1]],
        ];
        let out = [a[0] + c[0], 0.0, a[1] + c[1]];
        b.patch(look::boards(), grey(light), |part| {
            // The staves stand up, so the picture is turned.
            face(part, &four, out);
            for uv in part.uv.iter_mut().rev().take(4) {
                *uv = [uv[1], uv[0]];
            }
            face(part, &four, out.map(|n| -n));
        });
        if !b.gone([0.0, 0.1, 0.4, 0.8]) {
            b.on(look::rust(), [190, 180, 170], |part| {
                let eaves = foot + high - 0.1;
                let [a, c] = [point(n, radius + 0.2), point(n + 1, radius + 0.2)];
                face(
                    part,
                    &[
                        [a[0], eaves, a[1]],
                        [c[0], eaves, c[1]],
                        [0.0, eaves + 1.05, 0.0],
                    ],
                    [out[0], 2.0, out[2]],
                );
                face(
                    part,
                    &[
                        [a[0], eaves, a[1]],
                        [c[0], eaves, c[1]],
                        [0.0, eaves + 1.0, 0.0],
                    ],
                    [0.0, -1.0, 0.0],
                );
            });
        }
    }
    for y in [0.35, 1.0, 1.7, 2.4, 2.95] {
        b.on(iron.0, iron.1, |part| {
            let hoop: Vec<_> = (0..=round)
                .map(|n| {
                    let [x, z] = point(n, radius + 0.012);
                    ([x, foot + y, z], 0.02)
                })
                .collect();
            part.tube(&hoop, 4);
        });
    }
    weathered(&mut b, 9.0, 21);
    let mut far = Part::new(look::boards());
    far.tube(
        &[
            ([0.0, foot, 0.0], radius),
            ([0.0, foot + high, 0.0], radius),
            ([0.0, foot + high + 1.0, 0.0], 0.0),
        ],
        8,
    );
    let piece = Piece {
        far: vec![far],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// The house over the stairs, with a door that nobody closed, and ventilators beside it.
pub(super) fn stairhouse(name: Name, seed: u32) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let [w, d, h] = [2.0 * MODULE, 2.5 * MODULE, 2.7];
    b.on(look::brick(state), WHITE, |part| {
        for (from, right, toward) in [
            ([0.0, 0.0, 0.0], [w, 0.0, 0.0], [0.0, 0.0, -1.0]),
            ([0.0, 0.0, d], [w, 0.0, 0.0], [0.0, 0.0, 1.0]),
            ([0.0, 0.0, 0.0], [0.0, 0.0, d], [-1.0, 0.0, 0.0]),
            ([w, 0.0, 0.0], [0.0, 0.0, d], [1.0, 0.0, 0.0]),
        ] {
            grid(part, from, [right, [0.0, h, 0.0]], [2, 2], toward);
        }
    });
    b.on(look::stone(), WHITE, |part| {
        part.block(
            [w / 2.0, h + 0.06, d / 2.0],
            [w / 2.0 + 0.1, 0.07, d / 2.0 + 0.1],
            0.02,
        );
    });
    b.on(look::enamel(State::Broken), look::DARK, |part| {
        part.block([w / 2.0, 1.05, -0.02], [0.45, 1.05, 0.03], 0.01);
    });
    let mut dice = Dice::new("vents", state);
    for (x, z) in [(w + 1.6, 0.8), (w + 2.7, 2.4), (-1.5, 2.0)] {
        let high = dice.from(0.7, 1.2);
        b.on(look::rust(), [220, 214, 206], |part| {
            part.tube(
                &[
                    ([x, 0.0, z], 0.16),
                    ([x, high, z], 0.16),
                    ([x, high, z], 0.34),
                    ([x, high + 0.16, z], 0.30),
                    ([x, high + 0.3, z], 0.0),
                ],
                8,
            );
        });
    }
    b.on(look::enamel(State::Broken), [176, 178, 170], |part| {
        part.block([w + 2.0, 0.55, d + 0.6], [0.8, 0.5, 0.55], 0.03);
    });
    weathered(&mut b, 6.0, seed);
    let mut far = Part::new(look::brick(state));
    far.block(
        [w / 2.0, h / 2.0, d / 2.0],
        [w / 2.0, h / 2.0, d / 2.0],
        0.0,
    );
    let piece = Piece {
        far: vec![far],
        solid: vec![solid([0.0; 3], [w, h, d])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// A mast with crossbars and wires, as a house had it that wanted to hear and to see.
pub(super) fn mast(name: Name, high: f32) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let lean = b.by([0.0, 0.03, 0.10, 0.22]);
    let top = [high * lean, high, 0.0];
    b.on(look::rust(), WHITE, |part| {
        part.tube(&[([0.0; 3], 0.05), (top, 0.022)], 5);
        for (t, half) in [(0.98, 0.8), (0.90, 1.1), (0.82, 0.95), (0.6, 0.6)] {
            let at = top.map(|n| n * t);
            part.tube(
                &[
                    (plus(at, [0.0, 0.0, 1.0], -half), 0.012),
                    (plus(at, [0.0, 0.0, 1.0], half), 0.012),
                ],
                4,
            );
        }
        for (x, z) in [(-1.6, -1.2), (1.6, -1.2), (0.0, 1.9)] {
            part.tube(&[(top.map(|n| n * 0.8), 0.006), ([x, 0.0, z], 0.006)], 3);
        }
    });
    b.into_piece(Piece::new(name))
}

/// A quarter of a round roof, whose corner would be at 0, 0, with its ledge.
pub(super) fn roof_round(name: Name, radius: f32) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let way = Way::Round(radius);
    let long = way.long(0.0);
    let steps = 14;
    b.on(look::tar(), [196, 190, 180], |part| {
        let rim: Vec<_> = places(0.0, long, steps)
            .map(|u| way.at([u, 0.02], 0.2))
            .collect();
        for pair in rim.windows(2) {
            face(
                part,
                &[[radius, 0.02, radius], pair[0], pair[1]],
                [0.0, 1.0, 0.0],
            );
        }
    });
    b.on(look::concrete(), WHITE, |part| {
        slab(part, way, [0.0, long], [-0.02, 0.24], [-0.72, 0.0]);
        slab(part, way, [0.0, long], [0.24, 0.34], [-0.12, THICK]);
        field(part, way, [0.0, long], [0.0, 0.34], THICK, true);
    });
    weathered(&mut b, 1.6, 4);
    let mut far = Part::new(look::concrete());
    slab(&mut far, way, [0.0, long], [-0.02, 0.3], [-0.6, 0.0]);
    let piece = Piece {
        far: vec![far],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}
