// SPDX-License-Identifier: GPL-3.0-only

//! The robots of the street: one that swept, and one that was a policeman.
//!
//! Each looks to the north and stands with its middle at X 0.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::gear::spikes;
use super::hull::painted;
use super::look;
use super::machines::{ahead, glowing, hoop, sheet, upright, words};
use crate::form::{Build, OUT, Plane, Point, UP, WHITE, count, crate_of, places, plus, solid};
use crate::kit::{Frame, Name, Piece, Socket, State, sine_and_cosine};
use crate::tools::{Tools, part, turn};

/// The robot that swept: half an egg on three wheels, with one wide eye, two arms that end in round brushes, and a hump that was
/// full of dust.
pub(super) fn sweeper(state: State) -> Piece {
    let name = "sweeper_1";
    let mut b = Build::new(name, state);
    let shape = |around: f32, up: f32| -> Point {
        let [sine, cosine] = sine_and_cosine(around);
        let [rise, flat] = sine_and_cosine(up);
        // It is longer behind, where the hump is.
        let long = if sine > 0.0 { 0.72 } else { 0.50 };
        [0.50 * flat * cosine, 0.30 + 0.78 * rise, long * flat * sine]
    };
    let mut dome = part(look::enamel(state));
    dome.sheet([22, 8], |a, c| shape(a * TAU, c * FRAC_PI_2 * 0.985));
    let slot = |[x, y, z]: Point| {
        // The eye is one long slot.
        if z > 0.0 {
            return 1.0;
        }
        let [a, c] = [(x.abs() - 0.18).max(0.0), y - 0.80];
        (a * a + c * c).sqrt() - 0.075
    };
    let (dome, edges) = dome.cut(slot, 0.04);
    painted(&mut b, dome, look::CREAM, 181);
    super::hull::framed(&mut b, &edges, 0.02);
    let mut skirt = part(look::enamel(state));
    skirt.sheet([22, 2], |a, c| {
        let [x, _, z] = shape(a * TAU, 0.0);
        let out = 1.0 + 0.04 * (1.0 - c);
        [x * out, 0.14 + 0.16 * c, z * out]
    });
    painted(&mut b, skirt, look::CORAL, 183);
    b.on(look::enamel(State::Kept), look::BLACK, |part| {
        part.block([0.0, 0.80, -0.27], [0.27, 0.09, 0.03], 0.02);
        part.tube(
            &[([-0.36, 0.13, 0.35], 0.10), ([-0.28, 0.13, 0.35], 0.10)],
            9,
        );
        part.tube(&[([0.28, 0.13, 0.35], 0.10), ([0.36, 0.13, 0.35], 0.10)], 9);
        part.tube(
            &[([-0.04, 0.08, -0.36], 0.08), ([0.04, 0.08, -0.36], 0.08)],
            10,
        );
    });
    let lit = b.dice.from(-0.14, 0.14);
    b.on(look::enamel(State::Kept), [200, 70, 52], |part| {
        part.lathe(
            [lit, 0.80, -0.315],
            &ahead(),
            &[[0.05, 0.0], [0.03, 0.02], [0.0, 0.026]],
            9,
        );
    });
    b.on(look::steel(), WHITE, |part| {
        // A ridge over the head, an antenna and a chimney for the dust.
        let ridge: Vec<(Point, f32)> = places(1.08, PI - 0.1, 12)
            .map(|up| {
                let side = if up < FRAC_PI_2 {
                    -FRAC_PI_2
                } else {
                    FRAC_PI_2
                };
                (
                    plus(
                        shape(side, if up < FRAC_PI_2 { up } else { PI - up }),
                        UP,
                        0.012,
                    ),
                    0.02,
                )
            })
            .collect();
        part.tube(&ridge, 6);
        part.tube(
            &[([0.22, 0.98, 0.1], 0.012), ([0.26, 1.42, 0.16], 0.005)],
            5,
        );
        part.lathe(
            [0.26, 1.43, 0.16],
            &upright(),
            &[[0.0, -0.022], [0.022, 0.0], [0.0, 0.022]],
            8,
        );
        part.lathe(
            [-0.18, 0.92, 0.34],
            &turn(0.25, 0.0, 0.1),
            &[
                [0.07, 0.0],
                [0.065, 0.16],
                [0.10, 0.20],
                [0.085, 0.20],
                [0.05, 0.14],
            ],
            9,
        );
    });
    for side in [-1.0_f32, 1.0] {
        let lost = side > 0.0 && b.is(State::Broken);
        let reach = if b.is(State::Broken) { 0.10 } else { 0.0 };
        let [shoulder, elbow, wrist]: [Point; 3] = [
            [side * 0.45, 0.62, -0.10],
            [side * 0.72, 0.52 - reach, -0.40],
            [side * 0.56, 0.24, -0.74],
        ];
        b.on(look::steel(), WHITE, |part| {
            part.lathe(
                shoulder,
                &turn(0.0, 0.0, -side * FRAC_PI_2),
                &[[0.10, -0.06], [0.10, 0.03], [0.05, 0.07], [0.0, 0.075]],
                9,
            );
            // An arm of rings, as a hose has them.
            for (from, to, last) in [(shoulder, elbow, false), (elbow, wrist, true)] {
                if lost && last {
                    continue;
                }
                let path: Vec<(Point, f32)> = (0..=14)
                    .map(|n| {
                        let at = crate::tools::mix(from, to, count(n) / 14.0);
                        (at, if n % 2 == 0 { 0.036 } else { 0.047 })
                    })
                    .collect();
                part.tube(&path, 8);
            }
        });
        if lost {
            continue;
        }
        let lean = turn(-0.10, 0.0, side * 0.05);
        b.on(look::enamel(state), look::CORAL, |part| {
            part.lathe(
                [wrist[0], 0.13, wrist[2]],
                &lean,
                &[[0.20, 0.0], [0.19, 0.04], [0.08, 0.09], [0.0, 0.10]],
                12,
            );
        });
        b.on(look::cloth(), [110, 92, 70], |part| {
            // Bristles that spread to the ground.
            part.lathe(
                [wrist[0], 0.13, wrist[2]],
                &lean,
                &[[0.27, -0.125], [0.23, -0.06], [0.18, 0.005]],
                14,
            );
        });
    }
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    far.on(look::enamel(state), look::CREAM, |part| {
        part.sheet([8, 3], |a, c| shape(a * TAU, c * 1.5));
    });
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: vec![
            solid([-0.5, 0.0, -0.45], [0.5, 1.0, 0.65]),
            solid([-0.75, 0.0, -0.95], [0.75, 0.3, -0.45]),
        ],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// The robot policeman: a box like a bullet in which a telephone to the station was, with a head, a cap, a star and two arms that
/// said stop and go.
pub(super) fn policeman(state: State) -> Piece {
    let name = "police_box_1";
    let mut b = Build::new(name, state);
    b.on(look::concrete(), WHITE, |part| {
        part.lathe(
            [0.0; 3],
            &upright(),
            &[
                [0.0, -0.1],
                [0.62, -0.1],
                [0.62, 0.08],
                [0.57, 0.13],
                [0.0, 0.13],
            ],
            14,
        );
    });
    let mut body = part(look::enamel(state));
    body.lathe(
        [0.0, 0.13, 0.0],
        &upright(),
        &[
            [0.46, 0.0],
            [0.46, 0.05],
            [0.42, 0.09],
            [0.42, 0.62],
            [0.46, 1.16],
            [0.45, 1.34],
            [0.36, 1.50],
            [0.20, 1.58],
        ],
        18,
    );
    // The small door stands open where somebody called for help.
    let door = |[x, y, z]: Point| {
        if z > 0.0 {
            return 1.0;
        }
        (x.abs() - 0.16).max((y - 0.84).abs() - 0.24)
    };
    let (body, edges) = body.cut(door, 0.03);
    painted(&mut b, body, look::BLUE, 191);
    super::hull::framed(&mut b, &edges, 0.02);
    b.on(look::enamel(State::Kept), look::BLACK, |part| {
        crate_of(part, [-0.18, 0.58, -0.34], [0.18, 1.10, -0.28], 0.0);
        for side in [-1.0_f32, 1.0] {
            crate_of(
                part,
                [side * 0.17 - 0.01, 0.58, -0.44],
                [side * 0.17 + 0.01, 1.10, -0.28],
                0.0,
            );
        }
        // The receiver hangs in it.
        part.tube(
            &[
                ([-0.05, 0.72, -0.37], 0.016),
                ([-0.05, 0.92, -0.365], 0.016),
            ],
            7,
        );
        for y in [0.71, 0.93] {
            part.lathe(
                [-0.05, y, -0.38],
                &ahead(),
                &[[0.03, -0.01], [0.034, 0.02], [0.0, 0.025]],
                10,
            );
        }
    });
    let open = b.by([0.25, 1.3, 1.9, 2.2]);
    if !b.gone([0.0, 0.0, 0.2, 0.6]) {
        b.put([-0.175, 0.60, -0.43], [0.0, open, 0.0], |b| {
            b.on(look::enamel(state), look::BLUE, |part| {
                crate_of(part, [0.0, 0.0, -0.012], [0.35, 0.48, 0.012], 0.0);
            });
            b.on(look::steel(), WHITE, |part| {
                part.tube(
                    &[([0.31, 0.24, -0.014], 0.012), ([0.31, 0.24, -0.04], 0.018)],
                    8,
                );
            });
        });
    }
    b.on(look::steel(), WHITE, |part| {
        for y in [0.22, 1.20, 1.255] {
            let wide = if y < 1.0 { 0.425 } else { 0.462 };
            hoop(part, [0.0, y + 0.08, 0.0], wide, 0.014, &upright(), 24);
        }
        part.lathe(
            [0.0, 1.68, 0.0],
            &upright(),
            &[[0.20, 0.0], [0.13, 0.03], [0.12, 0.08], [0.15, 0.11]],
            12,
        );
    });
    // The head turned away, and in a ruin it lies in its own arms.
    let nod = [
        b.by([0.0, 0.0, 0.25, 0.7]),
        b.by([0.0, 0.5, 0.9, 1.4]),
        b.by([0.0, 0.0, 0.12, 0.35]),
    ];
    b.put([0.0, 1.78, 0.0], nod, |b| {
        let mut head = part(look::enamel(state));
        head.lathe(
            [0.0; 3],
            &upright(),
            &[[0.13, 0.0], [0.19, 0.04], [0.205, 0.16], [0.195, 0.29]],
            14,
        );
        painted(b, head, look::CREAM, 193);
        let mut cap = part(look::enamel(state));
        cap.lathe(
            [0.0, 0.285, 0.0],
            &turn(0.05, 0.0, 0.0),
            &[
                [0.20, 0.0],
                [0.27, 0.01],
                [0.28, 0.03],
                [0.25, 0.085],
                [0.15, 0.11],
                [0.0, 0.115],
            ],
            14,
        );
        painted(b, cap, look::BLUE, 197);
        b.on(look::enamel(State::Kept), look::BLACK, |part| {
            // The visor, two eyes and a mouth like the front of a radio.
            part.sheet([8, 2], |a, c| {
                let [sine, cosine] = sine_and_cosine((a - 0.5) * 2.0);
                let far = 0.20 + 0.13 * c;
                [far * sine, 0.30 - 0.045 * c, -far * cosine]
            });
            part.sheet([8, 2], |a, c| {
                let [sine, cosine] = sine_and_cosine((0.5 - a) * 2.0);
                let far = 0.20 + 0.13 * c;
                [far * sine, 0.296 - 0.045 * c, -far * cosine]
            });
            for x in [-0.082_f32, 0.082] {
                part.lathe(
                    [x, 0.20, -0.172],
                    &ahead(),
                    &[[0.042, -0.02], [0.042, 0.02], [0.0, 0.022]],
                    9,
                );
            }
            crate_of(part, [-0.075, 0.055, -0.205], [0.075, 0.115, -0.17], 0.01);
        });
        b.on(look::steel(), WHITE, |part| {
            for x in [-0.082_f32, 0.082] {
                part.lathe(
                    [x, 0.20, -0.172],
                    &ahead(),
                    &[
                        [0.054, -0.02],
                        [0.054, 0.022],
                        [0.042, 0.026],
                        [0.040, 0.018],
                    ],
                    10,
                );
            }
            for n in 0..4 {
                let x = -0.055 + count(n) * 0.0367;
                crate_of(
                    part,
                    [x - 0.005, 0.05, -0.212],
                    [x + 0.005, 0.12, -0.20],
                    0.0,
                );
            }
            for side in [-1.0_f32, 1.0] {
                part.lathe(
                    [side * 0.20, 0.17, 0.0],
                    &turn(0.0, 0.0, -side * FRAC_PI_2),
                    &[
                        [0.055, -0.02],
                        [0.055, 0.02],
                        [0.03, 0.04],
                        [0.012, 0.10],
                        [0.0, 0.10],
                    ],
                    10,
                );
            }
        });
    });
    // The arms: one up, one to the side.
    for side in [-1.0_f32, 1.0] {
        let up = if side < 0.0 {
            b.by([1.35, 1.2, 0.2, -1.1])
        } else {
            b.by([0.0, -0.1, -0.9, -1.2])
        };
        if side > 0.0 && b.is(State::Ruined) {
            continue;
        }
        let [sine, cosine] = sine_and_cosine(up);
        let shoulder = [side * 0.44, 1.42, 0.0];
        let way = [side * cosine, sine, 0.0];
        b.on(look::steel(), WHITE, |part| {
            part.lathe(
                shoulder,
                &turn(0.0, 0.0, -side * FRAC_PI_2),
                &[[0.09, -0.05], [0.09, 0.02], [0.05, 0.06], [0.0, 0.065]],
                9,
            );
            part.tube(&[(shoulder, 0.03), (plus(shoulder, way, 0.50), 0.024)], 8);
        });
        // A flat hand with the word that nobody obeys any more: red says stop, green says go.
        let palm = plus(shoulder, way, 0.64);
        let tint = if side < 0.0 { look::RED } else { [78, 128, 92] };
        b.on(look::enamel(state), tint, |part| {
            part.lathe(
                palm,
                &ahead(),
                &[
                    [0.0, -0.014],
                    [0.14, -0.012],
                    [0.15, 0.0],
                    [0.14, 0.012],
                    [0.0, 0.014],
                ],
                14,
            );
        });
        b.on(look::steel(), WHITE, |part| {
            hoop(part, palm, 0.15, 0.010, &turn(FRAC_PI_2, 0.0, 0.0), 18);
        });
    }
    let plane = sheet([0.0, 1.36, -0.472]);
    b.on(look::steel(), WHITE, |part| {
        let star: Vec<Point> = spikes([0.0, 0.11], [0.085, 0.036], 5)
            .iter()
            .map(|at| plane.point(*at, 0.0))
            .collect();
        crate::form::fill(part, &star, OUT);
    });
    let word = Plane {
        from: [0.0, 1.17, -0.462],
        ..plane
    };
    words(&mut b, &word, "POLICE", [0.075, 0.3], 0.014, look::CREAM);
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    far.on(look::enamel(state), look::BLUE, |part| {
        part.tube(
            &[
                ([0.0; 3], 0.45),
                ([0.0, 1.6, 0.0], 0.4),
                ([0.0, 2.15, 0.0], 0.2),
            ],
            6,
        );
    });
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: vec![
            solid([-0.46, 0.0, -0.46], [0.46, 1.62, 0.46]),
            solid([-0.2, 1.62, -0.2], [0.2, 2.2, 0.2]),
        ],
        sockets: vec![Socket {
            name: "lamp",
            at: Frame::at(0.0, 2.18, 0.0),
        }],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// The lamp on the cap of the policeman.
pub(super) fn policeman_light(state: State) -> Piece {
    let mut b = Build::new("police_light", state);
    let (surface, tint) = glowing(state, look::ROSE);
    b.on(surface, tint, |part| {
        part.lathe(
            [0.0; 3],
            &upright(),
            &[[0.055, 0.0], [0.055, 0.05], [0.04, 0.085], [0.0, 0.10]],
            9,
        );
    });
    b.on(look::steel(), WHITE, |part| {
        part.lathe(
            [0.0; 3],
            &upright(),
            &[[0.075, -0.02], [0.075, 0.005], [0.055, 0.012]],
            9,
        );
    });
    b.into_piece(Piece {
        kind: look::lamp(state, look::ROSE, 5.0),
        ..Piece::new(Name::new("retro", "police_light", state))
    })
}
