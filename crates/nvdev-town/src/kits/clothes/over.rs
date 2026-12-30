// SPDX-License-Identifier: GPL-3.0-only

//! Flat things that lie over other clothes: straps over the shoulders, the bib of an overall, an apron.

use std::f32::consts::PI;

use super::form::{Form, Limb, Weights};
use super::garments::Dress;
use super::math::{V, around, cross, curve, hills, less, mix, plus, real, smooth, unit};
use super::mesh::Mesh;
use super::shell::Shell;

const ALL: &[Limb] = &[Limb::Trunk, Limb::Left, Limb::Right];

/// A tape along a line of places, each with the way out of the body there.
pub(super) fn tape(
    mesh: &mut Mesh,
    line: &[(V, V)],
    [wide, thick]: [f32; 2],
    tint: V,
    moves: impl Fn(V) -> Weights,
) {
    let profile = [
        (-0.5, -0.0008, 0.5),
        (-0.47, thick * 0.75, 1.1),
        (0.0, thick, 0.98),
        (0.47, thick * 0.75, 1.1),
        (0.5, -0.0008, 0.5),
    ];
    let mut shell = Shell::new(profile.len(), false);
    for (number, (at, out)) in line.iter().enumerate() {
        let [before, after] = [number.saturating_sub(1), (number + 1).min(line.len() - 1)];
        let way = unit(less(line[after].0, line[before].0));
        let left = unit(cross(way, *out));
        let out = unit(cross(left, way));
        shell.row(profile.map(|(aside, high, _)| plus(plus(*at, left, aside * wide), out, high)));
    }
    shell.weights = shell.at.iter().map(|at| moves(*at)).collect();
    shell.draw(mesh, [0.07, 0.0], |_, column| {
        tint.map(|n| n * profile[column].2)
    });
}

/// No spot is much nearer than those beside it: what is stiff goes over a hollow and not into it.
fn stiff(far: &[f32], round: usize) -> Vec<f32> {
    let near = |n: usize| n.saturating_sub(round)..(n + round + 1).min(far.len());
    let most: Vec<f32> = (0..far.len())
        .map(|n| far[near(n)].iter().copied().fold(0.0, f32::max))
        .collect();
    (0..far.len())
        .map(|n| {
            let all = &most[near(n)];
            all.iter().sum::<f32>() / real(all.len())
        })
        .collect()
}

/// The way of a strap from the front over the shoulder to the back: how far beside the middle it is where it begins, on the
/// shoulder and where it ends, and the heights of both ends.
pub(super) fn over_shoulder(
    dress: &Dress,
    aside: [f32; 3],
    [front, back]: [f32; 2],
    off: f32,
) -> Vec<(V, V)> {
    let form = dress.form;
    let arm = form.sides[1].arm;
    let middle = mix(form.neck[2], arm[2], 0.5);
    let turn = arm[1] - 0.035;
    let mut rays: Vec<(V, V)> = Vec::new();
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a strap is a metre long"
    )]
    let steps = |from: f32| (((turn - from) / 0.028).ceil() as usize).max(2);
    let count = steps(front);
    for n in 0..count {
        let part = real(n) / real(count);
        rays.push((
            [
                mix(aside[0], aside[1], part),
                mix(front, turn, part),
                middle,
            ],
            [0.0, 0.0, -1.0],
        ));
    }
    for n in 0..=10_usize {
        let [sine, cosine] = crate::kit::sine_and_cosine(real(n) / 10.0 * PI);
        rays.push(([aside[1], turn, middle], [0.0, sine, -cosine]));
    }
    let count = steps(back);
    for n in 1..=count {
        let part = real(n) / real(count);
        rays.push((
            [mix(aside[1], aside[2], part), mix(turn, back, part), middle],
            [0.0, 0.0, 1.0],
        ));
    }
    let far: Vec<f32> = rays
        .iter()
        .map(|(from, way)| {
            let far = form.reach(ALL, *from, *way, 0.22, 0.0).unwrap_or(0.08);
            far.max(dress.worn.reach(*from, *way, 0.26)) + off
        })
        .collect();
    // It is pulled tight: it lies on what stands out and spans what is hollow.
    let near = |n: usize| &far[n.saturating_sub(1)..(n + 2).min(far.len())];
    let far: Vec<f32> = (0..far.len())
        .map(|n| far[n].max(near(n).iter().sum::<f32>() / real(near(n).len())))
        .collect();
    rays.iter()
        .zip(far)
        .map(|((from, way), far)| (plus(*from, *way, far), *way))
        .collect()
}

/// The piece before the chest of an overall, from the waistband up. Its first row is the upper edge.
pub(super) fn bib(dress: &Dress, waist: f32, high: f32, wide: [f32; 2]) -> Shell {
    const ROWS: usize = 11;
    const COLUMNS: usize = 12;
    let form = dress.form;
    let middle = mix(form.neck[2], form.sides[1].arm[2], 0.5);
    let mut far: Vec<Vec<f32>> = Vec::new();
    let place = |row: usize, column: usize| {
        let down = real(row) / real(ROWS);
        let half = mix(wide[0], wide[1], smooth(0.1, 1.0, down));
        let aside = half * (2.0 * real(column) / real(COLUMNS) - 1.0);
        [aside, waist + high * (1.0 - down), middle]
    };
    for row in 0..=ROWS {
        let line: Vec<f32> = (0..=COLUMNS)
            .map(|column| {
                let from = place(row, column);
                let far = form
                    .reach(ALL, from, [0.0, 0.0, -1.0], 0.30, 0.0)
                    .unwrap_or(0.1);
                far.max(dress.worn.reach(from, [0.0, 0.0, -1.0], 0.34)) + 0.0035
            })
            .collect();
        far.push(stiff(&line, 2));
    }
    let mut shell = Shell::new(COLUMNS + 1, false);
    for row in 0..=ROWS {
        shell.row((0..=COLUMNS).map(|column| {
            let up: Vec<f32> = (row.saturating_sub(2)..(row + 3).min(ROWS + 1))
                .map(|row| far[row][column])
                .collect();
            let far = far[row][column].max(up.iter().sum::<f32>() / real(up.len()));
            // It falls away a little at its upper corners.
            let fold = 0.002 * hills(91, [real(column) * 0.5, real(row) * 0.35]);
            plus(place(row, column), [0.0, 0.0, -1.0], far + fold)
        }));
    }
    shell.weights = shell
        .at
        .iter()
        .map(|at| dress.worn.weights(form, *at))
        .collect();
    shell
}

/// An apron that is tied around the waist: how high its band is, where it ends, and how far around it goes.
pub(super) fn apron(mesh: &mut Mesh, dress: &Dress, [top, end]: [f32; 2], half: f32) -> Shell {
    const ROWS: usize = 20;
    const COLUMNS: usize = 22;
    let form = dress.form;
    let middle = [0.0, 0.0, form.hip[2]];
    let radii: Vec<Vec<f32>> = (0..=ROWS)
        .map(|row| {
            let y = mix(top, end, real(row) / real(ROWS));
            let line: Vec<f32> = (0..=COLUMNS)
                .map(|column| {
                    dress
                        .worn
                        .radius(middle, y, half * (2.0 * real(column) / real(COLUMNS) - 1.0))
                })
                .collect();
            stiff(&line, 1)
        })
        .collect();
    let mut shell = Shell::new(COLUMNS + 1, false);
    for row in 0..=ROWS {
        let down = real(row) / real(ROWS);
        shell.row((0..=COLUMNS).map(|column| {
            let angle = half * (2.0 * real(column) / real(COLUMNS) - 1.0);
            let above = row.saturating_sub(1);
            // Gathers below the band, which open further down.
            let fold =
                0.007 * smooth(0.0, 0.35, down) * hills(93, [angle * 5.0, down * 1.2]).max(-0.4);
            let far = radii[row][column].max(radii[above][column] - 0.004) + 0.005 + fold;
            let way = around(angle);
            let lower = 0.012 * hills(95, [angle * 2.0, 0.0]) * down;
            [
                middle[0] + way[0] * far,
                mix(top, end, down) + lower,
                middle[2] + way[2] * far,
            ]
        }));
    }
    shell.weights = shell
        .at
        .iter()
        .map(|at| dress.worn.weights(form, *at))
        .collect();
    shell.draw(mesh, [half * 0.2, 0.0], |row, column| {
        let edge = row == ROWS || column == 0 || column == COLUMNS;
        [if edge { 0.82 } else { 1.0 }; 3]
    });
    // The hem along its sides and its lower end.
    let sides = |column: usize, inner: usize| -> Vec<(V, V)> {
        (0..=ROWS)
            .map(|row| {
                let [edge, beside] =
                    [column, inner].map(|column| shell.at[row * (COLUMNS + 1) + column]);
                (
                    plus(edge, less(beside, edge), 0.35),
                    around(half * (2.0 * real(column) / real(COLUMNS) - 1.0)),
                )
            })
            .collect()
    };
    let moves = |at: V| dress.worn.weights(form, at);
    for (column, inner) in [(0, 1), (COLUMNS, COLUMNS - 1)] {
        tape(
            mesh,
            &sides(column, inner),
            [0.014, 0.0014],
            [1.0; 3],
            moves,
        );
    }
    let last: Vec<(V, V)> = (0..=COLUMNS)
        .map(|column| {
            let at = shell.at[ROWS * (COLUMNS + 1) + column];
            (
                plus(at, [0.0, 1.0, 0.0], 0.008),
                around(half * (2.0 * real(column) / real(COLUMNS) - 1.0)),
            )
        })
        .collect();
    tape(mesh, &last, [0.018, 0.0014], [1.0; 3], moves);
    shell
}

/// A band around the waist over all that is worn there, and its ends that hang from a knot at the back.
pub(super) fn tied(mesh: &mut Mesh, dress: &Dress, y: f32, wide: f32) {
    const COLUMNS: usize = 40;
    let form = dress.form;
    let middle = [0.0, 0.0, form.hip[2]];
    let angle = |n: usize| real(n % COLUMNS) / real(COLUMNS) * std::f32::consts::TAU;
    let far: Vec<f32> = (0..COLUMNS)
        .map(|n| dress.worn.radius(middle, y, angle(n)))
        .collect();
    let twice: Vec<f32> = far.iter().chain(&far).chain(&far).copied().collect();
    let far = stiff(&twice, 2);
    let spot = |n: usize, y: f32, more: f32| {
        let way = around(angle(n));
        (
            [
                middle[0] + way[0] * (far[COLUMNS + n % COLUMNS] + more),
                y,
                middle[2] + way[2] * (far[COLUMNS + n % COLUMNS] + more),
            ],
            way,
        )
    };
    let line: Vec<(V, V)> = (0..=COLUMNS).map(|n| spot(n, y, 0.0045)).collect();
    let moves = |at: V| dress.worn.weights(form, at);
    tape(mesh, &line, [wide, 0.002], [1.0; 3], moves);
    let back = COLUMNS / 2;
    let (knot, out) = spot(back, y, 0.010);
    for (aside, long) in [(0.035_f32, 0.24), (-0.03, 0.20)] {
        let ends: Vec<(V, V)> = (0..=6)
            .map(|n| {
                let down = real(n) / 6.0;
                let y = y - long * down;
                let far = dress.worn.radius(middle, y, PI) + 0.008;
                let away = curve(
                    &[(0.0, knot[2] - middle[2]), (0.3, far + 0.01), (1.0, far)],
                    down,
                );
                (
                    [aside * smooth(0.0, 0.7, down), y, middle[2] + away.max(far)],
                    out,
                )
            })
            .collect();
        tape(mesh, &ends, [wide * 0.8, 0.0015], [0.95; 3], moves);
    }
    for (aside, turned) in [(0.03, 0.02), (-0.03, 0.012)] {
        let bow = [
            (0.0, 0.0, 0.0),
            (aside, turned, 0.012),
            (aside * 1.9, turned * 0.4, 0.016),
            (aside, -turned, 0.010),
            (0.0, 0.0, 0.004),
        ];
        let bow: Vec<(V, V)> = bow
            .iter()
            .map(|(x, up, away)| ([knot[0] + x, knot[1] + up, knot[2] + away], out))
            .collect();
        tape(mesh, &bow, [wide * 0.7, 0.0015], [0.98; 3], moves);
    }
}

/// How low the lowest of a form's shoulders is, for straps that begin below them.
pub(super) fn chest(form: &Form) -> f32 {
    form.sides[1].arm[1] - 0.135
}
