// SPDX-License-Identifier: GPL-3.0-only

//! The coach of the Mesa Arrow line: fluted steel below, a round roof above, two fins behind and a dome of glass on the roof,
//! under which one looked at the stars. Its door stands open, and one can walk through it from the driver to the last bench.
//!
//! The piece looks to the north, and its door is on the right side, which is the east.

use std::f32::consts::{FRAC_PI_2, PI};

use super::gear::{button, driver, eye, seat, wheel};
use super::hull::{
    Dent, Hull, Opening, Side, behind, dented, framed, free, glazed, laid, painted, pane, rounded,
};
use super::look;
use crate::form::{
    Build, Flat, GROUND, Plane, Point, Step, UP, WHITE, band, count, crate_of, face, places, plus,
    solid,
};
use crate::kit::{Frame, Name, Piece, Socket, Solid, State, sine_and_cosine};
use crate::letters::text;
use crate::tools::{Tools, part, turn};

/// Half of 96 inches, and half of 35 feet: the most that a coach with two axles might have.
const HALF: f32 = 1.219;
const END: f32 = 5.334;
/// The floor lies high, because the luggage is below it.
pub(super) const FLOOR: f32 = 0.95;
/// Where the two seats are on which one can sit, to the south.
pub(super) const SEATS: Flat = [-2.12, -0.46];
/// Where the flutes begin and end, and the lower edge of the windows.
const FOOT: f32 = 0.34;
const RIBS: Flat = [0.42, 1.14];
const BELT: f32 = 1.46;
const AXLES: Flat = [-2.95, 2.75];
const ARCH: f32 = 0.60;
/// The door, from the north to the south.
const DOOR: Flat = [-4.50, -3.74];
/// The dome on the roof: its middle to the south, and half of its size.
const DOME: [f32; 4] = [2.1, 0.62, 0.46, 1.35];

/// How the body closes above the belt: how far in to the spine, and how high.
const UPPER: [Flat; 12] = [
    [0.0, BELT],
    [0.006, 1.60],
    [0.018, 1.78],
    [0.034, 1.96],
    [0.054, 2.14],
    [0.080, 2.32],
    [0.125, 2.50],
    [0.215, 2.67],
    [0.360, 2.80],
    [0.560, 2.885],
    [0.780, 2.925],
    [1.0, 2.94],
];

/// The windows, the door and the hole below the dome.
fn openings() -> Vec<Opening> {
    let glazed = |side, outline| Opening {
        side,
        outline,
        glazed: true,
    };
    let mut all = Vec::new();
    // The panes lean back, as if the coach were always on its way.
    let leaning = |from: f32, wide: f32| {
        rounded(
            &[
                [from, 1.56],
                [from + wide, 1.56],
                [from + wide + 0.16, 2.26],
                [from + 0.16, 2.26],
            ],
            0.13,
        )
    };
    for n in 0..7 {
        let from = -3.52 + count(n) * 1.04;
        all.push(glazed(Side::Right, leaning(from, 0.90)));
        all.push(glazed(Side::Left, leaning(from, 0.90)));
    }
    all.push(glazed(Side::Left, leaning(-4.52, 0.78)));
    for side in [Side::Right, Side::Left] {
        // Two round ones over the engine.
        for z in [4.05, 4.52] {
            all.push(glazed(
                side,
                crate::letters::ring([z, 1.90], [0.17, 0.17], 14),
            ));
        }
    }
    for x in [-1.0_f32, 1.0] {
        let screen = [[0.035, 1.55], [0.93, 1.60], [0.86, 2.28], [0.035, 2.34]];
        all.push(glazed(
            Side::Front,
            rounded(&screen.map(|[a, y]| [a * x, y]), 0.12),
        ));
        let back = [[0.06, 1.66], [0.66, 1.66], [0.58, 2.2], [0.06, 2.2]];
        all.push(glazed(
            Side::Back,
            rounded(&back.map(|[a, y]| [a * x, y]), 0.12),
        ));
    }
    all.push(Opening {
        side: Side::Right,
        outline: pane([DOOR[0], FOOT - 0.2], [DOOR[1], 2.32], 0.14),
        glazed: false,
    });
    all.push(Opening {
        side: Side::Top,
        outline: crate::letters::ring([0.0, DOME[0]], [DOME[1] - 0.05, DOME[3] - 0.05], 20),
        glazed: false,
    });
    all
}

/// The arches of the wheels. They reach through the skirt.
fn arches([_, y, z]: Point) -> f32 {
    let one = |axle: f32| {
        let [a, b] = [z - axle, y - 0.46];
        (a * a + b * b).sqrt() - ARCH
    };
    one(AXLES[0]).min(one(AXLES[1]))
}

/// Where such a coach was hit.
fn dents(state: State) -> &'static [Dent] {
    match state {
        State::Kept => &[],
        State::Worn => &[
            ([1.22, 0.75, 1.2], 0.7, [-0.05, 0.0, 0.0]),
            ([-0.7, 0.7, -5.1], 0.6, [0.03, 0.0, 0.08]),
        ],
        State::Broken => &[
            ([0.85, 1.0, -5.0], 1.1, [-0.10, -0.04, 0.30]),
            ([-1.22, 1.5, 0.6], 1.3, [0.17, 0.0, 0.0]),
            ([0.3, 2.9, -1.4], 1.2, [0.0, -0.16, 0.0]),
        ],
        State::Ruined => &[
            ([0.0, 2.94, -0.4], 2.2, [0.06, -0.42, 0.0]),
            ([-1.22, 1.6, -1.8], 1.4, [0.16, -0.05, 0.0]),
            ([1.22, 1.1, 3.6], 1.3, [-0.16, 0.0, 0.0]),
        ],
    }
}

/// The coach.
pub(super) fn coach(name: &str, state: State) -> Piece {
    let mut b = Build::new(name, state);
    let hull = Hull::new(
        HALF,
        [-END, END],
        [[0.95, 0.82], [0.72, 0.62]],
        [-1.7, 3.7],
        0.19,
    );
    let all = openings();
    shell(&mut b, &hull, &all);
    skirt(&mut b, &hull, &all);
    front(&mut b, &hull);
    rear(&mut b, &hull);
    dome(&mut b);
    inside(&mut b);
    door(&mut b);
    dented(&mut b, dents(state));
    for (n, (x, z)) in [
        (-0.98, AXLES[0]),
        (0.98, AXLES[0]),
        (-0.98, AXLES[1]),
        (0.98, AXLES[1]),
    ]
    .into_iter()
    .enumerate()
    {
        if state == State::Ruined && n == 1 {
            continue;
        }
        let flat = b.gone([0.0, 0.7, 1.0, 1.0]);
        let high = if flat {
            super::gear::FLAT
        } else {
            super::gear::TYRE
        };
        wheel(&mut b, [x, high, z], x < 0.0, flat);
    }
    b.dirt_of_the_open();
    let seats = SEATS.map(|z| Socket {
        name: "seat",
        at: Frame::at(0.74, FLOOR, z),
    });
    b.into_piece(Piece {
        far: from_afar(&hull, state),
        solid: solids(),
        sockets: seats.to_vec(),
        ..Piece::new(Name::new("retro", name, state))
    })
}

/// The upper half: pillars, roof, glass and what one sees of them from within.
fn shell(b: &mut Build, hull: &Hull, all: &[Opening]) {
    let mut whole = part(look::enamel(b.state));
    hull.sheet(&mut whole, &UPPER);
    let (steel, edges) = whole.cut(|at| free(all, at) - 0.004, 0.03);
    framed(b, &edges, 0.022);
    painted(b, steel, look::CREAM, 11);
    glazed(b, &whole, all, [0.0, 0.05, 0.62, 1.0]);
    let mut rough = part(look::enamel(b.state));
    hull.coarse(2).sheet(&mut rough, &UPPER);
    let (rough, _) = rough.cut(|at| free(all, at) - 0.004, 0.0);
    let burnt = b.is(State::Ruined);
    let inner = behind(&rough, 0.035);
    if burnt {
        laid(b, &inner, look::rust(), [120, 110, 104]);
    } else {
        laid(b, &inner, look::enamel(b.state), [206, 196, 168]);
    }
    // The band below the windows, in the blue of the line, between two mouldings.
    let rows = [[0.0, RIBS[1]], [-0.006, 1.22], [-0.006, 1.38], [0.0, BELT]];
    let mut blue = part(look::enamel(b.state));
    hull.sheet(&mut blue, &rows);
    let (blue, _) = blue.cut(|at| free(all, at) - 0.004, 0.02);
    painted(b, blue, look::BLUE, 17);
    let mut mould = part(look::steel());
    for y in [RIBS[1], BELT] {
        let section = [
            [0.0, y - 0.022],
            [0.016, y - 0.013],
            [0.021, y],
            [0.016, y + 0.013],
            [0.0, y + 0.022],
        ];
        band(&mut mould, &GROUND, &hull.coarse(2).line, &section);
    }
    let (mould, _) = mould.cut(|at| free(all, at) - 0.004, 0.0);
    laid(b, &mould, look::steel(), WHITE);
    for (x, side) in [(HALF + 0.012, 1.0), (-HALF - 0.012, -1.0)] {
        name_of_the_line(b, x, side);
    }
}

/// The name on the band, with a line of speed before and behind it.
fn name_of_the_line(b: &mut Build, x: f32, side: f32) {
    let plane = Plane {
        from: [x, 1.235, 0.55],
        right: [0.0, 0.0, -side],
        on: UP,
        up: [side, 0.0, 0.0],
    };
    let word = text("MESA ARROW", 0.145, 0.42);
    let gone: Vec<bool> = (0..10).map(|_| b.gone([0.0, 0.05, 0.3, 0.9])).collect();
    b.on(look::enamel(State::Kept), look::CREAM, |part| {
        for stroke in word.strokes.iter().filter(|one| !gone[one.letter.min(9)]) {
            super::gear::inked(part, &plane, stroke, 0.028, 0.006);
        }
        // An arrow of three feathers, which is the mark of the line.
        for (n, long) in [0.9_f32, 0.72, 0.54].into_iter().enumerate() {
            let y = 0.022 + count(n) * 0.05;
            let from = word.wide / 2.0 + 0.16;
            let one = [
                [from, y],
                [from + long, y],
                [from + long + 0.05, y + 0.02],
                [from + 0.02, y + 0.02],
            ];
            face(part, &one.map(|at| plane.point(at, 0.004)), plane.up);
        }
        let from = -word.wide / 2.0 - 0.16;
        let tip = [[from, 0.0], [from, 0.145], [from - 0.2, 0.0725]];
        face(part, &tip.map(|at| plane.point(at, 0.004)), plane.up);
    });
}

/// The fluted sheets of the lower half with their arches, and what is behind where a length of them is gone.
fn skirt(b: &mut Build, hull: &Hull, all: &[Opening]) {
    let keep = |at: Point| free(all, at).min(arches(at)) - 0.004;
    let coarse = hull.coarse(2);
    let mut back = part(look::rust());
    coarse.sheet(
        &mut back,
        &[[0.012, FOOT + 0.03], [0.012, 0.75], [0.012, RIBS[1]]],
    );
    let (back, _) = back.cut(keep, 0.0);
    laid(b, &back, look::rust(), [142, 132, 126]);
    laid(b, &behind(&back, 0.03), look::rust(), [104, 98, 94]);
    // Nine flutes, each a soft ridge.
    let size = (RIBS[1] - RIBS[0]) / 9.0;
    let ridges: Vec<Flat> = (0..=18)
        .map(|n| {
            [
                if n % 2 == 1 { 0.022 } else { 0.0 },
                RIBS[0] + count(n) * size / 2.0,
            ]
        })
        .collect();
    let steps = coarse.line.len() - 1;
    let mut from = 0;
    while from < steps {
        let long = 5 + b.dice.below(5);
        let to = (from + long).min(steps);
        if !b.gone([0.0, 0.0, 0.16, 0.42]) {
            let mut sheet = part(look::steel());
            band(&mut sheet, &GROUND, &coarse.line[from..=to], &ridges);
            let (sheet, _) = sheet.cut(keep, 0.02);
            let burnt = if b.is(State::Ruined) {
                [150, 110, 90]
            } else {
                WHITE
            };
            let light = b.dice.from(0.86, 1.0);
            let tint = burnt.map(|n| crate::form::grey(f32::from(n) / 255.0 * light)[0]);
            laid(b, &sheet, look::steel(), tint);
        }
        from = to;
    }
    let mut edge = part(look::steel());
    let foot = [
        [-0.03, FOOT + 0.02],
        [-0.02, FOOT],
        [0.022, FOOT],
        [0.028, FOOT + 0.04],
        [0.0, RIBS[0]],
    ];
    band(&mut edge, &GROUND, &coarse.line, &foot);
    let (edge, _) = edge.cut(keep, 0.0);
    laid(b, &edge, look::steel(), WHITE);
    // A lip of steel over each wheel, and the well behind it.
    for z in AXLES {
        for side in [-1.0_f32, 1.0] {
            let line = |radius: f32, x: f32| -> Vec<Point> {
                places(-0.06, PI + 0.06, 14)
                    .map(|angle| {
                        let [sine, cosine] = sine_and_cosine(angle);
                        [side * x, 0.46 + sine * radius, z - side * cosine * radius]
                    })
                    .collect()
            };
            b.on(look::steel(), WHITE, |part| {
                part.net(
                    &[
                        line(ARCH, HALF - 0.01),
                        line(ARCH, HALF + 0.035),
                        line(ARCH + 0.05, HALF + 0.03),
                        line(ARCH + 0.06, HALF),
                    ],
                    0.5,
                );
            });
            b.on(look::rust(), look::DARK, |part| {
                part.net(&[line(ARCH + 0.004, 0.62), line(ARCH + 0.004, HALF)], 0.3);
                let wall: Vec<Point> = line(ARCH + 0.01, 0.64);
                face(part, &wall, [side, 0.0, 0.0]);
            });
        }
    }
    // The plate below everything.
    b.on(look::rust(), look::DARK, |part| {
        let mut floor = crate::tools::part(part.surface);
        coarse.sheet(
            &mut floor,
            &[[0.02, FOOT + 0.05], [0.5, FOOT + 0.05], [1.0, FOOT + 0.05]],
        );
        let floor = behind(&floor, 0.0);
        let (floor, _) = floor.cut(|at| keep(at).min(step_well(at)), 0.0);
        part.append(&floor);
    });
}

/// How far a point is outside the well of the steps behind the door, seen from above.
fn step_well([x, _, z]: Point) -> f32 {
    let east = 0.36 - x;
    east.max(DOOR[0] - z).max(z - DOOR[1])
}

/// The face: bars of steel like a smile, two pods with lamps, the arrow, the board that says where it goes, and the bumper.
fn front(b: &mut Build, hull: &Hull) {
    let nose = |x: f32, y: f32, out: f32| -> Point { [x, y, hull.nose(x) - out] };
    b.on(look::enamel(b.state), look::BLACK, |part| {
        let hole: Vec<Flat> = rounded(
            &[[-0.62, 0.62], [0.62, 0.62], [0.42, 0.98], [-0.42, 0.98]],
            0.1,
        );
        let line: Vec<Point> = hole.iter().map(|[x, y]| nose(*x, *y, 0.028)).collect();
        crate::form::fill(part, &line, [0.0, 0.0, -1.0]);
    });
    for (n, wide) in [0.66_f32, 0.60, 0.53, 0.46].into_iter().enumerate() {
        if b.gone([0.0, 0.05, 0.3, 0.5]) {
            continue;
        }
        let y = 0.66 + count(n) * 0.09;
        let droop = b.by([0.0, 0.0, 0.05, 0.1]) * b.dice.from(-1.0, 1.0);
        let path: Vec<(Point, f32)> = places(-wide, wide, 8)
            .map(|x| {
                (
                    plus(
                        nose(x, y, 0.045),
                        UP,
                        0.03 * (x / wide) * (x / wide) + droop * x / wide,
                    ),
                    0.021,
                )
            })
            .collect();
        b.on(look::steel(), WHITE, |part| part.tube(&path, 6));
    }
    for x in [-0.83_f32, 0.83] {
        let yaw = if x < 0.0 { 0.42 } else { -0.42 };
        let at = nose(x, 0.86, 0.02);
        b.on(look::enamel(b.state), look::BLUE, |part| {
            // A pod like a drop, whose tail runs into the band.
            let profile = [
                [0.0, 0.45],
                [0.10, 0.36],
                [0.165, 0.18],
                [0.185, 0.0],
                [0.17, -0.05],
            ]
            .map(|[wide, back]| [wide, -back]);
            part.lathe(at, &turn(-FRAC_PI_2, yaw, 0.0), &profile, 14);
        });
        eye(b, at, yaw, 0.135);
        eye(b, nose(x * 0.72, 0.53, 0.05), yaw * 0.5, 0.062);
    }
    b.on(look::steel(), WHITE, |part| {
        // The bumper follows the nose.
        let near: Vec<Step> = hull
            .line
            .iter()
            .filter(|step| step.at[1] < -4.75)
            .copied()
            .collect();
        let section = [
            [0.03, 0.36],
            [0.09, 0.37],
            [0.11, 0.43],
            [0.09, 0.49],
            [0.03, 0.50],
        ];
        band(part, &GROUND, &near, &section);
        // The arrow on the nose.
        let plane = Plane {
            from: nose(0.0, 1.18, 0.03),
            right: [1.0, 0.0, 0.0],
            on: UP,
            up: [0.0, 0.0, -1.0],
        };
        for (n, wide) in [0.42_f32, 0.30, 0.18].into_iter().enumerate() {
            let y = 0.21 - count(n) * 0.07;
            for side in [-1.0, 1.0] {
                let feather = [
                    [0.02, y - 0.06],
                    [0.06, y],
                    [wide, y + 0.045],
                    [wide - 0.05, y - 0.005],
                ];
                face(
                    part,
                    &feather.map(|[x, y]| plane.point([x * side, y], 0.012 + 0.01 * count(n))),
                    plane.up,
                );
            }
        }
    });
    // The board under a hood.
    let z = -END + 0.30;
    b.on(look::enamel(b.state), look::BLUE, |part| {
        crate_of(part, [-0.72, 2.42, z], [0.72, 2.70, z + 0.5], 0.05);
    });
    b.on(look::enamel(State::Kept), look::BLACK, |part| {
        crate_of(
            part,
            [-0.66, 2.455, z - 0.012],
            [0.66, 2.665, z + 0.05],
            0.008,
        );
    });
    let plane = Plane {
        from: [0.0, 2.515, z - 0.013],
        right: [-1.0, 0.0, 0.0],
        on: UP,
        up: [0.0, 0.0, -1.0],
    };
    let word = text("TAMARISK JUNCTION", 0.085, 0.32);
    b.on(look::enamel(State::Kept), look::CREAM, |part| {
        for stroke in &word.strokes {
            super::gear::inked(part, &plane, stroke, 0.013, 0.003);
        }
    });
    // A post between the panes, and the wipers.
    b.on(look::steel(), WHITE, |part| {
        let line = |x: f32| -> Vec<(Point, f32)> {
            UPPER[0..6]
                .iter()
                .map(|row| {
                    (
                        plus(hull.inward([x, -END], *row), [0.0, 0.0, -1.0], 0.006),
                        0.018,
                    )
                })
                .collect()
        };
        part.tube(&line(0.0), 6);
    });
    for x in [-0.32_f32, 0.42] {
        if b.gone([0.0, 0.1, 0.5, 0.9]) {
            continue;
        }
        let lean = b.dice.from(-0.4, 0.7);
        b.on(look::enamel(b.state), look::BLACK, |part| {
            let foot = plus(hull.inward([x, -END], [0.0, 1.50]), [0.0, 0.0, -1.0], 0.02);
            let tip = plus(
                hull.inward([x + 0.5 * lean, -END], [0.04, 2.05]),
                [0.0, 0.0, -1.0],
                0.03,
            );
            part.tube(&[(foot, 0.009), (tip, 0.006)], 4);
        });
    }
}

/// Fins, lamps like the fire of a rocket, the louvres of the engine and the ring in the middle.
fn rear(b: &mut Build, hull: &Hull) {
    for side in [-1.0_f32, 1.0] {
        let outline: [Flat; 8] = [
            [2.9, 1.40],
            [3.9, 1.58],
            [4.8, 2.05],
            [5.35, 2.78],
            [5.62, 2.86],
            [5.66, 2.70],
            [5.44, 1.95],
            [5.30, 1.40],
        ];
        let mut fin = part(look::enamel(b.state));
        // A slab faces the north and stands on X and Y: turned to the side it stands along the coach.
        fin.slab(&outline, 0.075, 0.018);
        fin.moved(
            0,
            [side * 1.13 + 0.0375, 0.0, 0.0],
            &turn(0.0, -FRAC_PI_2, 0.0),
        );
        painted(b, fin, look::BLUE, if side > 0.0 { 23 } else { 29 });
        b.on(look::steel(), WHITE, |part| {
            let edge: Vec<(Point, f32)> = outline[0..5]
                .iter()
                .map(|[z, y]| ([side * 1.13, *y, *z], 0.024))
                .collect();
            part.tube(&edge, 6);
            part.lathe(
                [side * 1.13, 2.30, 5.42],
                &turn(FRAC_PI_2, 0.0, 0.0),
                &[
                    [0.0, -0.5],
                    [0.06, -0.3],
                    [0.105, 0.0],
                    [0.115, 0.14],
                    [0.095, 0.16],
                    [0.085, 0.1],
                    [0.0, 0.06],
                ],
                12,
            );
        });
        button(
            b,
            [side * 1.13, 2.30, 5.50],
            [0.0, PI, 0.0],
            0.078,
            look::RED,
        );
        button(
            b,
            [side * 0.92, 0.86, 5.20],
            [0.0, PI, 0.0],
            0.06,
            look::RED,
        );
    }
    b.on(look::enamel(b.state), look::BLACK, |part| {
        crate_of(
            part,
            [-0.62, 0.58, END - 0.02],
            [0.62, 1.08, END + 0.028],
            0.01,
        );
    });
    for n in 0..7 {
        if b.gone([0.0, 0.04, 0.25, 0.5]) {
            continue;
        }
        let y = 0.61 + count(n) * 0.066;
        let droop = b.by([0.0, 0.0, 0.04, 0.09]) * b.dice.from(-1.0, 1.0);
        b.on(look::steel(), WHITE, |part| {
            let slat = [
                [-0.6, y - droop, END + 0.03],
                [0.6, y + droop, END + 0.03],
                [0.6, y + droop + 0.05, END + 0.065],
                [-0.6, y - droop + 0.05, END + 0.065],
            ];
            face(part, &slat, [0.0, -0.4, 1.0]);
            face(part, &slat, [0.0, 0.4, -1.0]);
            part.tube(&[(slat[3], 0.008), (slat[2], 0.008)], 4);
        });
    }
    b.on(look::steel(), WHITE, |part| {
        let west: Vec<Step> = hull
            .line
            .iter()
            .take_while(|step| step.at[1] > 4.8)
            .copied()
            .collect();
        let near: Vec<Step> = hull
            .line
            .iter()
            .rev()
            .take_while(|step| step.at[1] > 4.8)
            .copied()
            .collect();
        let section = [
            [0.03, 0.36],
            [0.09, 0.37],
            [0.11, 0.43],
            [0.09, 0.49],
            [0.03, 0.50],
        ];
        for line in [near, west] {
            band(part, &GROUND, &line, &section);
        }
    });
}

/// The dome of glass on the roof with its ribs of steel.
fn dome(b: &mut Build) {
    let [middle, wide, high, long] = DOME;
    let foot = 2.87;
    let point = |around: f32, up: f32| -> Point {
        let [sine, cosine] = sine_and_cosine(around);
        let [rise, flat] = sine_and_cosine(up * FRAC_PI_2);
        [
            wide * cosine * flat,
            foot + high * rise,
            middle + long * sine * flat,
        ]
    };
    let whole = !b.gone([0.0, 0.3, 1.0, 1.0]);
    if !b.is(State::Ruined) {
        let mut glass = part(look::glass(b.state));
        let rows: Vec<Vec<Point>> = places(0.0, 1.0, 6)
            .map(|up| {
                places(0.0, 2.0 * PI, 24)
                    .map(|around| point(around, up))
                    .collect()
            })
            .collect();
        glass.net(&rows, 0.2);
        let teeth: Vec<f32> = (0..17).map(|_| b.dice.from(0.35, 1.0)).collect();
        if !whole {
            let hole = if b.is(State::Broken) { 1.05 } else { 0.42 };
            let at = [b.dice.from(-0.1, 0.2), middle + b.dice.from(-0.5, 0.5)];
            glass = glass
                .cut(
                    |[x, _, z]| crate::tools::star([x - at[0], (z - at[1]) * 0.6], &teeth, hole),
                    0.0,
                )
                .0;
        }
        glass.backs(0, 0.005);
        laid(b, &glass, look::glass(b.state), WHITE);
    }
    let tint = if b.is(State::Ruined) {
        [150, 110, 90]
    } else {
        WHITE
    };
    b.on(look::steel(), tint, |part| {
        let ring: Vec<(Point, f32)> = places(0.0, 2.0 * PI, 24)
            .map(|around| (point(around, 0.0), 0.035))
            .collect();
        part.tube(&ring, 6);
        for n in 0..4 {
            let around = count(n) * PI / 4.0;
            let hoop: Vec<(Point, f32)> = places(-1.0, 1.0, 10)
                .map(|up| {
                    let side = if up < 0.0 { around + PI } else { around };
                    (point(side, 1.0 - up.abs()), 0.014)
                })
                .collect();
            part.tube(&hoop, 5);
        }
        part.lathe(
            [0.0, foot + high, middle],
            &turn(0.0, 0.0, 0.0),
            &[
                [0.09, -0.01],
                [0.08, 0.03],
                [0.03, 0.05],
                [0.014, 0.18],
                [0.0, 0.19],
            ],
            10,
        );
    });
}

/// The floor, the steps, the seats, racks for hats, lamps that are dead, and the place of the driver.
fn inside(b: &mut Build) {
    let hull = Hull::new(
        HALF,
        [-END, END],
        [[0.95, 0.82], [0.72, 0.62]],
        [-1.7, 3.7],
        0.6,
    );
    let mut floor = part(look::rubber());
    hull.sheet(&mut floor, &[[0.025, FLOOR], [0.4, FLOOR], [1.0, FLOOR]]);
    let (floor, _) = floor.cut(step_well, 0.05);
    laid(b, &floor, look::rubber(), [214, 196, 172]);
    b.on(look::enamel(b.state), [150, 146, 138], |part| {
        // Two steps and the walls of their well.
        for (n, high) in [0.34_f32, 0.645].into_iter().enumerate() {
            let east = 1.20 - count(n) * 0.28;
            crate_of(
                part,
                [0.36, high - 0.05, DOOR[0] + 0.01],
                [east, high, DOOR[1] - 0.01],
                0.012,
            );
        }
        crate_of(part, [0.34, FOOT, DOOR[0]], [0.36, FLOOR, DOOR[1]], 0.0);
        for z in [DOOR[0] - 0.02, DOOR[1]] {
            crate_of(part, [0.36, FOOT, z], [1.2, FLOOR - 0.01, z + 0.02], 0.0);
        }
    });
    b.on(look::steel(), WHITE, |part| {
        // Something to hold on to at the steps, and the rails of the racks.
        for z in [DOOR[0] + 0.05, DOOR[1] + 0.06] {
            part.tube(
                &[
                    [0.42, FLOOR, z],
                    [0.42, FLOOR + 0.95, z],
                    [0.95, FLOOR + 0.95, z],
                ]
                .map(|at| (at, 0.015)),
                6,
            );
        }
        for side in [-1.0_f32, 1.0] {
            for (x, y) in [(0.80, 2.36), (0.92, 2.34), (1.04, 2.34)] {
                part.tube(
                    &[([side * x, y, -3.4], 0.011), ([side * x, y, 4.2], 0.011)],
                    4,
                );
            }
            for n in 0..6 {
                let z = -3.3 + count(n) * 1.48;
                part.tube(
                    &[[side * 0.78, 2.38, z], [side * 1.12, 2.33, z]].map(|at| (at, 0.012)),
                    4,
                );
            }
        }
        // The bar behind the driver.
        part.tube(
            &[
                [-1.1, FLOOR + 0.9, -3.62],
                [-0.38, FLOOR + 0.9, -3.62],
                [-0.38, 2.6, -3.62],
            ]
            .map(|at| (at, 0.016)),
            6,
        );
    });
    for n in 0..9 {
        let z = -2.95 + count(n) * 0.83;
        for (row, x) in [-0.74_f32, 0.74].into_iter().enumerate() {
            // Those that one can sit on are things of their own.
            if row == 1 && matches!(n, 1 | 3) || b.gone([0.0, 0.03, 0.14, 0.2]) {
                continue;
            }
            let much = b.by([0.0, 0.02, 0.12, 0.2]);
            let lean = [0, 1, 2].map(|_| b.dice.from(-much, much));
            seat(b, [x, FLOOR, z], 0.86, lean, look::CORAL);
        }
    }
    for x in [-0.55_f32, 0.55] {
        seat(b, [x, FLOOR, 4.55], 1.06, [0.0; 3], look::CORAL);
    }
    driver(b, [-0.66, FLOOR, -4.05], look::DARK);
    b.on(look::enamel(b.state), look::BLUE, |part| {
        // The board before the driver, round as the nose is.
        part.block([0.0, FLOOR + 0.42, -END + 0.42], [0.72, 0.30, 0.16], 0.08);
        part.block([-0.62, FLOOR + 0.74, -END + 0.50], [0.36, 0.09, 0.13], 0.05);
    });
    b.on(look::enamel(State::Kept), look::CREAM, |part| {
        for (n, x) in [-0.82_f32, -0.62, -0.42].into_iter().enumerate() {
            let size = if n == 1 { 0.085 } else { 0.058 };
            part.lathe(
                [x, FLOOR + 0.76, -END + 0.63],
                &turn(1.25, 0.0, 0.0),
                &[[size, 0.0], [size, 0.012], [0.0, 0.012]],
                12,
            );
        }
    });
}

/// The two leaves of the door, folded back against each other at its front edge.
fn door(b: &mut Build) {
    if b.gone([0.0, 0.0, 0.3, 0.8]) {
        return;
    }
    let much = b.by([0.0, 0.05, 0.2, 0.4]);
    for (n, yaw) in [0.10_f32, -0.06].into_iter().enumerate() {
        let lean = b.dice.from(-much, much);
        let at = [HALF - 0.02, 0.40, DOOR[0] - 0.02 + count(n) * 0.07];
        b.put(at, [0.0, yaw + lean * 0.4, lean * 0.15], |b| {
            b.on(look::steel(), WHITE, |part| {
                for x in [0.0, 0.34] {
                    crate_of(part, [x, 0.0, 0.0], [x + 0.035, 1.86, 0.03], 0.008);
                }
                for y in [0.0, 0.62, 0.70, 1.825] {
                    crate_of(part, [0.035, y, 0.002], [0.34, y + 0.035, 0.028], 0.0);
                }
            });
            b.on(look::enamel(b.state), look::BLUE, |part| {
                crate_of(part, [0.03, 0.03, 0.010], [0.345, 0.63, 0.022], 0.0);
            });
            if !b.gone([0.0, 0.2, 0.8, 1.0]) {
                b.on(look::glass(b.state), WHITE, |part| {
                    crate_of(part, [0.03, 0.73, 0.013], [0.345, 1.83, 0.018], 0.0);
                });
            }
        });
    }
}

/// What one bumps into: walls with the gap of the door, steps, the floor, and seats on both sides of the way through.
fn solids() -> Vec<Solid> {
    let wall = 0.07;
    let [out, top, end] = [HALF, 2.94, END];
    vec![
        // The floor, but for the well of the steps.
        solid([-out, FLOOR - 0.12, -end + 0.3], [0.36, FLOOR, end - 0.1]),
        solid([0.36, FLOOR - 0.12, -end + 0.3], [out, FLOOR, DOOR[0]]),
        solid([0.36, FLOOR - 0.12, DOOR[1]], [out, FLOOR, end - 0.1]),
        solid([0.36, 0.0, DOOR[0]], [1.20, 0.34, DOOR[1]]),
        solid([0.36, 0.34, DOOR[0]], [0.92, 0.645, DOOR[1]]),
        solid([0.36, 0.645, DOOR[0]], [0.64, FLOOR, DOOR[1]]),
        // The walls, the nose, the back and the roof.
        solid([-out, 0.34, -end + 0.6], [wall - out, top - 0.3, end - 0.4]),
        solid([out - wall, 0.34, DOOR[1]], [out, top - 0.3, end - 0.4]),
        solid([-0.9, 0.34, -end], [0.9, 2.3, -end + 0.35]),
        solid([-1.1, 0.34, end - 0.35], [1.1, top - 0.3, end + 0.05]),
        solid([-0.95, 2.80, -end + 1.0], [0.95, top, 0.75]),
        solid([-0.95, 2.80, 3.45], [0.95, top, end - 0.5]),
        // The seats: what is between them and the wall nobody reaches.
        solid([wall - out, FLOOR, -3.2], [-0.31, 1.95, 4.0]),
        solid([0.31, FLOOR, -3.2], [out - wall, 1.40, -2.65]),
        solid([0.31, FLOOR, -1.6], [out - wall, 1.95, -0.95]),
        solid([0.31, FLOOR, 0.05], [out - wall, 1.95, 4.0]),
        solid([-1.1, FLOOR, 4.25], [1.1, 1.95, end - 0.3]),
        solid([-1.1, FLOOR, -end + 0.3], [-0.34, 1.6, -3.7]),
    ]
}

/// What is seen from the end of the road.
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
    let burnt = state == State::Ruined;
    let steel = if burnt { [150, 110, 90] } else { WHITE };
    rows(look::steel(), steel, &[[0.0, FOOT], [0.0, RIBS[1]]]);
    rows(
        look::enamel(state),
        look::BLUE,
        &[[0.0, RIBS[1]], [0.0, 1.56]],
    );
    rows(
        look::enamel(state),
        look::DARK,
        &[[0.01, 1.56], [0.07, 2.26]],
    );
    rows(
        look::enamel(state),
        look::CREAM,
        &[[0.07, 2.26], [0.2, 2.65], [1.0, 2.94]],
    );
    b.into_parts()
}
