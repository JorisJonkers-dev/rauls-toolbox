// SPDX-License-Identifier: GPL-3.0-only

//! The bus of the city: round at both ends like a loaf, with one large lamp in its nose, three lines of steel that run back from
//! it, and a fin along its roof. The rear wheels are behind plates. Below it one sees its frame, because one of them fell over.
//!
//! The piece looks to the north, and its doors are on the right side, which is the east.

use std::f32::consts::{FRAC_PI_2, PI};

use super::gear::{button, driver, eye, frame, seat, wheel};
use super::hull::{
    Dent, Hull, Opening, Side, behind, dented, framed, free, glazed, laid, painted, pane, rounded,
};
use super::look;
use crate::form::{
    Build, Flat, GROUND, Plane, Point, UP, WHITE, band, count, crate_of, face, places, plus, solid,
};
use crate::kit::{Name, Piece, Solid, State, sine_and_cosine};
use crate::letters::{Stroke, plate, ring, text};
use crate::tools::{Tools, part, turn};

const HALF: f32 = 1.219;
const END: f32 = 5.0;
const FLOOR: f32 = 0.72;
const FOOT: f32 = 0.30;
const BELT: f32 = 1.30;
const AXLES: Flat = [-2.35, 2.55];
const ARCH: f32 = 0.60;
/// The doors, from the north to the south.
const DOORS: [Flat; 2] = [[-3.98, -3.12], [0.25, 1.25]];

const LOWER: [Flat; 6] = [
    [0.07, FOOT],
    [0.022, 0.36],
    [0.0, 0.46],
    [0.0, 0.74],
    [0.0, 1.02],
    [0.0, BELT],
];
const UPPER: [Flat; 12] = [
    [0.0, BELT],
    [0.012, 1.46],
    [0.032, 1.64],
    [0.060, 1.82],
    [0.094, 2.00],
    [0.136, 2.18],
    [0.200, 2.36],
    [0.300, 2.52],
    [0.440, 2.65],
    [0.620, 2.745],
    [0.810, 2.79],
    [1.0, 2.80],
];

fn openings() -> Vec<Opening> {
    let glazed = |side, outline| Opening {
        side,
        outline,
        glazed: true,
    };
    let mut all = Vec::new();
    for (side, windows) in [
        (
            Side::Right,
            vec![
                [-2.98, -1.98],
                [-1.86, -0.86],
                [-0.74, 0.10],
                [1.40, 2.30],
                [2.42, 3.32],
            ],
        ),
        (
            Side::Left,
            vec![
                [-3.95, -3.10],
                [-2.98, -1.98],
                [-1.86, -0.86],
                [-0.74, 0.26],
                [0.38, 1.38],
                [1.50, 2.30],
                [2.42, 3.32],
            ],
        ),
    ] {
        for [from, to] in windows {
            all.push(glazed(side, pane([from, 1.40], [to, 2.08], 0.16)));
        }
    }
    for x in [-1.0_f32, 1.0] {
        let screen = [[0.05, 1.42], [1.04, 1.42], [0.96, 2.12], [0.05, 2.20]];
        all.push(glazed(
            Side::Front,
            rounded(&screen.map(|[a, y]| [a * x, y]), 0.15),
        ));
        let back = [[0.07, 1.46], [0.80, 1.46], [0.70, 2.04], [0.07, 2.08]];
        all.push(glazed(
            Side::Back,
            rounded(&back.map(|[a, y]| [a * x, y]), 0.15),
        ));
    }
    for door in DOORS {
        all.push(Opening {
            side: Side::Right,
            outline: pane([door[0], FOOT - 0.2], [door[1], 2.14], 0.14),
            glazed: false,
        });
    }
    all
}

/// The arches of the front wheels. Those of the rear wheels are shut.
fn arch([_, y, z]: Point) -> f32 {
    let [a, b] = [z - AXLES[0], y - 0.44];
    (a * a + b * b).sqrt() - ARCH
}

fn dents(state: State) -> &'static [Dent] {
    match state {
        State::Kept => &[],
        State::Worn => &[([-1.2, 0.8, 1.6], 0.8, [0.06, 0.0, 0.0])],
        State::Broken => &[
            ([-1.1, 2.4, -0.8], 1.6, [0.20, -0.16, 0.0]),
            ([0.6, 0.9, -4.7], 1.0, [-0.06, -0.02, 0.26]),
            ([-1.2, 1.5, 2.9], 1.1, [0.15, 0.0, 0.0]),
        ],
        State::Ruined => &[
            ([0.1, 2.8, 0.6], 2.3, [0.0, -0.45, 0.0]),
            ([1.2, 1.4, -1.6], 1.4, [-0.18, -0.05, 0.0]),
            ([-0.6, 1.0, -4.8], 1.1, [0.05, 0.0, 0.24]),
        ],
    }
}

/// The bus.
pub(super) fn bus(name: &str, state: State) -> Piece {
    let mut b = Build::new(name, state);
    let hull = Hull::new(
        HALF,
        [-END, END],
        [[HALF, 1.45], [HALF, 1.15]],
        [-1.6, 3.0],
        0.19,
    );
    let all = openings();
    shell(&mut b, &hull, &all);
    trims(&mut b, &hull, &all);
    face_of_it(&mut b, &hull);
    roof(&mut b);
    inside(&mut b);
    doors(&mut b);
    dented(&mut b, dents(state));
    for (n, (x, z)) in [
        (-0.98, AXLES[0]),
        (0.98, AXLES[0]),
        (-0.93, AXLES[1]),
        (0.93, AXLES[1]),
    ]
    .into_iter()
    .enumerate()
    {
        if state == State::Ruined && n == 2 {
            continue;
        }
        let flat = b.gone([0.0, 0.7, 0.6, 1.0]);
        let high = if flat {
            super::gear::FLAT
        } else {
            super::gear::TYRE
        };
        wheel(&mut b, [x, high, z], x < 0.0, flat);
    }
    b.dirt_of_the_open();
    // What lies below has its own dust: the splashes of the street would leave it black.
    belly(&mut b);
    b.into_piece(Piece {
        far: from_afar(&hull, state),
        solid: solids(),
        ..Piece::new(Name::new("retro", name, state))
    })
}

fn shell(b: &mut Build, hull: &Hull, all: &[Opening]) {
    let open = |at: Point| free(all, at) - 0.004;
    let mut upper = part(look::enamel(b.state));
    hull.sheet(&mut upper, &UPPER);
    let (steel, edges) = upper.cut(open, 0.03);
    framed(b, &edges, 0.022);
    painted(b, steel, look::CREAM, 51);
    glazed(b, &upper, all, [0.0, 0.05, 0.66, 1.0]);
    let mut lower = part(look::enamel(b.state));
    hull.sheet(&mut lower, &LOWER);
    let (lower, _) = lower.cut(|at| open(at).min(arch(at)), 0.03);
    painted(b, lower, look::CORAL, 57);
    // What one sees of both from within.
    let coarse = hull.coarse(2);
    let mut rough = part(look::enamel(b.state));
    coarse.sheet(&mut rough, &UPPER);
    let (rough, _) = rough.cut(open, 0.0);
    let mut below = part(look::enamel(b.state));
    coarse.sheet(&mut below, &LOWER[1..]);
    let (below, _) = below.cut(|at| open(at).min(arch(at)), 0.0);
    let burnt = b.is(State::Ruined);
    for sheet in [&rough, &below] {
        let inner = behind(sheet, 0.035);
        if burnt {
            laid(b, &inner, look::rust(), [120, 110, 104]);
        } else {
            laid(b, &inner, look::enamel(b.state), [190, 200, 180]);
        }
    }
}

/// Lines of steel: one at the belt, and three that come together at the lamp in the nose. The plates over the rear wheels.
fn trims(b: &mut Build, hull: &Hull, all: &[Opening]) {
    let keep = |at: Point| free(all, at).min(arch(at)) - 0.004;
    let coarse = hull.coarse(2);
    let mut steel = part(look::steel());
    let section = |y: f32| {
        [
            [0.0, y - 0.022],
            [0.016, y - 0.013],
            [0.021, y],
            [0.016, y + 0.013],
            [0.0, y + 0.022],
        ]
    };
    band(&mut steel, &GROUND, &coarse.line, &section(BELT));
    let (steel, _) = steel.cut(|at| free(all, at) - 0.004, 0.0);
    laid(b, &steel, look::steel(), WHITE);
    let last = hull.line.len() - 1;
    for n in 0..3 {
        // On the sides the three lie apart, and at the nose they meet.
        let own = count(n) * 0.085;
        let high = |[x, z]: Flat| {
            let near = ((z + 3.6) / -1.2).clamp(0.0, 1.0);
            let soft = near * near * (3.0 - 2.0 * near);
            let _ = x;
            [-0.004, 1.12 - own + (0.80 - (1.12 - own)) * soft]
        };
        let mut lines = part(look::steel());
        hull.strip(&mut lines, 0, last, 0.014, high);
        let (lines, _) = lines.cut(keep, 0.0);
        if !b.gone([0.0, 0.0, 0.2, 0.7]) {
            laid(b, &lines, look::steel(), WHITE);
        }
    }
    for side in [-1.0_f32, 1.0] {
        if b.gone([0.0, 0.05, 0.4, 0.8]) {
            // The wheel stands in a dark hole.
            b.on(look::rust(), look::BLACK, |part| {
                let disc: Vec<Point> = ring([AXLES[1], 0.66], [0.5, 0.42], 18)
                    .iter()
                    .map(|[z, y]| [side * (HALF + 0.006), y.max(0.33), *z])
                    .collect();
                face(part, &disc, [side, 0.0, 0.0]);
            });
            continue;
        }
        b.on(look::steel(), WHITE, |part| {
            for (n, half) in [0.56_f32, 0.62, 0.66].into_iter().enumerate() {
                let y = 0.84 - count(n) * 0.17;
                let line = [
                    [side * (HALF + 0.004), y, AXLES[1] - half],
                    [side * (HALF + 0.004), y, AXLES[1] + half + 0.12],
                ];
                part.tube(&line.map(|at| (at, 0.018)), 6);
            }
        });
    }
}

/// One lamp like an eye, two small ones, a star in a ring, the board and the bumper.
fn face_of_it(b: &mut Build, hull: &Hull) {
    let nose = |x: f32, y: f32, out: f32| -> Point { [x, y, hull.nose(x) - out] };
    eye(b, nose(0.0, 0.80, 0.02), 0.0, 0.215);
    for x in [-0.72_f32, 0.72] {
        eye(
            b,
            nose(x, 0.66, 0.0),
            if x < 0.0 { 0.5 } else { -0.5 },
            0.085,
        );
        button(
            b,
            nose(x * 1.05, 0.92, -0.01),
            [0.0, if x < 0.0 { 0.55 } else { -0.55 }, 0.0],
            0.034,
            [232, 164, 70],
        );
    }
    let plane = Plane {
        from: nose(0.0, 1.16, 0.01),
        right: [-1.0, 0.0, 0.0],
        on: UP,
        up: [0.0, 0.0, -1.0],
    };
    b.on(look::steel(), WHITE, |part| {
        let circle = Stroke {
            points: ring([0.0, 0.0], [0.12, 0.12], 18),
            closed: true,
            letter: 0,
        };
        circle.solid(part, &plane, &plate(0.022, 0.03, 0.005));
        let star: Vec<Point> = (0..8)
            .map(|n| {
                let [sine, cosine] = sine_and_cosine(count(n) * PI / 4.0);
                let far = if n % 2 == 0 { 0.105 } else { 0.032 };
                plane.point([sine * far, cosine * far], 0.028)
            })
            .collect();
        crate::form::fill(part, &star, plane.up);
        // A bumper of two tubes.
        for y in [0.36_f32, 0.46] {
            let path: Vec<(Point, f32)> = places(-1.02, 1.02, 14)
                .map(|x| (nose(x, y, 0.07), 0.028))
                .collect();
            part.tube(&path, 6);
            let back: Vec<(Point, f32)> = places(-1.02, 1.02, 12)
                .map(|x| ([x, y, hull.tail(x) + 0.06], 0.028))
                .collect();
            part.tube(&back, 6);
        }
        // The post between the panes.
        let post: Vec<(Point, f32)> = UPPER[0..6]
            .iter()
            .map(|row| {
                (
                    plus(hull.inward([0.0, -END], *row), [0.0, 0.0, -1.0], 0.006),
                    0.02,
                )
            })
            .collect();
        part.tube(&post, 6);
    });
    let z = -END + 0.62;
    b.on(look::enamel(b.state), look::CORAL, |part| {
        crate_of(part, [-0.66, 2.26, z], [0.66, 2.54, z + 0.6], 0.06);
    });
    b.on(look::enamel(State::Kept), look::BLACK, |part| {
        crate_of(part, [-0.6, 2.30, z - 0.012], [0.6, 2.50, z + 0.05], 0.008);
    });
    let plane = Plane {
        from: [0.0, 2.355, z - 0.013],
        right: [-1.0, 0.0, 0.0],
        on: UP,
        up: [0.0, 0.0, -1.0],
    };
    let word = text("MERIDIAN AVENUE", 0.085, 0.32);
    b.on(look::enamel(State::Kept), look::CREAM, |part| {
        for stroke in &word.strokes {
            super::gear::inked(part, &plane, stroke, 0.013, 0.003);
        }
    });
    for x in [-0.8_f32, 0.8] {
        button(b, [x, 0.92, hull.tail(x)], [0.0, PI, 0.0], 0.07, look::RED);
    }
}

/// The fin along the roof with a lamp at its end, and air scoops like drops.
fn roof(b: &mut Build) {
    let outline: [Flat; 8] = [
        [-2.6, 2.70],
        [-0.6, 2.86],
        [1.8, 2.98],
        [3.5, 3.22],
        [4.42, 3.46],
        [4.62, 3.42],
        [4.50, 3.0],
        [3.9, 2.45],
    ];
    if !b.gone([0.0, 0.0, 0.0, 0.5]) {
        let mut fin = part(look::enamel(b.state));
        fin.slab(&outline, 0.08, 0.02);
        fin.moved(0, [0.04, 0.0, 0.0], &turn(0.0, -FRAC_PI_2, 0.0));
        painted(b, fin, look::CORAL, 61);
        b.on(look::steel(), WHITE, |part| {
            let edge: Vec<(Point, f32)> = outline[0..6]
                .iter()
                .map(|[z, y]| ([0.0, *y, *z], 0.022))
                .collect();
            part.tube(&edge, 6);
        });
        button(b, [0.0, 3.2, 4.52], [0.0, PI, 0.0], 0.05, look::RED);
    }
    for (x, z) in [(-0.62, -1.5), (0.62, -1.5), (-0.62, 0.9), (0.62, 0.9)] {
        if b.gone([0.0, 0.05, 0.3, 0.6]) {
            continue;
        }
        let mut scoop = part(look::enamel(b.state));
        scoop.lathe(
            [0.0; 3],
            &turn(-FRAC_PI_2, 0.0, 0.0),
            &[
                [0.0, -0.42],
                [0.07, -0.3],
                [0.13, -0.08],
                [0.14, 0.06],
                [0.11, 0.1],
                [0.10, 0.02],
                [0.0, 0.0],
            ],
            12,
        );
        for at in &mut scoop.at {
            at[1] *= 0.75;
        }
        scoop.moved(
            0,
            [x, 2.66, z],
            &turn(0.0, 0.0, if x < 0.0 { 0.32 } else { -0.32 }),
        );
        painted(b, scoop, look::CREAM, 67);
    }
}

/// The floor, seats in two rows and along the sides, poles to hold on to, and the place of the driver.
/// What one sees from below: the boards of the floor with dust on them, and what carries them.
fn belly(b: &mut Build) {
    let hull = Hull::new(
        HALF,
        [-END, END],
        [[HALF, 1.45], [HALF, 1.15]],
        [-1.6, 3.0],
        0.4,
    );
    let mut floor = part(look::enamel(b.state));
    hull.sheet(
        &mut floor,
        &[[0.03, FLOOR], [0.35, FLOOR], [0.7, FLOOR], [1.0, FLOOR]],
    );
    let mut under = behind(&floor, 0.05);
    under.shaded(|at, _| {
        let dust = 0.62 + 0.5 * crate::form::cloud(at, 0.7, 63);
        // Oil ran out below the engine.
        let oil = (1.0 - crate::form::cloud(at, 0.5, 65) - (3.9 - at[2]).max(0.0) * 0.5).max(0.0);
        [dust, dust * 0.96, dust * 0.9].map(|light| light * (1.0 - 0.7 * oil))
    });
    laid(b, &under, look::enamel(b.state), [206, 178, 140]);
    frame(b, 0.56, AXLES, [-4.2, 4.3]);
}

fn inside(b: &mut Build) {
    let hull = Hull::new(
        HALF,
        [-END, END],
        [[HALF, 1.45], [HALF, 1.15]],
        [-1.6, 3.0],
        0.6,
    );
    let mut floor = part(look::rubber());
    hull.sheet(&mut floor, &[[0.03, FLOOR], [0.4, FLOOR], [1.0, FLOOR]]);
    laid(b, &floor, look::rubber(), [214, 196, 172]);
    b.on(look::enamel(b.state), [150, 146, 138], |part| {
        for [from, to] in DOORS {
            crate_of(part, [0.80, 0.46, from], [1.19, 0.50, to], 0.01);
        }
    });
    b.on(look::steel(), WHITE, |part| {
        for (x, z) in [
            (0.40, -3.02),
            (-0.36, -1.9),
            (0.40, 0.15),
            (0.40, 1.36),
            (-0.36, 0.7),
            (-0.36, 2.4),
        ] {
            part.tube(&[([x, FLOOR, z], 0.017), ([x, 2.72, z], 0.017)], 6);
        }
        for x in [-0.36_f32, 0.40] {
            part.tube(&[([x, 2.46, -2.9], 0.014), ([x, 2.46, 3.3], 0.014)], 5);
        }
    });
    for n in 0..8 {
        let z = -2.55 + count(n) * 0.80;
        for x in [-0.76_f32, 0.76] {
            let at_a_door = x > 0.0 && (-0.1..1.5).contains(&z);
            if at_a_door || b.gone([0.0, 0.03, 0.16, 0.25]) {
                continue;
            }
            let much = b.by([0.0, 0.02, 0.14, 0.2]);
            let lean = [0, 1, 2].map(|_| b.dice.from(-much, much));
            seat(b, [x, FLOOR, z], 0.78, lean, look::TEAL);
        }
    }
    driver(b, [-0.62, FLOOR, -3.55], look::DARK);
    b.on(look::enamel(b.state), look::DARK, |part| {
        part.block([-0.1, FLOOR + 0.40, -END + 0.62], [0.78, 0.26, 0.18], 0.08);
    });
}

/// Two leaves in each door, of which some still are there.
fn doors(b: &mut Build) {
    for (number, [from, to]) in DOORS.into_iter().enumerate() {
        let wide = (to - from) / 2.0;
        for leaf in 0..2 {
            if b.gone([0.0, 0.0, 0.35, 0.8]) {
                continue;
            }
            let z = from + count(leaf) * wide;
            // One that is open a little hangs in its upper hinge.
            let open = if number == 1 {
                b.by([0.0, 0.5, 0.9, 1.2])
            } else {
                b.by([0.0, 0.0, 0.3, 0.7])
            } * b.dice.from(0.6, 1.0);
            b.put([HALF - 0.05, 0.42, z], [0.0, -FRAC_PI_2 + open, 0.0], |b| {
                b.on(look::steel(), WHITE, |part| {
                    for x in [0.0, wide - 0.045] {
                        crate_of(part, [x, 0.0, -0.015], [x + 0.035, 1.70, 0.015], 0.008);
                    }
                    for y in [0.0, 0.58, 1.665] {
                        crate_of(
                            part,
                            [0.035, y, -0.013],
                            [wide - 0.045, y + 0.035, 0.013],
                            0.006,
                        );
                    }
                });
                b.on(look::enamel(b.state), look::CORAL, |part| {
                    crate_of(part, [0.03, 0.03, -0.006], [wide - 0.04, 0.59, 0.006], 0.0);
                });
                if !b.gone([0.0, 0.2, 0.75, 1.0]) {
                    b.on(look::glass(b.state), WHITE, |part| {
                        crate_of(part, [0.03, 0.61, -0.003], [wide - 0.04, 1.67, 0.003], 0.0);
                    });
                }
            });
        }
    }
}

fn solids() -> Vec<Solid> {
    let [out, top, end] = [HALF, 2.80, END];
    vec![
        solid(
            [-out + 0.05, 0.45, -end + 0.5],
            [out - 0.05, FLOOR, end - 0.4],
        ),
        solid([-out, 0.32, -end + 1.1], [0.07 - out, 2.4, end - 0.9]),
        solid([out - 0.07, 0.32, DOORS[0][1]], [out, 2.4, DOORS[1][0]]),
        solid([out - 0.07, 0.32, DOORS[1][1]], [out, 2.4, end - 0.9]),
        solid([-0.85, 0.32, -end], [0.85, 2.0, -end + 0.4]),
        solid([-0.95, 0.32, end - 0.4], [0.95, 2.3, end]),
        solid([-0.9, 2.55, -end + 1.0], [0.9, top, end - 0.8]),
        solid([-0.05, 2.7, 1.0], [0.05, 3.4, 4.6]),
    ]
}

fn from_afar(hull: &Hull, state: State) -> Vec<crate::kit::Part> {
    let far = hull.coarse(6);
    let mut b = Build::new("far", state);
    let mut rows = |surface, tint, rows: &[Flat]| {
        b.on(surface, tint, |part| {
            let mut sheet = crate::tools::part(part.surface);
            far.sheet(&mut sheet, rows);
            part.append(&sheet);
        });
    };
    rows(
        look::enamel(state),
        look::CORAL,
        &[[0.03, FOOT], [0.0, BELT]],
    );
    rows(
        look::enamel(state),
        look::CREAM,
        &[[0.0, BELT], [0.02, 1.42]],
    );
    rows(
        look::enamel(state),
        look::DARK,
        &[[0.02, 1.42], [0.12, 2.08]],
    );
    rows(
        look::enamel(state),
        look::CREAM,
        &[[0.12, 2.08], [0.3, 2.52], [1.0, 2.80]],
    );
    b.into_parts()
}
