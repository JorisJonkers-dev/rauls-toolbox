// SPDX-License-Identifier: GPL-3.0-only

//! The machines of the street: one that sells a drink, a box for newspapers, a meter for parking, a clock, a rocket for children,
//! and a lamp with rings. The robots have a file of their own.
//!
//! Each looks to the north and stands with its middle at X 0.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::hull::{laid, painted, pane as square};
use super::{look, robots};
use crate::form::{
    Build, Flat, OUT, Plane, Point, Tint, UP, WHITE, count, crate_of, face, places, plus, solid,
};
use crate::kit::{Frame, Kind, Name, Part, Piece, Socket, State, Surface, sine_and_cosine};
use crate::letters::{Stroke, plate, text};
use crate::tools::{Tools, part, turn};
use crate::write::Turn;

/// Everything of a street that wanted a coin or gave an order, in a state.
pub(super) fn pieces(state: State) -> Vec<Piece> {
    vec![
        drinks(state),
        drinks_light(state),
        news(state),
        meter(state),
        clock(state),
        robots::sweeper(state),
        robots::policeman(state),
        robots::policeman_light(state),
        rocket(state),
        rings(state),
        rings_light(state),
    ]
}

pub(super) fn upright() -> Turn {
    turn(0.0, 0.0, 0.0)
}

/// What a lathe makes looks to the north after this turn.
pub(super) fn ahead() -> Turn {
    turn(-FRAC_PI_2, 0.0, 0.0)
}

/// A plane that somebody reads who stands before the piece.
pub(super) fn sheet(from: Point) -> Plane {
    Plane {
        from,
        right: [-1.0, 0.0, 0.0],
        on: UP,
        up: OUT,
    }
}

/// Words on a plane, flat letters with cut edges.
pub(super) fn words(
    b: &mut Build,
    plane: &Plane,
    says: &str,
    [high, apart]: Flat,
    thick: f32,
    tint: Tint,
) {
    let word = text(says, high, apart);
    b.on(look::enamel(State::Kept), tint, |part| {
        for stroke in &word.strokes {
            super::gear::inked(part, plane, stroke, thick, 0.005);
        }
    });
}

/// A flat shape on a plane, so far in front of it, that is seen from its front.
fn patch(b: &mut Build, plane: &Plane, points: &[Flat], front: f32, tint: Tint) {
    b.on(look::enamel(State::Kept), tint, |part| {
        let all: Vec<Point> = points.iter().map(|at| plane.point(*at, front)).collect();
        crate::form::fill(part, &all, plane.up);
    });
}

pub(super) fn hoop(
    part: &mut Part,
    middle: Point,
    wide: f32,
    thick: f32,
    lean: &Turn,
    steps: usize,
) {
    let path: Vec<(Point, f32)> = places(0.0, TAU, steps)
        .map(|angle| {
            let [sine, cosine] = sine_and_cosine(angle);
            (
                plus(middle, lean.of([wide * cosine, 0.0, wide * sine]), 1.0),
                thick,
            )
        })
        .collect();
    part.tube(&path, 6);
}

pub(super) fn glowing(state: State, colour: [u8; 3]) -> (Surface, Tint) {
    if state < State::Broken {
        (look::glow(colour), WHITE)
    } else {
        (look::enamel(state), [186, 176, 168])
    }
}

/// The machine that sold cold Sunup: round as a loaf, with a sun that rises on its door, a window for the bottles, a crank and a
/// mouth from which they came.
fn drinks(state: State) -> Piece {
    let name = "drinks_1";
    let mut b = Build::new(name, state);
    let [half, deep] = [0.42_f32, 0.38];
    // The outline from the front, and the body as it goes back from its round edge.
    let front = |shrink: f32| -> Vec<Flat> {
        let mut all: Vec<Flat> = vec![[-half + shrink, 0.12 + shrink]];
        all.push([half - shrink, 0.12 + shrink]);
        all.push([half - shrink, 1.36]);
        all.extend(places(0.0, PI, 14).map(|angle| {
            let [sine, cosine] = sine_and_cosine(angle);
            [(half - shrink) * cosine, 1.36 + (0.50 - shrink) * sine]
        }));
        all.push([-half + shrink, 1.36]);
        all.push(all[0]);
        all
    };
    let row = |shrink: f32, z: f32| -> Vec<Point> {
        front(shrink).iter().map(|[x, y]| [*x, *y, z]).collect()
    };
    let mut body = part(look::enamel(state));
    body.net(
        &[
            row(0.0, deep),
            row(0.0, 0.0),
            row(0.0, -deep + 0.07),
            row(0.02, -deep + 0.02),
            row(0.07, -deep),
        ],
        0.6,
    );
    let back: Vec<Point> = front(0.0)[..front(0.0).len() - 1]
        .iter()
        .map(|[x, y]| [*x, *y, deep])
        .collect();
    face(&mut body, &back, [0.0, 0.0, 1.0]);
    painted(&mut b, body, look::RED, 141);
    let open = b.is(State::Broken);
    let plate_of = front(0.075);
    b.on(look::enamel(state), look::RED, |part| {
        let mut points = row(0.07, -deep);
        points.pop();
        face(part, &points, OUT);
    });
    let plane = sheet([0.0, 0.0, -deep]);
    let mirror = |points: &[Flat]| -> Vec<Flat> { points.iter().map(|[x, y]| [-x, *y]).collect() };
    // The upper half of the front is the sky with the sun, and the lower half has what one needs.
    let sky: Vec<Flat> = plate_of.iter().filter(|at| at[1] > 1.0).copied().collect();
    let mut sky = mirror(&sky);
    sky.insert(0, [0.075 - half, 1.02]);
    sky.push([half - 0.075, 1.02]);
    patch(&mut b, &plane, &sky, 0.004, look::CREAM);
    b.on(look::enamel(State::Kept), [232, 164, 70], |part| {
        // Nine beams and half of a disc.
        for n in 0..9 {
            let angle = (count(n) + 0.5) * PI / 9.0;
            let at = |turned: f32, far: f32| {
                let [sine, cosine] = sine_and_cosine(turned);
                plane.point([far * cosine, 1.02 + far * sine], 0.007)
            };
            face(
                part,
                &[
                    at(angle - 0.07, 0.17),
                    at(angle - 0.10, 0.33),
                    at(angle + 0.10, 0.33),
                    at(angle + 0.07, 0.17),
                ],
                OUT,
            );
        }
        let disc: Vec<Point> = places(0.0, PI, 14)
            .map(|angle| {
                let [sine, cosine] = sine_and_cosine(angle);
                plane.point([0.145 * cosine, 1.02 + 0.145 * sine], 0.009)
            })
            .collect();
        face(part, &disc, OUT);
    });
    words(
        &mut b,
        &Plane {
            from: [0.0, 1.415, -deep],
            ..plane
        },
        "SUNUP",
        [0.15, 0.22],
        0.03,
        look::RED,
    );
    words(
        &mut b,
        &Plane {
            from: [0.0, 0.885, -deep],
            ..plane
        },
        "COLD",
        [0.075, 0.3],
        0.015,
        look::CREAM,
    );
    // The window with five necks in it. In a worse state it is gone and somebody took them.
    b.on(look::enamel(State::Kept), look::BLACK, |part| {
        crate_of(
            part,
            [-0.31, 0.36, -deep - 0.008],
            [0.06, 0.83, -deep + 0.05],
            0.01,
        );
    });
    b.on(look::steel(), WHITE, |part| {
        let frame = Stroke {
            points: square([-0.075, 0.35], [0.325, 0.84], 0.05),
            closed: true,
            letter: 0,
        };
        frame.solid(part, &plane, &plate(0.035, 0.028, 0.008));
        // The mouth with its lip, the crank and the slot.
        crate_of(
            part,
            [-0.33, 0.17, -deep - 0.05],
            [0.10, 0.20, -deep],
            0.008,
        );
        crate_of(part, [0.15, 0.62, -deep - 0.02], [0.31, 0.83, -deep], 0.01);
        part.lathe(
            [0.23, 0.46, -deep],
            &ahead(),
            &[
                [0.065, 0.0],
                [0.06, 0.02],
                [0.02, 0.028],
                [0.02, 0.05],
                [0.0, 0.055],
            ],
            14,
        );
        part.tube(
            &[
                ([0.23, 0.46, -deep - 0.045], 0.012),
                ([0.23 + 0.10, 0.41, -deep - 0.055], 0.011),
            ],
            6,
        );
        // A frame of steel around the whole front and two lines at the foot.
        let edge: Vec<(Point, f32)> = front(0.05)
            .iter()
            .map(|[x, y]| ([*x, *y, -deep - 0.004], 0.012))
            .collect();
        part.tube(&edge, 6);
        for y in [0.05, 0.09] {
            crate_of(
                part,
                [-half + 0.02, y - 0.015, -deep + 0.02],
                [half - 0.02, y + 0.012, deep - 0.02],
                0.006,
            );
        }
        for x in [-half + 0.08, half - 0.08] {
            for z in [-deep + 0.10, deep - 0.08] {
                part.tube(&[([x, 0.0, z], 0.03), ([x, 0.13, z], 0.024)], 8);
            }
        }
    });
    b.on(look::enamel(State::Kept), look::BLACK, |part| {
        crate_of(
            part,
            [0.222, 0.70, -deep - 0.024],
            [0.238, 0.76, -deep],
            0.0,
        );
        crate_of(
            part,
            [-0.31, 0.21, -deep - 0.004],
            [0.08, 0.31, -deep + 0.04],
            0.0,
        );
    });
    if !open {
        b.on(look::glass(state), [170, 120, 70], |part| {
            for n in 0..5 {
                let y = 0.42 + count(n) * 0.085;
                part.lathe(
                    [-0.125, y, -deep - 0.014],
                    &turn(0.0, 0.0, FRAC_PI_2),
                    &[
                        [0.0, -0.13],
                        [0.032, -0.125],
                        [0.032, 0.02],
                        [0.013, 0.07],
                        [0.013, 0.12],
                        [0.0, 0.122],
                    ],
                    8,
                );
            }
        });
    }
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    far.on(look::enamel(state), look::RED, |part| {
        crate_of(part, [-half, 0.0, -deep], [half, 1.8, deep], 0.0);
    });
    b.into_piece(Piece {
        kind: Kind::Holds,
        far: far.into_parts(),
        solid: vec![solid([-half, 0.0, -deep], [half, 1.80, deep])],
        sockets: vec![Socket {
            name: "lamp",
            at: Frame::at(0.0, 1.02, -deep - 0.02),
        }],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// The line of light around the sun of the machine.
fn drinks_light(state: State) -> Piece {
    let mut b = Build::new("drinks_light", state);
    let (surface, tint) = glowing(state, look::ROSE);
    b.on(surface, tint, |part| {
        let path: Vec<(Point, f32)> = places(0.06, PI - 0.06, 14)
            .map(|angle| {
                let [sine, cosine] = sine_and_cosine(angle);
                ([0.36 * cosine, 0.36 * sine * 1.05, 0.0], 0.0095)
            })
            .collect();
        part.tube(&path, 6);
    });
    b.into_piece(Piece {
        kind: look::lamp(state, look::ROSE, 3.5),
        ..Piece::new(Name::new("retro", "drinks_light", state))
    })
}

/// The box from which one took the newspaper: its lid is a window, and it stands on one leg with three toes.
fn news(state: State) -> Piece {
    let name = "news_1";
    let mut b = Build::new(name, state);
    let tint = [look::BLUE, look::CORAL, look::BLUE, look::CORAL][state as usize];
    b.on(look::steel(), WHITE, |part| {
        part.tube(&[([0.0, 0.02, 0.0], 0.035), ([0.0, 0.52, 0.0], 0.03)], 8);
        for n in 0..3 {
            let [sine, cosine] = sine_and_cosine(count(n) * TAU / 3.0 + FRAC_PI_2);
            part.tube(
                &[
                    ([0.0, 0.10, 0.0], 0.022),
                    ([0.17 * cosine, 0.05, 0.17 * sine], 0.018),
                    ([0.25 * cosine, 0.012, 0.25 * sine], 0.012),
                ],
                6,
            );
        }
    });
    // Seen from the side the box has a round back and a front that leans.
    let outline: Vec<Flat> = vec![
        [-0.19, 0.50],
        [0.17, 0.50],
        [0.20, 0.56],
        [0.20, 0.98],
        [0.15, 1.10],
        [0.05, 1.15],
        [-0.06, 1.14],
        [-0.21, 0.74],
        [-0.22, 0.56],
    ];
    let mut body = part(look::enamel(state));
    body.slab(&outline, 0.46, 0.02);
    body.moved(0, [0.23, 0.0, 0.0], &turn(0.0, -FRAC_PI_2, 0.0));
    painted(&mut b, body, tint, 151);
    // The front is the lid: it leans from its foot to its hinge.
    let lean = Plane {
        from: [0.0, 0.745, -0.213],
        right: [-1.0, 0.0, 0.0],
        on: crate::form::unit([0.0, 0.40, 0.15]),
        up: crate::form::unit([0.0, 0.15, -0.40]),
    };
    b.on(look::enamel(State::Kept), look::BLACK, |part| {
        let hole = square([-0.18, 0.05], [0.18, 0.36], 0.03);
        let points: Vec<Point> = hole.iter().map(|at| lean.point(*at, 0.006)).collect();
        face(part, &points, lean.up);
    });
    b.on(look::enamel(State::Kept), [226, 216, 190], |part| {
        // The last newspaper, folded, with its head and its lines.
        let points = [[-0.155, 0.07], [0.155, 0.07], [0.155, 0.33], [-0.155, 0.33]];
        face(part, &points.map(|at| lean.point(at, 0.009)), lean.up);
    });
    b.on(look::enamel(State::Kept), [70, 64, 58], |part| {
        for (n, y) in [0.285_f32, 0.215, 0.185, 0.155, 0.125, 0.095]
            .into_iter()
            .enumerate()
        {
            let high = if n == 0 { 0.028 } else { 0.012 };
            for side in [-1.0_f32, 1.0] {
                let ends = if n == 0 { [0.0, 0.14] } else { [0.012, 0.14] };
                let four = [
                    [ends[0] * side, y],
                    [ends[1] * side, y],
                    [ends[1] * side, y + high],
                    [ends[0] * side, y + high],
                ];
                face(part, &four.map(|at| lean.point(at, 0.0105)), lean.up);
            }
        }
    });
    b.on(look::steel(), WHITE, |part| {
        let frame = Stroke {
            points: square([-0.195, 0.035], [0.195, 0.375], 0.04),
            closed: true,
            letter: 0,
        };
        frame.solid(part, &lean, &plate(0.03, 0.02, 0.005));
        part.tube(
            &[
                lean.point([-0.07, 0.015], 0.01),
                lean.point([-0.07, 0.015], 0.04),
                lean.point([0.07, 0.015], 0.04),
                lean.point([0.07, 0.015], 0.01),
            ]
            .map(|at| (at, 0.008)),
            5,
        );
        // The box for coins sits on top like a hat.
        crate_of(part, [-0.075, 1.13, -0.03], [0.075, 1.24, 0.10], 0.02);
    });
    b.on(look::enamel(State::Kept), look::BLACK, |part| {
        crate_of(part, [-0.02, 1.17, -0.034], [0.02, 1.178, -0.02], 0.0);
    });
    let foot = sheet([0.0, 0.575, -0.222]);
    words(
        &mut b,
        &foot,
        "THE MERIDIAN CALL",
        [0.034, 0.24],
        0.007,
        look::CREAM,
    );
    b.dirt_of_the_open();
    b.into_piece(Piece {
        kind: Kind::Holds,
        solid: vec![solid([-0.23, 0.0, -0.22], [0.23, 1.2, 0.2])],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// The meter: a post, a head like a bullet with a dial, a hand and a red flag that says that the time is over.
fn meter(state: State) -> Piece {
    let name = "parking_meter";
    let mut b = Build::new(name, state);
    let lean = [
        b.by([0.0, 0.0, 0.08, 0.25]),
        0.0,
        b.by([0.0, 0.02, -0.10, 0.5]),
    ];
    b.on(look::concrete(), WHITE, |part| {
        part.lathe(
            [0.0; 3],
            &upright(),
            &[[0.0, -0.08], [0.10, -0.08], [0.09, 0.02], [0.0, 0.03]],
            10,
        );
    });
    b.put([0.0; 3], lean, |b| {
        b.on(look::steel(), WHITE, |part| {
            part.tube(&[([0.0, -0.05, 0.0], 0.03), ([0.0, 1.05, 0.0], 0.026)], 6);
            part.lathe(
                [0.0, 1.05, 0.0],
                &upright(),
                &[[0.03, -0.03], [0.045, 0.0], [0.04, 0.04]],
                10,
            );
        });
        if b.is(State::Ruined) {
            // Somebody took the head for its coins.
            return;
        }
        let mut head = part(look::enamel(state));
        head.lathe(
            [0.0, 1.09, 0.0],
            &upright(),
            &[
                [0.0, 0.0],
                [0.06, 0.0],
                [0.085, 0.05],
                [0.095, 0.14],
                [0.10, 0.22],
                [0.092, 0.30],
                [0.065, 0.37],
                [0.025, 0.41],
                [0.0, 0.415],
            ],
            10,
        );
        for at in &mut head.at {
            at[2] *= 0.72;
        }
        head.soften(0, 0.5);
        painted(b, head, look::TEAL, 161);
        for side in [-1.0_f32, 1.0] {
            let back = side > 0.0;
            let look_out = turn(-FRAC_PI_2, if back { PI } else { 0.0 }, 0.0);
            let z = side * 0.062;
            b.on(look::steel(), WHITE, |part| {
                part.lathe(
                    [0.0, 1.32, z],
                    &look_out,
                    &[[0.074, 0.0], [0.074, 0.014], [0.062, 0.018], [0.060, 0.010]],
                    12,
                );
            });
            b.on(look::enamel(State::Kept), look::CREAM, |part| {
                part.lathe(
                    [0.0, 1.32, z],
                    &look_out,
                    &[[0.062, 0.010], [0.0, 0.010]],
                    12,
                );
            });
            let plane = Plane {
                from: [0.0, 1.32, z + side * 0.0115],
                right: [side, 0.0, 0.0],
                on: UP,
                up: [0.0, 0.0, side],
            };
            b.on(look::enamel(State::Kept), look::BLACK, |part| {
                // Marks for the minutes, and the hand that stopped.
                for n in 0..7 {
                    let [sine, cosine] = sine_and_cosine((count(n) - 3.0) * 0.42);
                    let at = |far: f32, off: f32| {
                        plane.point(
                            [far * sine + off * cosine, far * cosine - off * sine],
                            0.0005,
                        )
                    };
                    face(
                        part,
                        &[
                            at(0.042, -0.002),
                            at(0.042, 0.002),
                            at(0.055, 0.002),
                            at(0.055, -0.002),
                        ],
                        plane.up,
                    );
                }
            });
            b.on(look::enamel(State::Kept), look::RED, |part| {
                let [sine, cosine] = sine_and_cosine(1.22);
                let at = |far: f32, off: f32| {
                    plane.point(
                        [far * sine + off * cosine, far * cosine - off * sine],
                        0.0012,
                    )
                };
                face(
                    part,
                    &[
                        at(-0.012, -0.004),
                        at(-0.012, 0.004),
                        at(0.046, 0.001),
                        at(0.046, -0.001),
                    ],
                    plane.up,
                );
                let flag = [
                    [-0.04, -0.045],
                    [0.04, -0.045],
                    [0.04, -0.012],
                    [-0.04, -0.012],
                ];
                face(part, &flag.map(|at| plane.point(at, 0.0009)), plane.up);
            });
        }
        b.on(look::steel(), WHITE, |part| {
            crate_of(part, [0.082, 1.16, -0.02], [0.105, 1.22, 0.02], 0.0);
            part.tube(
                &[([0.0, 1.17, -0.06], 0.012), ([0.0, 1.17, -0.085], 0.012)],
                8,
            );
            crate_of(part, [-0.024, 1.163, -0.094], [0.024, 1.177, -0.084], 0.0);
        });
    });
    b.dirt_of_the_open();
    b.into_piece(Piece {
        kind: Kind::Static,
        solid: vec![solid([-0.05, 0.0, -0.05], [0.05, 1.45, 0.05])],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// The clock of the street: a post with a waist and a lens with a dial on both sides, which stopped at twelve minutes to ten.
fn clock(state: State) -> Piece {
    let name = "street_clock";
    let mut b = Build::new(name, state);
    b.on(look::concrete(), WHITE, |part| {
        part.lathe(
            [0.0; 3],
            &upright(),
            &[
                [0.0, -0.1],
                [0.40, -0.1],
                [0.40, 0.08],
                [0.36, 0.12],
                [0.0, 0.12],
            ],
            12,
        );
    });
    let mut post = part(look::enamel(state));
    post.lathe(
        [0.0; 3],
        &upright(),
        &[
            [0.30, 0.12],
            [0.28, 0.22],
            [0.17, 0.34],
            [0.12, 0.60],
            [0.085, 1.4],
            [0.07, 2.2],
            [0.075, 2.7],
            [0.12, 2.92],
            [0.20, 3.02],
        ],
        12,
    );
    painted(&mut b, post, look::TEAL, 171);
    let middle = [0.0, 3.62, 0.0];
    b.on(look::steel(), WHITE, |part| {
        for y in [0.36, 2.72] {
            part.lathe(
                [0.0, y, 0.0],
                &upright(),
                &[[0.10, -0.03], [0.185, 0.0], [0.10, 0.03]],
                12,
            );
        }
        // The ring of the lens with four wings on its sides and an antenna.
        part.lathe(
            middle,
            &ahead(),
            &[
                [0.50, -0.17],
                [0.60, -0.17],
                [0.64, -0.10],
                [0.655, 0.0],
                [0.64, 0.10],
                [0.60, 0.17],
                [0.50, 0.17],
            ],
            22,
        );
        for side in [-1.0_f32, 1.0] {
            for (n, y) in [0.16_f32, 0.0, -0.16].into_iter().enumerate() {
                let long = [0.30, 0.42, 0.30][n];
                part.tube(
                    &[
                        ([side * 0.62, middle[1] + y, 0.0], 0.022),
                        ([side * (0.64 + long), middle[1] + y * 1.5, 0.0], 0.006),
                    ],
                    6,
                );
            }
        }
        part.tube(
            &[
                ([0.0, middle[1] + 0.62, 0.0], 0.03),
                ([0.0, middle[1] + 1.15, 0.0], 0.006),
            ],
            6,
        );
        for (up, wide) in [(0.80, 0.12), (0.92, 0.08)] {
            hoop(part, [0.0, middle[1] + up, 0.0], wide, 0.01, &upright(), 14);
        }
    });
    for side in [-1.0_f32, 1.0] {
        let look_out = turn(-FRAC_PI_2, if side > 0.0 { PI } else { 0.0 }, 0.0);
        let z = side * 0.16;
        b.on(look::enamel(State::Kept), look::CREAM, |part| {
            part.lathe(
                [middle[0], middle[1], z],
                &look_out,
                &[[0.52, 0.0], [0.0, 0.012]],
                22,
            );
        });
        let plane = Plane {
            from: [0.0, middle[1], z + side * 0.014],
            right: [side, 0.0, 0.0],
            on: UP,
            up: [0.0, 0.0, side],
        };
        b.on(look::enamel(State::Kept), look::BLACK, |part| {
            for n in 0..12 {
                let [sine, cosine] = sine_and_cosine(count(n) * TAU / 12.0);
                let half = if n % 3 == 0 { 0.022 } else { 0.010 };
                let at = |far: f32, off: f32| {
                    plane.point(
                        [far * sine + off * cosine, far * cosine - off * sine],
                        0.002,
                    )
                };
                face(
                    part,
                    &[
                        at(0.36, -half * 0.4),
                        at(0.36, half * 0.4),
                        at(0.46, half),
                        at(0.46, -half),
                    ],
                    plane.up,
                );
            }
            // The hands. One of a worse clock came down to the six.
            let fallen = state >= State::Broken && side < 0.0;
            for (angle, long, half) in [
                (if fallen { PI + 0.06 } else { -TAU / 5.0 }, 0.40, 0.012),
                (-TAU * 0.183, 0.26, 0.018),
            ] {
                let [sine, cosine] = sine_and_cosine(angle);
                let at = |far: f32, off: f32| {
                    plane.point(
                        [far * sine + off * cosine, far * cosine - off * sine],
                        0.006,
                    )
                };
                face(
                    part,
                    &[
                        at(-0.06, -half),
                        at(-0.06, half),
                        at(long, half * 0.3),
                        at(long, -half * 0.3),
                    ],
                    plane.up,
                );
            }
        });
        if !b.gone([0.0, 0.1, 0.7, 1.0]) {
            let mut pane = part(look::glass(state));
            pane.lathe(
                [middle[0], middle[1], z],
                &look_out,
                &[[0.52, 0.02], [0.40, 0.045], [0.20, 0.06], [0.0, 0.065]],
                16,
            );
            laid(&mut b, &pane, look::glass(state), WHITE);
        }
    }
    let lean = b.by([0.0, 0.0, 0.0, 0.10]);
    b.bend(|[_, y, _]| [lean * y, -lean * y * 0.05, 0.0]);
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    far.on(look::enamel(state), look::TEAL, |part| {
        part.tube(&[([0.0; 3], 0.12), ([0.0, 3.1, 0.0], 0.08)], 5);
    });
    far.on(look::enamel(state), look::CREAM, |part| {
        part.lathe(
            middle,
            &ahead(),
            &[[0.0, -0.16], [0.6, -0.15], [0.6, 0.15], [0.0, 0.16]],
            10,
        );
    });
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: vec![
            solid([-0.3, 0.0, -0.3], [0.3, 0.3, 0.3]),
            solid([-0.1, 0.3, -0.1], [0.1, 3.0, 0.1]),
        ],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// The rocket for children: it stood on an arm that rocked it for a coin, with a saddle, two handles, fins and round windows.
fn rocket(state: State) -> Piece {
    let name = "rocket_ride_2";
    let mut b = Build::new(name, state);
    b.on(look::enamel(state), look::CREAM, |part| {
        crate_of(part, [-0.42, 0.0, -0.80], [0.42, 0.20, 0.80], 0.05);
    });
    b.on(look::steel(), WHITE, |part| {
        for y in [0.05, 0.15] {
            for x in [-0.424_f32, 0.424] {
                part.tube(&[([x, y, -0.72], 0.012), ([x, y, 0.72], 0.012)], 5);
            }
        }
        // The arm, thick at its foot.
        part.lathe(
            [0.0, 0.19, 0.05],
            &upright(),
            &[[0.20, 0.0], [0.18, 0.04], [0.08, 0.08], [0.06, 0.30]],
            14,
        );
        // The box for the coin on its own post.
        part.tube(
            &[([0.30, 0.18, -0.60], 0.022), ([0.30, 0.78, -0.60], 0.022)],
            8,
        );
    });
    b.on(look::enamel(state), look::RED, |part| {
        crate_of(part, [0.20, 0.76, -0.66], [0.40, 1.02, -0.53], 0.025);
    });
    b.on(look::enamel(State::Kept), look::BLACK, |part| {
        crate_of(part, [0.293, 0.90, -0.664], [0.307, 0.95, -0.65], 0.0);
    });
    let box_ = Plane {
        from: [0.30, 0.80, -0.661],
        right: [-1.0, 0.0, 0.0],
        on: UP,
        up: OUT,
    };
    words(&mut b, &box_, "10", [0.06, 0.3], 0.012, look::CREAM);
    // It points up a little, and one whose arm broke lies with its nose on the ground.
    let tilt = [
        b.by([0.16, 0.10, -0.12, -0.42]),
        0.0,
        b.by([0.0, 0.05, -0.22, 0.5]),
    ];
    let high = b.by([0.86, 0.86, 0.80, 0.70]);
    b.put([0.0, high, 0.05], tilt, ship);
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    far.on(look::enamel(state), look::RED, |part| {
        part.lathe(
            [0.0, 0.86, 0.05],
            &ahead(),
            &[
                [0.0, -0.95],
                [0.18, -0.8],
                [0.30, 0.0],
                [0.2, 0.7],
                [0.0, 1.05],
            ],
            8,
        );
        crate_of(part, [-0.42, 0.0, -0.80], [0.42, 0.20, 0.80], 0.0);
    });
    b.into_piece(Piece {
        kind: Kind::Seat,
        far: far.into_parts(),
        solid: vec![
            solid([-0.42, 0.0, -0.80], [0.42, 0.20, 0.80]),
            solid([-0.28, 0.55, -0.85], [0.28, 1.10, 0.95]),
            solid([0.20, 0.2, -0.66], [0.40, 1.02, -0.53]),
        ],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// The rocket itself, with its nose to the north and its middle at 0, 0, 0.
fn ship(b: &mut Build) {
    let state = b.state;
    let hull = [
        [0.0, -0.86],
        [0.13, -0.86],
        [0.17, -0.78],
        [0.24, -0.55],
        [0.295, -0.2],
        [0.31, 0.10],
        [0.285, 0.42],
        [0.22, 0.70],
    ];
    let mut body = part(look::enamel(state));
    body.lathe([0.0; 3], &ahead(), &hull, 22);
    // The hole in which a child sat.
    let seat = |[x, y, z]: Point| {
        if y < 0.0 {
            return 1.0;
        }
        let [a, c] = [x / 0.19, (z - 0.16) / 0.33];
        (a * a + c * c).sqrt() - 1.0
    };
    let (body, edges) = body.cut(|at| seat(at) * 0.19, 0.03);
    painted(b, body, look::RED, 201);
    super::hull::framed(b, &edges, 0.03);
    let mut nose = part(look::enamel(state));
    nose.lathe(
        [0.0; 3],
        &ahead(),
        &[[0.22, 0.70], [0.13, 0.93], [0.045, 1.08], [0.0, 1.10]],
        16,
    );
    painted(b, nose, look::CREAM, 203);
    b.on(look::enamel(State::Kept), look::BLACK, |part| {
        part.lathe(
            [0.0, -0.05, 0.16],
            &upright(),
            &[[0.27, 0.0], [0.0, 0.0]],
            10,
        );
    });
    b.on(look::enamel(state), look::DARK, |part| {
        part.block([0.0, 0.03, 0.24], [0.16, 0.05, 0.20], 0.03);
        part.block_turned(
            [0.0, 0.20, 0.43],
            [0.15, 0.17, 0.035],
            0.02,
            &turn(0.2, 0.0, 0.0),
        );
    });
    b.on(look::steel(), WHITE, |part| {
        for on in [0.70, -0.55] {
            let wide = if on > 0.0 { 0.226 } else { 0.246 };
            hoop(
                part,
                [0.0, 0.0, -on],
                wide,
                0.014,
                &turn(FRAC_PI_2, 0.0, 0.0),
                22,
            );
        }
        part.tube(&[([0.0, 0.0, -1.09], 0.012), ([0.0, 0.0, -1.30], 0.003)], 5);
        // The handles.
        part.tube(
            &[([-0.13, 0.36, -0.10], 0.014), ([0.13, 0.36, -0.10], 0.014)],
            6,
        );
        part.tube(
            &[([0.0, 0.18, -0.14], 0.016), ([0.0, 0.36, -0.10], 0.014)],
            6,
        );
        // The nozzle.
        part.lathe(
            [0.0, 0.0, 0.84],
            &turn(FRAC_PI_2, 0.0, 0.0),
            &[
                [0.10, 0.0],
                [0.12, 0.05],
                [0.17, 0.16],
                [0.15, 0.16],
                [0.08, 0.04],
                [0.0, 0.03],
            ],
            12,
        );
        for side in [-1.0_f32, 1.0] {
            for z in [-0.36_f32, 0.62] {
                // A round window on each side, before and behind the seat.
                let x = if z < 0.0 { 0.272 } else { 0.225 };
                part.lathe(
                    [side * x, 0.06, z],
                    &turn(0.0, 0.0, -side * FRAC_PI_2),
                    &[[0.075, -0.03], [0.075, 0.016], [0.055, 0.02], [0.05, 0.012]],
                    9,
                );
            }
        }
    });
    b.on(look::enamel(State::Kept), look::BLACK, |part| {
        for side in [-1.0_f32, 1.0] {
            for z in [-0.36_f32, 0.62] {
                let x = if z < 0.0 { 0.272 } else { 0.225 };
                part.lathe(
                    [side * x, 0.06, z],
                    &turn(0.0, 0.0, -side * FRAC_PI_2),
                    &[[0.052, 0.012], [0.0, 0.012]],
                    9,
                );
            }
        }
    });
    let outline: Vec<Flat> = vec![
        [0.42, 0.20],
        [0.62, 0.26],
        [0.94, 0.56],
        [1.08, 0.58],
        [1.04, 0.38],
        [0.86, 0.10],
    ];
    for n in 0..3 {
        if n == 1 && b.is(State::Broken) {
            continue;
        }
        let mut fin = part(look::enamel(state));
        fin.slab(&outline, 0.045, 0.012);
        fin.moved(0, [0.0225, 0.0, 0.0], &turn(0.0, -FRAC_PI_2, 0.0));
        let around = turn(0.0, 0.0, count(n) * TAU / 3.0);
        fin.moved(0, [0.0; 3], &around);
        painted(b, fin, look::CREAM, 205 + u32::try_from(n).unwrap_or(0));
    }
    for side in [-1.0_f32, 1.0] {
        let plane = Plane {
            from: [side * 0.300, -0.13, 0.12],
            right: [0.0, 0.0, -side],
            on: UP,
            up: [side, 0.0, 0.0],
        };
        words(
            b,
            &plane,
            "LITTLE DIPPER",
            [0.075, 0.24],
            0.014,
            look::CREAM,
        );
    }
}

/// The lamp of the street of tomorrow: a stem like a needle that carries three rings, each smaller than the one below.
fn rings(state: State) -> Piece {
    let name = "ring_lamp";
    let mut b = Build::new(name, state);
    let lean = [0.0, 0.0, b.by([0.0, 0.01, 0.05, 0.12])];
    b.on(look::concrete(), WHITE, |part| {
        part.lathe(
            [0.0; 3],
            &upright(),
            &[
                [0.0, -0.1],
                [0.34, -0.1],
                [0.34, 0.06],
                [0.30, 0.10],
                [0.0, 0.10],
            ],
            12,
        );
    });
    let mut stem = part(look::enamel(state));
    stem.lathe(
        [0.0; 3],
        &turn(lean[0], lean[1], lean[2]),
        &[
            [0.24, 0.08],
            [0.18, 0.18],
            [0.10, 0.50],
            [0.07, 1.2],
            [0.055, 3.0],
            [0.05, 4.4],
            [0.02, 5.6],
            [0.004, 6.1],
        ],
        9,
    );
    painted(&mut b, stem, look::CREAM, 211);
    b.put([0.0; 3], lean, |b| {
        for (n, (y, wide)) in RINGS.into_iter().enumerate() {
            let tilt = if b.gone([0.0, 0.0, 0.4, 0.8]) {
                b.dice.from(0.15, 0.4)
            } else {
                0.0
            };
            let level = turn(tilt, 0.0, tilt * 0.6);
            b.on(look::steel(), WHITE, |part| {
                // The ring is a channel that is open below, where the tube lies.
                let rows = [
                    [wide - 0.045, 0.0],
                    [wide - 0.05, 0.05],
                    [wide, 0.075],
                    [wide + 0.05, 0.05],
                    [wide + 0.045, 0.0],
                ]
                .map(|[far, up]: Flat| {
                    places(0.0, TAU, 24)
                        .map(|angle| {
                            let [sine, cosine] = sine_and_cosine(angle);
                            plus([0.0, y, 0.0], level.of([far * cosine, up, far * sine]), 1.0)
                        })
                        .collect::<Vec<Point>>()
                });
                let mut rows = rows.to_vec();
                rows.reverse();
                part.net(&rows, 0.4);
                part.lathe(
                    [0.0, y, 0.0],
                    &upright(),
                    &[[0.05, -0.05], [0.09, 0.0], [0.05, 0.05]],
                    10,
                );
                for m in 0..3 {
                    let [sine, cosine] = sine_and_cosine(count(m) * TAU / 3.0 + count(n) * 0.5);
                    let end = plus(
                        [0.0, y, 0.0],
                        level.of([wide * cosine, 0.05, wide * sine]),
                        1.0,
                    );
                    part.tube(&[([0.0, y, 0.0], 0.014), (end, 0.010)], 5);
                }
            });
        }
    });
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    far.on(look::enamel(state), look::CREAM, |part| {
        part.tube(&[([0.0; 3], 0.10), ([0.0, 5.9, 0.0], 0.03)], 4);
    });
    far.on(look::steel(), WHITE, |part| {
        for (y, wide) in RINGS {
            hoop(part, [0.0, y, 0.0], wide, 0.05, &upright(), 8);
        }
    });
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: vec![
            solid([-0.3, 0.0, -0.3], [0.3, 0.12, 0.3]),
            solid([-0.09, 0.0, -0.09], [0.09, 5.8, 0.09]),
        ],
        sockets: vec![Socket {
            name: "lamp",
            at: Frame::default(),
        }],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// Each ring of the lamp: how high, and how far from the stem.
const RINGS: [(f32, f32); 3] = [(4.10, 0.66), (4.65, 0.47), (5.15, 0.30)];

/// The tubes in the rings. The upper one of a lamp that flickers is dead.
fn rings_light(state: State) -> Piece {
    let mut b = Build::new("ring_light", state);
    for (n, (y, wide)) in RINGS.into_iter().enumerate() {
        let dead = n == 2 && b.is(State::Worn);
        let (surface, tint) = if dead {
            (look::enamel(state), [186, 176, 168])
        } else {
            glowing(state, look::SEA)
        };
        b.on(surface, tint, |part| {
            hoop(part, [0.0, y + 0.012, 0.0], wide, 0.022, &upright(), 24);
        });
    }
    b.into_piece(Piece {
        kind: look::lamp(state, look::SEA, 11.0),
        ..Piece::new(Name::new("retro", "ring_light", state))
    })
}
