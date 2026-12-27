// SPDX-License-Identifier: GPL-3.0-only

//! What sits on a head: a hat with a brim, a cap, goggles. A head has hair, so all of it stands off from the skin.

use std::f32::consts::{PI, TAU};

use super::form::{Form, Limb};
use super::math::{V, around, curve, hills, mix, plus, real, smooth, unit};
use super::mesh::Mesh;
use super::sewn::spot_of;
use super::shell::Shell;

const COLUMNS: usize = 40;
/// The columns of the peak of a cap, and the sides of a glass of goggles.
const WIDE: usize = 14;
const SIDES: usize = 20;
/// How far hair below a hat stands off.
const HAIR: f32 = 0.009;

/// A head as somebody measures it who sells hats.
struct Head {
    top: f32,
    middle: V,
    bone: u8,
}

impl Head {
    fn new(form: &Form) -> Self {
        let skin = &form.body.surface.at;
        let top = skin.iter().map(|at| at[1]).fold(0.0, f32::max);
        let near = skin.iter().filter(|at| at[1] > top - 0.09).map(|at| at[2]);
        let (low, high) = near.fold((f32::MAX, f32::MIN), |(low, high), z| {
            (low.min(z), high.max(z))
        });
        Self {
            top,
            middle: [0.0, 0.0, f32::midpoint(low, high)],
            bone: form.bone("Head"),
        }
    }

    /// How far a band around the head is from its middle at a height. A band spans what is hollow, so it takes the widest of
    /// what is near.
    fn band(&self, form: &Form, y: f32, angle: f32, gap: f32) -> f32 {
        let from = [self.middle[0], y, self.middle[2]];
        let at = |turn: f32| form.reach(&[Limb::Head], from, around(angle + turn), 0.16, gap);
        [-0.16, 0.0, 0.16]
            .map(|turn| at(turn).unwrap_or(0.05))
            .into_iter()
            .sum::<f32>()
            / 3.0
    }
}

fn turn(column: usize) -> f32 {
    real(column % COLUMNS) / real(COLUMNS) * TAU
}

/// A hat of felt with a brim that the sun and many hands have bent, a crown with a crease, and a band.
#[allow(clippy::too_many_lines, reason = "one hat from the crown to the band")]
pub(super) fn brimmed(form: &Form) -> Mesh {
    let head = Head::new(form);
    let base = head.top - 0.071;
    // It sits a little lower at the front, and the band is an oval.
    let low = |angle: f32| base - 0.002 * -around(angle)[2];
    let round: Vec<f32> = (0..=COLUMNS)
        .map(|column| head.band(form, low(turn(column)), turn(column), HAIR))
        .collect();
    let mut shell = Shell::new(COLUMNS + 1, true);
    let point = |column: usize, wide: f32, high: f32| {
        let way = around(turn(column));
        let radius = round[column % COLUMNS] * wide;
        [
            head.middle[0] + way[0] * radius,
            low(turn(column)) + high,
            head.middle[2] + way[2] * radius,
        ]
    };
    // The crown from its middle to its edge and down: how wide, and how high.
    let crown = [
        (0.0, 0.122),
        (0.2, 0.122),
        (0.42, 0.123),
        (0.62, 0.124),
        (0.76, 0.122),
        (0.85, 0.114),
        (0.905, 0.098),
        (0.945, 0.07),
        (0.98, 0.036),
        (1.0, 0.012),
        (1.012, 0.0),
    ];
    for (wide, high) in crown {
        shell.row((0..=COLUMNS).map(|column| {
            let mut at = point(column, wide, high);
            let [x, z] = [at[0] - head.middle[0], at[2] - head.middle[2]];
            let up = smooth(0.05, 0.12, high);
            // The crease goes from the front to the back and is deepest in the middle; at the front two fingers have pinched it.
            let along = 1.0 - smooth(0.05, 0.1, z.abs());
            at[1] -= 0.034 * up * (1.0 - smooth(0.004, 0.036, x.abs())) * mix(0.45, 1.0, along);
            let front = smooth(0.01, 0.075, -z);
            at[0] -= x * 0.24 * front * up;
            at[1] += (0.006 * hills(3, [x * 22.0 + 9.0, z * 22.0 + 9.0])
                - 0.014 * smooth(0.02, 0.1, z))
                * up;
            at
        }));
    }
    let brim = |column: usize, out: f32| {
        let way = around(turn(column));
        let mut at = plus(point(column, 1.012, 0.0), way, 0.078 * out);
        let side = way[0] * way[0];
        // Its sides go up, its front and its back go down, and no part is like the other.
        let lift = 0.036 * side * side - 0.016 * (1.0 - side) - 0.004;
        at[1] += lift * out * out + 0.007 * hills(8, [turn(column) * 1.4, 0.0]) * out;
        at
    };
    for out in [0.12, 0.35, 0.6, 0.85, 1.0] {
        shell.row((0..=COLUMNS).map(|column| brim(column, out)));
    }
    let above = shell.high();
    // Its edge is folded and sewn, and then it goes back below.
    for (out, down) in [
        (1.02, 0.0015),
        (1.0, 0.004),
        (0.85, 0.0032),
        (0.35, 0.003),
        (0.02, 0.003),
    ] {
        shell.row((0..=COLUMNS).map(|column| plus(brim(column, out), [0.0, -1.0, 0.0], down)));
    }
    shell.row((0..=COLUMNS).map(|column| point(column, 0.985, 0.03)));
    let shell = shell.with(head.bone);
    let mut mesh = Mesh::default();
    let last = shell.high() - 1;
    shell.draw(&mut mesh, [0.0; 2], |row, column| {
        // Sweat above the band and dust on the brim; its inside is dark.
        let inner = if row > above { 0.62 } else { 1.0 };
        let deep = if row == last { 0.3 } else { 1.0 };
        let rim = if (above - 1..=above + 1).contains(&row) {
            1.14
        } else {
            1.0
        };
        let stain = 1.0
            - 0.28
                * smooth(6.0, 8.0, real(row))
                * (1.0 - smooth(10.0, 11.0, real(row)))
                * (0.6 + 0.4 * hills(5, [turn(column) * 2.0, 1.0]));
        [inner * deep * rim * stain; 3]
    });
    // The band, with a bow at the left side.
    let mut band = Shell::new(COLUMNS + 1, true);
    for (high, out) in [
        (0.029, 0.0),
        (0.0285, 0.0022),
        (0.016, 0.0026),
        (0.003, 0.0024),
        (0.0015, 0.0),
    ] {
        let wide = curve(&[(0.0, 1.012), (0.012, 1.0), (0.036, 0.98)], high);
        band.row(
            (0..=COLUMNS).map(|column| plus(point(column, wide, high), around(turn(column)), out)),
        );
    }
    let band = band.with(head.bone);
    band.draw(&mut mesh, [0.1, 0.1], |row, _| {
        [
            [0.2; 3],
            [0.36, 0.3, 0.27],
            [0.3, 0.25, 0.23],
            [0.34, 0.28, 0.25],
            [0.2; 3],
        ][row]
    });
    for (aside, wide) in [(0.0, 0.012), (0.6, 0.02), (-0.6, 0.02)] {
        let spot = band.spot(2.0, real(COLUMNS) * 0.75 + aside);
        mesh.block(&spot, [0.0; 2], [wide, 0.024, 0.0032], [0.36, 0.3, 0.27]);
    }
    mesh
}

/// A cap of cloth: six pieces that meet below a button, and a peak that has been bent in a pocket.
pub(super) fn cap(form: &Form) -> Mesh {
    let head = Head::new(form);
    let base = head.top - 0.066;
    let low = |angle: f32| base - 0.003 * -around(angle)[2];
    let mut shell = Shell::new(COLUMNS + 1, true);
    let point = |column: usize, part: f32, out: f32| {
        let angle = turn(column);
        let way = around(angle);
        // From the top down along the head: at 0 it is above the middle, at 1 at the band.
        let [sine, cosine] = crate::kit::sine_and_cosine(part * PI * 0.5);
        let from = [head.middle[0], low(angle), head.middle[2]];
        let to = unit(plus(way.map(|n| n * sine), [0.0, 1.0, 0.0], cosine));
        let far = form
            .reach(&[Limb::Head], from, to, 0.17, HAIR + 0.002)
            .unwrap_or(0.07);
        // It stands up at the front, and falls in a little between its seams.
        let front = smooth(0.2, 0.9, -way[2]) * 4.0 * part * (1.0 - part);
        let seam = (real(column % COLUMNS) / real(COLUMNS) * 6.0).fract();
        let slack = 0.006 * 4.0 * part * (1.0 - part) * 4.0 * seam * (1.0 - seam);
        let soft = 0.004 * hills(21, [angle * 1.9, part * 4.0]) * smooth(0.1, 0.4, part);
        plus(from, to, far + out + 0.011 * front + slack + soft)
    };
    let rows = 9;
    for row in 0..=rows {
        shell.row((0..=COLUMNS).map(|column| point(column, real(row) / real(rows), 0.0)));
    }
    shell.row((0..=COLUMNS).map(|column| plus(point(column, 1.0, 0.0), [0.0, -1.0, 0.0], 0.004)));
    shell.row((0..=COLUMNS).map(|column| plus(point(column, 1.0, -0.004), [0.0, 1.0, 0.0], 0.008)));
    let shell = shell.with(head.bone);
    let mut mesh = Mesh::default();
    shell.draw(&mut mesh, [0.0; 2], |row, column| {
        let seam = (real(column % COLUMNS) * 6.0 / real(COLUMNS)).fract();
        let dark = if row > 0 && row < rows && !(0.12..=0.88).contains(&seam) {
            0.8
        } else {
            1.0
        };
        [if row > rows { 0.4 } else { dark }; 3]
    });
    let mut band = Shell::new(COLUMNS + 1, true);
    for (up, out) in [
        (0.026, 0.0),
        (0.0255, 0.0024),
        (0.002, 0.0026),
        (-0.004, 0.0024),
        (-0.005, 0.0),
    ] {
        band.row((0..=COLUMNS).map(|column| {
            let part = 1.0 - (up / 0.13_f32).max(0.0);
            plus(point(column, part, out), [0.0, 1.0, 0.0], up.min(0.0))
        }));
    }
    let band = band.with(head.bone);
    band.draw(&mut mesh, [0.1, 0.1], |row, _| {
        [[0.5; 3], [1.08; 3], [0.9; 3], [1.1; 3], [0.5; 3]][row]
    });
    mesh.button(
        &spot_of(point(0, 0.0, 0.0), [0.0, 1.0, 0.0], shell.weights[0]),
        [0.0; 2],
        0.007,
        [0.9; 3],
    );
    // The peak: bent over the brow, and thick.
    let mut peak = Shell::new(WIDE + 1, false);
    let place = |column: usize, out: f32| {
        let part = real(column) / real(WIDE) * 2.0 - 1.0;
        let angle = -part * 1.02;
        let way = around(angle);
        let from = plus(
            head.middle,
            way,
            head.band(form, low(angle), angle, HAIR + 0.004),
        );
        let far = 0.066 * out * (1.0 - part * part * part * part);
        [
            from[0] + way[0] * far * 0.45,
            low(angle) + 0.002 - 0.35 * far - 0.016 * part * part * out,
            from[2] - far,
        ]
    };
    for out in [0.0, 0.3, 0.6, 0.85, 1.0] {
        peak.row((0..=WIDE).map(|column| place(WIDE - column, out)));
    }
    for (out, down) in [(1.02, 0.002), (1.0, 0.0042), (0.5, 0.004), (0.0, 0.004)] {
        peak.row((0..=WIDE).map(|column| plus(place(WIDE - column, out), [0.0, -1.0, 0.0], down)));
    }
    peak.with(head.bone).draw(&mut mesh, [0.2, 0.0], |row, _| {
        [if row > 5 {
            0.5
        } else if row > 3 {
            1.12
        } else {
            1.0
        }; 3]
    });
    mesh
}

/// Goggles pushed up to the forehead: two cups of metal with dark glass, a bridge, and a strap around the head. The first mesh
/// is of leather and the second of metal.
pub(super) fn goggles(form: &Form) -> [Mesh; 2] {
    let head = Head::new(form);
    // Higher at the front than at the back.
    let high = |angle: f32| head.top - 0.068 + 0.016 * -around(angle)[2];
    let at = |angle: f32, up: f32, out: f32| {
        let y = high(angle) + up;
        let way = around(angle);
        let radius = head.band(form, y, angle, HAIR - 0.004) + out;
        [
            head.middle[0] + way[0] * radius,
            y,
            head.middle[2] + way[2] * radius,
        ]
    };
    let mut leather = Mesh::default();
    let mut strap = Shell::new(COLUMNS + 1, true);
    for (up, out) in [
        (0.0125, -0.001),
        (0.012, 0.002),
        (0.0, 0.0028),
        (-0.012, 0.002),
        (-0.0125, -0.001),
    ] {
        strap.row((0..=COLUMNS).map(|column| at(turn(column), up, out)));
    }
    let strap = strap.with(head.bone);
    strap.draw(&mut leather, [0.0; 2], |row, _| {
        [[0.35; 3], [1.0; 3], [0.92; 3], [1.0; 3], [0.35; 3]][row]
    });
    let mut metal = Mesh::default();
    for side in [-1.0_f32, 1.0] {
        let middle = at(side * 0.36, 0.0, 0.0);
        let front = unit(plus(around(side * 0.3), [0.0, 1.0, 0.0], 0.3));
        let right = unit(super::math::cross(front, [0.0, 1.0, 0.0]));
        let up = super::math::cross(right, front);
        let ring = |wide: f32, deep: f32| {
            (0..=SIDES).map(move |n| {
                // To the left seen from the front, as everywhere.
                let [sine, cosine] =
                    crate::kit::sine_and_cosine(real(n % SIDES) / real(SIDES) * TAU);
                let out = plus(right.map(|n| n * cosine), up, -sine);
                plus(plus(middle, out, wide), front, deep)
            })
        };
        // A soft edge of leather on the skin, then the cup with vents, its rim, and the glass deep in it. The rows go from the
        // skin to the front and in to the middle, so that the outside is outside.
        let mut cup = Shell::new(SIDES + 1, true);
        for (wide, deep) in [(0.028, -0.010), (0.029, 0.000), (0.026, 0.004)] {
            cup.row(ring(wide, deep));
        }
        cup.with(head.bone)
            .draw(&mut leather, [0.1; 2], |_, _| [0.8; 3]);
        let mut rim = Shell::new(SIDES + 1, true);
        for (wide, deep) in [
            (0.022, 0.001),
            (0.022, 0.0078),
            (0.0235, 0.0085),
            (0.0235, 0.0135),
            (0.0215, 0.0152),
            (0.019, 0.0145),
            (0.0175, 0.0105),
            (0.0, 0.0105),
        ] {
            rim.row(ring(wide, deep));
        }
        rim.with(head.bone)
            .draw(&mut metal, [0.0; 2], |row, column| {
                let vent = if row == 1 && column % 4 < 2 { 0.3 } else { 1.0 };
                if row > 5 {
                    [0.13, 0.17, 0.14]
                } else {
                    [vent; 3]
                }
            });
    }
    let mut bridge = spot_of(at(0.0, 0.0, 0.004), around(0.0), strap.weights[0]);
    bridge.right = [-1.0, 0.0, 0.0];
    metal.block(&bridge, [0.0; 2], [0.018, 0.006, 0.005], [0.9; 3]);
    let buckle = spot_of(at(2.2, 0.0, 0.003), around(2.2), strap.weights[0]);
    metal.block(&buckle, [0.0; 2], [0.016, 0.028, 0.003], [0.95; 3]);
    [leather, metal]
}
