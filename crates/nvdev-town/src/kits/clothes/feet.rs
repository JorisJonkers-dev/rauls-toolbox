// SPDX-License-Identifier: GPL-3.0-only

//! Boots and shoes: an upper of leather that is drawn over the foot, a sole with a heel, laces.

use std::f32::consts::PI;

use super::form::{Form, Limb};
use super::math::{V, around, hills, less, long, mix, plus, real, smooth, unit};
use super::mesh::Mesh;
use super::shell::{Shell, copy, turned};

const COLUMNS: usize = 32;
/// The rows from the last one of the shaft down to the sole.
const FAN: usize = 10;

/// How a shoe is made.
#[derive(Debug, Clone, Copy)]
pub(super) struct Last {
    /// How high it goes.
    pub(super) top: f32,
    /// How many rows its shaft has.
    pub(super) shaft: usize,
    /// How many crossings of the laces there are, and how many rows from one to the next.
    pub(super) laces: (usize, f32),
    /// How deep the folds are that walking has made.
    pub(super) folds: f32,
}

fn angle(column: usize) -> f32 {
    real(column % COLUMNS) / real(COLUMNS) * 2.0 * PI
}

/// Both shoes of a pair.
pub(super) fn pair(form: &Form, last: Last) -> Mesh {
    let mut mesh = Mesh::default();
    for side in 0..2 {
        one(&mut mesh, form, side, last);
    }
    mesh
}

/// How far the skin of a foot is. It looks far enough to find the toes, and not so far that it finds the other foot.
fn reach(form: &Form, from: V, way: V, gap: f32) -> Option<f32> {
    let front = (-way[2]).max(0.0);
    form.reach(
        &[Limb::Trunk],
        from,
        way,
        mix(0.105, 0.25, front * front),
        gap,
    )
}

/// The outline of the sole: the widest that the foot is anywhere near the ground, and round over the toes.
fn outline(form: &Form, foot: V) -> Vec<f32> {
    let mut sole: Vec<f32> = (0..=COLUMNS)
        .map(|column| {
            let way = around(angle(column));
            let at =
                |y: f32| reach(form, [foot[0], y, foot[2]], way, 0.012).unwrap_or(0.04) - 0.005;
            [0.012, 0.022, 0.034, 0.05]
                .map(at)
                .into_iter()
                .fold(0.036, f32::max)
        })
        .collect();
    for _ in 0..3 {
        let before = sole.clone();
        for column in 0..=COLUMNS {
            let [a, b] = [(column + COLUMNS - 1) % COLUMNS, (column + 1) % COLUMNS];
            // Only outwards: a shoe is as wide as the widest of a foot.
            sole[column] = mix(before[column], f32::midpoint(before[a], before[b]), 0.5)
                .max(before[column] - 0.002);
        }
    }
    sole
}

fn one(mesh: &mut Mesh, form: &Form, side: usize, last: Last) {
    let [_, knee, foot] = form.leg(side);
    let seed = 40 + u32::try_from(side).unwrap_or(0);
    let sole = outline(form, foot);
    let mut upper = Shell::new(COLUMNS + 1, true);
    for row in 0..=last.shaft {
        let y = mix(
            last.top,
            0.118_f32.min(last.top),
            real(row) / real(last.shaft),
        );
        let part = ((y - foot[1]) / (knee[1] - foot[1])).clamp(0.0, 1.0);
        let middle = [mix(foot[0], knee[0], part), y, mix(foot[2], knee[2], part)];
        upper.row((0..=COLUMNS).map(|column| {
            let way = around(angle(column));
            let fold = hills(seed, [angle(column) * 1.3, y * 34.0]) * last.folds;
            let far = reach(form, middle, way, 0.0075).unwrap_or(0.045);
            plus(
                middle,
                way,
                far + fold * (1.0 - smooth(0.13, 0.24, y)).max(0.25),
            )
        }));
    }
    let from = [foot[0], 0.034, foot[2]];
    let start: Vec<V> = upper.at[upper.at.len() - COLUMNS - 1..].to_vec();
    for row in 1..=FAN {
        let part = real(row) / real(FAN);
        upper.row((0..=COLUMNS).map(|column| {
            let way = around(angle(column));
            // The way from the shaft to the edge of the sole. Where the foot is further out, it pushes the leather there.
            let edge = plus([from[0], 0.021, from[2]], way, sole[column]);
            let to = less(
                [0, 1, 2].map(|n| mix(start[column][n], edge[n], part)),
                from,
            );
            let far = long(to);
            let to = unit(to);
            let skin = reach(form, from, to, 0.011).unwrap_or(0.0) - 0.004;
            // Over the toes it is a round cap.
            let cap = far + 0.018 * (part * (1.0 - part) * 4.0) * smooth(0.45, 0.95, part);
            let fold = hills(seed + 2, [angle(column) * 2.0, part * 7.0])
                * last.folds
                * 0.5
                * (1.0 - part);
            plus(from, to, skin.max(cap) + fold)
        }));
    }
    upper.relax(0.5, 2);
    let upper = upper.on(form, &[Limb::Trunk]);
    let first = upper.high() - FAN - 1;
    upper.draw(mesh, [0.0, 0.0], |row, column| {
        let below = real(row) - real(first);
        // Its upper edge is doubled, and a cap over the toes has a seam.
        let ends = if row == 0 { 1.15 } else { 1.0 };
        let toes = around(angle(column))[2] < -0.88 && row == first + 7;
        let low = smooth(real(FAN) - 2.0, real(FAN), below);
        [ends * if toes { 0.6 } else { 1.0 } * (1.0 - 0.3 * low); 3]
    });
    // Its inside, as deep as one sees into it.
    let mut inside = Shell::new(COLUMNS + 1, true);
    for (row, in_by) in [(2, 0.004), (0, 0.003), (0, 0.0)] {
        let id = |column: usize| row * (COLUMNS + 1) + column;
        inside.row(
            (0..=COLUMNS).map(|column| plus(upper.at[id(column)], around(angle(column)), -in_by)),
        );
    }
    inside
        .on(form, &[Limb::Trunk])
        .draw(mesh, [0.2, 0.2], |row, _| {
            [[0.25; 3], [0.7; 3], [1.0; 3]][row]
        });
    // The sole: a welt that stands out, a groove below it, and a heel.
    let mut below = Shell::new(COLUMNS + 1, true);
    for (y, out) in [
        (0.0225, -0.001),
        (0.0225, 0.0055),
        (0.0165, 0.0062),
        (0.0155, 0.0035),
        (0.0010, 0.0042),
        (0.0002, 0.0),
    ] {
        below.row((0..=COLUMNS).map(|column| {
            let way = around(angle(column));
            let at = plus([from[0], y, from[2]], way, sole[column] + out);
            // Between the ball and the heel the sole is narrow and does not touch the ground.
            let back = at[2] - from[2];
            let arch = smooth(-0.075, -0.045, back)
                * (1.0 - smooth(-0.012, -0.002, back))
                * (1.0 - smooth(0.012, 0.02, y));
            plus(plus(at, way, -0.007 * arch), [0.0, 1.0, 0.0], 0.006 * arch)
        }));
    }
    below.row((0..=COLUMNS).map(|_| [from[0], 0.0, from[2] - 0.03]));
    let tints = [
        [0.5, 0.42, 0.36],
        [0.6, 0.5, 0.42],
        [0.45, 0.4, 0.36],
        [0.2; 3],
        [0.28; 3],
        [0.2; 3],
        [0.2; 3],
    ];
    below
        .on(form, &[Limb::Trunk])
        .draw(mesh, [0.4, 0.4], |row, _| tints[row]);
    laces(mesh, &upper, last);
}

/// Laces that cross over the tongue, from the top down to where the foot bends.
fn laces(mesh: &mut Mesh, upper: &Shell, last: Last) {
    let (count, step) = last.laces;
    for number in 0..count {
        let row = 0.55 + real(number) * step;
        for (sign, high) in [(1.0, 0.0012), (-1.0, 0.0034)] {
            // The front is where the columns begin and end.
            let mut spot = upper.spot(row, 0.0);
            spot.at = plus(spot.at, spot.normal, high);
            let spot = turned(spot, sign * 0.32);
            mesh.block(
                &spot,
                [0.1, 0.1],
                [0.036, 0.0042, 0.0026],
                [0.42, 0.38, 0.33],
            );
        }
        for side in [1.05, real(COLUMNS) - 1.05] {
            mesh.block(
                &upper.spot(row, side),
                [0.0, 0.0],
                [0.0075, 0.0075, 0.0018],
                [0.8, 0.72, 0.5],
            );
        }
    }
}

/// Socks or stockings up to a height.
pub(super) fn socks(mesh: &mut Mesh, form: &Form, top: f32, off: f32) {
    copy(
        mesh,
        form,
        off,
        [1.0; 3],
        |at, _| at[1] < top && at[1] > 0.05,
        |at| [at[0] + at[2], -at[1]],
    );
}
