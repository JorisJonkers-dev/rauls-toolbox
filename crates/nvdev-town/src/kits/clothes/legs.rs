// SPDX-License-Identifier: GPL-3.0-only

//! Trousers: two legs that are one ring at the waist, and a seam between them that goes from the front to the back.

use super::cloth::{Cloth, Hang, Stuff};
use super::crease;
use super::form::{Form, Limb, SIDES};
use super::math::{V, around, between, curve, less, mix, plus, real, smooth};
use crate::kit::sine_and_cosine;

/// How trousers are cut. All girths are measured on the garment.
#[derive(Debug, Clone, Copy)]
pub(super) struct Cut {
    /// The waistband's upper edge above the crotch.
    pub(super) rise: f32,
    /// How much wider than the body the seat is.
    pub(super) seat: f32,
    /// How far around one leg is below the crotch, at the knee and at its end, for each metre around the hips.
    pub(super) girths: [f32; 3],
    /// How high above the ground they end.
    pub(super) end: f32,
    /// How many times longer than the way the legs are.
    pub(super) long: f32,
    pub(super) stuff: Stuff,
    /// How deep the folds are that it begins with.
    pub(super) folds: f32,
    pub(super) seed: u32,
    /// How far they stay from the skin.
    pub(super) gap: f32,
}

/// How far below the crotch the fork is.
pub(super) const DROP: f32 = 0.018;

/// How many points the ring of the waist has, and how many the seam between the legs has within its ends.
const WAIST: usize = 36;
const FORK: usize = 9;
const HALF: usize = WAIST / 2;
/// The points of a ring of a leg.
const LEG: usize = HALF + FORK + 1;
const UPPER: usize = 8;
const LOWER: usize = 28;

/// The panels, each from the waist or the fork down.
#[derive(Debug, Clone, Copy)]
pub(super) struct Side {
    /// Above the fork: the front, then the back.
    pub(super) upper: [usize; 2],
    /// The leg: the front, then the back.
    pub(super) leg: [usize; 2],
}

/// Trousers that hang.
pub(super) struct Legs {
    pub(super) cloth: Cloth,
    /// Left, then right.
    pub(super) sides: [Side; 2],
    /// The height of the upper edge.
    pub(super) top: f32,
    /// The seams in the middle, at the front and at the back: each point with the ones beside it.
    pub(super) middle: [Vec<[u32; 3]>; 2],
}

/// How high the trunk ends between the legs.
pub(super) fn crotch(form: &Form) -> f32 {
    let mut y = form.sides[0].knee[1] + 0.1;
    let middle = [form.hip[0], 0.0, form.sides[0].leg[2]];
    while y < form.hip[1] {
        if form.far(&[Limb::Trunk], [middle[0], y, middle[2]]).0 < 0.0 {
            return y;
        }
        y += 0.004;
    }
    y
}

/// Moves a point out of a foot in a shoe, whoever wears it: a shaft around the ankle, and a last to the toes.
pub(super) fn out_of_shoe(foot: V, at: V) -> V {
    let shaft = [[foot[0], 0.34, foot[2] + 0.008], [foot[0], 0.09, foot[2]]];
    let last = [
        [foot[0], 0.075, foot[2] - 0.01],
        [foot[0], 0.03, foot[2] - 0.15],
    ];
    let mut at = at;
    for ([a, b], [upper, lower]) in [(shaft, [0.062, 0.056]), (last, [0.05, 0.044])] {
        let (way, there) = (less(b, a), less(at, a));
        let run = super::math::dot(way, way);
        let part = (super::math::dot(there, way) / run).clamp(0.0, 1.0);
        let on = plus(a, way, part);
        let out = less(at, on);
        let far = super::math::long(out).max(1e-6);
        let radius = mix(upper, lower, part);
        if far < radius {
            at = plus(on, out, radius / far);
        }
    }
    at
}

impl Legs {
    #[allow(
        clippy::too_many_lines,
        reason = "one pattern from the waist to the hem"
    )]
    pub(super) fn new(form: &Form, cut: &Cut, steps: usize) -> Self {
        let hips = form.band(crotch(form) + 0.09, 0.0).round();
        let cut = &Cut {
            girths: cut.girths.map(|girth| girth * (0.65 * hips + 0.35)),
            ..*cut
        };
        let crossing = crotch(form) - DROP;
        let top = crossing + cut.rise;
        let split = crossing + 0.075;
        let mut cloth = Cloth::default();
        let gap = cut.gap;
        // The ring above the fork.
        let seat = form.band(crossing + 0.11, 0.0).round() + cut.seat;
        let waist = form.band(top - 0.02, 0.0).round() + 0.03;
        let parts: Vec<f32> = (0..WAIST).map(|n| real(n) / real(WAIST)).collect();
        let mut upper: Vec<Vec<u32>> = Vec::new();
        for row in 0..=UPPER {
            let part = real(row) / real(UPPER);
            let y = mix(top - 0.036, split, part);
            let round = mix(waist, seat, smooth(0.0, 0.72, part));
            let ring = form.band(y, gap).points(round, &parts);
            upper.push(
                ring.into_iter()
                    .map(|at| cloth.point(at, gap, &[Limb::Trunk]))
                    .collect(),
            );
        }
        // The waist is held by its band.
        let band = form.band(top - 0.036, 0.0095);
        for (id, at) in upper[0].clone().into_iter().zip(band.points(0.0, &parts)) {
            cloth.pins.push((id, at));
        }
        // The seam between the legs, from the front to the back.
        let last = upper[UPPER].clone();
        let [front, back] = [last[0], last[HALF]].map(|id| cloth.at[id as usize]);
        let inseam: Vec<u32> = (1..=FORK)
            .map(|n| {
                let part = real(n) / real(FORK + 1);
                let [sine, cosine] = sine_and_cosine(part * std::f32::consts::PI);
                let z = mix(front[2], back[2], (1.0 - cosine) / 2.0);
                let y = split - (split - crossing) * sine.max(0.0).sqrt();
                cloth.point([0.0, y, z], gap, &[Limb::Trunk])
            })
            .collect();
        let mut legs = Vec::new();
        for (side, sign) in SIDES.into_iter().enumerate() {
            legs.push(leg(
                form,
                cut,
                &mut cloth,
                side,
                sign,
                [&last, &inseam],
                crossing,
            ));
        }
        // Beside the fork the cloth is drawn into folds, at the front and less at the back.
        for at in &mut cloth.at {
            let front = at[2] < form.hip[2];
            let by =
                crease::fork(at[0].abs(), at[1] - crossing - 0.02) * if front { 1.0 } else { 0.7 };
            at[2] += by * if front { -1.0 } else { 1.0 };
        }
        let sides = [0, 1].map(|side| panels(&mut cloth, &upper, &legs[side], side));
        let knee = form.sides[0].knee[1];
        let down = top - knee;
        let hem = top - cut.end;
        cloth.cut(cut.stuff, |_, [_, far]| {
            // Knees are pushed out by the years, and at the end the cloth lies on the shoe.
            let longer = curve(
                &[
                    (0.3, cut.long),
                    (down - 0.12, cut.long),
                    (down, cut.long + 0.015),
                    (down + 0.12, cut.long),
                    (hem - 0.22, cut.long),
                    (hem - 0.08, cut.long + 0.012),
                ],
                far,
            );
            [1.0, longer]
        });
        cloth.crumple(form, cut.seed, [7.0, 3.0], |_| [cut.folds, 0.15]);
        // Which leg a point belongs to: 0 for none.
        let mut owner = vec![0.0; cloth.at.len()];
        for (leg, sign) in legs.iter().zip(SIDES) {
            for id in leg.iter().skip(1).flatten() {
                owner[*id as usize] = sign;
            }
        }
        let feet = form.sides.map(|side| side.foot);
        let held = |point: usize, at: V| {
            let sign: f32 = owner[point];
            let mut at = at;
            if sign != 0.0 {
                at[0] = sign * (at[0] * sign).max(0.004);
                if at[1] < 0.36 {
                    at = out_of_shoe(feet[usize::from(sign > 0.0)], at);
                }
                at[1] = at[1].max(0.012);
            }
            at
        };
        cloth.hang(
            form,
            &Hang {
                steps,
                stuff: cut.stuff,
                held: &held,
            },
        );
        cloth.finish(form, |_, _| &[Limb::Trunk], 4);
        let middle = [0, HALF].map(|at| {
            let beside = |row: &Vec<u32>| [row[(at + WAIST - 1) % WAIST], row[at], row[at + 1]];
            upper.iter().map(beside).collect()
        });
        Self {
            cloth,
            sides,
            top,
            middle,
        }
    }
}

/// The rings of a leg. The first is half of the ring above the fork with the seam between the legs.
fn leg(
    form: &Form,
    cut: &Cut,
    cloth: &mut Cloth,
    side: usize,
    sign: f32,
    [last, inseam]: [&[u32]; 2],
    crossing: f32,
) -> Vec<Vec<u32>> {
    // Each ring goes around from the front over +X, and begins where the outer half begins: at the front for the right leg,
    // and at the back for the left one.
    let mut first: Vec<u32> = Vec::with_capacity(LEG);
    if sign > 0.0 {
        first.extend(&last[..=HALF]);
        first.extend(inseam.iter().rev());
    } else {
        first.extend(&last[HALF..]);
        first.push(last[0]);
        first.extend(inseam.iter());
    }
    debug_assert_eq!(first.len(), LEG);
    let start: Vec<V> = first.iter().map(|id| cloth.at[*id as usize]).collect();
    let mut rows = vec![first];
    let joints = form.leg(side);
    let start_y = crossing - 0.012;
    let knee = joints[1][1];
    let folds = [(start_y, 0.05), (knee, 0.1), (cut.end + 0.07, 0.09)];
    // The rows begin at the fork itself, which is the ring above them: the first place is that ring again.
    for y in crease::rows(start_y, cut.end, LOWER - 1, &folds)
        .into_iter()
        .skip(1)
    {
        let part = (start_y - y) / (start_y - cut.end);
        let round = curve(
            &[
                (0.03, cut.girths[0]),
                (0.45, cut.girths[1]),
                (1.0, cut.girths[2]),
            ],
            part,
        );
        let (middle, ..) = form.along(Limb::Trunk, joints, joints[0][1] - y);
        let radius = round / std::f32::consts::TAU;
        let ring = (0..LEG).map(|column| {
            let outer = if sign > 0.0 {
                0.0
            } else {
                std::f32::consts::PI
            };
            let angle = outer
                + std::f32::consts::PI
                    * if column <= HALF {
                        real(column) / real(HALF)
                    } else {
                        1.0 + real(column - HALF) / real(FORK + 1)
                    };
            let way = around(angle);
            let radius = radius + crease::leg(angle, knee - y, y - cut.end, sign);
            let mut at = [middle[0] + way[0] * radius, y, middle[2] + way[2] * radius];
            // What does not fit between the legs is before and behind them.
            let over = (0.006 - at[0] * sign).max(0.0);
            at[0] += over * sign;
            at[2] += way[2] * over * 0.8;
            between(start[column], at, smooth(0.0, 0.13, part - 0.01))
        });
        let ring: Vec<V> = ring.collect();
        rows.push(
            ring.into_iter()
                .map(|at| cloth.point(at, cut.gap, &[Limb::Trunk]))
                .collect(),
        );
    }
    rows
}

/// The four panels of one side. Each has the seam at the hip as the line that runs straight down.
fn panels(cloth: &mut Cloth, upper: &[Vec<u32>], leg: &[Vec<u32>], side: usize) -> Side {
    const QUARTER: usize = HALF / 2;
    const INNER: usize = FORK.div_ceil(2);
    let whole = |row: &Vec<u32>, from: usize| -> Vec<u32> {
        (0..=QUARTER).map(|n| row[(from + n) % row.len()]).collect()
    };
    let right = side == 1;
    let above = |cloth: &mut Cloth, from: usize, centre: usize| {
        let ids: Vec<u32> = upper.iter().flat_map(|row| whole(row, from)).collect();
        cloth.panel(QUARTER + 1, ids, centre, [0.0; 2])
    };
    // On the right the front comes first, and the hip is its last column. On the left the back comes first.
    let [one, two] = if right {
        [0, QUARTER]
    } else {
        [HALF, HALF + QUARTER]
    };
    let first = above(cloth, one, QUARTER);
    let second = above(cloth, two, 0);
    let far = |cloth: &Cloth, panel: usize| {
        let panel = &cloth.panels[panel];
        panel.flat[panel.flat.len() - 1][1]
    };
    // Each leg panel hangs below its own upper panel: the fork row lies in both, and their heights have to agree.
    let below = [far(cloth, first), far(cloth, second)];
    // In a leg the hip is the column `QUARTER`; the seam on its inside is in the middle of the fork.
    let count = leg[0].len();
    let wide = QUARTER + INNER + 1;
    let columns = |from: usize| -> Vec<u32> {
        leg.iter()
            .flat_map(|row| (0..wide).map(move |n| row[(from + n) % count]))
            .collect()
    };
    let one = cloth.panel(wide, columns(count - INNER), wide - 1, [0.0, below[0]]);
    let two = cloth.panel(wide, columns(QUARTER), 0, [0.0, below[1]]);
    if right {
        Side {
            upper: [first, second],
            leg: [one, two],
        }
    } else {
        Side {
            upper: [second, first],
            leg: [two, one],
        }
    }
}
