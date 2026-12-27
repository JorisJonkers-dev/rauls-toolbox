// SPDX-License-Identifier: GPL-3.0-only

//! What lies around the two buildings: slabs of concrete before them, and the kitchen of blocks behind the diner.

use super::dirt::{drift, rust_below, splashes, water_below};
use super::form::{
    Build, Flat, GROUND, OUT, Point, Step, UP, WHITE, band, bar, boxed, cloud, count, crate_of,
    fill, grid, places, plus, solid, straight,
};
use super::letters::on_a_wall;
use super::look;
use super::panes::shade;
use super::room::lathe;
use crate::kit::{MODULE, Name, Part, Piece, State, sine_and_cosine};

fn piece(name: &str, state: State) -> Piece {
    Piece::new(Name::new("roadstop", name, state))
}

/// Four slabs of concrete, 8 feet each, with a joint of tar between them. A slab tips, loses a corner, or has sand on it.
fn apron(state: State) -> Piece {
    let name = "apron_4";
    let mut b = Build::new(name, state);
    let size = 2.0 * MODULE;
    let top = 0.035;
    // What shows where a slab broke, and in the joints.
    b.on(super::dirt::sand(), [186, 172, 156], |part| {
        grid(
            part,
            [0.0, top - 0.02, 0.0],
            [[2.0 * size, 0.0, 0.0], [0.0, 0.0, 2.0 * size]],
            [2, 2],
            UP,
        );
    });
    for n in 0..4 {
        let [x, z] = [count(n % 2) * size, count(n / 2) * size];
        let tip = b.by([0.0, 0.004, 0.014, 0.03]);
        let [one, two, light] = [
            b.dice.from(-tip, tip),
            b.dice.from(0.0, tip),
            b.dice.from(0.86, 1.0),
        ];
        let gap = 0.012;
        let [low, far] = [gap, size - gap];
        let mut edge: Vec<Flat> = vec![[low, low], [far, low], [far, far], [low, far]];
        if b.gone([0.0, 0.15, 0.6, 0.9]) {
            // A corner broke off along a ragged line.
            let cut = b.dice.from(0.35, 0.9);
            edge.splice(
                0..1,
                [
                    [low, cut],
                    [cut * 0.45, cut * 0.62],
                    [cut * 0.6, cut * 0.3],
                    [cut, low],
                ],
            );
        }
        let turned = b.dice.chance(0.5);
        let up = |[x, z]: Flat| top + one * (x / size - 0.5) + two * (z / size);
        let place = |at: Flat| {
            if turned {
                [size - at[0], size - at[1]]
            } else {
                at
            }
        };
        let corners: Vec<Point> = edge
            .iter()
            .map(|at| place(*at))
            .map(|at| [x + at[0], up(at), z + at[1]])
            .collect();
        b.patch(look::concrete(state), shade(light), |part| {
            fill(part, &corners, UP);
            let foot = corners.iter().cycle().skip(1).zip(&corners);
            for (a, c) in foot.take(corners.len()) {
                let middle = [x + size / 2.0, 0.0, z + size / 2.0];
                let away = [
                    f32::midpoint(a[0], c[0]) - middle[0],
                    0.0,
                    f32::midpoint(a[2], c[2]) - middle[2],
                ];
                super::form::face(
                    part,
                    &[*a, *c, [c[0], -0.04, c[2]], [a[0], -0.04, a[2]]],
                    away,
                );
            }
        });
    }
    // Oil that dripped, and sand in the joints.
    b.weather(|at, _| {
        let stain = (cloud(at, 1.7, 21) * 1.5 - 0.6).clamp(0.0, 1.0);
        [1.0 - 0.3 * stain, 1.0 - 0.32 * stain, 1.0 - 0.36 * stain]
    });
    let long = 2.0 * size;
    // The wind carries sand over the edges on every side, and what lies next to them hides it.
    for (turn, x, z) in [
        (0.0, 0.0, 0.0),
        (1.0, 0.0, long),
        (2.0, long, long),
        (3.0, long, 0.0),
    ] {
        b.put(
            [x, 0.0, z],
            [0.0, turn * std::f32::consts::FRAC_PI_2, 0.0],
            |b| skirt(b, long, top),
        );
    }
    let mut far = Build::new("far", state);
    far.on(look::concrete(state), WHITE, |part| {
        grid(
            part,
            [0.0, top, 0.0],
            [[long, 0.0, 0.0], [0.0, 0.0, long]],
            [1, 1],
            UP,
        );
    });
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: vec![solid([0.0, -0.05, 0.0], [long, top, long])],
        ..piece(name, state)
    })
}

/// How far sand reaches out from a corner of the slabs.
const AT_A_CORNER: f32 = 0.8;

/// Sand along one edge of the slabs: it lies on them in tongues and covers the edge down to the ground, and thins out both ways.
fn skirt(b: &mut Build, long: f32, top: f32) {
    let mut line: Vec<[f32; 3]> = places(0.0, long, 14)
        .map(|x| [x, b.dice.from(0.15, 0.95), b.dice.from(0.45, 1.05)])
        .collect();
    // Two edges meet at a corner with as much sand each, and a quarter of a round heap lies between them.
    for end in [0, 14] {
        line[end][2] = AT_A_CORNER;
    }
    let row = |[x, on, off]: [f32; 3]| {
        let far = |z: f32| if z > 0.0 { z * on } else { z * off };
        [
            ([x, top + 0.004, far(1.0)], 0.0),
            ([x, top + 0.010, far(0.45)], 0.55),
            ([x, top + 0.014, 0.0], 1.0),
            ([x, 0.030, far(-0.25)], 0.9),
            ([x, 0.008, far(-0.6)], 0.5),
            ([x, 0.006, far(-1.0)], 0.0),
        ]
    };
    b.film(super::dirt::sand(), |part| {
        for pair in line.windows(2) {
            let [a, c] = [row(pair[0]), row(pair[1])];
            for n in 0..5 {
                let four = [a[n], c[n], c[n + 1], a[n + 1]];
                let at = four.map(|(at, _)| at);
                super::form::quad(part, at, [UP; 4], at.map(|[x, _, z]| [x, z]));
                super::form::fade(part, four.map(|(_, solid)| solid));
            }
        }
        for [one, two] in [[0.0, 0.25], [0.25, 0.5], [0.5, 0.75], [0.75, 1.0]] {
            let ray = |turn: f32| {
                let [sine, cosine] = sine_and_cosine(turn * std::f32::consts::FRAC_PI_2);
                let far = AT_A_CORNER * (1.0 - 0.12 * sine * cosine);
                [
                    (0.0, 0.049, 1.0),
                    (0.25, 0.030, 0.9),
                    (0.6, 0.008, 0.5),
                    (1.0, 0.006, 0.0),
                ]
                .map(|(out, y, solid)| ([-sine * far * out, y, -cosine * far * out], solid))
            };
            let [a, c] = [ray(one), ray(two)];
            let half = plus(a[1].0, plus(c[1].0, a[1].0, -1.0), 0.5);
            for four in [
                [a[0], a[1], (half, a[1].1), c[1]],
                [a[1], a[2], c[2], c[1]],
                [a[2], a[3], c[3], c[2]],
            ] {
                let at = four.map(|(at, _)| at);
                super::form::quad(part, at, [UP; 4], at.map(|[x, _, z]| [x, z]));
                super::form::fade(part, four.map(|(_, solid)| solid));
            }
        }
    });
}

const WIDE: f32 = 6.0 * MODULE;
const DEEP: f32 = 2.0 * MODULE;
const HIGH: f32 = 2.6;

/// The line round the three free sides of the kitchen, from the west over its back to the east. It stands behind the diner,
/// so that its open side is at Z 0.
fn around() -> [Vec<Step>; 3] {
    let side = |x: f32, out: f32, from: f32, to: f32| -> Vec<Step> {
        places(from, to, 3)
            .map(|z| Step {
                at: [x, z],
                out: [out, 0.0],
                long: z,
            })
            .collect()
    };
    let back = places(WIDE, 0.0, 6)
        .map(|x| Step {
            at: [x, DEEP],
            out: [0.0, 1.0],
            long: WIDE - x,
        })
        .collect();
    [side(0.0, -1.0, DEEP, 0.0), back, side(WIDE, 1.0, 0.0, DEEP)]
}

/// The kitchen that was built on behind: blocks below white paint, a door of steel, a flue, bottles of gas, and the soda's
/// name on its side.
fn kitchen(state: State) -> Piece {
    let name = "diner_kitchen";
    let mut b = Build::new(name, state);
    let wall = look::stucco(state);
    for line in around() {
        b.patch(wall, [236, 232, 220], |part| {
            band(
                part,
                &GROUND,
                &line,
                &[[0.0, -0.05], [0.0, 0.5], [0.0, 1.5], [0.0, HIGH]],
            );
        });
        b.on(look::zinc(state), WHITE, |part| {
            band(
                part,
                &GROUND,
                &line,
                &[
                    [0.02, HIGH - 0.06],
                    [0.05, HIGH - 0.06],
                    [0.05, HIGH + 0.04],
                    [-0.2, HIGH + 0.06],
                ],
            );
        });
        splashes(&mut b, &line, 0.006, 0.9);
        rust_below(&mut b, &line, 0.008, HIGH - 0.06, 0.9);
        drift(&mut b, &line, 0.8, 0.22);
    }
    b.on(look::tar(State::Worn), WHITE, |part| {
        grid(
            part,
            [0.0, HIGH + 0.03, 0.0],
            [[WIDE, 0.0, 0.0], [0.0, 0.0, DEEP]],
            [4, 2],
            UP,
        );
    });
    b.put(
        [WIDE - 1.2, 0.0, DEEP],
        [0.0, std::f32::consts::PI, 0.0],
        back_door,
    );
    let west = super::form::Plane {
        from: [-0.005, 0.95, DEEP / 2.0 + 0.06],
        right: [0.0, 0.0, 1.0],
        on: UP,
        up: [-1.0, 0.0, 0.0],
    };
    on_a_wall(&mut b, &west, wall, "SUNUP", [0.52, 0.11], [214, 96, 62]);
    // The flue with its hood, on stays.
    b.on(look::zinc(state), WHITE, |part| {
        let at = [2.2, HIGH, DEEP - 0.7];
        lathe(
            part,
            at,
            &[
                [0.0, 0.3],
                [0.05, 0.2],
                [0.05, 0.15],
                [1.25, 0.15],
                [1.25, 0.2],
                [1.3, 0.2],
            ],
            12,
        );
        lathe(
            part,
            [at[0], at[1] + 1.36, at[2]],
            &[[0.0, 0.05], [0.0, 0.27], [0.12, 0.03]],
            12,
        );
        for angle in [0.4, 2.5, 4.6] {
            let [sine, cosine] = sine_and_cosine(angle);
            bar(
                part,
                &boxed(0.012, 0.012, 0.0),
                [at[0] + 0.15 * cosine, HIGH + 1.0, at[2] + 0.15 * sine],
                [at[0] + 0.7 * cosine, HIGH + 0.03, at[2] + 0.7 * sine],
                OUT,
            );
        }
        // A meter and its pipe.
        crate_of(part, [5.0, 1.2, DEEP], [5.3, 1.62, DEEP + 0.13], 0.015);
        part.tube(
            &[
                ([5.15, 1.62, DEEP + 0.06], 0.018),
                ([5.15, HIGH + 0.5, DEEP + 0.06], 0.018),
            ],
            7,
        );
        part.tube(
            &[
                ([5.15, 1.2, DEEP + 0.06], 0.014),
                ([5.15, 0.0, DEEP + 0.06], 0.014),
            ],
            6,
        );
    });
    for (n, x) in [0.5, 0.95].into_iter().enumerate() {
        gas(&mut b, [x, 0.0, DEEP + 0.3], n == 1);
    }
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    for line in around() {
        far.on(wall, WHITE, |part| {
            band(
                part,
                &GROUND,
                &[line[0], line[line.len() - 1]],
                &[[0.0, 0.0], [0.0, HIGH]],
            );
        });
    }
    far.on(look::tar(State::Worn), WHITE, |part| {
        grid(
            part,
            [0.0, HIGH, 0.0],
            [[WIDE, 0.0, 0.0], [0.0, 0.0, DEEP]],
            [1, 1],
            UP,
        );
    });
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: vec![solid([0.0; 3], [WIDE, HIGH, DEEP])],
        ..piece(name, state)
    })
}

/// A door of steel in its frame, with a step, a lamp's arm and a mat of dirt.
fn back_door(b: &mut Build) {
    let state = b.state;
    b.on(look::green(state), WHITE, |part| {
        crate_of(part, [-0.47, 0.18, -0.03], [0.47, 2.2, 0.02], 0.012);
        for (low, high) in [
            ([-0.36, 1.25, -0.036], [0.36, 2.05, -0.028]),
            ([-0.36, 0.36, -0.036], [0.36, 1.1, -0.028]),
        ] {
            crate_of(part, low, high, 0.006);
        }
    });
    b.on(look::steel(state), WHITE, |part| {
        for x in [-0.53, 0.47] {
            crate_of(part, [x, 0.18, -0.05], [x + 0.06, 2.26, 0.02], 0.008);
        }
        crate_of(part, [-0.53, 2.2, -0.05], [0.53, 2.26, 0.02], 0.008);
        part.tube(
            &[
                ([0.38, 1.12, -0.03], 0.012),
                ([0.38, 1.12, -0.08], 0.012),
                ([0.26, 1.12, -0.085], 0.01),
            ],
            7,
        );
    });
    b.on(look::concrete(state), WHITE, |part| {
        crate_of(part, [-0.62, -0.05, -0.8], [0.62, 0.17, 0.0], 0.02);
    });
    water_below(b, &straight(-0.6, 0.6, 0.0, 1), 0.008, 0.2, 0.2);
}

/// A bottle of gas with its collar; the second one has fallen in a worse state.
fn gas(b: &mut Build, at: Point, second: bool) {
    let down = second && b.is(State::Broken);
    let [turn, up] = if down {
        [std::f32::consts::FRAC_PI_2, 0.19]
    } else {
        [0.0; 2]
    };
    b.put([at[0], up, at[2]], [turn, 0.3, 0.0], |b| {
        let outline = [
            [0.0, 0.17],
            [0.03, 0.185],
            [0.95, 0.185],
            [1.08, 0.15],
            [1.14, 0.06],
            [1.14, 0.1],
            [1.26, 0.1],
            [1.26, 0.09],
        ];
        b.patch(look::enamel(b.state), [206, 208, 204], |part: &mut Part| {
            lathe(part, [0.0; 3], &outline, 14);
        });
    });
}

/// These pieces, in this state.
pub(super) fn pieces(state: State) -> Vec<Piece> {
    vec![apron(state), kitchen(state)]
}
