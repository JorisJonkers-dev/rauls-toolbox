// SPDX-License-Identifier: GPL-3.0-only

//! What is screwed to a car: wheels, lamps, bumpers, seats, the steering wheel and the engine.

use super::super::tools::{Dice, Point, Tools, plus, real};
use crate::kit::{Part, sine_and_cosine};
use crate::write::Turn;

const QUARTER: f32 = std::f32::consts::FRAC_PI_2;

/// The radius of a tyre of 6.70 by 15 inches, and of the wheel without it.
pub(in super::super) const TYRE: f32 = 0.355;
pub(super) const RIM: f32 = 0.205;
/// How high the axle is above the ground with a flat tyre.
pub(super) const FLAT: f32 = 0.268;

/// Adds a tyre without air around an axle along X. Its outer side is at +X.
#[rustfmt::skip]
pub(in super::super) fn tyre(part: &mut Part, flat: f32) {
    let first = part.at.len();
    let start = part.triangles.len();
    let mut profile = [
        [0.198, 0.060],
        [0.235, 0.086],
        [0.290, 0.092],
        [0.332, 0.080],
        [0.353, 0.052],
        [0.355, 0.0],
        [0.353, -0.052],
        [0.332, -0.080],
        [0.290, -0.092],
        [0.235, -0.086],
        [0.198, -0.060],
    ];
    profile.reverse();
    part.lathe([0.0; 3], &Turn::new([0.0, 0.0, -QUARTER]), &profile, 18);
    // Where it carries the car it is flat, and its sides come out.
    for at in &mut part.at[first..] {
        let below = -flat - at[1];
        if below > -0.07 {
            let near = ((below + 0.07) / 0.07).clamp(0.0, 1.0);
            at[0] *= 1.0 + 0.34 * near;
            at[1] = at[1].max(-flat);
            at[2] *= 1.0 + 0.10 * near;
        }
    }
    part.soften(start, 0.55);
}

/// Adds the ring of white that a tyre of a sedan had.
pub(super) fn white_wall(part: &mut Part, flat: f32) {
    let ring = |wide: f32, out: f32| -> Vec<Point> {
        let one = |n: usize| {
            let [sine, cosine] = sine_and_cosine(real(n % 18) / 18.0 * std::f32::consts::TAU);
            let mut at = [out, -wide * cosine, wide * sine];
            let near = ((-flat - at[1] + 0.07) / 0.07).clamp(0.0, 1.0);
            at[0] *= 1.0 + 0.34 * near;
            at[1] = at[1].max(-flat);
            at
        };
        (0..=18).map(one).collect()
    };
    let rows = [ring(0.292, 0.0935), ring(0.242, 0.0895)];
    part.net(&rows, 0.5);
}

/// Adds the pressed steel of a wheel, and with it the lip that holds the tyre.
#[rustfmt::skip]
pub(super) fn wheel(part: &mut Part) {
    let turn = Turn::new([0.0, 0.0, -QUARTER]);
    let profile = [
        [0.210, -0.070],
        [0.172, -0.048],
        [0.172, 0.040],
        [0.206, 0.058],
        [0.206, 0.072],
        [0.186, 0.066],
        [0.160, 0.040],
        [0.125, 0.020],
        [0.095, 0.040],
        [0.050, 0.042],
        [0.0, 0.028],
    ];
    part.lathe([0.0; 3], &turn, &profile, 14);
    part.lathe([0.0; 3], &turn, &[[0.0, -0.055], [0.172, -0.05]], 14);
    for n in 0..5_u8 {
        let [sine, cosine] = sine_and_cosine(f32::from(n) * std::f32::consts::TAU / 5.0);
        let at = [0.036, 0.075 * cosine, 0.075 * sine];
        let end = plus(at, [1.0, 0.0, 0.0], 0.022);
        part.tube(&[(at, 0.011), (end, 0.010)], 4);
    }
}

/// Adds the bright cap of a wheel.
#[rustfmt::skip]
pub(super) fn cap(part: &mut Part) {
    let profile = [[0.142, 0.026], [0.138, 0.046], [0.098, 0.056], [0.088, 0.066], [0.050, 0.078], [0.0, 0.083]];
    part.lathe([0.0; 3], &Turn::new([0.0, 0.0, -QUARTER]), &profile, 14);
}

/// What a lathe makes looks along -Z after this turn.
pub(super) fn ahead() -> Turn {
    Turn::new([-QUARTER, 0.0, 0.0])
}

/// Adds the bright ring around a lamp that is at 0, 0, 0 and looks along -Z.
#[rustfmt::skip]
pub(super) fn lamp_ring(part: &mut Part) {
    let profile = [[0.112, -0.10], [0.116, 0.0], [0.113, 0.016], [0.104, 0.022], [0.093, 0.014], [0.090, 0.0]];
    part.lathe([0.0; 3], &ahead(), &profile, 16);
}

/// Adds the bowl in a lamp and what is left of its bulb.
#[rustfmt::skip]
pub(super) fn lamp_bowl(part: &mut Part) {
    let profile = [[0.091, 0.002], [0.078, -0.03], [0.05, -0.058], [0.0, -0.068]];
    part.lathe([0.0; 3], &ahead(), &profile, 12);
    let bulb = [[0.012, -0.064], [0.012, -0.035], [0.008, -0.026], [0.0, -0.024]];
    part.lathe([0.0; 3], &ahead(), &bulb, 6);
}

/// Adds the glass of a lamp, or the pieces that still sit in its ring.
#[rustfmt::skip]
pub(super) fn lamp_glass(part: &mut Part, whole: bool, dice: &mut Dice) {
    let profile = [[0.092, 0.008], [0.075, 0.022], [0.045, 0.031], [0.0, 0.034]];
    let mut glass = super::super::tools::part(part.surface);
    glass.lathe([0.0; 3], &ahead(), &profile, 14);
    if !whole {
        let teeth: Vec<f32> = (0..9).map(|_| dice.between(0.35, 0.95)).collect();
        let middle = [dice.about(0.03), dice.about(0.03)];
        let hole = |p: Point| star([p[0] - middle[0], p[1] - middle[1]], &teeth, 0.085);
        glass = glass.cut(hole, 0.0).0;
    }
    part.append(&glass);
}

/// How far a point is outside a hole with teeth. The hole has one tooth for each part, which says how deep it is.
pub(in super::super) fn star([x, y]: [f32; 2], teeth: &[f32], size: f32) -> f32 {
    let far = (x * x + y * y).sqrt();
    // A number that goes once around without an angle: 0 to 4.
    let sum = x.abs() + y.abs() + 1e-6;
    let quarter = y / sum;
    let around = if x >= 0.0 {
        1.0 + quarter
    } else {
        3.0 - quarter
    };
    let place = around / 4.0 * real(teeth.len());
    let whole = place.floor();
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a small number above 0"
    )]
    let number = whole as usize;
    let [a, b] = [number, number + 1].map(|n| teeth[n % teeth.len()]);
    far - size * (a + (b - a) * (place - whole))
}

/// Adds a bench for two or three with its back. Its front edge looks along -Z.
#[rustfmt::skip]
pub(super) fn bench(part: &mut Part, at: Point, wide: f32, dice: &mut Dice) {
    let sag = dice.between(0.02, 0.05);
    let seat = |[x, y, z]: Point| {
        let low = if y > 0.0 { sag * (1.0 - (x / wide) * (x / wide)) * (1.0 - z * z * 9.0).max(0.0) } else { 0.0 };
        // The seams of the cloth run to the back.
        let rib = if y > 0.05 { 0.008 * sine_and_cosine(x * 42.0)[0] } else { 0.0 };
        [x, y - low + rib, z]
    };
    let first = part.at.len();
    part.lump([wide, 0.09, 0.26], 0.06, 4, seat);
    part.moved(first, at, &Turn::new([0.08, 0.0, 0.0]));
    let first = part.at.len();
    part.lump([wide, 0.27, 0.075], 0.06, 4, |[x, y, z]| {
        let rib = if z < -0.03 { 0.008 * sine_and_cosine(x * 42.0)[0] } else { 0.0 };
        [x, y, z + rib + 0.02 * (1.0 - (y / 0.27) * (y / 0.27))]
    });
    part.moved(first, plus(at, [0.0, 0.30, 0.26], 1.0), &Turn::new([0.22, 0.0, 0.0]));
}

/// Adds what a fire leaves of a bench: the frame and its springs.
#[rustfmt::skip]
pub(super) fn springs(part: &mut Part, at: Point, wide: f32) {
    let line = |part: &mut Part, a: Point, b: Point| {
        part.tube(&[(plus(at, a, 1.0), 0.011), (plus(at, b, 1.0), 0.011)], 4);
    };
    let [front, back] = [-0.24, 0.24];
    for [y, z] in [[0.05, front], [0.05, back], [-0.08, front], [-0.08, back], [0.52, back + 0.12]] {
        line(part, [-wide, y, z], [wide, y, z]);
    }
    for side in [-wide, wide] {
        line(part, [side, -0.08, back], [side, 0.52, back + 0.12]);
        line(part, [side, 0.05, front], [side, 0.05, back]);
        line(part, [side, -0.08, front], [side, 0.05, front]);
    }
    // Wires that go to and fro between the bars, on the seat and on the back.
    for n in 0..9_u8 {
        let x = -wide + (f32::from(n) + 0.5) * wide * 2.0 / 9.0;
        let wave = |from: Point, to: Point| {
            let path = (0..=8_u8).map(|m| {
                let part = f32::from(m) / 8.0;
                let side = if m % 2 == 0 { 0.03 } else { -0.03 };
                let along = super::super::tools::mix(from, to, part);
                (plus(plus(at, along, 1.0), [side, 0.0, 0.0], 1.0), 0.004)
            });
            path.collect::<Vec<_>>()
        };
        part.tube(&wave([x, 0.055, front], [x, 0.055, back]), 3);
        part.tube(&wave([x, 0.06, back + 0.01], [x, 0.52, back + 0.12]), 3);
    }
}

/// Adds a steering wheel with its column.
#[rustfmt::skip]
pub(super) fn steering(part: &mut Part, at: Point) {
    let first = part.at.len();
    let on_ring = |angle: f32, far: f32| {
        let [sine, cosine] = sine_and_cosine(angle);
        [far * sine, 0.0, far * cosine]
    };
    let ring = (0..=18_u8).map(|n| {
        let angle = f32::from(n % 18) / 18.0 * std::f32::consts::TAU;
        (on_ring(angle, 0.205), 0.011)
    });
    part.tube(&ring.collect::<Vec<_>>(), 6);
    for angle in [0.5, 2.6, 4.7] {
        part.tube(&[([0.0, -0.05, 0.0], 0.010), (on_ring(angle, 0.2), 0.008)], 5);
    }
    let column = [(-0.02, 0.03), (-0.07, 0.028), (-0.08, 0.018), (-0.62, 0.018)];
    part.tube(&column.map(|(y, wide)| ([0.0, y, 0.0], wide)), 8);
    part.moved(first, at, &Turn::new([0.75, 0.0, 0.0]));
}

/// Adds an engine with six cylinders in a row and what stands around it: the pan, the head, the filter, the radiator.
#[rustfmt::skip]
pub(super) fn engine(part: &mut Part, at: Point, dice: &mut Dice) {
    let place = |by: Point| plus(at, by, 1.0);
    let pipe = |part: &mut Part, path: &[(Point, f32)], sides: u32| {
        let path: Vec<(Point, f32)> = path.iter().map(|(by, wide)| (place(*by), *wide)).collect();
        part.tube(&path, sides);
    };
    // The block, its head, the pan, and the radiator with the tank on it.
    for (by, half, bevel) in [
        ([0.0, 0.0, 0.0], [0.16, 0.17, 0.36], 0.012),
        ([0.0, 0.21, 0.0], [0.10, 0.045, 0.35], 0.02),
        ([0.02, -0.22, 0.05], [0.12, 0.06, 0.28], 0.02),
        ([0.0, 0.03, -0.56], [0.27, 0.24, 0.035], 0.01),
        ([0.0, 0.29, -0.56], [0.25, 0.03, 0.045], 0.018),
    ] {
        part.block(place(by), half, bevel);
    }
    // The pipe of the exhaust, the cap of the radiator and its hose.
    pipe(
        part,
        &[
            ([0.21, 0.10, -0.30], 0.034),
            ([0.22, 0.10, 0.28], 0.036),
            ([0.23, -0.02, 0.36], 0.032),
            ([0.23, -0.24, 0.40], 0.03),
        ],
        7,
    );
    pipe(part, &[([0.0, 0.31, -0.56], 0.03), ([0.0, 0.345, -0.56], 0.03)], 8);
    pipe(part, &[([0.05, 0.27, -0.54], 0.022), ([0.05, 0.30, -0.46], 0.024), ([0.02, 0.26, -0.36], 0.024)], 6);
    // For each cylinder its pipe, and on the other side its plug with a wire.
    for n in 0..6_u8 {
        let z = -0.29 + f32::from(n) * 0.115;
        pipe(part, &[([0.14, 0.08, z], 0.024), ([0.21, 0.10, z], 0.028)], 5);
        let end = [-0.25 + dice.about(0.02), 0.21, z + dice.about(0.03)];
        pipe(part, &[([-0.16, 0.10, z], 0.012), ([-0.21, 0.11, z], 0.009), (end, 0.005), ([-0.19, 0.27, 0.05], 0.005)], 3);
    }
    // The filter of the air sits on the top, wide and flat. Then the filter of the oil, and the pulley of the fan.
    let filter = [
        [0.045, -0.02],
        [0.05, 0.05],
        [0.13, 0.06],
        [0.145, 0.075],
        [0.145, 0.12],
        [0.13, 0.135],
        [0.03, 0.14],
        [0.02, 0.155],
        [0.0, 0.155],
    ];
    part.lathe(place([0.08, 0.26, -0.05]), &Turn::new([0.06, 0.0, 0.05]), &filter, 14);
    let oil = [[0.0, -0.05], [0.055, -0.05], [0.055, 0.12], [0.045, 0.135], [0.0, 0.135]];
    part.lathe(place([-0.17, 0.02, 0.18]), &Turn::new([0.0, 0.0, 0.3]), &oil, 10);
    part.lathe(
        place([0.0, 0.05, -0.37]),
        &ahead(),
        &[[0.07, 0.0], [0.07, 0.03], [0.02, 0.035], [0.02, 0.08], [0.0, 0.08]],
        10,
    );
    for n in 0..4_u8 {
        let mut blade = super::super::tools::part(part.surface);
        blade.block_turned([0.11, 0.0, 0.0], [0.075, 0.035, 0.002], 0.0, &Turn::new([0.5, 0.0, 0.0]));
        blade.moved(0, place([0.0, 0.05, -0.43]), &Turn::new([0.0, 0.0, f32::from(n) * QUARTER + 0.3]));
        part.append(&blade);
    }
}
