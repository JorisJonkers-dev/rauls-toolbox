// SPDX-License-Identifier: GPL-3.0-only

//! What is left where a part of a house fell: floors that end in the air and hang from their steel, the rooms behind them with
//! their wallpaper, and the heap at the foot.

use super::ground::strut;
use super::look;
use super::upper::weathered;
use super::wall::THICK;
use crate::form::{
    Build, Flat, Point, Tint, WHITE, cloud, count, face, fill, grey, grid, places, quad, solid,
};
use crate::kit::{MODULE, Name, Part, Piece};

/// The paint and the paper of the rooms, one after the other.
const PAPERS: [Tint; 6] = [
    [168, 186, 168],
    [206, 170, 126],
    [150, 166, 178],
    [196, 138, 120],
    [204, 196, 160],
    [140, 156, 132],
];

/// The floors behind a corner that fell. The corner of the house is at 0, 0, its front goes along X and its side along Z, and the
/// rooms are 6 modules deep. `keeps` says how far from the corner the lowest floor ends and how much farther each one above.
pub(super) fn floors(name: Name, levels: usize, each: f32, keeps: Flat) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let size = 6.0 * MODULE;
    for level in 0..=levels {
        let y = each * count(level);
        let cut = keeps[0] + keeps[1] * count(level);
        let steps = 9;
        // The broken edge goes aslant from one wall to the other.
        let mut edge: Vec<Flat> = places(0.0, 1.0, steps)
            .map(|t| {
                let rough = b.dice.from(-0.55, 0.55) * if t > 0.0 && t < 1.0 { 1.0 } else { 0.0 };
                let bow = 1.0 - 0.7 * t * (1.0 - t);
                let [x, z] = [cut * (1.0 - t) * bow + rough, cut * t * bow + rough * 0.7];
                [x.clamp(THICK, size), z.clamp(THICK, size)]
            })
            .collect();
        if cut >= 1.95 * size {
            continue;
        }
        if cut > size {
            edge.retain(|[x, z]| *x < size - 0.02 || *z < size - 0.02);
        }
        let mut outline: Vec<Point> = edge.iter().map(|[x, z]| [*x, y, *z]).collect();
        outline.extend(
            [[THICK, y, size], [size, y, size], [size, y, THICK]]
                .into_iter()
                .filter(|p| p[0] >= cut || p[2] >= cut || (p[0] > 1.0 && p[2] > 1.0)),
        );
        let below = |p: &Point| [p[0], p[1] - 0.26, p[2]];
        let top = if level == levels {
            look::tar()
        } else {
            look::boards()
        };
        b.on(top, [150, 142, 132], |part| {
            fill(part, &outline, [0.0, 1.0, 0.0]);
        });
        let low: Vec<Point> = outline.iter().map(below).collect();
        b.on(look::concrete(), [176, 170, 160], |part| {
            fill(part, &low, [0.0, -1.0, 0.0]);
        });
        for pair in edge.windows(2) {
            let [a, c] = [[pair[0][0], y, pair[0][1]], [pair[1][0], y, pair[1][1]]];
            b.on(look::concrete(), [214, 206, 196], |part| {
                face(part, &[a, c, below(&c), below(&a)], [-1.0, 0.0, -1.0]);
            });
            // Steel that was in the concrete.
            for _ in 0..2 {
                let t = b.dice.roll();
                let from = [a[0] + (c[0] - a[0]) * t, y - 0.12, a[2] + (c[2] - a[2]) * t];
                let long = b.dice.from(0.2, 1.1);
                let [dx, dz, drop] = [
                    -b.dice.from(0.4, 0.9),
                    -b.dice.from(0.4, 0.9),
                    b.dice.from(0.05, 0.8),
                ];
                let middle = [
                    from[0] + dx * long * 0.5,
                    from[1] - 0.05,
                    from[2] + dz * long * 0.5,
                ];
                let end = [
                    from[0] + dx * long * 0.8,
                    from[1] - drop * long,
                    from[2] + dz * long * 0.8,
                ];
                b.on(look::rust(), WHITE, |part| {
                    part.tube(&[(from, 0.013), (middle, 0.013), (end, 0.011)], 3);
                });
            }
        }
        if level == levels {
            continue;
        }
        // The two walls of the rooms, and one between them.
        let paper = PAPERS[(level * 2 + levels) % PAPERS.len()];
        let other = PAPERS[(level * 2 + levels + 1) % PAPERS.len()];
        let high = each - 0.26;
        b.on(look::plaster(), paper, |part| {
            grid(
                part,
                [THICK, y, size - 0.02],
                [[size * 0.52 - THICK, 0.0, 0.0], [0.0, high, 0.0]],
                [3, 2],
                [0.0, 0.0, -1.0],
            );
            grid(
                part,
                [size - 0.02, y, THICK],
                [[0.0, 0.0, size - THICK], [0.0, high, 0.0]],
                [5, 2],
                [-1.0, 0.0, 0.0],
            );
        });
        b.on(look::plaster(), other, |part| {
            grid(
                part,
                [size * 0.52, y, size - 0.02],
                [[size * 0.48, 0.0, 0.0], [0.0, high, 0.0]],
                [3, 2],
                [0.0, 0.0, -1.0],
            );
        });
        let from = (cut * 0.82 - size * 0.4).max(size * 0.35);
        if from < size - 0.8 {
            b.on(look::plaster(), other, |part| {
                let x = size * 0.52;
                let broken = [
                    [x, y, size],
                    [x, y, from + 0.4],
                    [x, y + high * 0.45, from],
                    [x, y + high * 0.7, from + 0.5],
                    [x, y + high, from + 0.2],
                    [x, y + high, size],
                ];
                face(part, &broken, [-1.0, 0.0, 0.0]);
                face(
                    part,
                    &broken.map(|[x, y, z]| [x + 0.12, y, z]),
                    [1.0, 0.0, 0.0],
                );
            });
        }
        // A door to the rest of the house, which is dark.
        b.on(look::enamel(b.state), [28, 26, 25], |part| {
            let x = size - 0.04;
            face(
                part,
                &[
                    [x, y, size * 0.66],
                    [x, y, size * 0.66 + 0.9],
                    [x, y + 2.1, size * 0.66 + 0.9],
                    [x, y + 2.1, size * 0.66],
                ],
                [-1.0, 0.0, 0.0],
            );
        });
    }
    // Columns and beams of steel stand where the corner was, as far as they hold.
    let iron = (look::rust(), WHITE);
    let reach = each * count(levels) * 0.62;
    strut(
        &mut b,
        iron,
        [0.7, 0.0, 0.7],
        [0.75, reach * 0.55, 0.72],
        [0.24, 0.24],
    );
    strut(
        &mut b,
        iron,
        [0.75, reach * 0.55, 0.72],
        [1.5, reach * 0.9, 0.2],
        [0.2, 0.2],
    );
    strut(
        &mut b,
        iron,
        [0.72, each, 0.72],
        [size, each - 0.2, 0.72],
        [0.14, 0.26],
    );
    strut(
        &mut b,
        iron,
        [0.72, each, 0.72],
        [0.72, each - 0.2, size],
        [0.14, 0.26],
    );
    strut(
        &mut b,
        iron,
        [size, each * 2.0 - 0.2, 0.72],
        [size * 0.4, each * 2.0 - 1.3, 0.5],
        [0.14, 0.26],
    );
    b.weather(|at, faces| {
        let light = 1.0 - 0.35 * cloud(at, 1.6, 8) - if faces[1] < -0.5 { 0.3 } else { 0.0 };
        // Far from the edge there is less light.
        let deep = ((at[0].min(at[2]) - 2.5) / 7.0).clamp(0.0, 0.5);
        let light = light * (1.0 - deep);
        [light, light * 0.97, light * 0.93]
    });
    let mut far = Part::new(look::concrete());
    for level in 1..=levels {
        far.block(
            [size * 0.72, each * count(level) - 0.13, size * 0.72],
            [size * 0.28, 0.13, size * 0.28],
            0.0,
        );
    }
    far.tint = vec![[120, 112, 104, 255]; far.at.len()];
    let mut back = Part::new(look::brick(b.state));
    back.flat(&[
        [size, 0.0, 0.0],
        [0.0, 0.0, size],
        [0.0, each * count(levels), size],
        [size, each * count(levels), 0.0],
    ]);
    back.tint = vec![[96, 88, 82, 255]; back.at.len()];
    let piece = Piece {
        far: vec![far, back],
        solid: vec![solid([size * 0.6, 0.0, size * 0.6], [size, 3.0, size])],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}

/// The heap at the foot of a wall that fell: brick, slabs of floors with their steel, and beams. Its middle is at 0.
pub(super) fn heap(name: Name, radius: f32, high: f32, seed: u32) -> Piece {
    let mut b = Build::new(&name.piece, name.state);
    let top = move |[x, z]: Flat| {
        let from = (x * x + z * z).sqrt() / radius;
        let rough = 0.62 * cloud([x, 0.0, z], 2.1, seed) + 0.38 * cloud([x, 4.0, z], 0.7, seed + 1);
        let slope = (1.0 - from * (0.8 + 0.5 * cloud([x, 9.0, z], 3.0, seed + 2))).max(0.0);
        // A little steeper at its foot than a cone.
        let slope = 0.7 * slope + 0.3 * slope.sqrt();
        high * slope * (0.55 + 0.75 * rough) - 0.03
    };
    let cells = 14;
    let step = 2.0 * radius / count(cells);
    b.on(look::rubble(), [222, 200, 182], |part| {
        for n in 0..cells {
            for m in 0..cells {
                let corners = [(0, 0), (1, 0), (1, 1), (0, 1)]
                    .map(|(a, c)| [count(n + a) * step - radius, count(m + c) * step - radius]);
                if corners.iter().all(|at| top(*at) <= 0.0) {
                    continue;
                }
                let normal = |[x, z]: Flat| {
                    let slope = |a: f32, c: f32| (a - c) / 0.6;
                    crate::form::unit([
                        slope(top([x - 0.3, z]), top([x + 0.3, z])),
                        1.0,
                        slope(top([x, z - 0.3]), top([x, z + 0.3])),
                    ])
                };
                quad(
                    part,
                    corners.map(|[x, z]| [x, top([x, z]), z]),
                    corners.map(normal),
                    corners,
                );
            }
        }
    });
    let spot = |b: &mut Build, reach: f32| {
        let angle = b.dice.from(0.0, std::f32::consts::TAU);
        let from = b.dice.roll().sqrt() * reach * radius;
        let [s, c] = crate::kit::sine_and_cosine(angle);
        [c * from, s * from]
    };
    // The dust of it lies far around and gets thin.
    b.film(look::sand(), |part| {
        let ring = 18;
        let at = |n: usize, r: f32| {
            let [s, c] =
                crate::kit::sine_and_cosine(count(n) / count(ring) * std::f32::consts::TAU);
            let r = r * radius * (0.92 + 0.16 * cloud([c * 2.0, 1.0, s * 2.0], 0.9, seed + 4));
            [c * r, s * r]
        };
        for n in 0..ring {
            for [near, far] in [[0.7, 0.98], [0.98, 1.4]] {
                let four = [at(n, near), at(n + 1, near), at(n + 1, far), at(n, far)];
                let points = four.map(|[x, z]| [x, top([x, z]).max(0.0) + 0.014, z]);
                quad(part, points, [[0.0, 1.0, 0.0]; 4], four);
                let [inner, outer] = [near, far].map(|r| ((1.4 - r) / 0.5).clamp(0.0, 0.85));
                crate::form::fade(part, [inner, inner, outer, outer]);
            }
        }
    });
    // Lumps of wall that held together, and single bricks between them.
    for n in 0..210 {
        let whole = n < 70;
        let [x, z] = spot(&mut b, if whole { 1.05 } else { 1.25 });
        let half = if whole {
            let size = b.dice.from(0.09, 0.24);
            [size * 1.4, size * 0.6, size * 0.8]
        } else {
            [0.100, 0.029, 0.047]
        };
        let light = b.dice.from(0.75, 1.0);
        let turn = [
            b.dice.from(-0.6, 0.6),
            b.dice.from(0.0, 6.0),
            b.dice.from(-0.6, 0.6),
        ];
        let y = top([x, z]).max(0.0) + half[1] * 0.6;
        b.put([x, y, z], turn, |b| {
            let shift = [b.dice.from(0.0, 1.6), b.dice.from(0.0, 1.6)];
            b.on(look::brick(b.state), grey(light), |part| {
                let first = part.uv.len();
                part.block([0.0; 3], half, 0.0);
                for uv in &mut part.uv[first..] {
                    *uv = [uv[0] + shift[0], uv[1] + shift[1]];
                }
            });
        });
    }
    // Pieces of the floors.
    for n in 0..5 {
        let [x, z] = spot(&mut b, 0.75);
        let size = [b.dice.from(0.6, 1.5), 0.13, b.dice.from(0.5, 1.2)];
        let turn = [
            b.dice.from(-0.7, 0.7),
            b.dice.from(0.0, 6.0),
            b.dice.from(-0.7, 0.7),
        ];
        let y = top([x, z]).max(0.0) + 0.15 + 0.1 * count(n % 2);
        b.put([x, y, z], turn, |b| {
            b.on(look::concrete(), [214, 206, 196], |part| {
                part.block([0.0; 3], size, 0.03);
            });
            for k in 0..4 {
                let z = (count(k) - 1.5) * size[2] * 0.45;
                let long = b.dice.from(0.2, 0.8);
                b.on(look::rust(), WHITE, |part| {
                    part.tube(
                        &[
                            ([size[0] - 0.1, 0.0, z], 0.012),
                            ([size[0] + long * 0.6, 0.05, z], 0.012),
                            ([size[0] + long, -0.15, z + 0.1], 0.011),
                        ],
                        3,
                    );
                });
            }
        });
    }
    for _ in 0..4 {
        let [x, z] = spot(&mut b, 0.8);
        let [long, yaw, rise] = [
            b.dice.from(1.6, 3.4),
            b.dice.from(0.0, 6.0),
            b.dice.from(0.1, 0.7),
        ];
        let y = top([x, z]).max(0.0) + 0.2;
        b.put([x, y, z], [0.0, yaw, rise], |b| {
            strut(
                b,
                (look::rust(), WHITE),
                [-long / 2.0, 0.0, 0.0],
                [long / 2.0, 0.0, 0.0],
                [0.16, 0.22],
            );
        });
    }
    b.weather(|at, _| {
        let light = 1.05 - 0.35 * cloud(at, 0.9, seed + 7);
        [light, light * 0.97, light * 0.92]
    });
    weathered(&mut b, 20.0, seed);
    let mut far = Part::new(look::brick(name.state));
    far.tube(
        &[
            ([0.0, 0.0, 0.0], radius * 0.8),
            ([0.0, high * 0.7, 0.0], 0.0),
        ],
        8,
    );
    let piece = Piece {
        far: vec![far],
        solid: vec![solid(
            [-radius * 0.5, 0.0, -radius * 0.5],
            [radius * 0.5, high * 0.45, radius * 0.5],
        )],
        ..Piece::new(name)
    };
    b.into_piece(piece)
}
