// SPDX-License-Identifier: GPL-3.0-only

//! What time leaves on a wall: splashes of earth at its foot, rust and water that ran down from an edge, sand that the wind
//! heaps against it. The marks lie a little before the wall, so that they go over the joins of its panels.

use std::f32::consts::TAU;

use super::form::{
    Build, Flat, GROUND, Plane, Point, Step, UP, WHITE, cloud, count, fade, fill, lengths, places,
    plus, quad,
};
use crate::kit::{Material, Part, State, Surface, sine_and_cosine};

const fn layer(kind: Material, state: State) -> Surface {
    Surface::new(kind, state)
}

/// Sand that the wind left.
pub(super) const fn sand() -> Surface {
    Surface::new(Material::Sand, State::Worn)
}

/// A field along a line, `out` before it, between two heights. The picture of the marks is `from` to `to` metres down.
fn curtain(part: &mut Part, line: &[Step], out: f32, [top, foot]: Flat, [from, to]: Flat) {
    for pair in line.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        let at = |step: Step, y: f32| GROUND.point(plus_flat(step.at, step.out, out), y);
        let [left, right] = [a, b].map(|step| [step.out[0], 0.0, step.out[1]]);
        quad(
            part,
            [at(a, foot), at(b, foot), at(b, top), at(a, top)],
            [left, right, right, left],
            [[a.long, to], [b.long, to], [b.long, from], [a.long, from]],
        );
    }
}

fn plus_flat(a: Flat, b: Flat, times: f32) -> Flat {
    [a[0] + b[0] * times, a[1] + b[1] * times]
}

/// Splashes of earth at the foot of a wall, up to so high.
pub(super) fn splashes(b: &mut Build, line: &[Step], out: f32, high: f32) {
    let high = high * b.by([0.45, 0.8, 1.0, 1.0]);
    let shift = b.dice.from(0.0, 3.0);
    let line: Vec<Step> = line
        .iter()
        .map(|step| Step {
            long: step.long + shift,
            ..*step
        })
        .collect();
    b.on(layer(Material::FootDirt, State::Worn), WHITE, |part| {
        curtain(part, &line, out, [high, 0.0], [1.0 - high, 1.0]);
    });
}

/// Rust that ran down from an edge at this height, on some lengths of the line and more of them in a worse state.
pub(super) fn rust_below(b: &mut Build, line: &[Step], out: f32, y: f32, long: f32) {
    runs(
        b,
        layer(Material::RustRuns, State::Worn),
        line,
        [out, y, long],
        [0.06, 0.45, 0.8, 1.0],
    );
}

/// Dirty water that ran down from an edge at this height.
pub(super) fn water_below(b: &mut Build, line: &[Step], out: f32, y: f32, long: f32) {
    runs(
        b,
        layer(Material::WaterRuns, State::Worn),
        line,
        [out, y, long],
        [0.25, 0.6, 0.8, 0.9],
    );
}

fn runs(b: &mut Build, surface: Surface, line: &[Step], [out, y, long]: [f32; 3], here: [f32; 4]) {
    for some in lengths(line, 1) {
        if !b.gone(here) {
            continue;
        }
        let shift = b.dice.from(0.0, 2.0);
        let some = [0, 1].map(|n| Step {
            long: some[n].long + shift,
            ..some[n]
        });
        let long = long * b.dice.from(0.6, 1.0);
        b.on(surface, WHITE, |part| {
            curtain(part, &some, out, [y, y - long], [0.0, long]);
        });
    }
}

/// From a wall to where its sand ends.
const STEPS: f32 = 5.0;

/// Sand against a wall: so wide on the ground and so high at the wall, less and more along it.
pub(super) fn drift(b: &mut Build, line: &[Step], wide: f32, high: f32) {
    let part_of = b.by([0.0, 0.5, 1.0, 1.4]);
    if part_of == 0.0 {
        return;
    }
    let seed = 60 + u32::from(b.dice.chance(0.5));
    let place = |step: Step, n: usize| -> (Point, Point, f32) {
        let t = count(n) / STEPS;
        let much = part_of
            * (cloud([step.at[0], 0.0, step.at[1]], 1.4, seed) * 1.7 - 0.45).clamp(0.02, 1.0);
        let [far, y] = [
            wide * t * (0.4 + 0.6 * much.min(1.0)),
            high * much * (1.0 - t) * (1.0 - t),
        ];
        let at = GROUND.point(plus_flat(step.at, step.out, far), y + 0.006);
        let lean = 2.0 * high * much * (1.0 - t) / wide;
        // It ends in single grains.
        let solid = (much * 9.0).min(1.0) * (1.0 - t * t);
        (at, plus(UP, [step.out[0], 0.0, step.out[1]], lean), solid)
    };
    b.film(sand(), |part| {
        for pair in line.windows(2) {
            for n in 0..5 {
                let four =
                    [(0, n), (1, n), (1, n + 1), (0, n + 1)].map(|(side, n)| place(pair[side], n));
                let flat = four.map(|(at, _, _)| [at[0], at[2]]);
                quad(
                    part,
                    four.map(|(at, _, _)| at),
                    four.map(|(_, normal, _)| normal),
                    flat,
                );
                fade(part, four.map(|(_, _, solid)| solid));
            }
        }
    });
}

/// A place where the enamel came off down to the rust, with a run below it. It lies on a plane, `at` its middle.
fn chip(b: &mut Build, plane: &Plane, at: Flat, [wide, high]: Flat, foot: f32) {
    let points: Vec<Point> = places(0.0, TAU, 11)
        .take(11)
        .map(|angle| {
            let [sine, cosine] = sine_and_cosine(angle);
            let far = b.dice.from(0.55, 1.0);
            let y = (at[1] + sine * high * far).max(foot);
            plane.point([at[0] + cosine * wide * far, y], 0.0022)
        })
        .collect();
    let light = b.dice.from(0.6, 0.95);
    b.patch(super::look::rust(), super::panes::shade(light), |part| {
        fill(part, &points, plane.up);
    });
    let long = (at[1] - foot).min(high + b.dice.from(0.25, 0.9));
    if long < high + 0.05 {
        return;
    }
    let [left, right] = [at[0] - wide * 0.8, at[0] + wide * 0.8];
    let corners = [
        [left, at[1] - long],
        [right, at[1] - long],
        [right, at[1]],
        [left, at[1]],
    ];
    let shift = b.dice.from(0.0, 2.0);
    let places = [
        [left + shift, long],
        [right + shift, long],
        [right + shift, 0.0],
        [left + shift, 0.0],
    ];
    b.on(layer(Material::RustRuns, State::Worn), WHITE, |part| {
        quad(
            part,
            corners.map(|at| plane.point(at, 0.0032)),
            [plane.up; 4],
            places,
        );
    });
}

/// Rust on one sheet of a wall: it begins at the lower edge, in a corner or at a bolt of the upper edge, in few places and
/// large ones. Between them the enamel stays whole.
pub(super) fn chips(b: &mut Build, plane: &Plane, [left, right]: Flat, [low, high]: Flat) {
    let more = if low < 0.5 { 2.2 } else { 1.0 };
    let wide = right - left;
    for _ in 0..3 {
        if !b.gone([0.004, 0.06, 0.2, 0.42].map(|part| part * more)) {
            continue;
        }
        let size = b.dice.roll();
        let size = b.by([0.4, 0.75, 1.0, 1.4]) * (0.05 + 0.2 * size * size);
        let where_at = b.dice.roll();
        let along = b.dice.from(0.12, 0.88);
        let (at, field) = if where_at < 0.55 {
            ([left + wide * along, low], [size * 1.7, size * 0.6])
        } else if where_at < 0.8 {
            (
                [
                    if along < 0.5 { left } else { right },
                    low + (high - low) * along,
                ],
                [size * 0.6, size],
            )
        } else {
            (
                [
                    if along < 0.5 {
                        left + 0.08
                    } else {
                        right - 0.08
                    },
                    high - 0.05,
                ],
                [size * 0.5, size * 0.6],
            )
        };
        chip(
            b,
            plane,
            at,
            field,
            low.min(at[1]).min(if low < 0.5 { low } else { low - 0.5 }),
        );
    }
}

/// Rust on a sheet of a ceiling: where a bolt or a joint let the water through.
pub(super) fn chips_above(b: &mut Build, plane: &Plane, [left, right]: Flat, [low, high]: Flat) {
    if b.gone([0.0, 0.1, 0.3, 0.6]) {
        let x = if b.dice.chance(0.5) { left } else { right };
        let y = low + (high - low) * b.dice.roll();
        let size = b.dice.from(0.06, 0.3);
        chip(b, plane, [x, y], [size * 0.5, size], y - size);
    }
}

/// Dust and dirt that lies on the lower edge of a pane.
pub(super) fn dust(b: &mut Build, plane: &Plane, [left, right]: Flat, y: f32, high: f32) {
    let high = high * b.dice.from(0.6, 1.0);
    let shift = b.dice.from(0.0, 3.0);
    let corners = [[left, y], [right, y], [right, y + high], [left, y + high]];
    let places = [
        [left + shift, 1.0],
        [right + shift, 1.0],
        [right + shift, 0.45],
        [left + shift, 0.45],
    ];
    b.on(
        layer(Material::FootDirt, State::Worn),
        [226, 218, 206],
        |part| {
            quad(
                part,
                corners.map(|at| plane.point(at, 0.003)),
                [plane.up; 4],
                places,
            );
        },
    );
}
