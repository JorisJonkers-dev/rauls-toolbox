// SPDX-License-Identifier: GPL-3.0-only

//! Where people waited for the bus: a roof like the wings of a bird on two leaning blades, a smaller one like a plate on a pole,
//! a bench on splayed legs, a timetable behind glass, and the post with its sign.
//!
//! A stop looks to the street, which is the north of the piece. Its middle is at X 0.

use std::f32::consts::{FRAC_PI_2, PI};

use super::hull::{laid, painted, pane as square};
use super::look;
use crate::form::{
    Build, Flat, OUT, Plane, Point, Tint, UP, WHITE, bar, boxed, count, crate_of, face, grey,
    places, plus, solid,
};
use crate::kit::{Frame, Kind, Name, Piece, Socket, Solid, State, sine_and_cosine};
use crate::letters::{Stroke, curve, plate, text};
use crate::tools::{Tools, part, star, turn};

/// Half of the roof, and the line along which its two wings meet.
const WING: f32 = 2.65;
const VALLEY: [f32; 2] = [1.02, 2.46];
/// Where the two blades stand.
const BLADES: f32 = 1.42;

/// Everything of a stop in a state.
pub(super) fn pieces(state: State) -> Vec<Piece> {
    vec![
        winged(state),
        plate_on_a_pole(state),
        bench(state),
        post(state),
        light(state),
    ]
}

/// Where the roof begins and ends above such a place. Seen from above it is a boomerang: the tips lie further back.
fn edges(across: f32) -> Flat {
    let square = across * across;
    [-0.66 + 0.62 * square, 1.98 - 0.30 * square]
}

/// A point of the roof: from the west to the east from -1 to 1, and from the street to the back from 0 to 1.
fn wing(across: f32, back: f32) -> Point {
    let square = across * across;
    let [front, end] = edges(across);
    let z = front + (end - front) * back;
    let rise = if z < VALLEY[0] {
        let d = (VALLEY[0] - z) / 1.68;
        0.62 * d * (0.55 + 0.45 * d)
    } else {
        let d = (z - VALLEY[0]) / 0.96;
        0.34 * d * (0.4 + 0.6 * d)
    };
    [across * WING, VALLEY[1] + rise + 0.24 * square * square, z]
}

/// What has become of the roof: how a point of it moved.
fn fallen(state: State, at: Point) -> Point {
    let [x, y, z] = at;
    match state {
        State::Kept | State::Worn => at,
        State::Broken => {
            // Its east wing came down over the blade.
            let over = (x - BLADES + 0.15).max(0.0);
            [
                x - 0.32 * over * over,
                y - 0.62 * over * over - 0.10 * over,
                z,
            ]
        }
        State::Ruined => {
            // The east blade broke, and the roof hangs from the other one with a tip on the ground.
            let from = [-BLADES, VALLEY[1], VALLEY[0]];
            let bent = [0.0, -0.05 * (x + BLADES).max(0.0), 0.0];
            let turned = turn(0.16, 0.10, -0.47).of(plus(plus(at, from, -1.0), bent, 1.0));
            plus(from, turned, 1.0)
        }
    }
}

/// The round holes in the front wing, through which the sun drew discs on the walk: where their middles are.
const HOLES: [Flat; 5] = [
    [-1.5, 0.12],
    [-0.75, 0.02],
    [0.0, 0.0],
    [0.75, 0.02],
    [1.5, 0.12],
];

fn holes([x, _, z]: Point) -> f32 {
    HOLES
        .into_iter()
        .map(|[a, c]: Flat| {
            let [p, q] = [x - a, z - c];
            (p * p + q * q).sqrt() - 0.17
        })
        .fold(1.0, f32::min)
}

fn winged(state: State) -> Piece {
    let name = "stop_4";
    let mut b = Build::new(name, state);
    b.on(look::concrete(), WHITE, |part| {
        crate_of(part, [-2.44, -0.10, -0.12], [2.44, 0.12, 1.86], 0.03);
    });
    roof(&mut b);
    blades(&mut b);
    glass_behind(&mut b);
    timetable(&mut b);
    b.dirt_of_the_open();
    let blade = |x: f32, top: f32| solid([x - 0.07, 0.0, 1.0], [x + 0.07, top, 1.66]);
    let mut stops = vec![
        solid([-2.44, 0.0, -0.12], [2.44, 0.12, 1.86]),
        blade(-BLADES, 2.4),
        blade(BLADES, if state == State::Ruined { 0.8 } else { 2.4 }),
        solid([-BLADES, 0.4, 1.36], [BLADES, 0.7, 1.46]),
        Solid::Hull(
            [(-1.0, 0.0), (0.4, 0.0), (0.4, 1.0), (-1.0, 1.0)]
                .into_iter()
                .flat_map(|(x, z)| [0.0, 0.08].map(|up| plus(fallen(state, wing(x, z)), UP, up)))
                .collect(),
        ),
        Solid::Hull(
            [(0.4, 0.0), (1.0, 0.0), (1.0, 1.0), (0.4, 1.0)]
                .into_iter()
                .flat_map(|(x, z)| [0.0, 0.08].map(|up| plus(fallen(state, wing(x, z)), UP, up)))
                .collect(),
        ),
    ];
    if state < State::Broken {
        stops.push(solid([-BLADES, 0.5, 1.38], [BLADES, 2.1, 1.44]));
    }
    let mut far = Build::new("far", state);
    far.on(look::enamel(state), look::CREAM, |part| {
        for side in [-1.0_f32, 0.0] {
            let four = [
                (side, 0.0),
                (side + 1.0, 0.0),
                (side + 1.0, 1.0),
                (side, 1.0),
            ]
            .map(|(x, z)| fallen(state, wing(x, z)));
            face(part, &four[..3], UP);
            face(part, &[four[0], four[2], four[3]], UP);
            face(part, &four[..3], [0.0, -1.0, 0.0]);
            face(part, &[four[0], four[2], four[3]], [0.0, -1.0, 0.0]);
        }
    });
    far.on(look::enamel(state), look::CORAL, |part| {
        for x in [-BLADES, BLADES] {
            crate_of(part, [x - 0.05, 0.0, 1.2], [x + 0.05, 2.4, 1.5], 0.0);
        }
    });
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: stops,
        sockets: vec![
            Socket {
                name: "seat",
                at: Frame::at(0.25, 0.12, 0.98),
            },
            Socket {
                name: "lamp",
                at: Frame::at(0.0, 2.44, 0.78),
            },
        ],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// The two skins of the roof, its edge of steel and the ribs below it.
fn roof(b: &mut Build) {
    let state = b.state;
    let bent = |across: f32, back: f32| fallen(state, wing(across, back));
    let teeth: Vec<f32> = (0..15).map(|_| b.dice.from(0.4, 1.0)).collect();
    let torn = b.by([0.0, 0.0, 0.34, 0.62]);
    // It is cut as it was built, and bent afterwards.
    let skin = |top: bool, b: &mut Build| {
        let mut sheet = part(look::enamel(state));
        if top {
            sheet.sheet([18, 9], |a, c| plus(wing(2.0 * a - 1.0, c), UP, 0.07));
        } else {
            sheet.sheet([18, 9], |a, c| wing(1.0 - 2.0 * a, c));
        }
        let keep = |at: Point| {
            let gap = if torn > 0.0 {
                star([at[0] - 0.9, at[2] - 0.9], &teeth, torn)
            } else {
                1.0
            };
            holes(at).min(gap)
        };
        let (mut sheet, _) = sheet.cut(keep, if top { 0.05 } else { 0.0 });
        for at in &mut sheet.at {
            *at = fallen(state, *at);
        }
        sheet.soften(0, 0.5);
        painted(
            b,
            sheet,
            if top { look::CREAM } else { look::TEAL },
            if top { 71 } else { 73 },
        );
    };
    skin(true, b);
    skin(false, b);
    let edge: Vec<Flat> = places(-1.0, 1.0, 12)
        .map(|x| [x, 0.0])
        .chain(places(0.0, 1.0, 4).skip(1).map(|z| [1.0, z]))
        .chain(places(1.0, -1.0, 12).skip(1).map(|x| [x, 1.0]))
        .chain(places(1.0, 0.0, 4).skip(1).map(|z| [-1.0, z]))
        .collect();
    let line: Vec<(Point, f32)> = edge
        .iter()
        .map(|[x, z]| (plus(bent(*x, *z), UP, 0.035), 0.042))
        .collect();
    b.on(look::steel(), WHITE, |part| part.tube(&line, 5));
    // A rim of steel in every hole.
    b.on(look::steel(), WHITE, |part| {
        for [x, z] in HOLES {
            let rim: Vec<(Point, f32)> = places(0.0, 2.0 * PI, 12)
                .map(|angle| {
                    let [sine, cosine] = sine_and_cosine(angle);
                    let [across, z] = [(x + 0.175 * cosine) / WING, z + 0.175 * sine];
                    let [front, end] = edges(across);
                    let at = bent(across, (z - front) / (end - front));
                    (plus(at, UP, 0.035), 0.046)
                })
                .collect();
            part.tube(&rim, 4);
        }
    });
    // Ribs that run from the valley to the edge.
    b.on(look::enamel(state), look::CORAL, |part| {
        for n in 0..5 {
            let x = -0.8 + count(n) * 0.4;
            let rib: Vec<(Point, f32)> = places(0.03, 0.97, 7)
                .map(|z| (plus(bent(x, z), UP, -0.018), 0.022))
                .collect();
            part.tube(&rib, 4);
        }
        let spine: Vec<(Point, f32)> = places(-0.96, 0.96, 8)
            .map(|x| {
                let back = |z: f32| wing(x, z)[2] - VALLEY[0];
                let (mut low, mut high) = (0.0, 1.0);
                for _ in 0..12 {
                    let middle = f32::midpoint(low, high);
                    *(if back(middle) < 0.0 {
                        &mut low
                    } else {
                        &mut high
                    }) = middle;
                }
                (plus(bent(x, low), UP, -0.05), 0.055)
            })
            .collect();
        part.tube(&spine, 6);
    });
}

/// The two blades that carry the roof: broad where they bend.
fn blades(b: &mut Build) {
    let outline: Vec<Flat> = curve(
        &[
            [1.18, 0.10],
            [1.22, 0.9],
            [1.12, 1.65],
            [0.86, 2.16],
            [0.62, 2.52],
        ],
        4,
    )
    .into_iter()
    .chain(curve(
        &[
            [1.30, 2.52],
            [1.42, 2.1],
            [1.52, 1.4],
            [1.58, 0.7],
            [1.62, 0.10],
        ],
        4,
    ))
    .collect();
    for (side, x) in [(0, -BLADES), (1, BLADES)] {
        let broken = side == 1 && b.is(State::Ruined);
        let mut blade = part(look::enamel(b.state));
        blade.slab(&outline, 0.10, 0.02);
        if broken {
            blade = blade
                .cut(
                    |[_, y, z]| 0.74 + 0.22 * (z * 9.0 - (z * 9.0).floor()) - y,
                    0.0,
                )
                .0;
            blade.backs(0, 0.02);
        }
        blade.moved(0, [x + 0.05, 0.0, 0.0], &turn(0.0, -FRAC_PI_2, 0.0));
        painted(b, blade, look::CORAL, 79 + side);
        b.on(look::steel(), WHITE, |part| {
            crate_of(part, [x - 0.11, 0.10, 1.10], [x + 0.11, 0.15, 1.70], 0.01);
            for z in [1.16, 1.64] {
                part.tube(
                    &[([x - 0.08, 0.13, z], 0.014), ([x - 0.08, 0.18, z], 0.012)],
                    6,
                );
                part.tube(
                    &[([x + 0.08, 0.13, z], 0.014), ([x + 0.08, 0.18, z], 0.012)],
                    6,
                );
            }
        });
        if broken {
            // The upper half hangs from the roof.
            let mut rest = part(look::enamel(b.state));
            rest.slab(&outline, 0.10, 0.02);
            rest = rest
                .cut(
                    |[_, y, z]| y - 0.98 - 0.2 * (z * 9.0 - (z * 9.0).floor()),
                    0.0,
                )
                .0;
            rest.backs(0, 0.02);
            rest.moved(0, [x + 0.05, 0.0, 0.0], &turn(0.0, -FRAC_PI_2, 0.0));
            for at in &mut rest.at {
                *at = fallen(State::Ruined, *at);
            }
            rest.soften(0, 0.6);
            painted(b, rest, look::CORAL, 83);
        }
    }
}

/// Three panes in a frame behind the bench.
fn glass_behind(b: &mut Build) {
    let z = 1.41;
    let [low, high] = [0.46, 2.04];
    b.on(look::steel(), WHITE, |part| {
        for y in [low, high] {
            bar(
                part,
                &boxed(0.045, 0.05, 0.008),
                [-BLADES, y, z],
                [BLADES, y, z],
                OUT,
            );
        }
        for x in [-0.47, 0.47] {
            bar(
                part,
                &boxed(0.04, 0.045, 0.008),
                [x, low, z],
                [x, high, z],
                OUT,
            );
        }
    });
    for n in 0..3 {
        let from = -BLADES + 0.07 + count(n) * 0.93;
        let to = from + 0.84;
        if n == 0 {
            // The first field is a board for the timetable.
            b.on(look::enamel(b.state), look::TEAL, |part| {
                crate_of(
                    part,
                    [from, low + 0.02, z - 0.012],
                    [to + 0.03, high - 0.02, z + 0.012],
                    0.004,
                );
            });
            continue;
        }
        let gone = b.gone([0.0, 0.12, 0.85, 1.0]);
        if gone && b.is(State::Ruined) {
            continue;
        }
        let mut sheet = part(look::glass(b.state));
        sheet.sheet([6, 10], |a, c| {
            [to - (to - from) * a, low + (high - low) * c, z + 0.002]
        });
        if gone || b.gone([0.0, 0.3, 1.0, 1.0]) {
            let teeth: Vec<f32> = (0..15).map(|_| b.dice.from(0.4, 1.0)).collect();
            let middle = [
                b.dice.from(from + 0.2, to - 0.2),
                b.dice.from(low + 0.5, high - 0.3),
            ];
            let size = if gone { 0.86 } else { 0.22 };
            sheet = sheet
                .cut(
                    |[x, y, _]| star([x - middle[0], (y - middle[1]) * 0.8], &teeth, size),
                    0.0,
                )
                .0;
        }
        sheet.backs(0, 0.006);
        laid(b, &sheet, look::glass(b.state), WHITE);
    }
}

/// The timetable: a sheet of paper with its lines behind a frame, a head with a wing, and numbers of the lines.
fn timetable(b: &mut Build) {
    let [left, right, z] = [-1.30, -0.60, 1.392];
    let plane = Plane {
        from: [f32::midpoint(left, right), 0.0, z],
        right: [-1.0, 0.0, 0.0],
        on: UP,
        up: OUT,
    };
    let torn = b.by([0.0, 0.0, 0.3, 0.7]);
    b.on(look::enamel(State::Kept), look::CREAM, |part| {
        let mut paper = crate::tools::part(part.surface);
        paper.sheet([4, 6], |a, c| {
            [left + (right - left) * a, 0.82 + 0.82 * c, z - 0.004]
        });
        // Its lower corner came off.
        let (paper, _) = paper.cut(|[x, y, _]| (x - left) * 0.7 + (y - 0.82) - torn, 0.0);
        part.append(&paper);
    });
    b.on(look::enamel(State::Kept), [120, 108, 92], |part| {
        for row in 0..9 {
            let y = 1.56 - count(row) * 0.078;
            for column in 0..5 {
                let x = -0.29 + count(column) * 0.145;
                if (x + 0.35) * 0.7 + (y - 0.82) < torn + 0.05 {
                    continue;
                }
                let four = [
                    [x - 0.05, y],
                    [x + 0.05, y],
                    [x + 0.05, y + 0.018],
                    [x - 0.05, y + 0.018],
                ];
                face(
                    part,
                    &four.map(|at| plane.point([-at[0], at[1]], 0.0055)),
                    OUT,
                );
            }
        }
    });
    let word = text("BUS", 0.15, 0.3);
    b.on(look::enamel(State::Kept), look::CREAM, |part| {
        for stroke in &word.strokes {
            let raised = Plane {
                from: plus(plane.from, UP, 1.76),
                ..plane
            };
            super::gear::inked(part, &raised, stroke, 0.026, 0.006);
        }
    });
    let inner = square([left, 0.79], [right, 1.67], 0.05);
    let frame = Stroke {
        points: inner.iter().map(|[x, y]| [plane.from[0] - x, *y]).collect(),
        closed: true,
        letter: 0,
    };
    b.on(look::steel(), WHITE, |part| {
        frame.solid(part, &plane, &plate(0.035, 0.022, 0.006));
    });
}

/// A pole with a round roof like a plate, rings above it, and a seat that goes round the pole.
fn plate_on_a_pole(state: State) -> Piece {
    let name = "stop_2";
    let mut b = Build::new(name, state);
    let upright = turn(0.0, 0.0, 0.0);
    let lean = turn(
        b.by([0.0, 0.0, 0.05, 0.10]),
        0.0,
        b.by([0.0, 0.01, -0.06, 0.34]),
    );
    b.on(look::concrete(), WHITE, |part| {
        part.lathe(
            [0.0; 3],
            &upright,
            &[
                [0.0, -0.1],
                [0.62, -0.1],
                [0.62, 0.05],
                [0.58, 0.09],
                [0.0, 0.09],
            ],
            14,
        );
    });
    let tip = |by: Point| lean.of(by);
    b.on(look::steel(), WHITE, |part| {
        part.tube(
            &[
                (tip([0.0, 0.05, 0.0]), 0.075),
                (tip([0.0, 2.6, 0.0]), 0.05),
                (tip([0.0, 3.5, 0.0]), 0.022),
            ],
            10,
        );
        for (y, wide) in [(2.92, 0.30), (3.08, 0.22), (3.24, 0.14)] {
            let ring: Vec<(Point, f32)> = places(0.0, 2.0 * PI, 18)
                .map(|angle| {
                    let [sine, cosine] = sine_and_cosine(angle);
                    (tip([wide * cosine, y, wide * sine]), 0.014)
                })
                .collect();
            part.tube(&ring, 5);
            for angle in [0.0, PI / 1.5, PI / 0.75] {
                let [sine, cosine] = sine_and_cosine(angle);
                part.tube(
                    &[
                        (tip([0.0, y, 0.0]), 0.008),
                        (tip([wide * cosine, y, wide * sine]), 0.008),
                    ],
                    4,
                );
            }
        }
        part.lathe(
            tip([0.0, 3.5, 0.0]),
            &lean,
            &[[0.0, -0.05], [0.05, 0.0], [0.0, 0.05]],
            10,
        );
        // The arms that hold the seat.
        for n in 0..4 {
            let [sine, cosine] = sine_and_cosine(count(n) * FRAC_PI_2 + 0.4);
            part.tube(
                &[
                    (tip([0.0, 0.22, 0.0]), 0.02),
                    (tip([0.42 * cosine, 0.42, 0.42 * sine]), 0.016),
                ],
                5,
            );
        }
    });
    let hurt = b.by([0.0, 0.004, 0.02, 0.06]);
    let mut disc = part(look::enamel(state));
    disc.lathe(
        tip([0.0, 2.62, 0.0]),
        &lean,
        &[
            [1.26, 0.0],
            [1.12, 0.03],
            [0.8, 0.09],
            [0.35, 0.20],
            [0.05, 0.26],
        ],
        22,
    );
    let mut below = part(look::enamel(state));
    below.lathe(
        tip([0.0, 2.62, 0.0]),
        &lean,
        &[[0.05, 0.10], [0.4, 0.05], [0.9, -0.03], [1.26, -0.02]],
        22,
    );
    for sheet in [&mut disc, &mut below] {
        for at in &mut sheet.at {
            at[1] += (crate::form::cloud(*at, 0.5, 91) - 0.5) * hurt * 4.0;
        }
    }
    painted(&mut b, disc, look::CORAL, 91);
    painted(&mut b, below, look::CREAM, 93);
    b.on(look::steel(), WHITE, |part| {
        let edge: Vec<(Point, f32)> = places(0.0, 2.0 * PI, 22)
            .map(|angle| {
                let [sine, cosine] = sine_and_cosine(angle);
                let mut at = tip([1.26 * cosine, 2.61, 1.26 * sine]);
                at[1] += (crate::form::cloud(at, 0.5, 91) - 0.5) * hurt * 4.0;
                (at, 0.03)
            })
            .collect();
        part.tube(&edge, 6);
    });
    if !b.gone([0.0, 0.0, 0.25, 0.6]) {
        b.on(look::enamel(state), look::TEAL, |part| {
            part.lathe(
                tip([0.0, 0.42, 0.0]),
                &lean,
                &[
                    [0.16, 0.0],
                    [0.50, 0.0],
                    [0.54, 0.02],
                    [0.52, 0.05],
                    [0.18, 0.045],
                    [0.16, 0.0],
                ],
                18,
            );
        });
    }
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    far.on(look::enamel(state), look::CORAL, |part| {
        part.lathe(
            tip([0.0, 2.62, 0.0]),
            &lean,
            &[[0.0, -0.02], [1.26, 0.0], [0.05, 0.26]],
            8,
        );
        part.tube(&[([0.0; 3], 0.07), (tip([0.0, 3.5, 0.0]), 0.03)], 4);
    });
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: vec![
            solid([-0.5, 0.0, -0.5], [0.5, 0.47, 0.5]),
            solid([-0.08, 0.0, -0.08], [0.08, 2.6, 0.08]),
        ],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// A bench bent like a boomerang on splayed legs, for four.
fn bench(state: State) -> Piece {
    let name = "stop_bench_2";
    let mut b = Build::new(name, state);
    let slats = 5;
    for n in 0..slats {
        if b.gone([0.0, 0.05, 0.3, 0.55]) {
            continue;
        }
        let z = -0.20 + count(n) * 0.10;
        let slip = b.by([0.0, 0.004, 0.02, 0.06]) * b.dice.from(-1.0, 1.0);
        let light = b.dice.from(0.8, 1.0);
        let tint: Tint = look::CORAL.map(|n| grey(f32::from(n) / 255.0 * light)[0]);
        let line: Vec<Point> = places(-1.02, 1.02, 10)
            .map(|x| {
                [
                    x + slip,
                    0.45 + 0.018 * x * x + slip * 0.4,
                    z + 0.16 * x * x,
                ]
            })
            .collect();
        b.on(look::enamel(state), tint, |part| {
            part.sweep(
                &line,
                UP,
                &[
                    [-0.043, -0.012],
                    [0.043, -0.012],
                    [0.047, 0.0],
                    [0.040, 0.012],
                    [-0.040, 0.012],
                    [-0.047, 0.0],
                ],
            );
        });
    }
    b.on(look::steel(), WHITE, |part| {
        for x in [-0.72_f32, 0.72] {
            let deep = 0.16 * x * x;
            part.tube(
                &[
                    ([x, 0.43, deep - 0.22], 0.016),
                    ([x, 0.43, deep + 0.24], 0.016),
                ],
                6,
            );
            for (z, out) in [(-0.14, -0.13), (0.16, 0.13)] {
                part.tube(
                    &[
                        ([x, 0.43, deep + z], 0.020),
                        ([x + 0.10 * x.signum(), 0.0, deep + z + out], 0.010),
                    ],
                    7,
                );
            }
        }
        // The rail to lean on.
        let rail: Vec<(Point, f32)> = places(-0.98, 0.98, 10)
            .map(|x| ([x, 0.80, 0.33 + 0.16 * x * x], 0.021))
            .collect();
        part.tube(&rail, 7);
        for x in [-0.72_f32, 0.0, 0.72] {
            let deep = 0.16 * x * x;
            part.tube(
                &[
                    ([x, 0.43, deep + 0.18], 0.013),
                    ([x, 0.80, deep + 0.33], 0.013),
                ],
                5,
            );
        }
    });
    b.dirt_of_the_open();
    b.into_piece(Piece {
        kind: Kind::Seat,
        solid: vec![solid([-1.02, 0.0, -0.22], [1.02, 0.46, 0.36])],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// The post: a disc with the word, one wing that shows where the bus goes, and a star on top.
fn post(state: State) -> Piece {
    let name = "stop_post";
    let mut b = Build::new(name, state);
    let lean = [
        b.by([0.0, 0.01, 0.05, 0.12]),
        0.0,
        b.by([0.0, -0.02, 0.10, 0.36]),
    ];
    b.on(look::concrete(), WHITE, |part| {
        part.lathe(
            [0.0; 3],
            &turn(0.0, 0.0, 0.0),
            &[[0.0, -0.1], [0.19, -0.1], [0.17, 0.05], [0.0, 0.07]],
            9,
        );
    });
    b.put([0.0; 3], lean, upper_post);
    b.dirt_of_the_open();
    b.into_piece(Piece {
        solid: vec![solid([-0.06, 0.0, -0.06], [0.06, 3.0, 0.06])],
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// Everything of the post but its foot.
fn upper_post(b: &mut Build) {
    let state = b.state;
    let upright = turn(0.0, 0.0, 0.0);
    b.on(look::steel(), WHITE, |part| {
        part.tube(
            &[
                ([0.0, 0.0, 0.0], 0.045),
                ([0.0, 1.0, 0.0], 0.034),
                ([0.0, 3.05, 0.0], 0.026),
            ],
            9,
        );
        part.lathe(
            [0.0, 1.0, 0.0],
            &upright,
            &[[0.03, -0.05], [0.06, 0.0], [0.03, 0.05]],
            10,
        );
        let spikes: Vec<Point> = (0..6)
            .map(|n| {
                let [sine, cosine] = sine_and_cosine(count(n) * PI / 3.0 + 0.3);
                [
                    0.15 * cosine,
                    3.15 + if n % 2 == 0 { 0.09 } else { -0.09 },
                    0.15 * sine,
                ]
            })
            .collect();
        for spike in spikes {
            part.tube(&[([0.0, 3.15, 0.0], 0.012), (spike, 0.003)], 4);
        }
        part.tube(&[([0.0, 3.15, 0.0], 0.012), ([0.0, 3.40, 0.0], 0.002)], 4);
        part.lathe(
            [0.0, 3.15, 0.0],
            &upright,
            &[[0.0, -0.045], [0.045, 0.0], [0.0, 0.045]],
            10,
        );
    });
    let shape: Vec<Flat> = curve(
        &[
            [-0.28, 0.0],
            [-0.17, 0.27],
            [0.10, 0.30],
            [0.34, 0.22],
            [0.62, 0.21],
            [0.98, 0.30],
        ],
        4,
    )
    .into_iter()
    .chain(curve(
        &[
            [0.98, 0.30],
            [0.74, 0.06],
            [0.50, -0.10],
            [0.16, -0.26],
            [-0.14, -0.26],
            [-0.28, 0.0],
        ],
        4,
    ))
    .collect();
    let shape: Vec<Flat> = shape
        .iter()
        .enumerate()
        .filter(|(n, at)| {
            *n == 0 || {
                let before: Flat = shape[n - 1];
                (at[0] - before[0]).abs() + (at[1] - before[1]).abs() > 1e-3
            }
        })
        .map(|(_, at)| *at)
        .collect();
    let shape = &shape[..shape.len() - 1];
    let mut sign = part(look::enamel(state));
    sign.slab(shape, 0.05, 0.01);
    sign.moved(0, [0.0, 2.62, -0.025], &turn(0.0, 0.0, 0.0));
    painted(b, sign, look::CORAL, 101);
    b.on(look::steel(), WHITE, |part| {
        let edge: Vec<(Point, f32)> = shape
            .iter()
            .chain([&shape[0]])
            .map(|[x, y]| ([*x, 2.62 + y, 0.0], 0.026))
            .collect();
        part.tube(&edge, 5);
    });
    let word = text("BUS", 0.21, 0.24);
    for side in [-1.0_f32, 1.0] {
        let plane = Plane {
            from: [0.06, 2.53, side * 0.026],
            right: [side, 0.0, 0.0],
            on: UP,
            up: [0.0, 0.0, side],
        };
        b.on(look::enamel(State::Kept), look::CREAM, |part| {
            for stroke in &word.strokes {
                super::gear::inked(part, &plane, stroke, 0.036, 0.006);
            }
        });
    }
}

/// The lamp below the wings: a ring of glass around a small plate.
fn light(state: State) -> Piece {
    let name = "stop_light";
    let mut b = Build::new(name, state);
    let burns = state < State::Broken;
    b.on(look::steel(), WHITE, |part| {
        part.lathe(
            [0.0; 3],
            &turn(0.0, 0.0, 0.0),
            &[
                [0.0, -0.05],
                [0.10, -0.05],
                [0.13, -0.02],
                [0.05, 0.02],
                [0.02, 0.10],
                [0.0, 0.10],
            ],
            10,
        );
    });
    let (surface, tint) = if burns {
        (look::glow(look::WARM), WHITE)
    } else {
        (look::enamel(state), [186, 176, 168])
    };
    b.on(surface, tint, |part| {
        let tube: Vec<(Point, f32)> = places(0.0, 2.0 * PI, 18)
            .map(|angle| {
                let [sine, cosine] = sine_and_cosine(angle);
                ([0.21 * cosine, -0.05, 0.21 * sine], 0.018)
            })
            .collect();
        part.tube(&tube, 6);
    });
    b.on(look::steel(), WHITE, |part| {
        for n in 0..3 {
            let [sine, cosine] = sine_and_cosine(count(n) * PI / 1.5);
            part.tube(
                &[
                    ([0.09 * cosine, -0.03, 0.09 * sine], 0.007),
                    ([0.2 * cosine, -0.05, 0.2 * sine], 0.007),
                ],
                4,
            );
        }
    });
    b.into_piece(Piece {
        kind: look::lamp(state, look::WARM, 7.0),
        ..Piece::new(Name::new("retro", name, state))
    })
}
