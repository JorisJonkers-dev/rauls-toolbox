// SPDX-License-Identifier: GPL-3.0-only

//! What a mason makes: footings, steps and chimneys. All of it goes into the ground, so that nothing floats.

use super::timber::{Board, Dice, End, Heap, Point, facing, mix, plane, unit};
use super::walls::streaks;
use super::{FLOOR, Paint, bare_wood, seldom, zinc};
use crate::kit::{MODULE, Material, Part, Solid, State, Surface};
use crate::map::noise::{noise, smooth};

const FRONT: Point = [0.0, 0.0, -1.0];
/// So far below the ground everything begins.
const DEEP: f32 = -0.25;

/// Earth that splashed against stone.
fn splashed(heap: &mut Heap, seed: u32) {
    heap.soiled(|[x, y, z], normal| {
        let patch = noise([x * 1.3 + z, y * 2.0 + z * 0.7], seed);
        let low =
            smooth(0.30 + 0.22 * patch - y, 0.0, 0.30) * if normal[1] > 0.5 { 0.5 } else { 1.0 };
        let light = 0.92 + 0.14 * (patch - 0.5);
        [
            light * mix(1.0, 0.78, low),
            light * mix(1.0, 0.66, low),
            light * mix(1.0, 0.53, low),
        ]
    });
}

/// The footing below one or two modules of a wall, with the sloping board that keeps the rain off it.
pub(super) fn foundation(
    heap: &mut Heap,
    dice: &mut Dice,
    paint: &Paint,
    state: State,
    modules: u8,
    vent: bool,
) {
    let width = f32::from(modules) * MODULE;
    let stone = heap.on(Surface::new(Material::Concrete, state));
    let [top, z] = [FLOOR - 0.07, 0.020];
    // A few steps along it, so that the shade at its foot is not one straight line.
    for step in 0..4_u8 {
        let [a, b] = [step, step + 1].map(|n| width * f32::from(n) / 4.0);
        for [low, high] in [[DEEP, 0.0], [0.0, 0.14], [0.14, top]] {
            plane(
                stone,
                [[b, low, z], [a, low, z], [a, high, z], [b, high, z]],
                1.0,
            );
        }
    }
    if vent {
        let [left, right, low, high] = [0.62, 0.98, 0.13, 0.29];
        let dark = heap.on(bare_wood(State::Worn));
        plane(
            dark,
            [
                [right, low, z - 0.002],
                [left, low, z - 0.002],
                [left, high, z - 0.002],
                [right, high, z - 0.002],
            ],
            0.05,
        );
        let iron = heap.on(zinc(state));
        iron.block([0.80, low, z - 0.006], [0.195, 0.012, 0.010], 0.003);
        iron.block([0.80, high, z - 0.006], [0.195, 0.012, 0.010], 0.003);
        for x in [left, right] {
            iron.block([x, 0.21, z - 0.006], [0.012, 0.08, 0.010], 0.003);
        }
        for n in 0..7_u8 {
            iron.block(
                [left + 0.045 * (f32::from(n) + 1.0), 0.21, z - 0.004],
                [0.004, 0.08, 0.004],
                0.0,
            );
        }
    }
    let trim = heap.on(paint.trim(state));
    let ends = [End::Hidden; 2];
    Board::new(
        [0.0, FLOOR - 0.055, 0.0],
        [width, FLOOR - 0.055, 0.0],
        FRONT,
        0.125,
        0.024,
    )
    .ends(ends)
    .light(dice.of(0.9, 1.0))
    .add(trim, dice);
    Board::new(
        [0.0, FLOOR + 0.004, -0.018],
        [width, FLOOR + 0.004, -0.018],
        unit([0.0, 1.0, -0.35]),
        0.062,
        0.016,
    )
    .beam()
    .ends(ends)
    .add(trim, dice);
    splashed(heap, 41);
    streaks(
        heap,
        Material::FootDirt,
        [0.0, width],
        [-0.02, 0.34],
        -z + 0.003,
        0.95,
    );
    heap.holds([0.0, DEEP, 0.0], [width, FLOOR, 0.25]);
}

/// The corner of a footing, where the two pieces beside it leave a gap: they stand back from the wall.
pub(super) fn corner(heap: &mut Heap, state: State) {
    let stone = heap.on(Surface::new(Material::Concrete, state).seed(2));
    let top = FLOOR - 0.10;
    let low = -0.03;
    stone.block(
        [0.13, f32::midpoint(DEEP, top), 0.13],
        [0.13 - low, (top - DEEP) / 2.0, 0.13 - low],
        0.012,
    );
    splashed(heap, 42);
}

/// A footing from afar.
pub(super) fn far(state: State, modules: u8) -> Vec<Part> {
    let mut heap = Heap::default();
    let stone = heap.on(Surface::new(Material::Concrete, state));
    let [width, z] = [f32::from(modules) * MODULE, 0.0];
    plane(
        stone,
        [
            [width, DEEP, z],
            [0.0, DEEP, z],
            [0.0, FLOOR, z],
            [width, FLOOR, z],
        ],
        0.85,
    );
    heap.parts
}

/// A chimney from afar.
pub(super) fn far_chimney(state: State, high: f32) -> Vec<Part> {
    let mut brick = Part::new(Surface::new(Material::Brick, state));
    brick.block([0.0, 1.0, -0.21], [0.61, 1.0, 0.21], 0.0);
    brick.block(
        [0.0, f32::midpoint(2.0, high), -0.18],
        [0.36, (high - 2.0) / 2.0, 0.18],
        0.0,
    );
    vec![brick]
}

/// Three steps up to a floor, one module wide, between two low walls. They go down along -Z, and their back is at Z 0.
pub(super) fn steps(heap: &mut Heap, dice: &mut Dice, state: State, high: f32) {
    let stone = Surface::new(Material::Concrete, state).seed(2);
    let [left, right] = [0.10, MODULE - 0.10];
    let rise = high / 3.0;
    let tread = 0.28;
    for step in 0..3_u8 {
        let top = rise * f32::from(3 - step);
        let front = -tread * f32::from(step + 1);
        let slip = if state >= State::Broken {
            dice.off(0.012)
        } else {
            dice.off(0.003)
        };
        let middle = [
            MODULE / 2.0,
            f32::midpoint(DEEP, top) + slip,
            f32::midpoint(front, 0.0),
        ];
        let half = [(right - left) / 2.0, (top - DEEP) / 2.0, -front / 2.0];
        heap.on(stone).block(middle, half, 0.014);
        heap.holds([left, DEEP, front], [right, top, 0.0]);
    }
    for (x, out) in [(left - 0.045, 0.0), (right + 0.045, dice.of(-0.04, 0.0))] {
        let top = high + 0.02;
        let front = -3.0 * tread - 0.02 + out;
        heap.on(stone).block(
            [
                x,
                f32::midpoint(DEEP, top - 0.12),
                f32::midpoint(front, 0.0),
            ],
            [0.075, (top - 0.12 - DEEP) / 2.0, -front / 2.0],
            0.016,
        );
    }
    // A pipe to hold on to, that somebody bent.
    let iron = heap.on(Surface::new(Material::PaintedMetal, seldom(state)).colour([92, 92, 86]));
    let lean = if state >= State::Worn {
        dice.of(0.01, 0.06)
    } else {
        0.0
    };
    let x = right + 0.045;
    let foot = [x, high - 0.35, -3.0 * tread + 0.09];
    let head = [x + lean, 0.86 + 0.02, -3.0 * tread + 0.07];
    let back = [x, high + 0.86, -0.07];
    iron.tube(
        &[
            (foot, 0.017),
            (head, 0.017),
            (back, 0.017),
            ([x, high - 0.35, -0.07], 0.017),
        ],
        8,
    );
    splashed(heap, 43);
}

/// A chimney on the outside of a wall that looks along -Z: wide where the fire was, narrow above, and bricks missing at its
/// top. Its middle is at X 0, its back at Z 0, and it goes up to `high`.
pub(super) fn chimney(heap: &mut Heap, dice: &mut Dice, state: State, high: f32) {
    let brick = Surface::new(Material::Brick, state);
    let [wide, deep, shoulder] = [0.61, 0.42, 1.75];
    let [thin, less_deep] = [0.36, 0.36];
    let wall = heap.on(brick);
    wall.block(
        [0.0, f32::midpoint(DEEP, shoulder), -deep / 2.0],
        [wide, (shoulder - DEEP) / 2.0, deep / 2.0],
        0.006,
    );
    // The shoulders go in along a slope.
    let top = shoulder + 0.42;
    for side in [-1.0_f32, 1.0] {
        let at = [
            [side * wide, shoulder, -deep],
            [side * wide, shoulder, 0.0],
            [side * thin, top, 0.0],
            [side * thin, top, -deep],
        ];
        facing(wall, at, unit([side, 0.6, 0.0]), 0.95);
        facing(
            wall,
            [
                [side * thin, shoulder, -deep],
                [side * wide, shoulder, -deep],
                [side * thin, top, -deep],
                [side * thin, top, -deep],
            ],
            FRONT,
            1.0,
        );
    }
    facing(
        wall,
        [
            [-thin, shoulder, -deep],
            [thin, shoulder, -deep],
            [thin, top, -deep],
            [-thin, top, -deep],
        ],
        FRONT,
        1.0,
    );
    facing(
        wall,
        [
            [-thin, top, -deep],
            [thin, top, -deep],
            [thin, top, -less_deep],
            [-thin, top, -less_deep],
        ],
        [0.0, 1.0, 0.0],
        0.9,
    );
    let end = high - if state >= State::Broken { 0.45 } else { 0.0 };
    wall.block(
        [0.0, f32::midpoint(top - 0.05, end), -less_deep / 2.0],
        [thin, (end - (top - 0.05)) / 2.0, less_deep / 2.0],
        0.006,
    );
    if state >= State::Broken {
        // Rows of single bricks, fewer in every row.
        for row in 0..5_u8 {
            let y = end + 0.0677 * (f32::from(row) + 0.5);
            let shift = if row % 2 == 0 { 0.0 } else { 0.1016 };
            for (z, count) in [(-less_deep + 0.05, 4_u8), (-0.05, 4)] {
                for n in 0..count {
                    if dice.roll() < 0.18 + 0.2 * f32::from(row) {
                        continue;
                    }
                    let x = -thin + 0.1 + 0.2032 * f32::from(n) + shift * 0.5;
                    if x > thin - 0.08 {
                        continue;
                    }
                    let turn = crate::write::Turn::new([0.0, dice.off(0.05), 0.0]);
                    wall.block_turned(
                        [x, y, z + dice.off(0.006)],
                        [0.096, 0.029, 0.046],
                        0.005,
                        &turn,
                    );
                }
            }
        }
    } else {
        // Two rows that stand out, a slab, and a pot of clay.
        for (y, out) in [(high - 0.27, 0.025), (high - 0.20, 0.050)] {
            wall.block(
                [0.0, y, -less_deep / 2.0],
                [thin + out, 0.034, less_deep / 2.0 + out],
                0.006,
            );
        }
        let stone = heap.on(Surface::new(Material::Concrete, state));
        stone.block(
            [0.0, high - 0.13, -less_deep / 2.0],
            [thin + 0.07, 0.036, less_deep / 2.0 + 0.07],
            0.012,
        );
        let clay = heap.on(Surface::new(Material::Stucco, state).colour([158, 96, 66]));
        for x in [-0.16, 0.16] {
            let at = |y: f32, r: f32| ([x, high - 0.10 + y, -less_deep / 2.0], r);
            clay.tube(
                &[
                    at(0.0, 0.105),
                    at(0.20, 0.095),
                    at(0.20, 0.110),
                    at(0.235, 0.110),
                    at(0.235, 0.080),
                    at(0.05, 0.080),
                ],
                12,
            );
        }
    }
    splashed(heap, 47);
    // Soot above, and what the rain washed out of the mortar.
    heap.soiled(|[x, y, _], _| {
        let soot = smooth(y + 0.5 * noise([x * 3.0, y], 61), high - 1.3, high + 0.2) * 0.42;
        [1.0 - soot, 1.0 - soot, 1.0 - soot * 0.95]
    });
    streaks(
        heap,
        Material::FootDirt,
        [-wide, wide],
        [-0.02, 0.45],
        deep + 0.004,
        1.0,
    );
    heap.holds([-wide, DEEP, -deep], [wide, shoulder, 0.0]);
    heap.solid.push(Solid::Box {
        centre: [0.0, f32::midpoint(shoulder, high), -less_deep / 2.0],
        half: [thin, (high - shoulder) / 2.0, less_deep / 2.0],
        yaw: 0.0,
    });
}
