// SPDX-License-Identifier: GPL-3.0-only

//! What is worn over clothes: a scarf, a belt with pouches, gloves.

use std::f32::consts::TAU;

use super::form::{Form, Limb, Weights};
use super::math::{V, around, hills, less, mix, plus, real, smooth, unit};
use super::mesh::Mesh;
use super::sewn::{around_limb, on_trunk};
use super::shell::{Shell, copy, turned};
use super::worn::Worn;

/// A rope of cloth along a line: `size` gives for each point of the line how wide and how thick it is, and which way its thick
/// side faces. Folds run along it.
fn rope(
    mesh: &mut Mesh,
    form: &Form,
    line: &[V],
    seed: u32,
    measure: impl Fn(usize) -> ([f32; 2], V),
) {
    const SIDES: usize = 14;
    let mut shell = Shell::new(SIDES + 1, true);
    for (number, at) in line.iter().enumerate() {
        let [before, after] = [number.saturating_sub(1), (number + 1).min(line.len() - 1)];
        let way = unit(less(line[after], line[before]));
        let ([wide, thick], out) = measure(number);
        let out = unit(plus(out, way, -super::math::dot(out, way)));
        let across = super::math::cross(way, out);
        let ring = |column: usize| {
            let angle = real(column % SIDES) / real(SIDES) * TAU;
            let [sine, cosine] = crate::kit::sine_and_cosine(angle);
            // Three or four folds lie beside each other, and wander.
            let fold = 1.0
                + 0.24
                    * hills(
                        seed,
                        [angle * 1.25 + real(number) * 0.05, real(number) * 0.16],
                    );
            plus(
                plus(*at, across, sine * wide * fold),
                out,
                cosine * thick * fold,
            )
        };
        shell.row((0..=SIDES).map(ring));
    }
    shell
        .on(form, &[Limb::Trunk, Limb::Head])
        .draw(mesh, [0.0; 2], |row, column| {
            let angle = real(column % SIDES) / real(SIDES) * TAU;
            let deep = hills(seed, [angle * 1.25 + real(row) * 0.05, real(row) * 0.16]);
            [0.86 + 0.14 * smooth(-0.6, 0.5, deep); 3]
        });
}

/// A scarf that goes around the neck twice, with a knot at the side of the front and two ends that hang over the chest.
pub(super) fn scarf(form: &Form, worn: &Worn) -> Mesh {
    const STEPS: usize = 34;
    let mut mesh = Mesh::default();
    let limbs = [Limb::Trunk, Limb::Head];
    let around_neck = |y: f32, angle: f32, off: f32| {
        // It lies lower in front than at the nape.
        let y = y + 0.026 * around(angle)[2];
        let from = [0.0, y, form.neck[2] + 0.006];
        let way = around(angle);
        let far = form
            .reach(&[Limb::Trunk], from, way, 0.16, 0.002)
            .unwrap_or(0.055);
        let at = plus(from, way, far);
        let over = worn.high(at).min(0.034);
        plus(from, way, far.min(0.115) + over + off)
    };
    for (seed, high, off, wide) in [
        (61, -0.012, 0.012, [0.026, 0.013]),
        (67, 0.018, 0.013, [0.024, 0.012]),
    ] {
        let line: Vec<V> = (0..=STEPS)
            .map(|n| {
                let angle = real(n) / real(STEPS) * TAU + 0.35;
                let wave = 0.005 * hills(seed, [real(n % STEPS) * 0.3, 0.0]);
                around_neck(form.neck[1] + high + wave, angle, off)
            })
            .collect();
        rope(&mut mesh, form, &line, seed, |n| {
            let angle = real(n) / real(STEPS) * TAU + 0.35;
            (wide, plus(around(angle), [0.0, 1.0, 0.0], 0.5))
        });
    }
    // The ends fall from the knot, get wide, and lie on what is below.
    let knot = around_neck(form.neck[1] - 0.004, 0.35, 0.026);
    for (seed, aside, long) in [(71, 0.028, 0.26), (73, -0.034, 0.2)] {
        let line: Vec<V> = (0..=9)
            .map(|n| {
                let part = real(n) / 9.0;
                let x = knot[0] + aside * smooth(0.0, 0.5, part);
                let y = knot[1] - long * part;
                let front = [x, y, form.neck[2]];
                let way = [0.0, 0.0, -1.0];
                let far = form.reach(&limbs, front, way, 0.24, 0.0).unwrap_or(0.1);
                let on = plus(front, way, far);
                let at = plus(on, way, worn.high(on) + 0.008);
                // It hangs straight where the chest falls back.
                [
                    at[0],
                    at[1],
                    mix(knot[2], at[2], smooth(0.0, 0.25, part)).min(at[2]),
                ]
            })
            .collect();
        rope(&mut mesh, form, &line, seed, |n| {
            let part = real(n) / 9.0;
            (
                [
                    mix(0.017, 0.043, smooth(0.0, 0.7, part)),
                    mix(0.012, 0.0045, smooth(0.0, 0.6, part)),
                ],
                [0.0, 0.0, -1.0],
            )
        });
    }
    let across: Vec<V> = (0..=4)
        .map(|n| plus(knot, [real(n) / 4.0 - 0.5, 0.3 - real(n) * 0.12, 0.0], 0.05))
        .collect();
    rope(&mut mesh, form, &across, 79, |n| {
        (
            [0.022 - 0.004 * (real(n) - 2.0).abs(), 0.018],
            [0.0, 0.0, -1.0],
        )
    });
    mesh
}

/// A belt that hangs on the hips, lower at the right side, with pouches and a buckle. The surface has the colour of the metal.
#[allow(
    clippy::too_many_lines,
    reason = "one garment from the first cut to the last button"
)]
pub(super) fn pouches(form: &Form, worn: &Worn, waist: f32) -> Mesh {
    const COLUMNS: usize = 44;
    let brown: V = [0.46, 0.36, 0.29];
    let mut mesh = Mesh::default();
    let high = |angle: f32| waist - 0.055 - 0.022 * around(angle)[0] + 0.012 * around(angle)[2];
    let spot = |angle: f32, up: f32, out: f32| {
        let y = high(angle) + up;
        let mut spot = on_trunk(form, y, 0.0, angle);
        let over = [-0.018, 0.0, 0.018]
            .map(|dy| worn.high(plus(spot.at, [0.0, 1.0, 0.0], dy)))
            .into_iter()
            .fold(0.0, f32::max);
        spot.at = plus(spot.at, spot.normal, over + 0.004 + out);
        spot
    };
    // How far out it is changes little from place to place: leather is stiff.
    let base: Vec<_> = (0..COLUMNS)
        .map(|column| spot(real(column) / real(COLUMNS) * TAU, 0.0, 0.0))
        .collect();
    let far: Vec<f32> = (0..COLUMNS)
        .map(|column| {
            let near = |n: usize| {
                super::math::long(less(
                    base[(column + n) % COLUMNS].at,
                    [0.0, base[(column + n) % COLUMNS].at[1], 0.0],
                ))
            };
            [COLUMNS - 1, 0, 1].map(near).into_iter().sum::<f32>() / 3.0
        })
        .collect();
    let mut strap = Shell::new(COLUMNS + 1, true);
    for (up, out) in [
        (0.026, -0.002),
        (0.0255, 0.0022),
        (0.023, 0.0032),
        (0.0, 0.0034),
        (-0.023, 0.0032),
        (-0.0255, 0.0022),
        (-0.026, -0.002),
    ] {
        strap.row((0..=COLUMNS).map(|column| {
            let one = base[column % COLUMNS];
            let own = super::math::long(less(one.at, [0.0, one.at[1], 0.0]));
            plus(
                plus(
                    one.at,
                    one.normal,
                    out + (far[column % COLUMNS] - own).max(0.0),
                ),
                [0.0, 1.0, 0.0],
                up,
            )
        }));
    }
    let strap = strap.on(form, &[Limb::Trunk]);
    strap.draw(&mut mesh, [0.0; 2], |row, _| {
        let edge = [0.4, 0.8, 1.12, 0.94, 1.1, 0.75, 0.4][row];
        brown.map(|n| n * edge)
    });
    let place = |angle: f32, down: f32| {
        let mut spot = strap.spot(3.0, angle / TAU * real(COLUMNS));
        spot.normal = unit([spot.normal[0], 0.0, spot.normal[2]]);
        spot.right = unit(super::math::cross([0.0, 1.0, 0.0], spot.normal));
        spot.down = [0.0, -1.0, 0.0];
        spot.at = plus(spot.at, spot.down, down);
        spot
    };
    for (angle, wide, tall, thick) in [
        (0.62, 0.058, 0.085, 0.030),
        (1.02, 0.058, 0.085, 0.030),
        (2.35, 0.095, 0.12, 0.042),
        (4.05, 0.095, 0.11, 0.040),
        (5.3, 0.066, 0.095, 0.034),
    ] {
        let body = place(angle, tall * 0.2);
        let shade = 0.92 + 0.1 * hills(5, [angle * 3.0, 0.0]);
        let from = mesh.corners.len();
        mesh.pouch(&body, [wide, tall, thick]);
        // The flap comes over from above, with a stud; it is loose at one corner.
        let mut flap = turned(body, 0.03);
        flap.at = plus(
            plus(body.at, body.normal, thick * 0.94),
            body.down,
            -tall * 0.24,
        );
        mesh.block(
            &flap,
            [0.1, 0.0],
            [wide * 1.05, tall * 0.5, 0.0035],
            [1.08; 3],
        );
        mesh.dye(from, |_| brown.map(|n| n * shade));
        flap.at = plus(plus(flap.at, flap.normal, 0.0035), flap.down, tall * 0.16);
        mesh.button(&flap, [0.0; 2], 0.0048, [1.0; 3]);
        let mut lace = place(angle, 0.0);
        lace.at = plus(lace.at, lace.normal, 0.001);
        let from = mesh.corners.len();
        mesh.block(&lace, [0.0; 2], [wide * 0.5, 0.056, 0.004], [0.85; 3]);
        mesh.dye(from, |_| brown);
    }
    let middle = place(0.02, 0.0);
    for (right, down, size) in [
        (0.0, -0.028, [0.056, 0.007, 0.006]),
        (0.0, 0.028, [0.056, 0.007, 0.006]),
        (0.026, 0.0, [0.007, 0.058, 0.006]),
        (-0.026, 0.0, [0.007, 0.058, 0.006]),
        (0.0, 0.0, [0.05, 0.005, 0.007]),
    ] {
        let mut one = middle;
        one.at = plus(
            plus(plus(middle.at, middle.right, right), middle.down, down),
            middle.normal,
            0.002,
        );
        mesh.block(&one, [0.0; 2], size, [1.0; 3]);
    }
    mesh
}

/// Work gloves: the skin of a hand a little larger, with a cuff that stands off and a strap over the back of the hand.
pub(super) fn gloves(form: &Form) -> Mesh {
    let mut mesh = Mesh::default();
    for (side, limb) in [Limb::Left, Limb::Right].into_iter().enumerate() {
        let joints = form.arm(side);
        let way = unit(less(joints[2], joints[1]));
        let along = |at: V| super::math::dot(less(at, joints[2]), way);
        let hand = ["Left", "Right"][side];
        // The hand hangs beside a thigh, which has no glove.
        let ours: Vec<bool> = form
            .body
            .bones
            .iter()
            .map(|bone| {
                bone.name.contains(hand)
                    && (bone.name.contains("Hand") || bone.name.contains("Elbow"))
            })
            .collect();
        let own = |at: V, weights: &Weights| {
            weights
                .iter()
                .filter(|(bone, _)| ours[usize::from(*bone)])
                .map(|(_, weight)| weight)
                .sum::<f32>()
                > 0.5
                && at[0] * [-1.0, 1.0][side] > 0.0
                && along(at) > -0.02
                && super::math::apart(at, joints[2]) < 0.25
        };
        copy(&mut mesh, form, 0.0021, [1.0; 3], own, |at| {
            [at[2], along(at)]
        });
        let whole =
            super::math::apart(joints[0], joints[1]) + super::math::apart(joints[1], joints[2]);
        let rim = [
            (0.001, -0.003, 0.35),
            (0.0, 0.0085, 1.15),
            (0.002, 0.0115, 1.0),
            (0.03, 0.0065, 1.0),
            (0.048, 0.0035, 0.85),
            (0.052, 0.0045, 1.1),
            (0.062, 0.002, 0.9),
            (0.068, -0.003, 0.6),
        ];
        around_limb(
            &mut mesh,
            form,
            limb,
            joints,
            [whole - 0.055, 0.0],
            &rim,
            18,
        );
    }
    mesh
}
