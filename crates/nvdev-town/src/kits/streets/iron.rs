// SPDX-License-Identifier: GPL-3.0-only

//! What is made of iron in a street: the grate of a drain, the cover of a manhole, a hydrant.

use super::net::{Dice, Flat, Look, Net, Point, apart, push, shade, wave};
use super::road::{DIRT, asphalt, on_sand, sand};
use super::section::INCH;
use super::signs::heap;
use crate::kit::{Material, Name, Part, Piece, Solid, State, Surface, sine_and_cosine};
use crate::map::noise::smooth;
use crate::write::Turn;

/// Cast iron that has rusted for a long time.
pub(super) const fn iron() -> Surface {
    Surface::new(Material::Rust, State::Worn)
}

fn round(middle: Point, far: f32, count: u8, n: u8) -> Point {
    let [sine, cosine] = sine_and_cosine(f32::from(n) / f32::from(count) * std::f32::consts::TAU);
    [middle[0] + cosine * far, middle[1], middle[2] + sine * far]
}

/// What wheels and feet do to rust: it is brown and nearly black, and no longer red.
pub(super) const WORN: [f32; 3] = [0.52, 0.80, 1.0];

/// Asphalt or sand that rises from the road to something that lies in it, with a rough outer edge.
fn collar(part: &mut Part, inner: &[Flat], wide: f32, high: f32, light: f32, seed: u32) {
    let mut points: Vec<Flat> = inner.to_vec();
    let count = inner.len();
    let on = |n: usize, far: f32| {
        let at = inner[n % count];
        let long = apart(at, [0.0; 2]);
        at.map(|part| part * (1.0 + far / long))
    };
    for n in 0..count {
        let rough = 1.0 + 0.35 * wave(on(n, 0.0), 0.11, seed);
        points.push(on(n, wide * 0.55 * rough));
        points.push(on(n, wide * rough));
    }
    let first = count;
    let height = |at: Flat| {
        let place = points.iter().position(|other| apart(*other, at) < 1e-4);
        match place {
            Some(n) if n < first => high,
            Some(n) if (n - first).is_multiple_of(2) => high * 0.72,
            _ => -0.006,
        }
    };
    let net = Net::over(&points, height, |at| {
        // Only around it.
        let ring = inner
            .iter()
            .map(|other| apart(*other, at))
            .fold(9.0, f32::min);
        let far = inner
            .iter()
            .map(|other| apart(*other, [0.0; 2]))
            .fold(0.0, f32::max);
        apart(at, [0.0; 2]) > far * 0.985 || ring > 0.0 && !surrounded(inner, at)
    });
    let look = |at: Point| Look {
        uv: part_uv([at[0], at[2]]),
        tint: shade(
            [1.0, 0.98, 0.95],
            light + 0.06 * wave([at[0], at[2]], 0.1, seed),
            1.0,
        ),
    };
    net.draw(part, look, |_| true, |_| None);
}

fn part_uv(at: Flat) -> [f32; 2] {
    asphalt(State::Worn).uv(at[0] + 0.9, at[1] + 2.2)
}

/// Whether a place is within an outline without hollows.
fn surrounded(outline: &[Flat], at: Flat) -> bool {
    let count = outline.len();
    let side = |n: usize| {
        let [a, b] = [outline[n], outline[(n + 1) % count]];
        (b[0] - a[0]) * (at[1] - a[1]) - (b[1] - a[1]) * (at[0] - a[0])
    };
    (0..count).all(|n| side(n) >= 0.0) || (0..count).all(|n| side(n) <= 0.0)
}

/// Dark places in iron are tints, as nobody looks into a drain from above.
fn dark(part: &mut Part, corners: &[Point]) {
    let first = part.at.len();
    part.tint.resize(first, [255; 4]);
    part.flat(corners);
    for tint in &mut part.tint[first..] {
        *tint = shade([0.05; 3], 1.0, 1.0);
    }
}

fn tinted_from(part: &mut Part, first: usize, colour: [f32; 3], light: f32) {
    part.tint.resize(part.at.len(), [255; 4]);
    for tint in &mut part.tint[first..] {
        *tint = shade(colour, light, 1.0);
    }
}

/// The grate of a drain in the gutter: 2 feet along the kerb, which is behind it at +Z, and 1 foot 4 across. Its middle is
/// at 0, 0.
pub(super) fn drain(name: Name, seed: u32) -> Piece {
    let state = name.state;
    let mut dice = Dice::new(seed);
    let half = [12.0 * INCH, 8.0 * INCH];
    let mut part = Part::new(iron());
    let floor = 0.006;
    let [x, z] = half;
    dark(
        &mut part,
        &[
            [-x, floor, z],
            [x, floor, z],
            [x, floor, -z],
            [-x, floor, -z],
        ],
    );
    let first = part.at.len();
    let rim = 1.5 * INCH;
    let top = 0.022;
    for (middle, size) in [
        ([0.0, -z + rim * 0.5], [x, rim * 0.5]),
        ([0.0, z - rim * 0.5], [x, rim * 0.5]),
        ([-x + rim * 0.5, 0.0], [rim * 0.5, z - rim]),
        ([x - rim * 0.5, 0.0], [rim * 0.5, z - rim]),
    ] {
        part.block(
            [middle[0], top * 0.5, middle[1]],
            [size[0], top * 0.5, size[1]],
            0.004,
        );
    }
    tinted_from(&mut part, first, WORN, 0.75);
    // Bars across the way of the water, and one along it that holds them. In a broken one some are gone.
    let first = part.at.len();
    let bars = 11_u8;
    for n in 0..bars {
        let gone = matches!(state, State::Broken | State::Ruined) && dice.part() < 0.25;
        let at = (f32::from(n) + 0.5) / f32::from(bars) * 2.0 - 1.0;
        if !gone {
            part.block(
                [at * (x - rim), 0.012, 0.0],
                [0.0085, 0.006, z - rim],
                0.002,
            );
        }
    }
    part.block([0.0, 0.010, 0.0], [x - rim, 0.004, 0.012], 0.0);
    tinted_from(&mut part, first, WORN, 0.95);
    let mut around = Part::new(sand());
    let corners = [
        [-x, -z],
        [0.0, -z],
        [x, -z],
        [x, 0.0],
        [x, z],
        [0.0, z],
        [-x, z],
        [-x, 0.0],
    ];
    ground_in(&mut around, &corners, 0.12, state, seed);
    let mut piece = Piece::new(name);
    piece.near = vec![part, around];
    piece
}

/// Dirt around something that lies in the road, solid at it and gone further out, and leaves in it.
fn ground_in(part: &mut Part, inner: &[Flat], wide: f32, state: State, seed: u32) {
    let solid = match state {
        State::Kept => 0.45,
        State::Worn => 0.7,
        State::Broken | State::Ruined => 0.95,
    };
    let count = inner.len();
    let mut rows: Vec<[u32; 3]> = Vec::new();
    for at in inner {
        let long = apart(*at, [0.0; 2]);
        let rough = 1.0 + 0.5 * wave(*at, 0.13, seed);
        rows.push(
            [
                (-0.01, 1.0),
                (0.45 * wide * rough, 0.6),
                (wide * rough, 0.0),
            ]
            .map(|(far, part_of)| {
                let on = at.map(|n| n * (1.0 + far / long));
                let look = Look {
                    uv: on_sand(on),
                    tint: shade(DIRT.map(|n| 1.75 * n), 1.0, solid * part_of),
                };
                push(part, [on[0], 0.0075, on[1]], [0.0, 1.0, 0.0], look)
            }),
        );
    }
    for n in 0..count {
        let [a, b] = [rows[n], rows[(n + 1) % count]];
        for k in 0..2 {
            let four = [a[k], a[k + 1], b[k + 1], b[k]];
            let [p, q, r] = [four[0], four[1], four[2]].map(|n| part.at[n as usize]);
            let up = (q[2] - p[2]) * (r[0] - p[0]) - (q[0] - p[0]) * (r[2] - p[2]);
            let order = if up > 0.0 {
                four
            } else {
                [four[3], four[2], four[1], four[0]]
            };
            part.triangles.push([order[0], order[1], order[2]]);
            part.triangles.push([order[0], order[2], order[3]]);
        }
    }
}

/// The cover of a manhole, 24 inches wide in its ring, with a collar of newer asphalt around it. Its middle is at 0, 0.
pub(super) fn manhole(name: Name, seed: u32) -> Piece {
    let state = name.state;
    let mut part = Part::new(iron());
    let sides = 24_u8;
    let cover = 12.0 * INCH;
    let ring = |far: f32, up: f32| -> Vec<Point> {
        (0..sides)
            .map(|n| round([0.0, up, 0.0], far, sides, n))
            .collect()
    };
    let band = |part: &mut Part, inside: &[Point], outside: &[Point]| {
        for n in 0..usize::from(sides) {
            let on = (n + 1) % usize::from(sides);
            part.flat(&[inside[n], inside[on], outside[on], outside[n]]);
        }
    };
    // The cover with its raised squares, the groove, the ring.
    let first = part.at.len();
    let mut top = ring(cover - 0.006, 0.014);
    top.reverse();
    part.flat(&top);
    band(&mut part, &ring(cover - 0.006, 0.014), &ring(cover, 0.011));
    tinted_from(&mut part, first, WORN, 0.6);
    let first = part.at.len();
    band(&mut part, &ring(cover, 0.007), &ring(cover + 0.012, 0.007));
    tinted_from(&mut part, first, [0.06; 3], 1.0);
    let first = part.at.len();
    band(
        &mut part,
        &ring(cover + 0.012, 0.016),
        &ring(cover + 0.055, 0.016),
    );
    band(
        &mut part,
        &ring(cover + 0.055, 0.016),
        &ring(cover + 0.065, 0.002),
    );
    tinted_from(&mut part, first, WORN, 0.8);
    let first = part.at.len();
    let step = 0.062;
    for column in -4_i8..=4 {
        for row in -4_i8..=4 {
            let at = [f32::from(column) * step, f32::from(row) * step];
            let far = apart(at, [0.0; 2]);
            // Two holes for the hook.
            let hook = row == 0 && (column == 4 || column == -4);
            if far > cover - 0.045 || hook {
                continue;
            }
            let half = 0.021;
            let up = 0.0185;
            let [x, z] = at;
            let corners = [[-half, half], [half, half], [half, -half], [-half, -half]];
            let high = corners.map(|[a, b]| [x + a, up, z + b]);
            let low = corners.map(|[a, b]| [x + a * 1.22, 0.0142, z + b * 1.22]);
            part.flat(&high);
            for n in 0..4 {
                let on = (n + 1) % 4;
                part.flat(&[low[n], low[on], high[on], high[n]]);
            }
        }
    }
    tinted_from(&mut part, first, WORN, 1.0);
    for side in [-1.0, 1.0] {
        let x = side * 4.0 * step;
        dark(
            &mut part,
            &[
                [x - 0.018, 0.0146, 0.009],
                [x + 0.018, 0.0146, 0.009],
                [x + 0.018, 0.0146, -0.009],
                [x - 0.018, 0.0146, -0.009],
            ],
        );
    }
    let mut around = Part::new(asphalt(state));
    let inner: Vec<Flat> = ring(cover + 0.060, 0.0)
        .iter()
        .map(|at| [at[0], at[2]])
        .collect();
    collar(&mut around, &inner, 0.17, 0.012, 0.72, seed);
    let mut piece = Piece::new(name);
    piece.near = vec![part, around];
    piece
}

/// A hydrant, 30 inches high, whose large nozzle looks to the street along -Z.
pub(super) fn hydrant(name: Name, seed: u32) -> Piece {
    let state = name.state;
    let mut dice = Dice::new(seed);
    let wear = if state == State::Kept {
        State::Worn
    } else {
        State::Broken
    };
    // Yellow paint with a red cap, as tints of one white.
    let paint = Surface::new(Material::PaintedMetal, wear).colour([196, 154, 62]);
    let mut part = Part::new(paint);
    let y = |up: f32, far: f32| ([0.0, up, 0.0], far);
    // The barrel with its flange at the ground, the bonnet, and the nut on top.
    part.tube(
        &[
            y(-0.05, 0.088),
            y(0.05, 0.088),
            y(0.05, 0.135),
            y(0.078, 0.135),
            y(0.082, 0.130),
            y(0.082, 0.092),
            y(0.10, 0.088),
            y(0.42, 0.088),
            y(0.44, 0.098),
            y(0.50, 0.100),
            y(0.52, 0.128),
            y(0.548, 0.128),
            y(0.552, 0.122),
        ],
        18,
    );
    let first = part.at.len();
    part.tube(
        &[
            y(0.550, 0.118),
            y(0.575, 0.112),
            y(0.62, 0.096),
            y(0.655, 0.068),
            y(0.675, 0.040),
            y(0.680, 0.030),
            y(0.700, 0.030),
            y(0.704, 0.022),
        ],
        18,
    );
    part.tube(&[y(0.70, 0.019), y(0.742, 0.015), y(0.744, 0.0)], 5);
    tinted_from(&mut part, first, [0.92, 0.50, 0.55], 0.9);
    // Three nozzles with their caps. Of a broken one a cap is gone.
    let lost = matches!(state, State::Broken | State::Ruined);
    for (number, (quarter, far)) in (0_u8..).zip([(0.0, 0.060), (1.0, 0.040), (-1.0, 0.040)]) {
        let first = part.at.len();
        let out = |from: f32, wide: f32| ([0.0, 0.0, -from], wide);
        let gone = lost && number == 1;
        let mut way = vec![
            out(0.05, far * 0.92),
            out(0.120, far * 0.92),
            out(0.120, far * 1.22),
            out(0.135, far * 1.22),
        ];
        if gone {
            way.extend([out(0.135, far * 0.86), out(0.09, far * 0.80)]);
        } else {
            way.extend([
                out(0.137, far * 1.12),
                out(0.165, far * 1.06),
                out(0.175, far * 0.85),
                out(0.176, 0.017),
                out(0.205, 0.014),
            ]);
        }
        part.tube(&way, if number == 0 { 14 } else { 12 });
        let turn = Turn::new([0.0, quarter * std::f32::consts::FRAC_PI_2, 0.0]);
        let up = if number == 0 { 0.36 } else { 0.40 };
        part.turn_from(first, [0.0, up, 0.0], &turn);
        part.tint.resize(part.at.len(), [255; 4]);
    }
    // Bolts of both flanges.
    for (up, far) in [(0.080, 0.113), (0.550, 0.110)] {
        for n in 0..8_u8 {
            let at = round([0.0, up, 0.0], far, 8, n);
            part.tube(&[(at, 0.011), ([at[0], at[1] + 0.012, at[2]], 0.010)], 6);
        }
    }
    part.tint.resize(part.at.len(), [255; 4]);
    // Dirt at the foot, and the colour goes where the sun and hands are.
    for (at, tint) in part.at.iter().zip(&mut part.tint) {
        let foot = 1.0 - smooth(at[1], 0.02, 0.22);
        let shadow = if at[1] < 0.05 { 0.75 } else { 1.0 };
        let dirt = [0.30, 0.38, 0.42].map(|n| 1.0 - n * foot);
        for n in 0..3 {
            let from = f32::from(tint[n]) / 255.0;
            tint[n] = shade([from * dirt[n] * shadow; 3], 1.0, 1.0)[n];
        }
    }
    let lean = match state {
        State::Kept => 0.01,
        State::Worn => 0.03,
        State::Broken => 0.09,
        State::Ruined => 0.30,
    };
    let turn = Turn::new([dice.between(-0.6, 0.6) * lean, 0.0, lean]);
    part.turn_from(0, [0.0; 3], &turn);
    let mut piece = Piece::new(name);
    piece.near = vec![part];
    piece.near.extend(heap(0.42, 0.045, seed + 3));
    piece.solid = vec![Solid::Box {
        centre: [0.0, 0.36, 0.0],
        half: [0.12, 0.36, 0.12],
        yaw: 0.0,
    }];
    piece
}
