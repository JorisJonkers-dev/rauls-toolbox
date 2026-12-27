// SPDX-License-Identifier: GPL-3.0-only

//! The streets of the city: asphalt with its crown, walks of slabs with their kerbs, yards and the square. Their heights are
//! those of the map.

use super::look;
use crate::form::{Build, Flat, Point, Tint, WHITE, cloud, count, fade, quad};
use crate::kit::{MODULE, Material, Name, Part, Piece, State, Surface};
use crate::map::city::{CROWN, FLOOR, GUTTER, HALF, KERB, WALK};
use crate::map::noise::smooth;

/// A field of cells with a height for each corner and without a corner where the way says no.
fn lay(part: &mut Part, [wide, deep]: Flat, cells: [usize; 2], high: impl Fn(Flat) -> f32) {
    let at = |n: usize, m: usize| {
        [
            wide * count(n) / count(cells[0]),
            deep * count(m) / count(cells[1]),
        ]
    };
    let point = |[x, z]: Flat| -> Point { [x, high([x, z]), z] };
    let normal = |[x, z]: Flat| {
        let step = 0.15;
        let slope = |a: f32, b: f32| (b - a) / (2.0 * step);
        let dx = slope(high([x - step, z]), high([x + step, z]));
        let dz = slope(high([x, z - step]), high([x, z + step]));
        crate::form::unit([-dx, 1.0, -dz])
    };
    for n in 0..cells[0] {
        for m in 0..cells[1] {
            let corners = [at(n, m), at(n + 1, m), at(n + 1, m + 1), at(n, m + 1)];
            quad(part, corners.map(point), corners.map(normal), corners);
        }
    }
}

/// Films of sand and dust that the wind left on a floor.
fn drifts(b: &mut Build, [wide, deep]: Flat, high: impl Fn(Flat) -> f32, seed: u32) {
    let much = b.by([0.0, 0.2, 0.4, 0.75]);
    let cells = [count_of(wide / 0.9), count_of(deep / 0.9)];
    b.film(look::sand(), |part| {
        for n in 0..cells[0] {
            for m in 0..cells[1] {
                let at = |a: usize, c: usize| {
                    [
                        wide * count(n + a) / count(cells[0]),
                        deep * count(m + c) / count(cells[1]),
                    ]
                };
                let corners = [at(0, 0), at(1, 0), at(1, 1), at(0, 1)];
                let thick = corners.map(|[x, z]| {
                    // Nothing at the edge of a piece, where the next one begins.
                    let edge = (x.min(wide - x).min(z).min(deep - z) / 1.2).clamp(0.0, 1.0);
                    let patch = 0.7 * cloud([x, 2.0, z], 3.3, seed)
                        + 0.3 * cloud([x, 7.0, z], 0.9, seed + 1);
                    ((patch - 0.62 + 0.3 * much) * 2.4).clamp(0.0, 0.85) * edge
                });
                if thick.iter().all(|part| *part <= 0.01) {
                    continue;
                }
                let raised = corners.map(|[x, z]| [x, high([x, z]) + 0.012, z]);
                quad(
                    part,
                    raised,
                    [[0.0, 1.0, 0.0]; 4],
                    corners.map(|[x, z]| [x * 0.9 + z * 0.3, z * 0.9 - x * 0.3]),
                );
                fade(part, thick);
            }
        }
    });
}

/// Sand along the edge of a road that has no kerb any more, 7 modules of it along X: on the road, which is on the side of -Z,
/// and on the land, which is at 0. The road goes under in the last two of them, or in the first two when `back`.
pub(super) fn sand_along(name: Name, back: bool, seed: u32) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let [long, half] = [7.0 * MODULE, HALF * MODULE];
    let high = |[x, z]: Flat| {
        let road = if z < 0.0 {
            let part = (half + z) / half;
            CROWN + (GUTTER - CROWN) * part * part
        } else {
            GUTTER * (1.0 - z / 1.5)
        };
        let bank = (1.0 - z.abs() / 1.2).max(0.0);
        let on = if back { long - x } else { x };
        let left = 1.0 - smooth(on, 5.0 * MODULE + 0.8, 5.0 * MODULE + 3.0);
        road * left + 0.015 + 0.06 * bank * cloud([x, 1.0, z], 1.7, seed)
    };
    let thick = |[x, z]: Flat| {
        let wanders = 0.9 * (cloud([x, 4.0, 0.0], 2.3, seed + 1) - 0.5);
        let side = 1.0 - smooth((z - wanders).abs(), 0.25, 1.0);
        side * smooth(x.min(long - x), 0.0, 2.4)
    };
    b.film(look::sand(), |part| {
        let cells = [count_of(long / 0.6), 6];
        let at = |n: usize, m: usize| {
            [
                long * count(n) / count(cells[0]),
                3.0 * count(m) / count(cells[1]) - 1.5,
            ]
        };
        for n in 0..cells[0] {
            for m in 0..cells[1] {
                let corners = [at(n, m), at(n + 1, m), at(n + 1, m + 1), at(n, m + 1)];
                let points = corners.map(|[x, z]| [x, high([x, z]), z]);
                quad(part, points, [[0.0, 1.0, 0.0]; 4], corners);
                fade(part, corners.map(thick));
            }
        }
    });
    b.into_piece(Piece::new(name))
}

fn count_of(size: f32) -> usize {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a piece is small"
    )]
    let cells = size.ceil().max(1.0) as usize;
    cells
}

/// Stains of oil, soot and water on a road, darker where the cars stood.
fn stained(b: &mut Build, seed: u32) {
    b.weather(|at, _| {
        let large = cloud(at, 4.1, seed + 3);
        let fine = cloud(at, 0.8, seed + 4);
        let light = 0.98 - 0.26 * large - 0.12 * fine;
        [light * 1.02, light, light * 0.96]
    });
}

/// How high a walk is, so far from the wall.
fn walk_high(from: f32) -> f32 {
    FLOOR + (KERB - FLOOR) * (from / (WALK * MODULE)).clamp(0.0, 1.0)
}

/// So many modules of a walk along X. The walls are at Z 0, and the kerb is at its south.
pub(super) fn walk(name: Name, long: usize, seed: u32) -> Piece {
    let state = name.state;
    let mut b = Build::new(&name.piece, state);
    let [length, deep] = [count(long) * MODULE, WALK * MODULE];
    let kerb = 0.16;
    let slabs = look::slabs(state);
    let bad = b.by([0.0, 0.012, 0.03, 0.05]);
    // The slabs are 1 module long and there are 3 to the kerb. Each settled in its own way.
    let rows = 3;
    let wide = (deep - kerb) / count(rows);
    for n in 0..long {
        for m in 0..rows {
            let x = [count(n) * MODULE, count(n + 1) * MODULE];
            let z = [count(m) * wide, count(m + 1) * wide];
            let light = b.dice.from(0.80, 1.0);
            let lifts = [0; 4].map(|_| b.dice.from(-bad, bad * 0.6));
            if b.gone([0.0, 0.0, 0.03, 0.10]) {
                b.on(look::sand(), WHITE, |part| {
                    let four = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
                    quad(
                        part,
                        four.map(|[x, z]| [x, walk_high(z) - 0.06, z]),
                        [[0.0, 1.0, 0.0]; 4],
                        four,
                    );
                });
                continue;
            }
            let gap = 0.008;
            let four = [
                [x[0] + gap, z[0] + gap],
                [x[1] - gap, z[0] + gap],
                [x[1] - gap, z[1] - gap],
                [x[0] + gap, z[1] - gap],
            ];
            let at = |n: usize| [four[n][0], walk_high(four[n][1]) + lifts[n], four[n][1]];
            b.on(slabs, crate::form::grey(light), |part| {
                quad(
                    part,
                    [at(0), at(1), at(2), at(3)],
                    [[0.0, 1.0, 0.0]; 4],
                    four,
                );
            });
            b.on(slabs, [168, 156, 142], |part| {
                for (n, toward) in [
                    (0, [0.0, 0.0, -1.0]),
                    (1, [1.0, 0.0, 0.0]),
                    (2, [0.0, 0.0, 1.0]),
                    (3, [-1.0, 0.0, 0.0]),
                ] {
                    let [p, q] = [at(n), at((n + 1) % 4)];
                    let low = |p: Point| [p[0], p[1] - 0.09, p[2]];
                    crate::form::face(part, &[p, q, low(q), low(p)], toward);
                }
            });
        }
    }
    // Sand fills the joints to a finger below the slabs.
    b.on(look::sand(), [178, 168, 158], |part| {
        part.flat(&[
            [0.0, FLOOR - 0.03, 0.0],
            [0.0, KERB - 0.03, deep],
            [length, KERB - 0.03, deep],
            [length, FLOOR - 0.03, 0.0],
        ]);
    });
    kerb_stones(&mut b, long, deep, kerb);
    b.weather(|at, _| {
        let patch = cloud(at, 2.2, seed);
        let fine = cloud(at, 0.5, seed + 1);
        // Rain that ran down the wall leaves the foot of it dark.
        let foot = (1.0 - at[2] / 0.6).clamp(0.0, 1.0) * 0.25;
        let light = 1.0 - 0.24 * patch - 0.12 * fine - foot;
        [light * 1.01, light, light * 0.97]
    });
    drifts(
        &mut b,
        [length, deep - kerb],
        |[_, z]| walk_high(z) + bad * 0.5,
        seed + 5,
    );
    let mut far = Part::new(slabs);
    far.flat(&[
        [0.0, FLOOR, 0.0],
        [0.0, KERB, deep],
        [length, KERB, deep],
        [length, FLOOR, 0.0],
    ]);
    far.tint = vec![[200, 194, 184, 255]; far.at.len()];
    let piece = Piece {
        far: vec![far],
        solid: vec![crate::form::solid(
            [0.0, -0.2, 0.0],
            [length, FLOOR - 0.01, deep],
        )],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// The stones of a kerb, 6 feet long: some of them leaned out and some lost a corner.
fn kerb_stones(b: &mut Build, long: usize, deep: f32, kerb: f32) {
    let surface = Surface::new(Material::Kerb, State::Worn);
    let mut x = 0.0;
    while x < count(long) * MODULE - 0.1 {
        let end = (x + 1.5 * MODULE).min(count(long) * MODULE);
        if !b.gone([0.0, 0.0, 0.05, 0.15]) {
            let [out, sinks] = [b.dice.from(-0.01, 0.03), b.dice.from(-0.02, 0.0)];
            b.on(surface, WHITE, |part| {
                part.block(
                    [
                        f32::midpoint(x, end),
                        KERB - 0.15 + sinks,
                        deep - kerb / 2.0 + out,
                    ],
                    [(end - x) / 2.0 - 0.006, 0.15, kerb / 2.0],
                    0.02,
                );
            });
        }
        x = end;
    }
}

/// The corner of a walk. The corner of the walls is at 0, 0, and the walk goes from there to the east and to the south; its kerb
/// has a radius of 3 modules, as the crossings of the kit `streets` have it.
pub(super) fn walk_corner(name: Name, seed: u32) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let steps = 8;
    let mut rim = vec![[WALK * MODULE, 0.0]];
    rim.extend((0..=steps).map(|n| {
        let [sine, cosine] =
            crate::kit::sine_and_cosine(count(n) / count(steps) * std::f32::consts::FRAC_PI_2);
        [cosine, sine].map(|n| (0.5 + 3.0 * n) * MODULE)
    }));
    rim.push([0.0, WALK * MODULE]);
    let at = |[x, z]: Flat, part: f32, y: f32| -> Point { [x * part, y, z * part] };
    // The way out from a point of the kerb, and how much of the way to it is the kerb itself.
    let inner = 1.0 - 0.16 / (WALK * MODULE);
    let slabs = look::slabs(name.state);
    let mut light = 1.0;
    for (n, pair) in rim.windows(2).enumerate() {
        let [a, c] = [pair[0], pair[1]];
        if n % 3 == 1 {
            light = b.dice.from(0.82, 1.0);
        }
        for [from, to] in [[0.0, 0.36], [0.36, 0.7], [0.7, inner]] {
            let four = [(a, from), (a, to), (c, to), (c, from)];
            b.on(slabs, crate::form::grey(light), |part| {
                let points = four.map(|(p, t)| at(p, t, FLOOR + (KERB - FLOOR) * t));
                quad(
                    part,
                    points,
                    [[0.0, 1.0, 0.0]; 4],
                    points.map(|[x, _, z]| [x, z]),
                );
            });
        }
        let out = [a[1] - c[1], c[0] - a[0]].map(|n| -n);
        b.on(Surface::new(Material::Kerb, State::Worn), WHITE, |part| {
            let rise = [out[0], 0.0, out[1]];
            crate::form::face(
                part,
                &[
                    at(a, inner, KERB),
                    at(c, inner, KERB),
                    at(c, 0.996, KERB),
                    at(a, 0.996, KERB),
                ],
                [0.0, 1.0, 0.0],
            );
            crate::form::face(
                part,
                &[
                    at(a, 1.0, KERB - 0.02),
                    at(c, 1.0, KERB - 0.02),
                    at(c, 1.0, GUTTER - 0.15),
                    at(a, 1.0, GUTTER - 0.15),
                ],
                rise,
            );
            crate::form::face(
                part,
                &[
                    at(a, 0.996, KERB),
                    at(c, 0.996, KERB),
                    at(c, 1.0, KERB - 0.02),
                    at(a, 1.0, KERB - 0.02),
                ],
                [rise[0], 2.0, rise[2]],
            );
        });
    }
    stained(&mut b, seed);
    let size = WALK * MODULE * 0.78;
    let piece = Piece {
        solid: vec![crate::form::solid(
            [0.0, -0.2, 0.0],
            [size, FLOOR - 0.01, size],
        )],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// A trench over the whole road, 1 module long, in which somebody looked for a pipe. Plates of steel lie over a part of it.
pub(super) fn trench(name: Name) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let [long, wide] = [MODULE, 2.0 * crate::map::city::HALF * MODULE];
    let top = |z: f32| {
        let part = (z / wide * 2.0 - 1.0).clamp(-1.0, 1.0);
        crate::map::city::CROWN + (GUTTER - crate::map::city::CROWN) * part * part
    };
    b.on(
        Surface::new(Material::Gravel, State::Worn),
        [176, 160, 142],
        |part| {
            lay(part, [long, wide], [4, 18], |[x, z]| {
                let side = (x.min(long - x) / 0.3).clamp(0.0, 1.0);
                top(z) - side * (0.30 + 0.14 * cloud([x, 1.0, z], 0.8, 5))
            });
        },
    );
    b.on(look::rust(), WHITE, |part| {
        part.tube(
            &[
                ([0.55, top(0.6) - 0.30, 0.2], 0.11),
                ([0.6, top(5.5) - 0.32, 5.2], 0.11),
            ],
            9,
        );
        part.tube(
            &[
                ([0.62, top(6.4) - 0.33, 6.3], 0.11),
                ([0.5, top(10.0) - 0.3, 10.6], 0.11),
            ],
            9,
        );
        for (z, turn) in [(2.1, 0.04), (3.45, -0.05), (8.4, 0.09)] {
            let half = [long / 2.0 + 0.32, 0.012, 0.62];
            part.block_turned(
                [long / 2.0, top(z) + 0.016, z],
                half,
                0.004,
                &crate::write::Turn::new([0.0, turn, 0.0]),
            );
        }
    });
    let piece = Piece {
        solid: vec![crate::form::solid([0.0, -0.3, 0.0], [long, 0.06, wide])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// A yard, a lane or a square of so many modules, with its north-west corner at 0, 0.
pub(super) fn yard(name: Name, [wide, deep]: [usize; 2], of: (Surface, Tint), seed: u32) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let size = [count(wide) * MODULE, count(deep) * MODULE];
    let rough = b.by([0.0, 0.01, 0.025, 0.05]);
    let high = move |[x, z]: Flat| {
        let edge = (x.min(size[0] - x).min(z).min(size[1] - z) / 1.0).clamp(0.0, 1.0);
        FLOOR + edge * rough * (cloud([x, 1.0, z], 1.4, seed) * 2.0 - 1.4)
    };
    b.on(of.0, of.1, |part| {
        lay(part, size, [wide.div_ceil(2), deep.div_ceil(2)], high);
    });
    stained(&mut b, seed);
    drifts(&mut b, size, high, seed + 5);
    let mut far = Part::new(of.0);
    lay(&mut far, size, [1, 1], |_| FLOOR);
    far.tint = vec![[196, 190, 178, 255]; far.at.len()];
    let piece = Piece {
        far: vec![far],
        solid: vec![crate::form::solid(
            [0.0, -0.2, 0.0],
            [size[0], FLOOR - 0.005, size[1]],
        )],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}
