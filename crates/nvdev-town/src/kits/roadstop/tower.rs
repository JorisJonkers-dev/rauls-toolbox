// SPDX-License-Identifier: GPL-3.0-only

//! The water tower: a riveted tank with a round bottom and a roof like a cone, on four legs that lean in, as small towns of
//! the plains built them. Its middle is at 0, 0, 0.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::dirt::{rust_below, water_below};
use super::form::{
    Build, Flat, GROUND, OUT, Point, Step, Tint, UP, WHITE, angle, band, bar, between, boxed,
    channel, count, crate_of, face, places, plus, quad, solid, unit,
};
use super::letters::text;
use super::look;
use super::panes::shade;
use super::room::lathe;
use crate::kit::{Name, Part, Piece, Solid, State, sine_and_cosine};

/// The gallery round the tank, the wall of the tank above it, and the tip of the roof.
const GALLERY: f32 = 17.4;
const WALL: f32 = 5.5;
const RADIUS: f32 = 3.35;
const TIP: f32 = GALLERY + WALL + 2.1;
/// How far a leg is from the middle on both axes, at the ground and at the gallery.
const LEG: Flat = [3.7, 2.42];
/// Where struts join the legs: three panels. A choice, as all its sizes are.
const JOINTS: [f32; 4] = [0.3, 6.0, 11.7, GALLERY - 0.25];

fn leg_at(corner: Flat, y: f32) -> Point {
    let far = between(LEG[0], LEG[1], (y / GALLERY).clamp(0.0, 1.0));
    [corner[0] * far, y, corner[1] * far]
}

const CORNERS: [Flat; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

/// A ring round the tank, each step with where outside is.
fn round(radius: f32, steps: usize) -> Vec<Step> {
    let step = |angle: f32| {
        let [sine, cosine] = sine_and_cosine(angle);
        Step {
            at: [cosine * radius, sine * radius],
            out: [cosine, sine],
            long: angle * radius,
        }
    };
    places(0.0, TAU, steps).map(step).collect()
}

/// A leg: two channels with a plate between them outside, and flat bars that zigzag over the other side.
fn leg(b: &mut Build, corner: Flat) {
    let [foot, head] = [leg_at(corner, 0.35), leg_at(corner, GALLERY)];
    let out = unit([corner[0], 0.0, corner[1]]);
    let side = [out[2], 0.0, -out[0]];
    let half = 0.17;
    b.patch(look::silver(b.state), WHITE, |part| {
        let iron = channel(0.09, 0.28, 0.012);
        for turn in [-1.0, 1.0] {
            let [a, c] = [foot, head].map(|at| plus(at, side, half * turn));
            bar(part, &iron, a, c, plus([0.0; 3], side, turn));
        }
        let strips = 44_usize;
        for n in 0..strips {
            let turn = if n % 2 == 0 { 1.0 } else { -1.0 };
            let [a, c] = [(n, turn), (n + 1, -turn)].map(|(n, turn)| {
                let along = plus(foot, plus(head, foot, -1.0), count(n) / count(strips));
                plus(plus(along, side, half * turn), out, 0.145)
            });
            bar(part, &boxed(0.055, 0.01, 0.0), a, c, out);
        }
    });
    b.on(look::concrete(b.state), WHITE, |part| {
        let rows = [(-0.3, 0.72), (0.12, 0.72), (0.34, 0.45)];
        for pair in rows.windows(2) {
            let [(low, wide), (high, less)] = [pair[0], pair[1]];
            let ring =
                |y: f32, far: f32| CORNERS.map(|[x, z]| [foot[0] + x * far, y, foot[2] + z * far]);
            let [under, over] = [ring(low, wide), ring(high, less)];
            for n in 0..4 {
                let next = (n + 1) % 4;
                let away = plus(plus(under[n], under[next], 1.0), foot, -2.0);
                face(
                    part,
                    &[under[n], under[next], over[next], over[n]],
                    [away[0], 0.3, away[2]],
                );
            }
        }
        face(
            part,
            &CORNERS.map(|[x, z]| [foot[0] + x * 0.45, 0.34, foot[2] + z * 0.45]),
            UP,
        );
    });
    b.on(look::rust(), WHITE, |part| {
        crate_of(
            part,
            plus(foot, [0.27, 0.01, 0.27], -1.0),
            plus(foot, [0.27, 0.03, 0.27], 1.0),
            0.004,
        );
        for [x, z] in CORNERS {
            lathe(
                part,
                plus(foot, [x * 0.21, 0.03, z * 0.21], 1.0),
                &[[0.0, 0.03], [0.03, 0.03], [0.03, 0.016], [0.07, 0.016]],
                6,
            );
        }
    });
}

/// Struts between the legs at every joint, and thin rods that cross in each field, with a turnbuckle where they are drawn tight.
fn frame(b: &mut Build) {
    for n in 0..4 {
        let [a, c] = [CORNERS[n], CORNERS[(n + 1) % 4]];
        let out = unit([a[0] + c[0], 0.0, a[1] + c[1]]);
        for y in &JOINTS[1..] {
            b.on(look::silver(b.state), WHITE, |part| {
                let iron = channel(0.08, 0.2, 0.01);
                for lift in [-0.09, 0.09] {
                    bar(
                        part,
                        &iron,
                        plus(leg_at(a, *y), UP, lift),
                        plus(leg_at(c, *y), UP, lift),
                        out,
                    );
                }
            });
        }
        for pair in JOINTS.windows(2) {
            for (one, other) in [(a, c), (c, a)] {
                if b.gone([0.0, 0.0, 0.08, 0.3]) {
                    continue;
                }
                let [low, high] = [leg_at(one, pair[0] + 0.25), leg_at(other, pair[1] - 0.15)];
                let sag = b.by([0.0, 0.01, 0.06, 0.12]);
                let middle = plus(plus(low, plus(high, low, -1.0), 0.5), UP, -sag);
                b.on(look::rust(), [196, 186, 178], |part| {
                    part.tube(&[(low, 0.017), (middle, 0.017), (high, 0.017)], 5);
                    let way = unit(plus(high, low, -1.0));
                    let at = plus(low, plus(high, low, -1.0), 0.18);
                    part.tube(
                        &[
                            (at, 0.017),
                            (plus(at, way, 0.04), 0.04),
                            (plus(at, way, 0.3), 0.04),
                            (plus(at, way, 0.34), 0.017),
                        ],
                        6,
                    );
                });
            }
        }
    }
}

/// The tank: a bowl, a wall of three rows of plates that lap over each other, and a roof of plates with an edge.
fn tank(b: &mut Build) {
    let steps = 28;
    let ring = round(1.0, steps);
    let silver = look::silver(b.state);
    // The bowl, seen from below.
    let bowl: Vec<Flat> = places(FRAC_PI_2, 0.0, 7)
        .map(|angle| {
            let [sine, cosine] = sine_and_cosine(angle);
            [
                cosine * (RADIUS - 0.03) - 1.0,
                GALLERY + 0.15 - sine * RADIUS * 0.96,
            ]
        })
        .collect();
    let scaled = |line: &[Step], far: f32| -> Vec<Step> {
        line.iter()
            .map(|step| Step {
                at: step.at,
                out: step.out,
                long: step.long * far,
            })
            .collect()
    };
    let line = scaled(&ring, RADIUS);
    b.patch(silver, [214, 212, 208], |part| {
        band(part, &GROUND, &line, &bowl);
    });
    for (n, plates) in line.windows(8).step_by(7).enumerate() {
        for row in 0..3 {
            if b.gone([0.0, 0.0, 0.03, 0.2]) && row > 0 {
                continue;
            }
            let [low, high] = [row, row + 1].map(|row| GALLERY + 0.12 + WALL * count(row) / 3.0);
            // Each row stands a hand over the one below, and every second plate lies over its neighbours.
            let far = RADIUS - 1.0
                + if row == 1 { 0.022 } else { 0.0 }
                + if (n + row) % 2 == 0 { 0.012 } else { 0.0 };
            let light = b.dice.from(0.9, 1.0);
            b.patch(silver, shade(light), |part| {
                band(
                    part,
                    &GROUND,
                    plates,
                    &[
                        [far - 0.02, low - 0.03],
                        [far, low - 0.03],
                        [far, high + 0.02],
                        [far - 0.02, high + 0.02],
                    ],
                );
            });
        }
    }
    b.on(look::rust(), look::DARK, |part| {
        band(
            part,
            &GROUND,
            &line,
            &[[RADIUS - 1.05, GALLERY + WALL], [RADIUS - 1.05, GALLERY]],
        );
    });
    let eave = GALLERY + WALL + 0.12;
    b.patch(silver, WHITE, |part| {
        let section = [
            [RADIUS - 1.0, eave - 0.06],
            [RADIUS - 0.8, eave - 0.1],
            [RADIUS - 0.78, eave - 0.04],
            [RADIUS - 1.9, eave + 0.72],
            [-0.75, TIP - 0.3],
            [-0.98, TIP - 0.16],
        ];
        band(part, &GROUND, &line, &section);
    });
    b.on(silver, WHITE, |part| {
        for step in ring.iter().step_by(4) {
            let at = |far: f32, y: f32| [step.at[0] * far, y, step.at[1] * far];
            bar(
                part,
                &boxed(0.05, 0.025, 0.0),
                at(RADIUS + 0.18, eave - 0.02),
                at(0.3, TIP - 0.27),
                UP,
            );
        }
        // A hatch, a vent with a ball, and a rod against lightning.
        lathe(
            part,
            [0.0, TIP - 0.3, 0.0],
            &[
                [0.0, 0.26],
                [0.18, 0.26],
                [0.24, 0.34],
                [0.34, 0.1],
                [0.4, 0.05],
            ],
            12,
        );
        lathe(
            part,
            [0.0, TIP + 0.08, 0.0],
            &[
                [0.0, 0.04],
                [0.05, 0.12],
                [0.14, 0.15],
                [0.23, 0.12],
                [0.28, 0.02],
                [1.1, 0.008],
            ],
            10,
        );
    });
    let at = |far: f32| -> Vec<Step> {
        line.iter()
            .map(|step| Step {
                at: step.at.map(|n| n * far),
                ..*step
            })
            .collect()
    };
    let wall = at(RADIUS + 0.036);
    rust_below(b, &wall, 0.002, eave - 0.1, 2.0);
    rust_below(b, &wall, 0.004, GALLERY + 0.12 + WALL / 3.0, 1.4);
    water_below(b, &wall, 0.003, eave - 0.1, 2.0);
}

/// The gallery: a floor on brackets, and a railing with posts, two rails and a lattice of flat bars.
fn gallery(b: &mut Build) {
    let steps = 28;
    let line = round(RADIUS, steps);
    let far = 0.82;
    b.patch(look::silver(b.state), [206, 204, 200], |part| {
        band(
            part,
            &GROUND,
            &line,
            &[
                [0.0, GALLERY - 0.03],
                [far, GALLERY - 0.03],
                [far + 0.02, GALLERY - 0.1],
                [far + 0.03, GALLERY + 0.02],
                [far, GALLERY + 0.02],
                [0.0, GALLERY + 0.02],
            ],
        );
    });
    let at = |step: &Step, out: f32, y: f32| {
        [
            step.at[0] + step.out[0] * out,
            y,
            step.at[1] + step.out[1] * out,
        ]
    };
    for (n, pair) in line.windows(2).enumerate() {
        b.on(look::silver(b.state), WHITE, |part| {
            let iron = angle(0.05, 0.007);
            bar(
                part,
                &iron,
                at(&pair[0], far, GALLERY),
                at(&pair[0], far, GALLERY + 1.07),
                OUT,
            );
            if n % 2 == 0 {
                bar(
                    part,
                    &iron,
                    at(&pair[0], -0.12, GALLERY - 0.75),
                    at(&pair[0], far - 0.05, GALLERY - 0.05),
                    UP,
                );
            }
        });
        if b.gone([0.0, 0.02, 0.14, 0.4]) {
            continue;
        }
        let bend = b.by([0.0, 0.0, 0.05, 0.2]) * b.dice.roll();
        b.on(look::silver(b.state), WHITE, |part| {
            for y in [0.55, 1.05] {
                bar(
                    part,
                    &boxed(0.05, 0.03, 0.0),
                    at(&pair[0], far, GALLERY + y),
                    at(&pair[1], far + bend, GALLERY + y - bend),
                    UP,
                );
            }
            for (low, high) in [(0.05, 0.53), (0.53, 0.05)] {
                bar(
                    part,
                    &boxed(0.03, 0.006, 0.0),
                    at(&pair[0], far, GALLERY + low),
                    at(&pair[1], far, GALLERY + high),
                    [pair[0].out[0], 0.0, pair[0].out[1]],
                );
            }
        });
    }
}

/// The riser in the middle with its flanges and the house of its valve, and the ladder on the leg to the south-east.
fn climb(b: &mut Build) {
    b.patch(look::silver(b.state), [222, 218, 212], |part| {
        let mut outline: Vec<Flat> = Vec::new();
        for n in 0..5 {
            let y = 3.0 * count(n);
            outline.extend([[y, 0.2], [y, 0.29], [y + 0.07, 0.29], [y + 0.07, 0.2]]);
        }
        outline.push([GALLERY - RADIUS * 0.96 + 0.3, 0.2]);
        lathe(part, [0.0, 1.0, 0.0].map(|n| n * 1.05), &outline, 12);
    });
    b.on(look::concrete(b.state), WHITE, |part| {
        crate_of(part, [-0.8, -0.2, -0.8], [0.8, 1.05, 0.8], 0.04);
    });
    b.on(look::green(b.state), WHITE, |part| {
        crate_of(part, [-0.35, 0.1, -0.83], [0.35, 0.92, -0.79], 0.01);
    });
    let corner = CORNERS[2];
    let out = unit([corner[0], 0.0, corner[1]]);
    let side = [out[2], 0.0, -out[0]];
    let [foot, head] =
        [leg_at(corner, 1.9), leg_at(corner, GALLERY + 1.0)].map(|at| plus(at, out, 0.36));
    b.on(look::silver(b.state), WHITE, |part| {
        for turn in [-0.2, 0.2] {
            bar(
                part,
                &boxed(0.05, 0.012, 0.0),
                plus(foot, side, turn),
                plus(head, side, turn),
                side,
            );
        }
        let rungs = 54_usize;
        for n in 0..=rungs {
            let at = plus(foot, plus(head, foot, -1.0), count(n) / count(rungs));
            part.tube(
                &[(plus(at, side, -0.2), 0.01), (plus(at, side, 0.2), 0.01)],
                4,
            );
        }
        for n in 0..5 {
            let at = plus(foot, plus(head, foot, -1.0), (count(n) + 0.3) / 5.0);
            for turn in [-0.2, 0.2] {
                bar(
                    part,
                    &boxed(0.03, 0.01, 0.0),
                    plus(at, side, turn),
                    plus(plus(at, side, turn), out, -0.24),
                    UP,
                );
            }
        }
        // Up the tank to the roof.
        let far = RADIUS + 0.2;
        let ladder = |turn: f32, y: f32| plus([out[0] * far, y, out[2] * far], side, turn);
        for turn in [-0.2, 0.2] {
            bar(
                part,
                &boxed(0.05, 0.012, 0.0),
                ladder(turn, GALLERY),
                ladder(turn, GALLERY + WALL + 0.3),
                side,
            );
        }
        for y in places(GALLERY + 0.3, GALLERY + WALL, 17) {
            part.tube(&[(ladder(-0.2, y), 0.01), (ladder(0.2, y), 0.01)], 4);
        }
    });
}

/// The name of the town round the tank, on two lines: each letter bends with the wall.
fn name_of_the_town(b: &mut Build) {
    let tint: Tint = [44, 58, 74];
    let radius = RADIUS + 0.041;
    for (says, y, high) in [
        ("TAMARISK", GALLERY + 3.25, 1.15),
        ("JUNCTION", GALLERY + 1.6, 1.15),
    ] {
        let letters = text(says, high, 0.24);
        // To the road in the south-west, and to the north-east.
        for middle in [FRAC_PI_2 + 0.5, 1.5 * PI + 0.5] {
            b.on(look::silver(b.state), tint, |part| {
                for stroke in &letters.strokes {
                    let steps = stroke.steps();
                    for pair in steps.windows(2) {
                        on_the_wall(part, pair, [middle, y, radius]);
                    }
                }
            });
        }
    }
}

/// One line of the brush on a round wall, cut so short that it follows it.
fn on_the_wall(part: &mut Part, pair: &[Step], [middle, y, radius]: [f32; 3]) {
    let long = pair[1].long - pair[0].long;
    let cuts = if long > 0.4 { 3_usize } else { 1 };
    let half = 0.1;
    // Seen from outside, the right is where the angle gets less.
    let place = |[x, up]: Flat| -> (Point, Point) {
        let [sine, cosine] = sine_and_cosine(middle - x / radius);
        (
            [cosine * radius, y + up, sine * radius],
            [cosine, 0.0, sine],
        )
    };
    for n in 0..cuts {
        let at = |n: usize, side: f32| -> Flat {
            let t = count(n) / count(cuts);
            [0, 1].map(|axis| {
                let edge = pair
                    .iter()
                    .map(|step| step.at[axis] + step.out[axis] * half * side);
                let edge: Vec<f32> = edge.collect();
                between(edge[0], edge[1], t)
            })
        };
        let flat = [at(n, -1.0), at(n + 1, -1.0), at(n + 1, 1.0), at(n, 1.0)];
        let four = flat.map(place);
        quad(
            part,
            four.map(|(at, _)| at),
            four.map(|(_, normal)| normal),
            flat,
        );
    }
}

fn far_tower(state: State) -> Vec<Part> {
    let mut b = Build::new("far", state);
    b.on(look::silver(state), WHITE, |part| {
        let tank = [
            [GALLERY - 2.9, 1.2],
            [GALLERY - 1.6, 2.6],
            [GALLERY, RADIUS],
            [GALLERY + WALL, RADIUS],
            [TIP, 0.1],
        ];
        lathe(part, [0.0; 3], &tank, 12);
        lathe(
            part,
            [0.0, GALLERY - 0.05, 0.0],
            &[[0.0, RADIUS + 0.8], [0.12, RADIUS + 0.8]],
            12,
        );
        lathe(part, [0.0; 3], &[[0.0, 0.25], [GALLERY - 2.8, 0.25]], 5);
        for corner in CORNERS {
            bar(
                part,
                &boxed(0.32, 0.32, 0.0),
                leg_at(corner, 0.0),
                leg_at(corner, GALLERY),
                OUT,
            );
        }
        for n in 0..4 {
            for y in [6.0, 11.7] {
                bar(
                    part,
                    &boxed(0.2, 0.12, 0.0),
                    leg_at(CORNERS[n], y),
                    leg_at(CORNERS[(n + 1) % 4], y),
                    UP,
                );
            }
        }
    });
    b.into_parts()
}

/// The tower, in this state.
pub(super) fn tower(state: State) -> Piece {
    let name = "tower";
    let mut b = Build::new(name, state);
    for corner in CORNERS {
        leg(&mut b, corner);
    }
    frame(&mut b);
    tank(&mut b);
    gallery(&mut b);
    climb(&mut b);
    name_of_the_town(&mut b);
    b.dirt_of_the_open();
    let mut solids = vec![Solid::Box {
        centre: [0.0, GALLERY + WALL / 2.0, 0.0],
        half: [2.5, WALL / 2.0, 2.5],
        yaw: 0.0,
    }];
    solids.push(solid([-0.8, 0.0, -0.8], [0.8, 1.05, 0.8]));
    for corner in CORNERS {
        let hull = [0.0, GALLERY].map(|y| {
            let at = leg_at(corner, y);
            CORNERS.map(|[x, z]| [at[0] + x * 0.2, y, at[2] + z * 0.2])
        });
        solids.push(Solid::Hull(hull.concat()));
    }
    b.into_piece(Piece {
        far: far_tower(state),
        solid: solids,
        ..Piece::new(Name::new("roadstop", name, state))
    })
}
