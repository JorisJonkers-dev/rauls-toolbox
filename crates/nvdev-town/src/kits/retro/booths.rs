// SPDX-License-Identifier: GPL-3.0-only

//! Telephones of the street: a booth of glass with a door that folds and a crown like a rocket's tail, the apparatus in it, and an
//! egg of steel in which one saw whom one spoke to.
//!
//! A booth looks to the north with its door. Its middle is at X 0 and Z 0.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::hull::{framed, laid, painted, pane as square};
use super::look;
use crate::form::{
    Build, Flat, Plane, Point, UP, WHITE, count, crate_of, face, places, plus, solid,
};
use crate::kit::{Frame, Kind, Name, Piece, Socket, State, sine_and_cosine};
use crate::letters::{Stroke, plate, text};
use crate::tools::{Tools, part, star, turn};

/// Half of the booth: 34 inches each way, and the height below its crown.
const HALF: f32 = 0.45;
const HEAD: f32 = 2.13;

/// Everything that rings, in a state.
pub(super) fn pieces(state: State) -> Vec<Piece> {
    vec![
        booth("booth_1", state, [0.0; 3]),
        booth("booth_1_leans", state, LEANS),
        apparatus("telephone", state, false),
        apparatus("telephone_hangs", state, true),
        crown_light(state),
        egg(state),
        egg_light(state),
    ]
}

/// How the one leans whose ground gave way.
pub(super) const LEANS: Point = [0.08, 0.0, 0.17];
/// The place where the apparatus hangs in a booth.
pub(super) const APPARATUS: Frame = Frame::at(0.0, 1.05, HALF - 0.07);

/// The plane of one of the four sides, seen from outside: 0 is the door, and then with the clock from above.
fn side(number: usize, off: f32) -> Plane {
    let [sine, cosine] = sine_and_cosine(count(number) * FRAC_PI_2);
    // The first looks to the north, the second to the east.
    let out = [sine, 0.0, -cosine];
    Plane {
        from: out.map(|n| n * (HALF + off)),
        right: [-cosine, 0.0, -sine],
        on: UP,
        up: out,
    }
}

fn booth(name: &str, state: State, lean: Point) -> Piece {
    let mut b = Build::new(name, state);
    let leans = lean[2];
    b.on(look::concrete(), WHITE, |part| {
        crate_of(part, [-0.55, -0.12, -0.55], [0.55, 0.06, 0.55], 0.02);
    });
    b.put([0.0, 0.05 - leans * 0.1, 0.0], lean, |b| {
        frame_of(b);
        walls(b);
        door(b);
        crown(b);
    });
    if leans > 0.0 {
        // The cable that came out of the ground with it.
        b.on(look::rubber(), WHITE, |part| {
            let line = crate::tools::curve(
                &[
                    [0.42, -0.02, 0.2],
                    [0.62, 0.22, 0.25],
                    [0.78, 0.10, 0.42],
                    [0.95, 0.0, 0.40],
                ],
                8,
            );
            crate::tools::pipe(part, &line, 0.014, 5);
        });
    }
    b.dirt_of_the_open();
    let tilt = turn(lean[0], lean[1], lean[2]);
    let mut far = Build::new("far", state);
    far.on(look::enamel(state), look::RED, |part| {
        let up = tilt.of([0.0, 2.35, 0.0]);
        crate_of(
            part,
            [up[0] - 0.47, HEAD, up[2] - 0.47],
            [up[0] + 0.47, 2.5, up[2] + 0.47],
            0.0,
        );
        crate_of(part, [-0.45, 0.05, -0.45], [0.45, 0.75, 0.45], 0.0);
    });
    far.on(look::enamel(state), look::DARK, |part| {
        crate_of(part, [-0.4, 0.75, -0.4], [0.4, HEAD, 0.4], 0.0);
    });
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: vec![
            solid([-0.55, 0.0, -0.55], [0.55, 0.06, 0.55]),
            solid([-0.47, 0.06, -0.45], [-0.41, HEAD, 0.45]),
            solid([0.41, 0.06, -0.45], [0.47, HEAD, 0.45]),
            solid([-0.45, 0.06, 0.40], [0.45, HEAD, 0.47]),
            solid([-0.48, HEAD, -0.48], [0.48, 2.55, 0.48]),
        ],
        sockets: vec![
            Socket {
                name: "telephone",
                at: APPARATUS,
            },
            Socket {
                name: "lamp",
                at: Frame::at(0.0, HEAD + 0.02, 0.0),
            },
        ],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// Four posts and the rails between them.
fn frame_of(b: &mut Build) {
    b.on(look::steel(), WHITE, |part| {
        for [x, z] in [[-1.0_f32, -1.0_f32], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
            let at = [x * (HALF - 0.02), z * (HALF - 0.02)];
            part.tube(
                &[
                    ([at[0], 0.0, at[1]], 0.032),
                    ([at[0], HEAD + 0.03, at[1]], 0.032),
                ],
                8,
            );
        }
        for number in 0..4 {
            let plane = side(number, -0.02);
            let rails: &[f32] = if number == 0 {
                &[HEAD - 0.02]
            } else {
                &[0.06, 0.72, 1.42, HEAD - 0.02]
            };
            for y in rails {
                let ends = [-HALF + 0.04, HALF - 0.04].map(|x| plane.point([x, *y], 0.0));
                part.tube(&ends.map(|at| (at, 0.018)), 6);
            }
        }
        crate_of(part, [-HALF, 0.0, -HALF], [HALF, 0.03, HALF], 0.008);
    });
}

/// Sheets below and glass above on three sides.
fn walls(b: &mut Build) {
    for number in 1..4 {
        let plane = side(number, -0.02);
        let field = |low: f32, high: f32| [[-HALF + 0.03, low], [HALF - 0.03, high]];
        if !b.gone([0.0, 0.0, 0.12, 0.35]) {
            let [from, to] = field(0.08, 0.70);
            let mut sheet = part(look::enamel(b.state));
            sheet.sheet([4, 4], |a, c| {
                let [x, y] = [
                    from[0] + (to[0] - from[0]) * a,
                    from[1] + (to[1] - from[1]) * c,
                ];
                // Pressed with a field in its middle.
                let deep = -0.02
                    * (1.0 - (2.0 * a - 1.0).abs())
                        .min(0.3)
                        .min(1.0 - (2.0 * c - 1.0).abs());
                plane.point([to[0] + from[0] - x, y], deep)
            });
            // Whichever way it was drawn, it is seen from both sides.
            sheet.backs(0, 0.012);
            painted(
                b,
                sheet,
                look::RED,
                111 + u32::try_from(number).unwrap_or(0),
            );
        }
        for [low, high] in [[0.74, 1.40], [1.44, HEAD - 0.04]] {
            glass(b, &plane, field(low, high));
        }
    }
}

/// A pane that is whole, has a star, or is gone but for its edge.
fn glass(b: &mut Build, plane: &Plane, [from, to]: [Flat; 2]) {
    let gone = b.gone([0.0, 0.12, 0.7, 1.0]);
    if gone && b.gone([0.0, 0.3, 0.4, 0.8]) {
        return;
    }
    let starred = b.gone([0.0, 0.25, 0.8, 1.0]);
    let mut sheet = part(look::glass(b.state));
    sheet.sheet([5, 5], |a, c| {
        plane.point(
            [
                from[0] + (to[0] - from[0]) * a,
                from[1] + (to[1] - from[1]) * c,
            ],
            0.0,
        )
    });
    if gone || starred {
        let teeth: Vec<f32> = (0..13).map(|_| b.dice.from(0.4, 1.0)).collect();
        let middle = [
            b.dice.from(from[0] * 0.5, to[0] * 0.5),
            b.dice.from(from[1] + 0.2, to[1] - 0.2),
        ];
        let size = if gone { 0.55 } else { 0.14 };
        let centre = plane.point(middle, 0.0);
        let across = |at: Point| {
            let way = plus(at, centre, -1.0);
            [crate::form::dot(way, plane.right), way[1]]
        };
        sheet = sheet.cut(|at| star(across(at), &teeth, size), 0.0).0;
    }
    if !sheet.triangles.is_empty() {
        sheet.backs(0, 0.005);
        laid(b, &sheet, look::glass(b.state), WHITE);
    }
}

/// The door of two leaves. Whoever was in it last left it half open.
fn door(b: &mut Build) {
    if b.gone([0.0, 0.0, 0.25, 0.6]) {
        return;
    }
    let open = b.by([1.0, 0.8, 0.95, 0.5]);
    let wide = 0.40;
    // The first leaf hangs on the west post and folds in, and the second one comes back to the front.
    let [sine, cosine] = sine_and_cosine(open);
    let first = [-HALF + 0.035, 0.05, -HALF + 0.02];
    let fold = [first[0] + wide * cosine, 0.05, first[2] + wide * sine];
    let much = b.by([0.0, 0.0, 0.05, 0.12]);
    for (at, yaw) in [(first, -open), (fold, open)] {
        let lean = b.dice.from(-much, much);
        let plane = Plane {
            from: [0.0; 3],
            right: [1.0, 0.0, 0.0],
            on: UP,
            up: [0.0, 0.0, -1.0],
        };
        b.put(at, [0.0, yaw, lean], |b| {
            b.on(look::steel(), WHITE, |part| {
                for x in [0.0, wide - 0.03] {
                    crate_of(part, [x, 0.0, -0.012], [x + 0.03, 2.04, 0.012], 0.0);
                }
                for y in [0.0, 0.62, 2.01] {
                    crate_of(
                        part,
                        [0.03, y, -0.011],
                        [wide - 0.03, y + 0.03, 0.011],
                        0.005,
                    );
                }
            });
            b.on(look::enamel(b.state), look::RED, |part| {
                crate_of(
                    part,
                    [0.028, 0.03, -0.006],
                    [wide - 0.028, 0.62, 0.006],
                    0.0,
                );
            });
            glass(b, &plane, [[0.03, 0.65], [wide - 0.03, 2.01]]);
        });
    }
}

/// The crown: a round roof in steps with four small fins, rings and a ball, and the word on each side.
fn crown(b: &mut Build) {
    let upright = turn(0.0, 0.0, 0.0);
    let mut box_ = part(look::enamel(b.state));
    let line = |out: f32, y: f32| -> Vec<Point> {
        let mut all: Vec<Point> =
            square([-HALF - out, -HALF - out], [HALF + out, HALF + out], 0.12)
                .iter()
                .map(|[x, z]| [*x, y, *z])
                .collect();
        all.push(all[0]);
        all
    };
    box_.net(
        &[
            line(-0.05, HEAD),
            line(0.03, HEAD),
            line(0.04, HEAD + 0.03),
            line(0.04, HEAD + 0.20),
            line(0.02, HEAD + 0.235),
            line(-0.02, HEAD + 0.245),
        ],
        0.6,
    );
    painted(b, box_, look::RED, 121);
    let dent = b.by([0.0, 0.0, 0.05, 0.14]);
    let mut cap = part(look::enamel(b.state));
    cap.lathe(
        [0.0, HEAD + 0.24, 0.0],
        &upright,
        &[
            [0.60, 0.0],
            [0.44, 0.012],
            [0.42, 0.055],
            [0.30, 0.095],
            [0.285, 0.14],
            [0.17, 0.18],
            [0.15, 0.24],
            [0.05, 0.27],
        ],
        14,
    );
    for at in &mut cap.at {
        at[1] -= dent * (crate::form::cloud(*at, 0.35, 3)) * 0.8;
    }
    painted(b, cap, look::CREAM, 123);
    let bent = b.by([0.0, 0.02, 0.3, 0.7]);
    b.on(look::steel(), WHITE, |part| {
        let foot = [0.0, HEAD + 0.48, 0.0];
        let way = [bent * 0.6, 1.0, bent * 0.25];
        part.tube(&[(foot, 0.018), (plus(foot, way, 0.42), 0.007)], 6);
        part.lathe(
            plus(foot, way, 0.43),
            &upright,
            &[[0.0, -0.035], [0.035, 0.0], [0.0, 0.035]],
            10,
        );
        for (up, wide) in [(0.12, 0.115), (0.20, 0.085), (0.28, 0.055)] {
            let middle = plus(foot, way, up);
            let hoop: Vec<(Point, f32)> = places(0.0, TAU, 10)
                .map(|angle| {
                    let [sine, cosine] = sine_and_cosine(angle);
                    (
                        plus(
                            middle,
                            [wide * cosine, -bent * wide * cosine * 0.6, wide * sine],
                            1.0,
                        ),
                        0.008,
                    )
                })
                .collect();
            part.tube(&hoop, 4);
        }
        // Four fins that run down over the corners.
        for n in 0..4 {
            let [sine, cosine] = sine_and_cosine(count(n) * FRAC_PI_2 + PI / 4.0);
            let line = [
                [0.16, 0.44],
                [0.34, 0.36],
                [0.52, 0.26],
                [0.60, 0.10],
                [0.585, -0.02],
            ]
            .map(|[far, up]: Flat| ([far * cosine, HEAD + up, far * sine], 0.013));
            part.tube(&line, 5);
        }
    });
    let word = text("TELEPHONE", 0.105, 0.24);
    let burns = b.state < State::Broken;
    for number in 0..4 {
        let plane = side(number, 0.0415);
        let plane = Plane {
            from: plus(plane.from, UP, HEAD + 0.062),
            ..plane
        };
        b.on(
            look::enamel(State::Kept),
            if burns { look::CREAM } else { [206, 196, 176] },
            |part| {
                for stroke in &word.strokes {
                    super::gear::inked(part, &plane, stroke, 0.019, 0.005);
                }
            },
        );
    }
}

/// The apparatus on the back wall: a box with a dial, slots, a bowl for coins that come back, and the receiver on its hook or on
/// its cord. Its box holds the coins. It counts from its middle, and its back is to the south.
fn apparatus(name: &str, state: State, hangs: bool) -> Piece {
    let mut b = Build::new(name, state);
    let ahead = turn(-FRAC_PI_2, 0.0, 0.0);
    b.on(look::enamel(state), look::BLACK, |part| {
        crate_of(part, [-0.11, -0.20, -0.13], [0.11, 0.20, 0.04], 0.02);
        crate_of(part, [-0.08, 0.20, -0.10], [0.08, 0.25, 0.03], 0.02);
    });
    b.on(look::steel(), WHITE, |part| {
        crate_of(part, [-0.20, -0.30, 0.04], [0.20, 0.34, 0.055], 0.01);
        part.lathe(
            [0.0, 0.05, -0.13],
            &ahead,
            &[
                [0.074, 0.0],
                [0.072, 0.012],
                [0.05, 0.016],
                [0.028, 0.014],
                [0.0, 0.02],
            ],
            16,
        );
        crate_of(part, [-0.07, -0.17, -0.137], [0.07, -0.10, -0.128], 0.0);
        // The hook, and three bells for three coins.
        part.tube(
            &[
                ([-0.11, 0.12, -0.05], 0.010),
                ([-0.16, 0.12, -0.06], 0.010),
                ([-0.17, 0.15, -0.09], 0.008),
            ],
            5,
        );
        for x in [-0.05, 0.0, 0.05] {
            part.lathe(
                [x, 0.225, -0.10],
                &ahead,
                &[[0.017, 0.0], [0.014, 0.008], [0.006, 0.008], [0.006, 0.0]],
                8,
            );
        }
    });
    b.on(look::enamel(State::Kept), look::BLACK, |part| {
        for n in 0..10 {
            let [sine, cosine] = sine_and_cosine(count(n) * 0.52 + 0.4);
            part.lathe(
                [0.05 * cosine, 0.05 + 0.05 * sine, -0.144],
                &ahead,
                &[[0.009, 0.0], [0.0, 0.003]],
                7,
            );
        }
    });
    let receiver = |b: &mut Build, at: Point, turned: Point| {
        b.put(at, turned, |b| {
            b.on(look::enamel(state), look::BLACK, |part| {
                part.tube(
                    &[
                        ([0.0, -0.09, 0.0], 0.015),
                        ([0.0, 0.0, 0.012], 0.013),
                        ([0.0, 0.09, 0.0], 0.015),
                    ],
                    7,
                );
                for y in [-0.10, 0.10] {
                    part.lathe(
                        [0.0, y, -0.012],
                        &ahead,
                        &[[0.022, -0.02], [0.033, 0.012], [0.028, 0.024], [0.0, 0.026]],
                        10,
                    );
                }
            });
        });
    };
    let cord: Vec<Point> = if hangs {
        receiver(&mut b, [-0.20, -0.62, -0.10], [0.1, 0.5, 0.12]);
        crate::tools::curve(
            &[
                [-0.08, -0.19, -0.05],
                [-0.13, -0.30, -0.10],
                [-0.19, -0.42, -0.10],
                [-0.20, -0.52, -0.10],
            ],
            5,
        )
    } else {
        receiver(&mut b, [-0.175, 0.05, -0.08], [0.0, 1.2, 0.0]);
        crate::tools::curve(
            &[
                [-0.08, -0.19, -0.05],
                [-0.15, -0.40, -0.08],
                [-0.20, -0.30, -0.08],
                [-0.175, -0.05, -0.08],
            ],
            5,
        )
    };
    b.on(look::rubber(), WHITE, |part| {
        crate::tools::pipe(part, &cord, 0.006, 4);
    });
    b.into_piece(Piece {
        kind: Kind::Holds,
        solid: vec![solid([-0.12, -0.2, -0.13], [0.12, 0.25, 0.05])],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// The plate of glass below the crown of a booth.
fn crown_light(state: State) -> Piece {
    let mut b = Build::new("booth_light", state);
    let (surface, tint) = lit(state);
    b.on(surface, tint, |part| {
        crate_of(part, [-0.28, -0.03, -0.28], [0.28, 0.0, 0.28], 0.008);
    });
    b.into_piece(Piece {
        kind: look::lamp(state, look::WARM, 4.5),
        ..Piece::new(Name::new("retro", "booth_light", state))
    })
}

fn lit(state: State) -> (crate::kit::Surface, crate::form::Tint) {
    if state < State::Broken {
        (look::glow(look::WARM), WHITE)
    } else {
        (look::enamel(state), [186, 176, 168])
    }
}

/// The egg for one who wants to be seen: a hood on a foot like a stem, a round pane in a ring, an eye above it, and a stool.
fn egg(state: State) -> Piece {
    let name = "videophone_1";
    let mut b = Build::new(name, state);
    let upright = turn(0.0, 0.0, 0.0);
    let ahead = turn(-FRAC_PI_2, 0.0, 0.0);
    b.on(look::concrete(), WHITE, |part| {
        part.lathe(
            [0.0, 0.0, 0.0],
            &upright,
            &[
                [0.0, -0.1],
                [0.98, -0.1],
                [0.98, 0.04],
                [0.94, 0.07],
                [0.0, 0.07],
            ],
            18,
        );
    });
    // The egg stands with its open side to the north and leans over whoever sits in it.
    let middle = [0.0, 1.36, 0.16];
    let size = [0.78_f32, 0.98, 0.80];
    let shape = |around: f32, up: f32, inner: f32| -> Point {
        let [sine, cosine] = sine_and_cosine(around);
        let [rise, flat] = sine_and_cosine(up);
        let wide = if rise > 0.0 { 1.0 } else { 0.92 + 0.08 * flat };
        plus(
            middle,
            [
                size[0] * flat * wide * cosine * inner,
                size[1] * rise * inner,
                size[2] * flat * wide * sine * inner,
            ],
            1.0,
        )
    };
    let mouth = |[x, y, z]: Point| {
        // An oval that is cut out of the front.
        let [a, c] = [x / 0.62, (y - 1.32) / 0.80];
        if z < 0.12 {
            (a * a + c * c).sqrt() - 1.0
        } else {
            1.0
        }
    };
    for (inner, tint, seed) in [(1.0, look::TEAL, 131_u32), (0.93, look::CORAL, 133)] {
        let mut shell = part(look::enamel(state));
        shell.sheet([24, 12], |a, c| {
            let around = if inner < 1.0 { -a } else { a } * TAU;
            shape(around, (c - 0.5) * PI * 0.985, inner)
        });
        let (shell, edges) = shell.cut(mouth, 0.0);
        painted(&mut b, shell, tint, seed);
        if inner >= 1.0 {
            framed(&mut b, &edges, 0.05);
        }
    }
    b.on(look::steel(), WHITE, |part| {
        part.lathe(
            [0.0, 0.05, 0.16],
            &upright,
            &[
                [0.36, 0.0],
                [0.34, 0.03],
                [0.20, 0.08],
                [0.15, 0.20],
                [0.17, 0.36],
                [0.26, 0.42],
            ],
            14,
        );
        // A crest over the top, as a helmet has it.
        let crest: Vec<(Point, f32)> = places(0.62, 2.0, 9)
            .map(|up| (shape(FRAC_PI_2, up, 1.03), 0.03))
            .collect();
        part.tube(&crest, 5);
        for wide in [0.10_f32, 0.065] {
            let up = if wide > 0.08 { 0.14 } else { 0.22 };
            let hoop: Vec<(Point, f32)> = places(0.0, TAU, 10)
                .map(|angle| {
                    let [sine, cosine] = sine_and_cosine(angle);
                    (
                        plus(middle, [wide * cosine, size[1] + up, wide * sine], 1.0),
                        0.009,
                    )
                })
                .collect();
            part.tube(&hoop, 4);
        }
        part.tube(
            &[
                (plus(middle, UP, size[1] - 0.02), 0.02),
                (plus(middle, UP, size[1] + 0.36), 0.005),
            ],
            6,
        );
    });
    // The pane, its ring, the eye above it, and the slots through which one was heard.
    let back = middle[2] + 0.50;
    b.on(look::steel(), WHITE, |part| {
        part.lathe(
            [0.0, 1.44, back],
            &ahead,
            &[
                [0.34, -0.10],
                [0.34, 0.03],
                [0.30, 0.06],
                [0.27, 0.04],
                [0.26, 0.0],
            ],
            18,
        );
        part.lathe(
            [0.0, 1.86, back - 0.14],
            &ahead,
            &[[0.07, -0.1], [0.07, 0.02], [0.05, 0.04], [0.04, 0.0]],
            9,
        );
        for n in 0..5 {
            let y = 1.04 - count(n) * 0.026;
            crate_of(
                part,
                [-0.11, y, back - 0.07],
                [0.11, y + 0.012, back - 0.02],
                0.0,
            );
        }
    });
    b.on(look::enamel(State::Kept), look::BLACK, |part| {
        part.lathe(
            [0.0, 1.44, back + 0.02],
            &ahead,
            &[[0.28, 0.0], [0.0, 0.0]],
            14,
        );
        part.lathe(
            [0.0, 1.86, back - 0.13],
            &ahead,
            &[[0.045, 0.0], [0.03, 0.02], [0.0, 0.028]],
            10,
        );
        crate_of(
            part,
            [-0.17, 0.90, back - 0.06],
            [0.17, 1.10, back + 0.05],
            0.02,
        );
    });
    let teeth: Vec<f32> = (0..15).map(|_| b.dice.from(0.4, 1.0)).collect();
    let hole = b.by([0.0, 0.0, 0.17, 0.30]);
    let mut pane = part(look::glass(state));
    pane.lathe(
        [0.0, 1.44, back],
        &ahead,
        &[[0.27, 0.03], [0.20, 0.06], [0.10, 0.078], [0.0, 0.084]],
        14,
    );
    if hole > 0.0 {
        pane = pane
            .cut(|[x, y, _]| star([x + 0.03, y - 1.47], &teeth, hole), 0.0)
            .0;
    }
    laid(&mut b, &pane, look::glass(state), WHITE);
    // The stool.
    b.on(look::steel(), WHITE, |part| {
        part.lathe(
            [0.0, 0.07, -0.42],
            &upright,
            &[
                [0.16, 0.0],
                [0.15, 0.02],
                [0.04, 0.04],
                [0.035, 0.42],
                [0.10, 0.45],
            ],
            10,
        );
    });
    b.on(look::enamel(state), look::CORAL, |part| {
        part.lathe(
            [0.0, 0.52, -0.42],
            &upright,
            &[
                [0.0, -0.01],
                [0.17, 0.0],
                [0.19, 0.035],
                [0.17, 0.07],
                [0.0, 0.055],
            ],
            12,
        );
    });
    let word = text("HELLO GLASS", 0.10, 0.3);
    let plane = Plane {
        from: [0.0, 2.13, -0.42],
        right: [-1.0, 0.0, 0.0],
        on: UP,
        up: [0.0, 0.0, -1.0],
    };
    b.on(look::enamel(state), look::RED, |part| {
        let board = square([-0.56, -0.05], [0.56, 0.15], 0.09);
        let one = Stroke {
            points: board.clone(),
            closed: true,
            letter: 0,
        };
        one.solid(part, &plane, &plate(0.02, 0.02, 0.004));
        let points: Vec<Point> = board.iter().map(|at| plane.point(*at, 0.0)).collect();
        face(part, &points, plane.up);
        face(
            part,
            &board
                .iter()
                .map(|at| plane.point(*at, -0.02))
                .collect::<Vec<_>>(),
            [0.0, 0.0, 1.0],
        );
    });
    b.on(look::enamel(State::Kept), look::CREAM, |part| {
        for stroke in &word.strokes {
            super::gear::inked(part, &plane, stroke, 0.018, 0.005);
        }
    });
    b.on(look::steel(), WHITE, |part| {
        for x in [-0.38, 0.38] {
            part.tube(
                &[([x, 2.15, -0.40], 0.012), ([x * 0.8, 2.12, 0.0], 0.012)],
                5,
            );
        }
    });
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    far.on(look::enamel(state), look::TEAL, |part| {
        part.sheet([8, 6], |a, c| shape(a * TAU, (c - 0.5) * PI * 0.985, 1.0));
        part.tube(&[([0.0, 0.0, 0.16], 0.2), ([0.0, 0.6, 0.16], 0.2)], 5);
    });
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: vec![
            solid([-0.9, 0.0, -0.9], [0.9, 0.07, 0.9]),
            solid([-0.6, 0.5, 0.3], [0.6, 2.3, 0.9]),
            solid([-0.78, 0.7, -0.1], [-0.6, 2.1, 0.6]),
            solid([0.6, 0.7, -0.1], [0.78, 2.1, 0.6]),
            solid([-0.18, 0.07, -0.60], [0.18, 0.58, -0.24]),
        ],
        sockets: vec![Socket {
            name: "lamp",
            at: Frame::at(0.0, 1.44, back - 0.02),
        }],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// What still moves on the pane: rings of light without a face.
fn egg_light(state: State) -> Piece {
    let mut b = Build::new("videophone_light", state);
    let burns = state < State::Broken;
    let (surface, tint) = if burns {
        (look::glow(look::SEA), WHITE)
    } else {
        (look::enamel(state), look::DARK)
    };
    let ahead = turn(-FRAC_PI_2, 0.0, 0.0);
    b.on(surface, tint, |part| {
        for wide in [0.22_f32, 0.15, 0.08] {
            part.lathe(
                [0.0; 3],
                &ahead,
                &[[wide, 0.0], [wide - 0.012, 0.003], [wide - 0.022, 0.0]],
                14,
            );
        }
        for n in 0..4 {
            let y = -0.16 + count(n) * 0.107;
            let half = 0.2 - (count(n) - 1.5).abs() * 0.045;
            face(
                part,
                &[
                    [-half, y, -0.004],
                    [half, y, -0.004],
                    [half, y + 0.006, -0.004],
                    [-half, y + 0.006, -0.004],
                ],
                [0.0, 0.0, -1.0],
            );
        }
    });
    b.into_piece(Piece {
        kind: look::lamp(state, look::SEA, 3.5),
        ..Piece::new(Name::new("retro", "videophone_light", state))
    })
}
