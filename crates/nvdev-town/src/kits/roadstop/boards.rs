// SPDX-License-Identifier: GPL-3.0-only

//! Two billboards on timber frames beside the county road. Paper hangs off them, and what lay below it shows. Their
//! pictures are in `posters`.

use super::look;
use super::panes::shade;
use super::posters::{orrin, paper, sunup};
use super::tubes::sheet;
use crate::form::{
    Build, Flat, OUT, Plane, Point, UP, WHITE, angle, bar, boxed, cloud, count, crate_of, face,
    fill, grid, places, plus, solid,
};
use crate::kit::{Name, Part, Piece, State, Surface};

/// The field: 25 by 12 feet, with its lower edge 9 feet above the ground (that height is a choice).
pub(super) const HALF: f32 = 3.81;
pub(super) const LOW: f32 = 2.74;
pub(super) const HIGH: f32 = 6.4;

/// The frame: five timbers in the ground, girts, braces behind, a walk of planks on brackets, and slats below.
fn frame(b: &mut Build) {
    let old = look::timber(if b.state < State::Broken {
        State::Worn
    } else {
        State::Broken
    });
    for x in places(-HALF + 0.35, HALF - 0.35, 4) {
        let [lean, tall] = [b.dice.from(-0.03, 0.03), HIGH - b.dice.from(0.05, 0.3)];
        let light = b.dice.from(0.72, 1.0);
        let tall = if b.gone([0.0, 0.0, 0.0, 0.25]) {
            LOW + 1.0
        } else {
            tall
        };
        b.patch(old, shade(light), |part| {
            bar(
                part,
                &boxed(0.15, 0.15, 0.012),
                [x - lean, -0.2, 0.22],
                [x, tall, 0.22],
                OUT,
            );
            bar(
                part,
                &boxed(0.09, 0.14, 0.008),
                [x + 0.1, 0.05, 2.3],
                [x + 0.1, LOW + 1.5, 0.3],
                [1.0, 0.0, 0.0],
            );
            bar(
                part,
                &boxed(0.09, 0.09, 0.008),
                [x - 0.1, 0.4, 2.0],
                [x - 0.1, 0.7, 0.2],
                [1.0, 0.0, 0.0],
            );
            crate_of(part, [x - 0.12, -0.15, 2.2], [x + 0.22, 0.12, 2.45], 0.015);
        });
        // The bracket of the walk.
        b.on(look::rust(), WHITE, |part| {
            let iron = angle(0.05, 0.007);
            bar(
                part,
                &iron,
                [x, LOW - 0.12, 0.2],
                [x, LOW - 0.12, -0.62],
                UP,
            );
            bar(
                part,
                &iron,
                [x, LOW - 0.6, 0.14],
                [x, LOW - 0.14, -0.55],
                [1.0, 0.0, 0.0],
            );
        });
    }
    b.patch(old, [226, 220, 212], |part| {
        for y in [LOW + 0.1, LOW + 1.2, LOW + 2.35, HIGH - 0.12] {
            bar(
                part,
                &boxed(0.07, 0.14, 0.008),
                [-HALF, y, 0.1],
                [HALF, y, 0.1],
                OUT,
            );
        }
        for y in [0.7, 2.1] {
            bar(
                part,
                &boxed(0.09, 0.04, 0.004),
                [-HALF, y, 0.16],
                [HALF, y, 0.16],
                OUT,
            );
        }
    });
    planks(b, old);
}

/// Three rows of planks before the board, and slats that hide the feet of the timbers and are the first to go.
fn planks(b: &mut Build, old: Surface) {
    for n in 0..6 {
        let z = -0.2 - 0.17 * count(n / 2);
        let [from, to] = [n % 2, n % 2 + 1].map(|side| -HALF + HALF * count(side));
        if b.gone([0.0, 0.03, 0.2, 0.5]) {
            continue;
        }
        let [light, sag] = [
            b.dice.from(0.7, 1.0),
            b.by([0.0, 0.01, 0.06, 0.16]) * b.dice.roll(),
        ];
        let plank = boxed(0.155, 0.045, 0.005);
        b.patch(old, shade(light), |part| {
            bar(
                part,
                &plank,
                [from + 0.005, LOW - 0.07, z],
                [to - 0.005, LOW - 0.07 - sag, z],
                UP,
            );
        });
    }
    for x in places(-HALF + 0.1, HALF - 0.2, 33) {
        if b.gone([0.03, 0.14, 0.45, 0.75]) {
            continue;
        }
        let [short, light] = [b.dice.from(0.0, 0.12), b.dice.from(0.66, 0.96)];
        // Where one nail is out, it hangs.
        let far = b.by([0.03, 0.03, 0.05, 0.05])
            + if b.gone([0.02, 0.14, 0.25, 0.4]) {
                0.6
            } else {
                0.0
            };
        let slip = b.dice.from(-far, far);
        let slat = boxed(0.13, 0.02, 0.0);
        b.on(old, shade(light), |part| {
            bar(
                part,
                &slat,
                [x + slip, 0.35 + short + slip.abs() * 0.4, 0.125],
                [x, LOW - 0.25, 0.13],
                OUT,
            );
        });
    }
}

/// The board with its moulding, and four lamps on arms that no longer burn.
fn field(b: &mut Build) {
    b.patch(look::zinc(State::Broken), [196, 188, 178], |part| {
        let sides = [[2.0 * HALF, 0.0, 0.0], [0.0, HIGH - LOW, 0.0]];
        grid(part, [-HALF, LOW, 0.02], sides, [8, 4], OUT);
        grid(part, [-HALF, LOW, 0.05], sides, [4, 2], [0.0, 0.0, 1.0]);
    });
    b.patch(look::green(b.state), WHITE, |part| {
        let wood = boxed(0.16, 0.07, 0.018);
        for y in [LOW - 0.04, HIGH + 0.04] {
            bar(
                part,
                &wood,
                [-HALF - 0.12, y, 0.0],
                [HALF + 0.12, y, 0.0],
                OUT,
            );
        }
        for x in [-HALF - 0.04, HALF + 0.04] {
            bar(part, &wood, [x, LOW - 0.1, 0.0], [x, HIGH + 0.1, 0.0], OUT);
        }
    });
    for x in places(-HALF + 0.95, HALF - 0.95, 3) {
        if b.gone([0.0, 0.1, 0.5, 0.8]) {
            continue;
        }
        let droop = b.by([0.0, 0.03, 0.2, 0.5]) * b.dice.roll();
        b.on(look::zinc(b.state), [170, 176, 166], |part| {
            let arm = [
                [0.06, 0.05],
                [0.42, -0.1],
                [0.52, -0.5],
                [0.46 - droop, -1.05],
                [0.38 - droop, -1.2],
            ];
            part.tube(&arm.map(|[y, z]| ([x, HIGH + y, z], 0.017)), 6);
            let head = [[0.4, -1.18, 0.04], [0.35, -1.15, 0.06], [0.27, -1.1, 0.17]];
            part.tube(&head.map(|[y, z, r]| ([x, HIGH + y - droop, z], r)), 12);
        });
    }
}

/// The paper that came off: what is below shows in ragged fields, and a strip hangs down from the edge of each.
fn torn(b: &mut Build, plane: &Plane) {
    for _ in 0..b.by([0, 5, 14, 26]) {
        let [x, y] = [b.dice.from(-3.4, 3.4), b.dice.from(LOW + 0.5, HIGH - 0.2)];
        let [wide, high] = [b.dice.from(0.1, 0.55), b.dice.from(0.16, 0.75)];
        let foot = (y - high).max(LOW + 0.03);
        let mut edge: Vec<Flat> = Vec::new();
        for n in 0..=5 {
            edge.push([
                x + wide * (0.2 * count(n) - 0.5),
                (y + b.dice.from(-0.05, 0.05)).min(HIGH - 0.03),
            ]);
        }
        for n in (0..=5).rev() {
            edge.push([
                x + wide * (0.16 * count(n) - 0.36),
                foot + b.dice.from(0.0, 0.12),
            ]);
        }
        let boards = b.dice.chance(0.6);
        let (surface, tint) = if boards {
            (look::timber(State::Worn), [150, 138, 122])
        } else {
            (paper(b.state), [186, 176, 152])
        };
        b.patch(surface, tint, |part| {
            let edge: Vec<Point> = edge.iter().map(|at| plane.point(*at, 0.019)).collect();
            fill(part, &edge, plane.up);
        });
        // The strip still hangs by its foot and curls.
        let rows = [(0.0, 0.021), (0.25, 0.07), (0.6, 0.11), (1.0, 0.08)]
            .map(|(part, up)| (foot + 0.06 - high * 0.6 * part, up));
        let [left, right] = [x - wide * 0.34, x + wide * 0.3];
        for pair in rows.windows(2) {
            let [(top, out), (low, further)] = [pair[0], pair[1]];
            let corners = [
                ([left, low], further),
                ([right, low], further),
                ([right, top], out),
                ([left, top], out),
            ];
            let corners = corners.map(|(at, up)| plane.point(at, up));
            b.on(paper(b.state), [214, 204, 180], |part| {
                face(part, &corners, plane.up);
                face(part, &corners, plus([0.0; 3], plane.up, -1.0));
            });
        }
    }
}

/// A billboard with one of the two pictures.
fn billboard(state: State, name: &str, picture: fn(&mut Build, &Plane)) -> Piece {
    let mut b = Build::new(name, state);
    let lean = b.by([0.0, 0.012, 0.03, 0.07]);
    let plane = sheet([0.0, 0.0, 0.018], false);
    b.put([0.0; 3], [-lean, 0.0, lean * 0.5], |b| {
        frame(b);
        field(b);
        picture(b, &plane);
        torn(b, &plane);
    });
    b.weather(|at, faces| {
        // The sun has bleached it, and water ran down.
        let light = 1.0 - 0.24 * cloud([at[0] * 3.0, at[1] * 0.35, at[2]], 0.5, 11);
        let below = if faces[1] < -0.5 { 0.72 } else { 1.0 };
        [1.0, 0.985, 0.96].map(|part| light * below * part)
    });
    b.dirt_of_the_open();
    let mut far = Build::new("far", State::Kept);
    let field = [[-HALF, LOW], [HALF, LOW], [HALF, HIGH], [-HALF, HIGH]];
    far.on(paper(state), [214, 140, 92], |part| {
        face(part, &field.map(|at| plane.point(at, 0.0)), OUT);
    });
    far.on(look::timber(State::Worn), WHITE, far_frame);
    b.into_piece(Piece {
        far: far.into_parts(),
        solid: vec![
            solid([-HALF, LOW, -0.03], [HALF, HIGH, 0.3]),
            solid([-HALF, 0.0, 0.1], [HALF, LOW, 0.3]),
        ],
        ..Piece::new(Name::new("roadstop", name, state))
    })
}

fn far_frame(part: &mut Part) {
    grid(
        part,
        [-HALF, LOW, 0.05],
        [[2.0 * HALF, 0.0, 0.0], [0.0, HIGH - LOW, 0.0]],
        [1, 1],
        [0.0, 0.0, 1.0],
    );
    for x in places(-HALF + 0.35, HALF - 0.35, 4) {
        crate_of(part, [x - 0.07, 0.0, 0.14], [x + 0.07, LOW, 0.3], 0.0);
    }
}

/// The two billboards, in this state.
pub(super) fn pieces(state: State) -> Vec<Piece> {
    vec![
        billboard(state, "billboard_sunup", sunup),
        billboard(state, "billboard_orrin", orrin),
    ]
}
