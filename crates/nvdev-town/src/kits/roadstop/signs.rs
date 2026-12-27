// SPDX-License-Identifier: GPL-3.0-only

//! The signs: letters on the roof of the diner, two signs on pylons, prices, and the tubes that run along the roofs.

use std::f32::consts::PI;

use super::form::{
    Build, Flat, GROUND, OUT, Plane, Point, Step, Tint, UP, WHITE, angle, band, bar, beam, boxed,
    count, crate_of, cross, places, plus, ribs, unit,
};
use super::letters::{Stroke, Text, curve, plate, ring, text};
use super::panes::shade;
use super::tubes::{along as run, burns, feeder, glass, lamp, owl, sheet, trays};
use super::{diner, look};
use crate::kit::{Frame, MODULE, Name, Piece, Socket, Solid, State};

fn piece(name: &str, state: State) -> Piece {
    Piece::new(Name::new("roadstop", name, state))
}

fn lamp_at(at: Point) -> Vec<Socket> {
    vec![Socket {
        name: "lamp",
        at: Frame { at, yaw: 0.0 },
    }]
}

/// A tube below the edge of the roof of the diner, over five modules.
fn eave_tube(state: State) -> Piece {
    let name = "diner_tube_5";
    let mut b = Build::new(name, state);
    let path: Vec<Point> = places(0.02, 5.0 * MODULE - 0.02, 5)
        .map(|x| [x, diner::TOP - 0.03, -0.2])
        .collect();
    run(&mut b, &path, [0.0, -1.0, 0.0], look::ROSE);
    b.into_piece(Piece {
        kind: lamp(state, look::ROSE, 5.0),
        sockets: lamp_at([2.5 * MODULE, diner::TOP - 0.2, -0.45]),
        ..piece(name, state)
    })
}

/// The name of the diner on its roof: two words of open trays with tubes on a frame of angle iron, propped from behind.
fn roof_sign(state: State) -> Piece {
    let name = "sign_roof";
    let mut b = Build::new(name, state);
    let lean = b.by([0.0, 0.015, 0.06, 0.16]);
    let says = text("DOT'S DINER", 0.78, 0.24);
    let half = says.wide / 2.0 + 0.1;
    let mut burning = 0;
    b.put([0.0; 3], [lean, 0.0, lean * 0.3], |b| {
        let iron = look::zinc(State::Broken);
        let post = angle(0.045, 0.006);
        b.on(iron, [176, 160, 146], |part| {
            for y in [0.32, 1.02] {
                bar(part, &post, [-half, y, 0.03], [half, y, 0.03], UP);
            }
            for n in 0..6 {
                let x = -half + 0.05 + (2.0 * half - 0.1) * count(n) / 5.0;
                bar(part, &post, [x, 0.0, 0.05], [x, 1.2, 0.05], [1.0, 0.0, 0.0]);
                bar(
                    part,
                    &post,
                    [x, 0.98, 0.06],
                    [x, 0.02, 0.9],
                    [1.0, 0.0, 0.0],
                );
                crate_of(part, [x - 0.07, -0.02, -0.02], [x + 0.07, 0.01, 0.12], 0.0);
            }
        });
        burning = trays(
            b,
            &says.strokes,
            &sheet([0.0, 0.28, 0.0], false),
            [0.12, 0.09],
            (look::red(b.state), WHITE),
            look::ROSE,
        );
        feeder(b, [half * 0.6, 0.16, 0.2]);
        // A pipe leads the wires down.
        b.on(look::zinc(State::Worn), WHITE, |part| {
            part.tube(
                &[
                    ([half * 0.6, 0.06, 0.24], 0.014),
                    ([half * 0.6, 0.02, 0.5], 0.014),
                    ([half * 0.6, 0.0, 1.0], 0.014),
                ],
                6,
            );
        });
    });
    b.weather(|at, _| [1.0 - 0.18 * super::form::cloud(at, 0.4, 5); 3]);
    debug_assert_eq!(burning > 0, burns(state));
    let solid = Solid::Box {
        centre: [0.0, 0.6, 0.05],
        half: [half, 0.6, 0.1],
        yaw: 0.0,
    };
    b.into_piece(Piece {
        kind: lamp(state, look::ROSE, 9.0),
        far: far_letters(state, &says, [0.0, 0.28, 0.0]),
        solid: vec![solid],
        sockets: lamp_at([0.0, 0.7, -0.8]),
        ..piece(name, state)
    })
}

/// Letters from afar: each stroke is a flat strip.
fn far_letters(state: State, says: &Text, at: Point) -> Vec<crate::kit::Part> {
    let mut b = Build::new("far", state);
    let (surface, tint) = if burns(state) {
        (look::glow(look::ROSE), WHITE)
    } else {
        (look::red(state), WHITE)
    };
    let plane = sheet(at, false);
    b.on(surface, tint, |part| {
        for stroke in &says.strokes {
            band(
                part,
                &plane,
                &stroke.steps(),
                &[[0.045, 0.05], [-0.045, 0.05]],
            );
        }
    });
    b.into_parts()
}

/// The name of the diner as a hand writes it, in one line of the pen and its two small marks. 1 is the height of the D.
fn written() -> Vec<Vec<Flat>> {
    vec![
        // The D: down its stem, round its foot and over to a loop at its head.
        curve(
            &[
                [0.2, 0.92],
                [0.17, 0.5],
                [0.1, 0.1],
                [0.02, 0.02],
                [0.0, 0.1],
                [0.1, 0.12],
                [0.34, 0.02],
                [0.6, 0.14],
                [0.72, 0.48],
                [0.6, 0.86],
                [0.3, 1.0],
                [0.04, 0.92],
                [-0.02, 0.76],
            ],
            4,
        ),
        // The o, on whose loop the t begins, and the s after it.
        curve(
            &[
                [1.06, 0.4],
                [0.9, 0.44],
                [0.81, 0.24],
                [0.88, 0.03],
                [1.04, 0.03],
                [1.13, 0.22],
                [1.06, 0.4],
                [1.14, 0.33],
                [1.3, 0.4],
                [1.5, 0.92],
                [1.44, 0.4],
                [1.44, 0.1],
                [1.54, 0.01],
                [1.72, 0.16],
            ],
            4,
        ),
        curve(&[[1.3, 0.6], [1.5, 0.63], [1.7, 0.62]], 3),
        curve(&[[1.84, 0.95], [1.87, 0.82], [1.8, 0.7]], 3),
        curve(
            &[
                [1.72, 0.16],
                [1.98, 0.46],
                [2.02, 0.4],
                [2.12, 0.18],
                [2.06, 0.02],
                [1.9, 0.03],
            ],
            4,
        ),
        // A long stroke below.
        curve(
            &[
                [2.06, 0.02],
                [2.4, 0.1],
                [2.1, -0.16],
                [1.2, -0.2],
                [0.2, -0.26],
            ],
            5,
        ),
    ]
}

/// The sign of the diner at the road: a fin of steel on two posts, a board in the shape of an arrow with the name in
/// tubes, and a row of round lamps along its edge.
fn pylon_diner(state: State) -> Piece {
    let name = "sign_pylon_diner";
    let mut b = Build::new(name, state);
    let lean = b.by([0.01, 0.035, 0.07, 0.17]);
    foot(&mut b, [0.55, 0.45]);
    b.put([0.0; 3], [lean * 0.4, 0.0, lean], |b| {
        posts(b, [-0.3, 0.3], 7.4);
        fin(b);
        for turned in [false, true] {
            dots_board(b, turned);
        }
        rim(b, &arrow(), 0.19);
        // The lower board with the word in letters.
        for turned in [false, true] {
            let side = if turned { 0.14 } else { -0.14 };
            let says = text("DINER", 0.56, 0.22);
            trays(
                b,
                &says.strokes,
                &sheet([0.0, 3.62, side], turned),
                [0.09, 0.07],
                (look::red(b.state), WHITE),
                look::SEA,
            );
        }
        let low: Vec<Flat> = vec![[-1.35, 3.42], [1.35, 3.42], [1.35, 4.36], [-1.35, 4.36]];
        body(b, &low, 0.135, look::enamel(b.state), WHITE);
        rim(b, &low, 0.145);
    });
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    far_boards(
        &mut far,
        look::teal(state),
        &[
            (arrow(), 0.18),
            (
                vec![[-1.35, 3.42], [1.35, 3.42], [1.35, 4.36], [-1.35, 4.36]],
                0.13,
            ),
        ],
        7.4,
    );
    b.into_piece(Piece {
        kind: lamp(state, look::EMBER, 9.0),
        far: far.into_parts(),
        solid: vec![
            upright(0.45, 3.7),
            Solid::Box {
                centre: [0.0, 5.3, 0.0],
                half: [2.2, 1.7, 0.2],
                yaw: 0.0,
            },
        ],
        sockets: lamp_at([0.0, 4.6, -1.6]),
        ..piece(name, state)
    })
}

fn upright(half: f32, high: f32) -> Solid {
    Solid::Box {
        centre: [0.0, high / 2.0, 0.0],
        half: [half, high / 2.0, 0.15],
        yaw: 0.0,
    }
}

/// A block of concrete in the ground with bolts round the posts.
fn foot(b: &mut Build, [x, z]: Flat) {
    b.on(look::concrete(b.state), WHITE, |part| {
        crate_of(part, [-x, -0.1, -z], [x, 0.16, z], 0.03);
    });
}

/// Two posts of wide-flange steel with plates at their feet.
fn posts(b: &mut Build, across: [f32; 2], high: f32) {
    b.on(look::red(b.state), WHITE, |part| {
        for x in across {
            bar(
                part,
                &beam(0.14, 0.15, 0.012),
                [x, 0.17, 0.0],
                [x, high, 0.0],
                [0.0, 0.0, 1.0],
            );
            crate_of(
                part,
                [x - 0.13, 0.155, -0.14],
                [x + 0.13, 0.18, 0.14],
                0.003,
            );
        }
        // Struts between them.
        for y in [0.9, 1.7, 2.5, 3.2] {
            crate_of(
                part,
                [across[0], y, -0.02],
                [across[1], y + 0.07, 0.02],
                0.004,
            );
        }
    });
    b.on(look::zinc(State::Broken), [150, 130, 116], |part| {
        for x in across {
            for (dx, dz) in [(-0.1, -0.11), (0.1, -0.11), (-0.1, 0.11), (0.1, 0.11)] {
                part.tube(
                    &[
                        ([x + dx, 0.17, dz], 0.016),
                        ([x + dx, 0.2, dz], 0.016),
                        ([x + dx, 0.2, dz], 0.009),
                        ([x + dx, 0.225, dz], 0.009),
                    ],
                    6,
                );
            }
        }
    });
}

/// The fin above and below the boards, of ribbed steel.
fn fin(b: &mut Build) {
    b.patch(look::steel(b.state), WHITE, |part| {
        for side in [-1.0_f32, 1.0] {
            let line = [-0.42, 0.42].map(|x| Step {
                at: [x, 0.09 * side],
                out: [0.0, side],
                long: x,
            });
            band(part, &GROUND, &line, &ribs([4.36, 4.62], 5, 0.012, 0.0));
            band(part, &GROUND, &line, &ribs([6.8, 8.1], 24, 0.012, 0.0));
            let end = [-0.1, 0.1].map(|z| Step {
                at: [0.42 * side, z],
                out: [side, 0.0],
                long: z,
            });
            band(part, &GROUND, &end, &[[0.0, 4.36], [0.0, 4.62]]);
            band(part, &GROUND, &end, &[[0.0, 6.8], [0.0, 8.1]]);
        }
    });
    b.on(look::teal(b.state), WHITE, |part| {
        crate_of(part, [-0.46, 8.1, -0.13], [0.46, 8.18, 0.13], 0.02);
    });
}

/// The outline of the upper board: a round body, out of which a band sweeps to the west and down into the head of an arrow.
fn arrow() -> Vec<Flat> {
    let mut all = curve(
        &[
            [1.62, 4.72],
            [0.6, 4.62],
            [-0.8, 4.68],
            [-1.7, 4.98],
            [-2.0, 5.6],
            [-1.8, 6.3],
            [-1.0, 6.74],
            [0.4, 6.86],
            [1.7, 6.72],
            [2.55, 6.2],
            [2.82, 5.3],
            [2.8, 4.45],
        ],
        3,
    );
    all.extend([[3.12, 4.45], [2.5, 3.55], [1.88, 4.45], [2.2, 4.45]]);
    all.extend(curve(&[[2.2, 4.9], [2.05, 5.22], [1.82, 5.1]], 2));
    all
}

/// A board of sheet steel with this outline, so thick to each side.
fn body(b: &mut Build, outline: &[Flat], half: f32, surface: crate::kit::Surface, tint: Tint) {
    b.patch(surface, tint, |part| {
        for turned in [false, true] {
            let side = if turned { half } else { -half };
            let corners: Vec<Point> = outline.iter().map(|[x, y]| [*x, *y, side]).collect();
            super::form::fill(part, &corners, [0.0, 0.0, side]);
        }
    });
}

/// An edge of steel round a board, with a lip on both sides.
fn rim(b: &mut Build, outline: &[Flat], half: f32) {
    let edge = Stroke {
        points: outline.to_vec(),
        closed: true,
        letter: 0,
    };
    let plane = Plane {
        from: [0.0; 3],
        right: [1.0, 0.0, 0.0],
        on: UP,
        up: [0.0, 0.0, 1.0],
    };
    let out = if around(outline) { -1.0 } else { 1.0 };
    let section = [
        [-0.05, half],
        [0.0, half + 0.012],
        [0.02, half],
        [0.02, 0.0],
        [0.02, -half],
        [0.0, -half - 0.012],
        [-0.05, -half],
    ];
    let mut section: Vec<Flat> = section.map(|[x, y]| [x * out, y]).to_vec();
    if out > 0.0 {
        section.reverse();
    }
    b.on(look::steel(b.state), WHITE, |part| {
        band(part, &plane, &edge.steps(), &section);
    });
}

/// Whether an outline goes round against the clock.
fn around(outline: &[Flat]) -> bool {
    let next = outline.iter().cycle().skip(1);
    let twice: f32 = outline
        .iter()
        .zip(next)
        .map(|(a, b)| a[0] * b[1] - a[1] * b[0])
        .sum();
    twice > 0.0
}

/// One side of the upper board: the written name in tubes over a painted shadow, and the lamps on its edge.
fn dots_board(b: &mut Build, turned: bool) {
    let half = 0.18;
    let side = if turned { half } else { -half };
    let toward = [0.0, 0.0, side];
    if !turned {
        body(b, &arrow(), half, look::teal(b.state), WHITE);
    }
    let size = 1.36;
    let plane = sheet([1.36, 5.1, side * 1.02], turned);
    let from = if turned {
        [-1.36, 5.1, side * 1.02]
    } else {
        plane.from
    };
    let plane = Plane { from, ..plane };
    for (number, points) in written().into_iter().enumerate() {
        let points: Vec<Flat> = points
            .iter()
            .map(|[x, y]| [x * size * 0.96, y * size])
            .collect();
        let stroke = Stroke {
            points,
            closed: false,
            letter: number,
        };
        b.on(look::enamel(b.state), WHITE, |part| {
            stroke.solid(part, &plane, &plate(0.17, 0.02, 0.006));
        });
        b.on(look::red(b.state), WHITE, |part| {
            stroke.solid(part, &plane, &plate(0.1, 0.045, 0.008));
        });
        if b.gone([0.0, 0.0, 0.3, 0.8]) {
            continue;
        }
        let dead = b.gone([0.0, 0.1, 1.0, 1.0]) && number > 1;
        let (surface, tint) = glass(b.state, look::ROSE, !dead);
        b.on(surface, tint, |part| {
            stroke.tube(part, &plane, 0.075, 0.012, 6);
        });
    }
    // Round lamps in cups, a hand in from the edge and a foot apart.
    for at in along(&arrow(), 0.3, 0.085) {
        bulb(b, [at[0], at[1], side], toward);
    }
}

/// Places along a closed outline, `every` metres apart and so far in from it.
fn along(outline: &[Flat], every: f32, deep: f32) -> Vec<Flat> {
    let mut all = Vec::new();
    let mut rest = every / 2.0;
    let next = outline.iter().cycle().skip(1);
    let sign = if around(outline) { 1.0 } else { -1.0 };
    for (a, c) in outline.iter().zip(next) {
        let way = [c[0] - a[0], c[1] - a[1]];
        let long = (way[0] * way[0] + way[1] * way[1]).sqrt().max(1e-4);
        let way = way.map(|n| n / long);
        while rest < long {
            all.push([
                a[0] + way[0] * rest - way[1] * sign * deep,
                a[1] + way[1] * rest + way[0] * sign * deep,
            ]);
            rest += every;
        }
        rest -= long;
    }
    all
}

/// A round lamp in its cup: it burns, is dead, or only the cup is left.
fn bulb(b: &mut Build, at: Point, toward: Point) {
    let way = unit(toward);
    b.on(look::steel(b.state), WHITE, |part| {
        part.tube(&[(at, 0.045), (plus(at, way, 0.02), 0.04)], 7);
    });
    if b.gone([0.02, 0.2, 0.6, 0.9]) {
        return;
    }
    let dead = b.gone([0.1, 0.4, 1.0, 1.0]);
    let (surface, tint) = glass(b.state, look::WARM, !dead);
    b.on(surface, tint, |part| {
        let outline = [(0.02, 0.014), (0.035, 0.027), (0.058, 0.026), (0.072, 0.0)];
        part.tube(&outline.map(|(up, r)| (plus(at, way, up), r)), 6);
    });
}

/// The sign of the filling station at the road: a round shield with the mark, the name on a board below it, and the prices.
fn pylon_station(state: State) -> Piece {
    let name = "sign_pylon_station";
    let mut b = Build::new(name, state);
    let lean = b.by([-0.008, -0.03, -0.065, -0.15]);
    foot(&mut b, [0.75, 0.45]);
    let shield = ring([0.0, 6.35], [1.12, 1.12], 36);
    let board = vec![[-1.7, 4.3], [1.7, 4.3], [1.7, 5.05], [-1.7, 5.05]];
    b.put([0.0; 3], [lean * 0.5, 0.0, lean], |b| {
        posts(b, [-0.5, 0.5], 5.6);
        body(b, &shield, 0.15, look::green(b.state), WHITE);
        rim(b, &shield, 0.16);
        body(b, &board, 0.12, look::enamel(b.state), WHITE);
        rim(b, &board, 0.13);
        for turned in [false, true] {
            let side = if turned { 1.0 } else { -1.0 };
            owl(b, &sheet([0.0, 6.4, 0.152 * side], turned), 1.0, true);
            let line = Stroke {
                points: ring([0.0, 0.0], [0.98, 0.98], 36),
                closed: true,
                letter: 0,
            };
            let plane = sheet([0.0, 6.35, 0.152 * side], turned);
            let (surface, tint) = glass(b.state, look::SEA, true);
            if !b.gone([0.0, 0.0, 0.4, 0.8]) {
                b.on(surface, tint, |part| {
                    line.tube(part, &plane, 0.04, 0.011, 6);
                });
            }
            let says = text("PALLAS", 0.46, 0.26);
            trays(
                b,
                &says.strokes,
                &sheet([0.0, 4.44, 0.122 * side], turned),
                [0.085, 0.06],
                (look::red(b.state), WHITE),
                look::ROSE,
            );
        }
        prices(b, [2.9, 4.1]);
    });
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    far_boards(
        &mut far,
        look::green(state),
        &[(ring([0.0, 6.35], [1.12, 1.12], 12), 0.15), (board, 0.12)],
        5.6,
    );
    b.into_piece(Piece {
        kind: lamp(state, look::EMBER, 9.0),
        far: far.into_parts(),
        solid: vec![
            upright(0.6, 4.2),
            Solid::Box {
                centre: [0.0, 5.9, 0.0],
                half: [1.7, 1.6, 0.2],
                yaw: 0.0,
            },
        ],
        sockets: lamp_at([0.0, 4.9, -1.5]),
        ..piece(name, state)
    })
}

/// Two boards with the prices of old, of which digits have fallen off. No page gave a price: they are made up.
fn prices(b: &mut Build, [low, high]: Flat) {
    let half = (high - low) / 2.0 - 0.02;
    for (n, says) in ["28", "31"].into_iter().enumerate() {
        let y = high - (count(n) + 1.0) * (half + 0.02);
        let hang = b.by([0.0, 0.0, 0.05, 0.2]) * b.dice.from(-1.0, 1.0);
        b.put([0.0, y + half, 0.0], [0.0, 0.0, hang], |b| {
            let outline = vec![[-0.62, -half], [0.62, -half], [0.62, 0.0], [-0.62, 0.0]];
            body(b, &outline, 0.03, look::enamel(b.state), WHITE);
            rim(b, &outline, 0.034);
            for turned in [false, true] {
                let side = if turned { 0.032 } else { -0.032 };
                let digits = text(says, half * 0.72, 0.2);
                let ninth = text("9", half * 0.34, 0.2);
                let plane = sheet([0.0, 0.14 * half - half, side], turned);
                let small = Plane {
                    from: plus([0.0, 0.52 * half - half, side], plane.right, 0.42),
                    ..plane
                };
                for (letters, plane, wide) in [(digits, plane, 0.075), (ninth, small, 0.03)] {
                    for stroke in letters.strokes {
                        if !b.gone([0.0, 0.04, 0.3, 0.6]) {
                            b.on(look::enamel(b.state), look::BLACK, |part| {
                                stroke.solid(part, &plane, &plate(wide, 0.008, 0.002));
                            });
                        }
                    }
                }
            }
        });
    }
}

/// Boards on two posts as they are seen from afar.
fn far_boards(b: &mut Build, surface: crate::kit::Surface, boards: &[(Vec<Flat>, f32)], high: f32) {
    b.on(surface, WHITE, |part| {
        for (outline, half) in boards {
            for side in [-*half, *half] {
                let corners: Vec<Point> = outline.iter().map(|[x, y]| [*x, *y, side]).collect();
                super::form::fill(part, &corners, [0.0, 0.0, side]);
            }
        }
        for x in [-0.4, 0.4] {
            crate_of(part, [x - 0.07, 0.0, -0.07], [x + 0.07, high, 0.07], 0.0);
        }
    });
}

/// Every sign, in this state.
pub(super) fn pieces(state: State) -> Vec<Piece> {
    let _ = (PI, OUT, shade(1.0), boxed(0.1, 0.1, 0.0), cross(UP, OUT));
    vec![
        eave_tube(state),
        roof_sign(state),
        pylon_diner(state),
        pylon_station(state),
    ]
}
