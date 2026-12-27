// SPDX-License-Identifier: GPL-3.0-only

//! The shelter at the county road, where the bus to the city stopped: ribbed steel and glass on a slab, a round roof edge as
//! the diner has it, and a bench inside. Its front is open, and its middle is at X 0.

use super::dirt::{drift, rust_below, splashes};
use super::look;
use super::panes::{pane, rail, shade};
use super::tubes::sheet;
use crate::form::{
    Build, Flat, GROUND, OUT, Plane, Step, UP, WHITE, band, bar, bend, boxed, crate_of, fill,
    joined, places, ribs, solid,
};
use crate::kit::{MODULE, Name, Piece, State};
use crate::letters::on_a_wall;

const HALF: f32 = 1.5 * MODULE;
const DEEP: f32 = 1.4;
const HEAD: f32 = 2.2;
const EDGE: f32 = 2.42;

/// The line outside along the west side, the back and the east side, with round corners behind.
fn around() -> Vec<Step> {
    let to = |at: Flat, out: Flat| Step { at, out, long: 0.0 };
    let r = 0.35;
    let side = |x: f32, out: f32, [from, to_z]: Flat| {
        places(from, to_z, 2)
            .map(move |z| to([x, z], [out, 0.0]))
            .collect::<Vec<_>>()
    };
    let quarter = std::f32::consts::FRAC_PI_2;
    let back = places(r - HALF, HALF - r, 4)
        .skip(1)
        .map(|x| to([x, DEEP], [0.0, 1.0]))
        .collect();
    joined(&[
        side(-HALF, -1.0, [0.0, DEEP - r]),
        bend([r - HALF, DEEP - r], r, [2.0 * quarter, quarter], 5).split_off(1),
        back,
        bend([HALF - r, DEEP - r], r, [quarter, 0.0], 5).split_off(1),
        side(HALF, 1.0, [DEEP - r, 0.0]).split_off(1),
    ])
}

/// The line round the whole roof, a hand and a half outside the walls.
fn roof_line() -> Vec<Step> {
    let r = 0.5;
    let [x, front, back] = [HALF + 0.25 - r, r - 0.55, DEEP + 0.2 - r];
    let quarter = std::f32::consts::FRAC_PI_2;
    let corners = [
        ([-x, front], 2.0),
        ([x, front], 3.0),
        ([x, back], 0.0),
        ([-x, back], 1.0),
    ];
    let mut all: Vec<Vec<Step>> = corners
        .map(|(at, turn)| bend(at, r, [quarter * turn, quarter * (turn + 1.0)], 5))
        .to_vec();
    let first = all[0][0];
    all.push(vec![first]);
    joined(&all)
}

/// The shelter, in this state.
pub(super) fn shelter(state: State) -> Piece {
    let name = "shelter";
    let mut b = Build::new(name, state);
    let line = around();
    b.on(look::concrete(state), WHITE, |part| {
        crate_of(
            part,
            [-HALF - 0.2, -0.08, -0.45],
            [HALF + 0.2, 0.1, DEEP + 0.15],
            0.025,
        );
    });
    walls(&mut b, &line);
    windows(&mut b);
    roof(&mut b);
    bench(&mut b);
    b.put([0.0, 0.1, 0.0], [0.0; 3], |b| {
        splashes(b, &line, 0.022, 0.6);
        rust_below(b, &line, 0.024, 0.95, 0.5);
    });
    let slab: Vec<Step> = line
        .iter()
        .map(|step| Step {
            at: [
                step.at[0] + step.out[0] * 0.16,
                step.at[1] + step.out[1] * 0.12,
            ],
            ..*step
        })
        .collect();
    drift(&mut b, &slab, 0.7, 0.16);
    b.dirt_of_the_open();
    let mut far = Build::new("far", state);
    far.on(look::steel(state), WHITE, |part| {
        crate_of(part, [-HALF, 0.0, DEEP - 0.08], [HALF, HEAD, DEEP], 0.0);
        for x in [-HALF, HALF - 0.06] {
            crate_of(part, [x, 0.0, 0.0], [x + 0.06, HEAD, DEEP], 0.0);
        }
    });
    far.on(look::teal(state), WHITE, |part| {
        crate_of(
            part,
            [-HALF - 0.25, HEAD, -0.55],
            [HALF + 0.25, EDGE + 0.06, DEEP + 0.2],
            0.0,
        );
    });
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: vec![
            solid([-HALF, 0.0, DEEP - 0.08], [HALF, HEAD, DEEP]),
            solid([-HALF, 0.0, 0.0], [0.06 - HALF, HEAD, DEEP]),
            solid([HALF - 0.06, 0.0, 0.0], [HALF, HEAD, DEEP]),
            solid([-HALF - 0.25, HEAD, -0.55], [HALF + 0.25, EDGE, DEEP + 0.2]),
            solid([-1.35, 0.1, DEEP - 0.62], [1.35, 0.52, DEEP - 0.1]),
        ],
        ..Piece::new(Name::new("roadstop", name, state))
    })
}

/// The lower half: ribbed sheets outside and flat ones inside, with a rail on top.
fn walls(b: &mut Build, line: &[Step]) {
    for some in crate::form::lengths(line, 3) {
        if b.gone([0.0, 0.04, 0.25, 0.55]) {
            continue;
        }
        let light = b.dice.from(0.88, 1.0);
        b.patch(look::steel(b.state), shade(light), |part| {
            band(part, &GROUND, some, &ribs([0.14, 1.0], 13, 0.014, 0.0));
            band(part, &GROUND, some, &[[-0.05, 1.0], [-0.05, 0.12]]);
        });
    }
    b.on(look::teal(b.state), WHITE, |part| {
        band(
            part,
            &GROUND,
            line,
            &[
                [-0.06, 1.0],
                [0.018, 1.0],
                [0.024, 1.02],
                [0.018, 1.045],
                [-0.06, 1.045],
            ],
        );
        band(
            part,
            &GROUND,
            line,
            &[[-0.06, 0.1], [0.012, 0.1], [0.016, 0.14], [-0.06, 0.15]],
        );
        for x in [-HALF + 0.035, HALF - 0.035] {
            crate_of(
                part,
                [x - 0.035, 0.1, -0.035],
                [x + 0.035, HEAD, 0.035],
                0.012,
            );
        }
    });
}

/// Panes above the rail, in frames.
fn windows(b: &mut Build) {
    let back = Plane {
        from: [0.0, 0.0, DEEP - 0.03],
        right: [-1.0, 0.0, 0.0],
        on: UP,
        up: [0.0, 0.0, 1.0],
    };
    let west = Plane {
        from: [0.03 - HALF, 0.0, 0.0],
        right: [0.0, 0.0, 1.0],
        on: UP,
        up: [-1.0, 0.0, 0.0],
    };
    let east = Plane {
        from: [HALF - 0.03, 0.0, 0.0],
        right: [0.0, 0.0, -1.0],
        on: UP,
        up: [1.0, 0.0, 0.0],
    };
    let r = 0.33;
    for (plane, ends) in [
        (back, [r - HALF, -0.5, 0.5, HALF - r].as_slice()),
        (west, &[0.04, DEEP - r]),
        (east, &[r - DEEP, -0.04]),
    ] {
        for x in ends {
            rail(b, &plane, [*x, 1.04], [*x, HEAD], [0.045, 0.05]);
        }
        for y in [1.065, HEAD - 0.02] {
            rail(
                b,
                &plane,
                [ends[0], y],
                [ends[ends.len() - 1], y],
                [0.045, 0.05],
            );
        }
        for pair in ends.windows(2) {
            pane(
                b,
                &plane,
                [pair[0] + 0.022, 1.09],
                [pair[1] - 0.022, HEAD - 0.04],
            );
        }
    }
}

/// The roof: a round edge of steel in the colour of the diner with the name of the road on it, and boards below.
fn roof(b: &mut Build) {
    let sag = b.by([0.0, 0.01, 0.06, 0.16]);
    b.put([0.0, 0.0, 0.0], [0.0, 0.0, sag * 0.5], |b| {
        let line = roof_line();
        b.patch(look::teal(b.state), WHITE, |part| {
            band(
                part,
                &GROUND,
                &line,
                &[
                    [-0.12, HEAD],
                    [-0.03, HEAD],
                    [0.0, HEAD + 0.03],
                    [0.0, EDGE - 0.03],
                    [-0.03, EDGE],
                    [-0.12, EDGE],
                ],
            );
        });
        b.on(look::steel(b.state), WHITE, |part| {
            for y in [HEAD + 0.03, EDGE - 0.045] {
                band(
                    part,
                    &GROUND,
                    &line,
                    &[
                        [0.0, y],
                        [0.012, y + 0.004],
                        [0.012, y + 0.012],
                        [0.0, y + 0.016],
                    ],
                );
            }
        });
        let edge = |far: f32, y: f32| {
            line.iter()
                .skip(1)
                .map(|step| {
                    [
                        step.at[0] - step.out[0] * far,
                        y,
                        step.at[1] - step.out[1] * far,
                    ]
                })
                .collect::<Vec<_>>()
        };
        b.on(look::tar(State::Worn), WHITE, |part| {
            fill(part, &edge(0.1, EDGE - 0.02), UP);
        });
        b.patch(look::enamel(b.state), WHITE, |part| {
            fill(part, &edge(0.1, HEAD + 0.005), [0.0, -1.0, 0.0]);
        });
        rust_below(b, &line, 0.016, EDGE - 0.02, 0.2);
        let front = sheet([0.0, HEAD + 0.065, -0.551], false);
        on_a_wall(
            b,
            &front,
            look::enamel(b.state),
            "COUNTY ROAD 7",
            [0.1, 0.021],
            WHITE,
        );
    });
}

/// A bench of slats on two irons. A worse one has lost slats.
fn bench(b: &mut Build) {
    b.on(look::rust(), [150, 146, 140], |part| {
        for x in [-1.05, 0.0, 1.05] {
            part.tube(
                &[
                    [x, 0.1, DEEP - 0.55],
                    [x, 0.5, DEEP - 0.55],
                    [x, 0.5, DEEP - 0.18],
                    [x, 0.1, DEEP - 0.14],
                ]
                .map(|at| (at, 0.02)),
                6,
            );
            part.tube(
                &[[x, 0.5, DEEP - 0.18], [x, 0.94, DEEP - 0.1]].map(|at| (at, 0.018)),
                6,
            );
        }
    });
    let slats: [[f32; 3]; 6] = [
        [0.535, 0.55, 0.0],
        [0.535, 0.43, 0.0],
        [0.535, 0.31, 0.0],
        [0.535, 0.2, 0.0],
        [0.7, 0.17, 1.0],
        [0.85, 0.14, 1.0],
    ];
    for [y, z, stands] in slats {
        if b.gone([0.0, 0.06, 0.3, 0.6]) {
            continue;
        }
        let light = b.dice.from(0.74, 1.0);
        let [tilt, slip] = [
            b.by([0.0, 0.004, 0.03, 0.12]) * b.dice.from(-1.0, 1.0),
            b.dice.from(-0.02, 0.02),
        ];
        let up = if stands > 0.0 { OUT } else { UP };
        b.patch(look::timber(State::Worn), shade(light), |part| {
            bar(
                part,
                &boxed(0.1, 0.03, 0.006),
                [slip - 1.35, y, DEEP - z],
                [slip + 1.35, y + tilt, DEEP - z],
                up,
            );
        });
    }
}
