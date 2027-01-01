// SPDX-License-Identifier: GPL-3.0-only

//! What people screwed to their houses: shutters, awnings, a cooler, an antenna, a box for letters, a planter, pipes.

use super::openings::WINDOW;
use super::timber::{Board, Dice, End, Heap, LAP, Point, facing, mix, plus, unit};
use super::{Paint, bare_wood, brass, rust, seldom, zinc};
use crate::kit::{Material, State, Surface, sine_and_cosine};

const FRONT: Point = [0.0, 0.0, -1.0];
const UP: Point = [0.0, 1.0, 0.0];

/// A pair of shutters beside a window of [`WINDOW`]. One of a worn pair hangs from its last screw.
pub(super) fn shutters(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State) {
    let [low, high] = [WINDOW.y[0] - 0.03, WINDOW.y[1] + 0.03];
    let wide = 0.34;
    for (number, middle) in [WINDOW.x[0] - 0.30, WINDOW.x[1] + 0.30]
        .into_iter()
        .enumerate()
    {
        if state >= State::Broken && dice.hits(0.4) {
            continue;
        }
        let door = heap.on(paint.door(state));
        let from = door.at.len();
        let [left, right] = [-wide / 2.0, wide / 2.0];
        let [foot, head] = [low - high, 0.0];
        for x in [left + 0.024, right - 0.024] {
            Board::new([x, foot, 0.0], [x, head, 0.0], FRONT, 0.048, 0.026)
                .ends([End::Sawn; 2])
                .add(door, dice);
        }
        for y in [foot + 0.035, f32::midpoint(foot, head), head - 0.035] {
            Board::new(
                [left + 0.048, y, 0.0],
                [right - 0.048, y, 0.0],
                FRONT,
                0.070,
                0.026,
            )
            .ends([End::Hidden; 2])
            .add(door, dice);
        }
        let mut y = foot + 0.085;
        while y < head - 0.08 {
            let near = (y - f32::midpoint(foot, head)).abs() < 0.05;
            let lost = !near && state >= State::Worn && dice.hits(0.05);
            if !near && !lost {
                Board::new(
                    [left + 0.046, y, -0.006],
                    [right - 0.046, y, -0.006],
                    unit([0.0, 0.6, -0.8]),
                    0.044,
                    0.006,
                )
                .ends([End::Hidden; 2])
                .light(dice.of(0.8, 0.98))
                .add(door, dice);
            }
            y += 0.036;
        }
        // It hangs from its upper outer corner.
        let falls = state >= State::Worn && number == 1 && dice.hits(0.6);
        let angle = if falls {
            dice.of(0.07, 0.20)
        } else {
            dice.off(0.006)
        };
        let turn = crate::write::Turn::new([0.0, 0.0, angle]);
        door.turn_from(from, [middle, high, -0.017], &turn);
    }
}

/// An awning of steel slats over a window, in two colours, on two arms.
pub(super) fn awning(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State) {
    let [left, right] = [WINDOW.x[0] - 0.20, WINDOW.x[1] + 0.20];
    let [top, out, fall] = [WINDOW.y[1] + 0.22, 0.62, 0.40];
    let count = 11_u8;
    let each = (right - left) / f32::from(count);
    let away = unit([0.0, out, -fall]);
    for n in 0..count {
        if state >= State::Broken && dice.hits(0.18) {
            continue;
        }
        let colour = if n % 2 == 0 { paint.trim } else { paint.door };
        let part = heap.on(Surface::new(Material::PaintedMetal, seldom(state)).colour(colour));
        let [a, b] = [n, n + 1].map(|n| left + each * f32::from(n));
        let bent = if state >= State::Worn {
            dice.of(0.0, 0.012)
        } else {
            0.0
        };
        let lift = if n % 2 == 0 { 0.008 } else { 0.0 };
        let at = |x: f32, along: f32, out_by: f32| {
            plus(
                [x, top - fall * along, -0.02 - out * along],
                away,
                out_by + lift,
            )
        };
        let four = [
            at(b, 1.0, bent),
            at(a, 1.0, bent),
            at(a, 0.0, 0.0),
            at(b, 0.0, 0.0),
        ];
        facing(part, four, away, dice.of(0.9, 1.0));
        facing(
            part,
            four.map(|at| plus(at, away, -0.002)),
            away.map(|n| -n),
            0.5,
        );
        // The lip in front hangs down in a tooth.
        let [p, q] = [four[1], four[0]];
        let tooth = [plus(p, UP, -0.085), plus(q, UP, -0.085)];
        facing(part, [q, p, tooth[0], tooth[1]], FRONT, 0.95);
        facing(
            part,
            [q, p, tooth[0], tooth[1]].map(|at| plus(at, FRONT, -0.002)),
            [0.0, 0.0, 1.0],
            0.5,
        );
    }
    let iron = heap.on(rust(state));
    for x in [left + 0.02, right - 0.02] {
        let foot = [x, top - fall - 0.42, -0.02];
        let tip = [x, top - fall - 0.01, -out];
        iron.tube(&[(foot, 0.008), (tip, 0.008)], 6);
        iron.tube(&[([x, top - fall - 0.012, -0.02], 0.007), (tip, 0.007)], 6);
    }
}

/// A cooler for the desert in a window: a box of steel with slots, on two brackets. Rust runs from its lower edge.
pub(super) fn cooler(heap: &mut Heap, dice: &mut Dice, state: State) {
    let middle = f32::midpoint(WINDOW.x[0], WINDOW.x[1]);
    let low = WINDOW.y[0] + 0.03;
    let steel =
        heap.on(Surface::new(Material::PaintedMetal, seldom(state)).colour([172, 166, 148]));
    let [half, tall, deep] = [0.36, 0.60, 0.50];
    let z = -0.06 - deep;
    let from = steel.at.len();
    // Corner posts, a top, a pan, and slats on three sides.
    for x in [-half + 0.02, half - 0.02] {
        for z in [z + 0.02, -0.08] {
            steel.block(
                [middle + x, low + tall / 2.0, z],
                [0.02, tall / 2.0, 0.02],
                0.004,
            );
        }
    }
    steel.block(
        [middle, low + tall + 0.012, z + deep / 2.0],
        [half + 0.012, 0.014, deep / 2.0 + 0.012],
        0.006,
    );
    steel.block(
        [middle, low + 0.045, z + deep / 2.0],
        [half + 0.004, 0.045, deep / 2.0 + 0.004],
        0.008,
    );
    let mut y = low + 0.115;
    while y < low + tall - 0.02 {
        let dent = if dice.hits(0.12) {
            dice.off(0.012)
        } else {
            0.0
        };
        let looks = unit([0.0, 0.7, -0.7]);
        let at = |x: f32, up: f32, out: f32| [middle + x, y + up + dent, z + 0.012 - out];
        facing(
            steel,
            [
                at(half - 0.04, -0.022, 0.012),
                at(-half + 0.04, -0.022, 0.012),
                at(-half + 0.04, 0.010, -0.010),
                at(half - 0.04, 0.010, -0.010),
            ],
            looks,
            0.9,
        );
        for side in [-1.0_f32, 1.0] {
            let at = |along: f32, up: f32, out: f32| {
                [middle + side * (half - 0.012 + out), y + up, z + along]
            };
            facing(
                steel,
                [
                    at(0.04, -0.022, 0.012),
                    at(deep - 0.04, -0.022, 0.012),
                    at(deep - 0.04, 0.010, -0.010),
                    at(0.04, 0.010, -0.010),
                ],
                unit([side, 0.8, 0.0]),
                0.9,
            );
        }
        y += 0.042;
    }
    let turn = crate::write::Turn::new([0.0, 0.0, dice.off(0.02)]);
    let shift = [0.0, 0.0, 0.0];
    let moved = turn.of([middle, low, 0.0]);
    steel.turn_from(
        from,
        [middle - moved[0] + shift[0], low - moved[1], 0.0],
        &turn,
    );
    let dark = heap.on(bare_wood(State::Worn));
    let back = z + 0.045;
    facing(
        dark,
        [
            [middle - half + 0.03, low + 0.08, back],
            [middle + half - 0.03, low + 0.08, back],
            [middle + half - 0.03, low + tall, back],
            [middle - half + 0.03, low + tall, back],
        ],
        FRONT,
        0.10,
    );
    for side in [-1.0_f32, 1.0] {
        let x = middle + side * (half - 0.045);
        facing(
            dark,
            [
                [x, low + 0.08, back],
                [x, low + 0.08, -0.08],
                [x, low + tall, -0.08],
                [x, low + tall, back],
            ],
            [side, 0.0, 0.0],
            0.10,
        );
    }
    let iron = heap.on(rust(state));
    for x in [middle - 0.28, middle + 0.28] {
        iron.tube(
            &[
                ([x, low - 0.40, -0.025], 0.010),
                ([x, low - 0.015, z + 0.10], 0.010),
            ],
            6,
        );
        iron.tube(
            &[
                ([x, low - 0.010, -0.025], 0.010),
                ([x, low - 0.010, z + 0.06], 0.010),
            ],
            6,
        );
    }
    super::walls::streaks(
        heap,
        Material::RustRuns,
        [middle - 0.36, middle + 0.36],
        [0.02, low - 0.02],
        0.0168,
        1.0,
    );
}

/// An antenna for the television on a mast with three wires, bent by the wind.
pub(super) fn antenna(heap: &mut Heap, dice: &mut Dice, state: State) {
    let steel = heap.on(Surface::new(Material::Steel, seldom(state)).colour([134, 132, 126]));
    let high = 2.3;
    let lean = [dice.off(0.10), dice.off(0.06)];
    let at = |y: f32| [lean[0] * y / high, y, lean[1] * y / high];
    steel.tube(
        &[(at(-0.25), 0.017), (at(1.2), 0.017), (at(high), 0.015)],
        8,
    );
    let turn = dice.off(0.4);
    let [sine, cosine] = sine_and_cosine(turn);
    let boom = |s: f32| {
        let [x, y, z] = at(high - 0.12);
        [x + s * sine, y - s * 0.03, z + s * cosine]
    };
    steel.tube(&[(boom(-0.75), 0.010), (boom(0.85), 0.010)], 6);
    for (number, s) in [-0.72_f32, -0.42, -0.15, 0.12, 0.40, 0.65, 0.82]
        .into_iter()
        .enumerate()
    {
        let half = mix(0.72, 0.30, (s + 0.72) / 1.54);
        let mut ends = [half, half];
        if dice.hits(0.30) {
            ends[number % 2] = dice.of(0.05, 0.2);
        }
        let droop = dice.off(0.10);
        let middle = boom(s);
        let tip = |side: f32, long: f32, down: f32| {
            [
                middle[0] + side * long * cosine,
                middle[1] - down * long,
                middle[2] - side * long * sine,
            ]
        };
        steel.tube(
            &[
                (tip(-1.0, ends[0], droop), 0.0065),
                (middle, 0.0065),
                (tip(1.0, ends[1], dice.off(0.05)), 0.0065),
            ],
            5,
        );
    }
    let wire = heap.on(rust(state));
    for (x, z) in [(1.1_f32, 0.3_f32), (-0.9, 0.8), (-0.2, -1.1)] {
        // The roof falls away on both sides of the ridge.
        let foot = [x, -0.10 - 0.5 * x.abs(), z];
        wire.tube(&[(at(1.75), 0.0030), (foot, 0.0030)], 4);
    }
}

/// The pipe of a drain through the roof, with its collar of lead.
pub(super) fn vent(heap: &mut Heap, dice: &mut Dice, state: State) {
    let iron = heap.on(zinc(state));
    let lean = dice.off(0.02);
    let at = |y: f32, radius: f32| ([lean * y, y, 0.0], radius);
    iron.tube(
        &[
            at(-0.2, 0.045),
            at(0.46, 0.045),
            at(0.46, 0.038),
            at(0.2, 0.038),
        ],
        12,
    );
    iron.tube(&[at(-0.10, 0.13), at(0.02, 0.085), at(0.09, 0.052)], 12);
}

/// A box for letters beside a door, with the flag of the postman down, and the number of the house below it.
pub(super) fn letters(heap: &mut Heap, dice: &mut Dice, state: State) {
    let steel = heap.on(Surface::new(Material::PaintedMetal, seldom(state)).colour([84, 92, 96]));
    let from = steel.at.len();
    steel.block([0.0, 1.30, -0.058], [0.155, 0.085, 0.045], 0.008);
    // Its lid leans over the front.
    let lid = [
        [-0.165, 1.392, -0.012],
        [0.165, 1.392, -0.012],
        [0.165, 1.372, -0.118],
        [-0.165, 1.372, -0.118],
    ];
    facing(steel, lid, unit([0.0, 1.0, -0.2]), 1.0);
    let lip = [
        lid[3],
        lid[2],
        plus(lid[2], UP, -0.045),
        plus(lid[3], UP, -0.045),
    ];
    facing(steel, lip, FRONT, 0.95);
    for side in [-1.0_f32, 1.0] {
        steel.tube(
            &[
                ([side * 0.10, 1.215, -0.05], 0.004),
                ([side * 0.10, 1.16, -0.06], 0.004),
                ([side * 0.10, 1.165, -0.10], 0.004),
            ],
            5,
        );
    }
    let turn = crate::write::Turn::new([0.0, 0.0, dice.off(0.05)]);
    let moved = turn.of([0.0, 1.3, 0.0]);
    steel.turn_from(from, [-moved[0], 1.3 - moved[1], 0.0], &turn);
    let brass = heap.on(brass(state));
    brass.block([0.0, 1.62, -0.018], [0.095, 0.045, 0.003], 0.0015);
}

/// A box with earth below a window, and the dry stalks of what grew in it.
pub(super) fn planter(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State) {
    let [left, right] = [WINDOW.x[0] - 0.08, WINDOW.x[1] + 0.08];
    let [low, high] = [WINDOW.y[0] - 0.36, WINDOW.y[0] - 0.13];
    let trim = heap.on(paint.door(state));
    let hang = if state >= State::Worn {
        dice.of(0.0, 0.05)
    } else {
        0.0
    };
    let middle = f32::midpoint(low, high);
    Board::new(
        [left, middle, -0.20],
        [right, middle - hang, -0.20],
        FRONT,
        high - low,
        0.018,
    )
    .beam()
    .add(trim, dice);
    for (x, y) in [(left + 0.009, middle), (right - 0.009, middle - hang)] {
        Board::new(
            [x, y, -0.03],
            [x, y, -0.20],
            [if x < 1.0 { -1.0 } else { 1.0 }, 0.0, 0.0],
            high - low,
            0.018,
        )
        .beam()
        .add(trim, dice);
    }
    let earth = heap.on(Surface::new(Material::DryEarth, State::Broken));
    let top = high - 0.045;
    facing(
        earth,
        [
            [left, top, -0.02],
            [right, top - hang, -0.02],
            [right, top - hang, -0.20],
            [left, top, -0.20],
        ],
        UP,
        0.75,
    );
    let under = [
        [left, low + 0.01, -0.02],
        [right, low + 0.01 - hang, -0.02],
        [right, low + 0.01 - hang, -0.20],
        [left, low + 0.01, -0.20],
    ];
    facing(heap.on(paint.door(state)), under, [0.0, -1.0, 0.0], 0.4);
    let straw = heap.on(Surface::new(Material::PoleWood, State::Worn).colour([152, 126, 82]));
    for _ in 0..22 {
        let x = dice.of(left + 0.05, right - 0.05);
        let z = dice.of(-0.17, -0.05);
        let tall = dice.of(0.08, 0.30);
        let bend = [dice.off(0.10), dice.off(0.06)];
        let path = [
            ([x, top - 0.02 - hang, z], 0.0032),
            (
                [x + bend[0] * 0.3, top + tall * 0.6, z + bend[1] * 0.3],
                0.0026,
            ),
            (
                [x + bend[0], top + tall * dice.of(0.7, 1.0), z + bend[1]],
                0.0010,
            ),
        ];
        straw.tube(&path, 3);
    }
}

/// A tap on the wall with a hose rolled up on a hook.
pub(super) fn hose(heap: &mut Heap, dice: &mut Dice, state: State) {
    let brass = heap.on(brass(state));
    brass.tube(
        &[
            ([0.0, 0.42, 0.0], 0.011),
            ([0.0, 0.42, -0.07], 0.011),
            ([0.0, 0.40, -0.10], 0.012),
            ([0.0, 0.355, -0.105], 0.012),
        ],
        8,
    );
    brass.tube(
        &[([0.0, 0.43, -0.07], 0.004), ([0.0, 0.47, -0.07], 0.004)],
        5,
    );
    brass.block([0.0, 0.474, -0.07], [0.028, 0.005, 0.009], 0.002);
    let rubber = heap.on(Surface::new(Material::Rubber, State::Broken).colour([74, 92, 62]));
    let mut path = vec![
        ([0.0, 0.35, -0.105], 0.0095),
        ([0.03, 0.12, -0.12], 0.0095),
        ([0.22, 0.05, -0.13], 0.0095),
        ([0.42, 0.26, -0.07], 0.0095),
    ];
    let turns = 4_u8;
    for step in 0..=turns * 10 {
        let angle = f32::from(step) / 10.0 * std::f32::consts::TAU;
        let [sine, cosine] = sine_and_cosine(angle);
        let wide = 0.17 + dice.off(0.012);
        path.push((
            [
                0.62 - wide * cosine,
                0.44 - wide * 1.12 * sine - 0.02,
                -0.035 - 0.011 * f32::from(step) / 10.0,
            ],
            0.0095,
        ));
    }
    rubber.tube(&path, 6);
    let iron = heap.on(rust(state));
    iron.tube(
        &[
            ([0.62, 0.62, 0.0], 0.008),
            ([0.62, 0.62, -0.10], 0.008),
            ([0.62, 0.66, -0.115], 0.008),
        ],
        6,
    );
}

/// Boards and shingles that came down and lie at the foot of a wall. They lie on the ground.
pub(super) fn fallen(heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State) {
    let count = match state {
        State::Kept => 2,
        State::Worn => 5,
        State::Broken => 11,
        State::Ruined => 20,
    };
    for number in 0..count {
        let long = dice.of(0.35, 1.7);
        let angle = dice.off(1.2);
        let [sine, cosine] = sine_and_cosine(angle);
        let [x, z] = [dice.of(0.2, 2.2), dice.of(-1.1, -0.15)];
        // One end lies on another board, now and then, and one sees below it.
        let leans = number > 2 && dice.hits(0.35);
        let up = if leans { dice.of(0.02, 0.10) } else { 0.004 };
        let surface = if dice.hits(0.55) {
            paint.body(State::Broken)
        } else {
            Surface::new(Material::BareBoards, State::Broken)
        };
        let from = [x - cosine * long / 2.0, 0.002, z - sine * long / 2.0];
        let to = [x + cosine * long / 2.0, up, z + sine * long / 2.0];
        let ends = [0, 1].map(|_| {
            if dice.hits(0.5) {
                End::Broken
            } else {
                End::Sawn
            }
        });
        let board = Board::new(from, to, UP, if dice.hits(0.6) { LAP } else { 0.09 }, 0.014)
            .ends(ends)
            .light(dice.of(0.7, 1.0));
        let board = if leans { board.beam() } else { board };
        board.add(heap.on(surface), dice);
    }
    let roof = heap.on(paint.roof(state));
    for _ in 0..count {
        let [x, z] = [dice.of(0.0, 2.4), dice.of(-1.3, -0.1)];
        let turn = crate::write::Turn::new([dice.off(0.08), dice.off(3.0), dice.off(0.08)]);
        let from = roof.at.len();
        let deep = dice.of(0.05, 0.12);
        // They lie flat, so one sees no more than their face.
        roof.flat(&[
            [-0.15, 0.0, deep],
            [0.15, 0.0, deep],
            [0.15, 0.0, -deep],
            [-0.15, 0.0, -deep],
        ]);
        roof.turn_from(from, [x, 0.014, z], &turn);
    }
    roof.tint.resize(roof.at.len(), [255; 4]);
}
