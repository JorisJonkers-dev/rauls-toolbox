// SPDX-License-Identifier: GPL-3.0-only

//! The pictures of the two billboards, drawn by code: a soda before a sun that rises, and the store that sells saws. Also
//! words that somebody painted on a wall.

use super::boards::{HALF, HIGH, LOW};
use super::look;
use super::panes::shade;
use crate::form::{
    Build, Flat, Plane, Point, Tint, bar, between, boxed, count, fill, places, plus,
};
use crate::kit::{State, Surface, sine_and_cosine};
use crate::letters::{Stroke, curve, plate, ring, text};

/// Paint on paper: it fades, and no part of it is one flat colour.
pub(super) fn paper(state: State) -> Surface {
    look::enamel(state)
}

/// A flat shape of one colour before the board.
fn shape(b: &mut Build, plane: &Plane, points: &[Flat], up: f32, tint: Tint) {
    b.on(paper(b.state), tint, |part| {
        let corners: Vec<Point> = points.iter().map(|at| plane.point(*at, up)).collect();
        fill(part, &corners, plane.up);
    });
}

/// A band over the whole width, between two heights above the lower edge.
fn wide(b: &mut Build, plane: &Plane, [low, high]: Flat, up: f32, tint: Tint) {
    let [low, high] = [LOW + low, LOW + high];
    shape(
        b,
        plane,
        &[[-HALF, low], [HALF, low], [HALF, high], [-HALF, high]],
        up,
        tint,
    );
}

/// Words of paint with a shadow of another colour, slanted if `slant` is not 0. Their foot is at `at`.
fn words(
    b: &mut Build,
    plane: &Plane,
    at: Flat,
    (says, slant): (&str, f32),
    [high, thick]: Flat,
    tints: [Tint; 2],
) {
    let letters = text(says, high, 0.26);
    let away = 0.055 * high;
    for ([x, y], up, tint) in [
        ([away, -away], 0.013, tints[1]),
        ([0.0; 2], 0.016, tints[0]),
    ] {
        let from = plane.point([at[0] + x, at[1] + y], 0.0);
        let moved = Plane {
            from,
            on: plus(plane.on, plane.right, slant),
            ..*plane
        };
        b.on(paper(b.state), tint, |part| {
            for stroke in &letters.strokes {
                stroke.solid(part, &moved, &plate(thick, up, 0.001));
            }
        });
    }
}

/// The lines where one sheet of paper lies over the next.
fn seams(b: &mut Build, plane: &Plane) {
    let middle = f32::midpoint(LOW, HIGH);
    let upright = places(-HALF, HALF, 5)
        .skip(1)
        .take(4)
        .map(|x| [[x, LOW], [x, HIGH]]);
    for [from, to] in upright.chain([[[-HALF, middle], [HALF, middle]]]) {
        b.on(paper(b.state), [150, 144, 134], |part| {
            bar(
                part,
                &boxed(0.012, 0.004, 0.0),
                plane.point(from, 0.0155),
                plane.point(to, 0.0155),
                plane.up,
            );
        });
    }
}

/// The soda: a sun that rises over hills, its rays, a bottle, and the name in large letters.
pub(super) fn sunup(b: &mut Build, plane: &Plane) {
    let middle = [1.35, LOW + 0.95];
    let all = HIGH - LOW;
    // The sky gets lighter towards the hills.
    for n in 0..8 {
        let mix = |a: f32, c: f32| shade(between(a, c, count(n) / 7.0))[0];
        let tint = [mix(0.98, 0.8), mix(0.78, 0.36), mix(0.44, 0.24)];
        wide(
            b,
            plane,
            [n, n + 1].map(|n| all * count(n) / 8.0),
            0.002,
            tint,
        );
    }
    for turn in places(0.12, 3.0, 8) {
        let reach = |turn: f32, far: f32| {
            let [sine, cosine] = sine_and_cosine(turn);
            let side = if cosine > 0.0 {
                HALF - middle[0]
            } else {
                HALF + middle[0]
            };
            let far = far
                .min((HIGH - 0.02 - middle[1]) / sine.max(0.02))
                .min(side / cosine.abs().max(0.01));
            [middle[0] + cosine * far, middle[1] + sine * far]
        };
        let ray = [
            reach(turn - 0.07, 1.25),
            reach(turn + 0.07, 1.25),
            reach(turn + 0.1, 9.0),
            reach(turn - 0.1, 9.0),
        ];
        shape(b, plane, &ray, 0.0045, [255, 222, 140]);
    }
    for (r, up, tint) in [
        (1.1, 0.006, [255, 236, 176]),
        (0.98, 0.0075, [250, 178, 54]),
    ] {
        shape(b, plane, &ring(middle, [r, r], 40), up, tint);
    }
    // Hills, the nearer the darker.
    for (tint, up, tops) in [
        ([176, 78, 54], 0.009, [0.9, 1.05, 0.85, 1.2, 1.0, 0.8, 0.95]),
        (
            [112, 48, 44],
            0.0105,
            [0.55, 0.7, 0.75, 0.5, 0.42, 0.6, 0.72],
        ),
    ] {
        let tops: Vec<Flat> = places(-HALF, HALF, 6)
            .zip(tops)
            .map(|(x, y)| [x, LOW + y])
            .collect();
        let mut line = curve(&tops, 5);
        line.extend([[HALF, LOW], [-HALF, LOW]]);
        shape(b, plane, &line, up, tint);
    }
    bottle(b, plane, [2.62, LOW + 0.22], 2.7);
    words(
        b,
        plane,
        [-1.22, LOW + 1.4],
        ("SUNUP", 0.16),
        [1.2, 0.24],
        [[255, 246, 214], [96, 34, 34]],
    );
    // A line of paint below the name.
    let points = curve(
        &[[-3.35, LOW + 0.98], [-1.6, LOW + 1.12], [0.55, LOW + 1.06]],
        6,
    );
    let under = Stroke {
        points,
        closed: false,
        letter: 0,
    };
    b.on(paper(b.state), [255, 246, 214], |part| {
        under.solid(part, plane, &plate(0.09, 0.016, 0.001));
    });
    seams(b, plane);
}

/// A bottle with a waist, so high, with a cap, a label and a light stripe.
fn bottle(b: &mut Build, plane: &Plane, [x, y]: Flat, high: f32) {
    let side = curve(
        &[
            [0.13, 0.0],
            [0.145, 0.22],
            [0.118, 0.33],
            [0.14, 0.45],
            [0.14, 0.54],
            [0.06, 0.74],
            [0.05, 0.9],
            [0.058, 0.95],
        ],
        3,
    );
    let round = |part: f32| -> Vec<Flat> {
        let right = side
            .iter()
            .map(|at| [x + at[0] * part * high, y + at[1] * high]);
        let left = side
            .iter()
            .rev()
            .map(|at| [x - at[0] * part * high, y + at[1] * high]);
        right.chain(left).collect()
    };
    let field = |[left, right]: Flat, [low, top]: Flat| {
        [[left, low], [right, low], [right, top], [left, top]]
            .map(|at| [x + at[0] * high, y + at[1] * high])
    };
    shape(b, plane, &round(1.12), 0.012, [255, 240, 200]);
    shape(b, plane, &round(0.96), 0.0135, [150, 58, 34]);
    shape(
        b,
        plane,
        &field([-0.09, -0.066], [0.27, 0.54]),
        0.015,
        [238, 172, 112],
    );
    shape(
        b,
        plane,
        &field([-0.062, 0.062], [0.94, 0.985]),
        0.015,
        [236, 226, 206],
    );
    shape(
        b,
        plane,
        &field([-0.135, 0.135], [0.12, 0.25]),
        0.0165,
        [255, 238, 196],
    );
    let label = Plane {
        from: plane.point([0.0; 2], 0.005),
        ..*plane
    };
    words(
        b,
        &label,
        [x, y + 0.155 * high],
        ("SUNUP", 0.0),
        [0.06 * high, 0.03],
        [[168, 52, 38], [255, 238, 196]],
    );
}

/// The hardware store: a saw, and the name on a red band.
pub(super) fn orrin(b: &mut Build, plane: &Plane) {
    wide(b, plane, [0.0, HIGH - LOW], 0.002, [232, 214, 168]);
    wide(b, plane, [0.0, 0.34], 0.004, [44, 62, 88]);
    wide(b, plane, [0.34, 0.42], 0.004, [250, 240, 214]);
    wide(b, plane, [1.95, 3.12], 0.004, [158, 44, 36]);
    words(
        b,
        plane,
        [0.0, LOW + 2.17],
        ("ORRIN & SONS", 0.0),
        [0.72, 0.15],
        [[255, 244, 212], [84, 18, 18]],
    );
    words(
        b,
        plane,
        [1.35, LOW + 0.92],
        ("HARDWARE", 0.0),
        [0.6, 0.13],
        [[44, 62, 88], [214, 178, 110]],
    );
    // A hand saw that lies on its back: a blade that narrows, teeth below it, and a grip with a hole for the hand.
    let up = |points: &[Flat]| -> Vec<Flat> { points.iter().map(|[x, y]| [*x, y + LOW]).collect() };
    let mut blade: Vec<Flat> = vec![[-3.55, 1.52], [-2.0, 1.72], [-2.0, 0.86]];
    for n in 0..20 {
        let [x, y] = [-2.03 - 1.5 * count(n) / 20.0, 0.86 + 0.46 * count(n) / 20.0];
        blade.extend([[x, y], [x - 0.02, y + 0.07]]);
    }
    blade.push([-3.55, 1.36]);
    shape(b, plane, &up(&blade), 0.007, [170, 182, 186]);
    let grip = |points: &[Flat], closed: bool| Stroke {
        points: up(points),
        closed,
        letter: 0,
    };
    b.on(paper(b.state), [140, 74, 38], |part| {
        let hand = grip(
            &[
                [-1.94, 1.66],
                [-1.62, 1.72],
                [-1.3, 1.52],
                [-1.36, 1.1],
                [-1.26, 0.86],
                [-1.62, 0.84],
                [-1.94, 0.94],
            ],
            true,
        );
        hand.solid(part, plane, &plate(0.17, 0.012, 0.001));
    });
    for y in [1.2, 1.42] {
        shape(
            b,
            plane,
            &ring([-1.95, LOW + y], [0.035, 0.035], 8),
            0.0135,
            [240, 226, 180],
        );
    }
    seams(b, plane);
}
