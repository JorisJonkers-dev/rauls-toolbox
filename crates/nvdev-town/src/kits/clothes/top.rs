// SPDX-License-Identifier: GPL-3.0-only

//! Everything that hangs from the shoulders: a front in two halves, a back, and a sleeve for each arm, sewn into a hole that
//! has the shape of the shoulder.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::cloth::{Cloth, Hang, Stuff};
use super::crease;
use super::form::{Form, Limb, ring};
use super::math::{V, between, curve, mix, plus, real, smooth};
use crate::kit::sine_and_cosine;

/// The points of half a front, of what goes below an arm, and up along a hole for an arm.
const HALF: usize = 7;
const UNDER: usize = 6;
const HOLE: usize = 9;
/// Those of half a neck, which is a part of half a front.
const NECK: usize = 3;
/// The points of a ring around the trunk, and of one around a sleeve.
const ROUND: usize = 4 * HALF + 2 * UNDER;
const SLEEVE: usize = 2 * HOLE + UNDER;
/// So many rings go from the hole for the arm to the first one that lies straight around the arm.
const CAP: usize = 4;

const ARMS: [&[Limb]; 2] = [&[Limb::Left, Limb::Trunk], &[Limb::Right, Limb::Trunk]];
const ONE: [&[Limb]; 2] = [&[Limb::Left], &[Limb::Right]];
const ALL: &[Limb] = &[Limb::Trunk, Limb::Left, Limb::Right];

/// A sleeve.
#[derive(Debug, Clone, Copy)]
pub(super) struct Sleeve {
    /// Where it ends: 0 at the shoulder and 1 at the wrist.
    pub(super) end: f32,
    /// How far around it is: at the upper arm, at the elbow and at its end, before it is gathered.
    pub(super) girths: [f32; 3],
    /// How far the cuff stands off from the wrist, for a sleeve that has one.
    pub(super) cuff: Option<f32>,
    /// How many times longer than the way it is.
    pub(super) long: f32,
}

/// How it is cut. Girths are measured on the garment, heights from the ground.
#[derive(Debug, Clone)]
pub(super) struct Cut {
    /// Heights below the arms from the top down, with how much wider than the body the cloth is there.
    pub(super) girths: Vec<(f32, f32)>,
    /// How many rows there are from the arms to the hem.
    pub(super) rows: usize,
    /// The height at which a belt or a band holds it, and how far that is from the body.
    pub(super) held: Option<(f32, f32)>,
    /// How many times longer than the way it is above that band.
    pub(super) long: f32,
    pub(super) sleeve: Option<Sleeve>,
    /// How deep the neck is cut at the front, from 0 to 1, and how wide its half is.
    pub(super) neck: [f32; 2],
    /// Both halves of the front hang apart, by so much at the hem.
    pub(super) open: Option<f32>,
    pub(super) stuff: Stuff,
    /// How deep the folds are that it begins with, and how much of those that wear has put into it.
    pub(super) folds: f32,
    pub(super) creased: f32,
    pub(super) gap: f32,
    pub(super) seed: u32,
}

/// The numbers of its panels.
#[derive(Debug, Clone, Default)]
pub(super) struct Panels {
    /// The front at the right side of the body, which is at +X, and that at the left one: above the arms' holes and below.
    pub(super) front: [[usize; 2]; 2],
    pub(super) back: [usize; 2],
    /// The left sleeve and the right one.
    pub(super) sleeves: Vec<usize>,
}

/// A garment that hangs from the shoulders.
pub(super) struct Top {
    pub(super) cloth: Cloth,
    pub(super) panels: Panels,
    /// The points around the neck, from the front over +X to the back and on.
    pub(super) neck: Vec<u32>,
    /// The height at which the sleeves begin below the arms.
    pub(super) under: f32,
    /// The seam around each hole for an arm: a point of the sleeve, one of the seam, and one of the trunk.
    pub(super) holes: Vec<Vec<[u32; 3]>>,
}

/// Where the shoulders of a body are.
struct Shoulders {
    /// Half of the neck, and where the seam of the sleeve is.
    neck: f32,
    tip: f32,
    /// The height below the arms.
    under: f32,
    seam: f32,
}

impl Shoulders {
    fn top(&self, form: &Form, x: f32) -> f32 {
        let x = x.abs().max(self.neck).copysign(x);
        let from = [x, self.under + 0.06, self.seam];
        // Not further up than where the neck begins: a neck gets wider again towards the head.
        let most = form.neck[1] + 0.015 - from[1];
        let reach = form.reach(ALL, from, [0.0, 1.0, 0.0], most, 0.0);
        from[1] + reach.unwrap_or(0.12)
    }

    /// The spot over the skin at `x`: `up` goes from 0 at the height below the arms to 1 on the shoulder.
    fn spot(&self, form: &Form, x: f32, up: f32, front: f32, gap: f32) -> V {
        let middle = self.top(form, x) - 0.075;
        let straight = middle - self.under;
        let whole = straight + 0.075 * FRAC_PI_2;
        let far = up * whole;
        let (y, angle) = if far < straight {
            (self.under + far, 0.0)
        } else {
            (middle, (far - straight) / 0.075)
        };
        let [sine, cosine] = sine_and_cosine(angle);
        let (from, way) = ([x, y, self.seam], [0.0, sine, -front * cosine]);
        // Not up along the neck: the cloth ends where it begins.
        let most = ((form.neck[1] + 0.02 - y) / sine.max(0.01)).min(0.24);
        let reach = form.reach(ALL, from, way, most, gap);
        plus(from, way, reach.unwrap_or(0.05).max(0.03))
    }
}

impl Top {
    #[allow(
        clippy::too_many_lines,
        reason = "one pattern from the neck to the hem"
    )]
    pub(super) fn new(form: &Form, cut: &Cut, steps: usize, held: &dyn Fn(V) -> V) -> Self {
        let mut cloth = Cloth::default();
        let gap = cut.gap;
        let arm = form.sides[1].arm;
        let mut at = Shoulders {
            neck: cut.neck[1],
            tip: arm[0].abs() + 0.012,
            under: 0.0,
            seam: mix(form.neck[2], arm[2], 0.5),
        };
        at.under = arm[1] - 0.135;
        // The ring below the arms, and all below that.
        let end = cut.girths[cut.girths.len() - 1].0;
        let wider: Vec<(f32, f32)> = cut.girths.iter().rev().copied().collect();
        let share = {
            let band = form.band(at.under, gap);
            let edge = 0.88 * at.tip / band.radius(FRAC_PI_2).max(0.05);
            let angle = FRAC_PI_2 * edge.clamp(0.5, 0.7);
            band.part(angle) * 4.0
        };
        let first: Vec<f32> = (0..=ROUND).map(|column| part_of(column, share)).collect();
        let mut trunk: Vec<Vec<u32>> = Vec::new();
        for row in 0..=cut.rows {
            let y = mix(at.under, end, real(row) / real(cut.rows));
            let band = form.band(y, gap);
            let round = band.round() + curve(&wider, y);
            let mut ring = band.points(round, &first);
            if let Some(open) = cut.open {
                // Both edges go apart to the hem, and lie over each other nowhere.
                let part = smooth(at.under, end, y) * open + 0.012;
                for (column, point) in ring.iter_mut().enumerate() {
                    let near = 1.0 - real(column.min(ROUND - column)) / real(HALF);
                    let sign = if column <= ROUND / 2 { 1.0 } else { -1.0 };
                    point[0] += sign * part * near.max(0.0);
                }
            }
            let mut ids: Vec<u32> = Vec::with_capacity(ROUND + 1);
            for (column, point) in ring.into_iter().enumerate() {
                if column == ROUND && cut.open.is_none() {
                    ids.push(ids[0]);
                } else {
                    ids.push(cloth.point(point, gap, ALL));
                }
            }
            trunk.push(ids);
        }
        // Over the shoulders. Each column of the front ends at the neck or on the shoulder, and so does each of the back.
        let base = trunk[0].clone();
        let low = |cloth: &Cloth, column: usize| cloth.at[base[column] as usize];
        let upper = |cloth: &mut Cloth, columns: [usize; 2], front: f32, shared: &[Option<u32>]| {
            let mut rows: Vec<Vec<u32>> = vec![base[columns[0]..=columns[1]].to_vec()];
            let starts: Vec<V> = (columns[0]..=columns[1])
                .map(|column| low(cloth, column))
                .collect();
            for row in 1..=HOLE {
                let part = real(row) / real(HOLE);
                let ids = starts.iter().enumerate().map(|(number, start)| {
                    if row == HOLE
                        && let Some(id) = shared[number]
                    {
                        return id;
                    }
                    let sign = if start[0] < 0.0 { -1.0 } else { 1.0 };
                    let column = (columns[0] + number) % ROUND;
                    // How many columns it is from the middle of the front or the back.
                    let aside = if front > 0.0 {
                        column.min(ROUND - column)
                    } else {
                        column.abs_diff(ROUND / 2)
                    };
                    let end = if aside <= NECK {
                        at.neck * real(aside) / real(NECK)
                    } else {
                        mix(at.neck, at.tip, real(aside - NECK) / real(HALF - NECK))
                    };
                    let deep = if front > 0.0 { cut.neck[0] } else { 0.09 };
                    let top = 1.0 - deep * (1.0 - (real(aside) / real(NECK)).min(1.0).powi(2));
                    let hollow =
                        4.0 * part * (1.0 - part) * 0.022 * (real(aside) / real(HALF)).powi(2);
                    let open =
                        cut.open.map_or(0.0, |_| 0.012 * (1.0 - part)) * f32::from(aside == 0);
                    let x = mix(start[0].abs(), end, smooth(0.0, 1.0, part)) - hollow;
                    let sign = if aside == 0 && number > 0 { -1.0 } else { sign };
                    let spot = at.spot(form, sign * x.max(open), part * top, front, gap);
                    let spot = between(
                        plus(*start, [0.0, spot[1] - start[1], 0.0], 1.0),
                        spot,
                        smooth(0.0, 0.35, part),
                    );
                    cloth.point(spot, gap, ALL)
                });
                let ids: Vec<u32> = ids.collect();
                rows.push(ids);
            }
            rows
        };
        let none = vec![None; 2 * HALF + 1];
        let back = upper(&mut cloth, [HALF + UNDER, 3 * HALF + UNDER], -1.0, &none);
        let on_top = back[HOLE].clone();
        // The front shares the seam on the shoulder with the back, but not the neck.
        let shared = |numbers: std::ops::RangeInclusive<usize>, turned: bool| -> Vec<Option<u32>> {
            numbers
                .map(|aside| {
                    let place = if turned { HALF + aside } else { HALF - aside };
                    (aside >= NECK).then(|| on_top[place])
                })
                .collect()
        };
        let right = upper(&mut cloth, [0, HALF], 1.0, &shared(0..=HALF, false));
        let mut over: Vec<Option<u32>> = shared(0..=HALF, true);
        over.reverse();
        let mut left = upper(&mut cloth, [ROUND - HALF, ROUND], 1.0, &over);
        if cut.open.is_none() {
            // One middle for both halves.
            for (a, b) in right.iter().zip(&mut left) {
                b[HALF] = a[0];
            }
        }
        let mut neck: Vec<u32> = right[HOLE][..=NECK].to_vec();
        neck.extend(&on_top[HALF - NECK + 1..HALF + NECK]);
        neck.extend(&left[HOLE][HALF - NECK..]);

        let mut sleeves = Vec::new();
        let mut holes = Vec::new();
        if let Some(sleeve) = &cut.sleeve {
            let edge = |rows: &[Vec<u32>], column: usize| -> Vec<u32> {
                rows.iter().map(|row| row[column]).collect()
            };
            // The hole for an arm, and once more the points beside it on the trunk.
            let round = |side: usize, aside: usize| -> Vec<u32> {
                let below = &trunk[aside];
                if side == 1 {
                    let [up, down] = [edge(&right, HALF - aside), edge(&back, aside)];
                    let below = below[HALF + 1..HALF + UNDER].iter().rev();
                    let all = up.iter().chain(down[..HOLE].iter().rev());
                    all.chain(below).copied().collect()
                } else {
                    let [up, down] = [edge(&back, 2 * HALF - aside), edge(&left, aside)];
                    let below = below[3 * HALF + UNDER + 1..ROUND - HALF].iter().rev();
                    let all = std::iter::once(&down[0]).chain(below);
                    all.chain(&up)
                        .chain(down[1..HOLE].iter().rev())
                        .copied()
                        .collect()
                }
            };
            for side in 0..2 {
                let rows = arm_of(form, cut, sleeve, &mut cloth, side, round(side, 0));
                let beside = round(side, 1);
                holes.push(
                    (0..=SLEEVE)
                        .map(|n| n % SLEEVE)
                        .map(|n| [rows[1][n], rows[0][n], beside[n]])
                        .collect(),
                );
                sleeves.push(rows);
            }
        }
        if !sleeves.is_empty() {
            // The cloth of the sides has a sleeve between itself and the arm, and the other way round.
            for (row, ids) in trunk.iter().enumerate() {
                for id in ids {
                    cloth.extra[*id as usize] = 0.016 * (real(row) / 3.0).min(1.0);
                }
            }
            for (row, id) in sleeves
                .iter()
                .flat_map(|sleeve| sleeve.iter().skip(1).enumerate())
                .flat_map(|(row, ids)| ids.iter().map(move |id| (row, id)))
            {
                cloth.extra[*id as usize] = 0.012 * (real(row) / 5.0).min(1.0);
            }
        }
        let panels = panels(&mut cloth, &trunk, &back, [&left, &right], &sleeves);
        for (row, ids) in trunk.iter().enumerate() {
            let above = (at.under - end) * (1.0 - real(row) / real(cut.rows));
            for (column, id) in ids.iter().enumerate().take(ROUND) {
                // From the middle of the front, to +X and to -X.
                let angle = first[column] - if first[column] > 0.5 { 1.0 } else { 0.0 };
                let point = &mut cloth.at[*id as usize];
                let out = super::math::unit([point[0], 0.0, point[2] - at.seam]);
                let by = crease::trunk(cut.seed, angle * 1.1, above, at.under - end);
                *point = plus(*point, out, by * cut.creased);
            }
        }
        // Folds run from below each arm to the chest and over the back.
        let pit = [at.tip * 0.92, at.under + 0.02];
        for point in &mut cloth.at {
            let aside = point[0].abs() - pit[0];
            if aside < 0.0 {
                let by = crease::armpit(aside, point[1] - pit[1]);
                point[2] += by * cut.creased * (point[2] - at.seam).signum();
            }
        }
        if let Some((y, off)) = cut.held {
            // The row that is nearest to the band is held by it.
            let row = |row: usize| (cloth.at[trunk[row][0] as usize][1] - y).abs();
            let row = (0..=cut.rows)
                .min_by(|a, b| row(*a).total_cmp(&row(*b)))
                .unwrap_or(0);
            let ring = form.band(y, off).points(0.0, &first);
            for (id, at) in trunk[row].iter().zip(ring).take(ROUND) {
                cloth.pins.push((*id, at));
            }
        }
        if cut.held.is_none() {
            // What hangs open would slide off, so it is held where its collar is.
            for id in &neck {
                cloth.pins.push((*id, cloth.at[*id as usize]));
            }
            // Its two edges stay beside each other down to the waist, as if somebody had just let go of them.
            let waist = form.hip[1] + 0.05;
            for id in trunk.iter().flat_map(|row| [row[0], row[ROUND]]) {
                let at = cloth.at[id as usize];
                if at[1] > waist {
                    cloth.pins.push((id, held(at)));
                }
            }
        }
        if let Some(Sleeve {
            cuff: Some(off), ..
        }) = cut.sleeve
        {
            for (side, sleeve) in sleeves.iter().enumerate() {
                let last = &sleeve[sleeve.len() - 1];
                let limb = [Limb::Left, Limb::Right][side];
                let down = sleeve_end(form, cut, side);
                let (middle, way, radius) = form.along(limb, form.arm(side), down);
                for (column, id) in last.iter().enumerate() {
                    cloth.pins.push((
                        *id,
                        ring((middle, way, radius + off), angle_of(side, column)),
                    ));
                }
            }
        }
        let arms = &panels.sleeves;
        let stretch = cut.sleeve.map_or(1.0, |sleeve| sleeve.long);
        let elbow = super::math::apart(form.sides[1].arm, form.sides[1].elbow);
        cloth.cut(cut.stuff, |panel, [_, down]| {
            if arms.contains(&panel) {
                // Elbows wear a cloth out: it is longer there than the arm.
                let there = curve(
                    &[(elbow - 0.1, 0.0), (elbow, 0.006), (elbow + 0.1, 0.0)],
                    down,
                );
                [1.0, stretch + there]
            } else if down > 0.0 {
                [1.0, cut.long]
            } else {
                [1.0, 1.0]
            }
        });
        let first_of_sleeves = sleeves
            .first()
            .map_or(usize::MAX, |sleeve| sleeve[1][0] as usize);
        let shoulder = at.under + 0.02;
        let heights: Vec<f32> = cloth.at.iter().map(|at| at[1]).collect();
        cloth.crumple(form, cut.seed, [9.0, 3.5], |point| {
            if point >= first_of_sleeves {
                [0.003, 0.1]
            } else if heights[point] > shoulder {
                [cut.folds * 0.2, 0.2]
            } else {
                [cut.folds, 0.55]
            }
        });
        cloth.hang(
            form,
            &Hang {
                steps,
                stuff: cut.stuff,
                held: &|_, at| held(at),
            },
        );
        for point in 0..cloth.at.len() {
            // The threads between the points are straight, so the last word has what is below.
            cloth.at[point] = held(cloth.at[point]);
        }
        let below = at.under - 0.04;
        let sleeve_from = sleeves
            .first()
            .map_or(usize::MAX, |sleeve| sleeve[1][0] as usize);
        cloth.finish(
            form,
            |point, at| {
                let side = usize::from(at[0] > 0.0);
                if point >= sleeve_from && at[1] < below {
                    // An arm hangs beside the trunk, but its sleeve goes with the arm alone.
                    ONE[side]
                } else if point >= sleeve_from {
                    ARMS[side]
                } else if at[1] < below {
                    &[Limb::Trunk]
                } else {
                    ALL
                }
            },
            // Between two legs a skirt goes with both.
            if end < form.sides[0].leg[1] - 0.2 {
                14
            } else {
                5
            },
        );
        Self {
            under: at.under,
            panels,
            neck,
            holes,
            cloth,
        }
    }
}

/// How far down the arm a sleeve ends.
fn sleeve_end(form: &Form, cut: &Cut, side: usize) -> f32 {
    let [arm, elbow, hand] = form.arm(side);
    let whole = super::math::apart(arm, elbow) + super::math::apart(elbow, hand);
    whole * cut.sleeve.map_or(1.0, |sleeve| sleeve.end)
}

/// The angle of a column of a sleeve around the arm: 0 is the front, a quarter is +X. A sleeve begins at the front below the
/// arm.
fn angle_of(side: usize, column: usize) -> f32 {
    let [over, under] = [145.0, 70.0].map(|angle: f32| angle * PI / 180.0);
    let up = |column: usize| over * real(column) / real(HOLE);
    let below = |column: usize| under * real(column) / real(UNDER);
    if side == 1 {
        let start = 305.0 * PI / 180.0;
        if column <= 2 * HOLE {
            start + up(column)
        } else {
            start + 2.0 * over + below(column - 2 * HOLE)
        }
    } else {
        let start = 55.0 * PI / 180.0;
        if column <= UNDER {
            start + below(column)
        } else {
            start + under + up(column - UNDER)
        }
    }
}

/// The rings of a sleeve; the first one is the hole for the arm.
fn arm_of(
    form: &Form,
    cut: &Cut,
    sleeve: &Sleeve,
    cloth: &mut Cloth,
    side: usize,
    hole: Vec<u32>,
) -> Vec<Vec<u32>> {
    debug_assert_eq!(hole.len(), SLEEVE);
    let limb = [Limb::Left, Limb::Right][side];
    let joints = form.arm(side);
    let end = sleeve_end(form, cut, side);
    let straight = 0.155_f32.min(end - 0.03);
    let elbow = super::math::apart(joints[0], joints[1]);
    let start: Vec<V> = hole.iter().map(|id| cloth.at[*id as usize]).collect();
    let turn = |down: f32, column: usize, (middle, way, radius): (V, V, f32)| {
        let part = down / end;
        let round = curve(
            &[
                (0.25, sleeve.girths[0]),
                (0.52, sleeve.girths[1]),
                (1.0, sleeve.girths[2]),
            ],
            part,
        );
        let angle = angle_of(side, column);
        let sign = if side == 1 { 1.0 } else { -1.0 };
        let gathers = f32::from(sleeve.cuff.is_some());
        let fold = crease::sleeve(angle, down - elbow, end - down, sign, gathers);
        ring(
            (middle, way, (round / TAU).max(radius + cut.gap) + fold),
            angle,
        )
    };
    let mut rows = vec![hole];
    let at_straight = form.along(limb, joints, straight);
    for row in 1..CAP {
        let part = real(row) / real(CAP);
        let ring = (0..SLEEVE).map(|column| {
            let there = between(start[column], turn(straight, column, at_straight), part);
            // Over the shoulder it goes out a little before it falls, and no further than the arm asks for.
            let sign = if side == 1 { 1.0 } else { -1.0 };
            let outer = (sine_and_cosine(angle_of(side, column))[0] * sign).max(0.0);
            plus(
                there,
                [sign, 0.1, 0.0],
                0.010 * outer * 4.0 * part * (1.0 - part),
            )
        });
        let ring: Vec<V> = ring.collect();
        rows.push(
            ring.into_iter()
                .map(|at| cloth.point(at, cut.gap, ARMS[side]))
                .collect(),
        );
    }
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a sleeve has few rows"
    )]
    let count = (((end - straight) / 0.0195).round() as usize).max(1);
    for down in crease::rows(straight, end, count, &[(elbow, 0.075), (end - 0.04, 0.05)]) {
        let at_down = form.along(limb, joints, down);
        let ring: Vec<V> = (0..SLEEVE)
            .map(|column| turn(down, column, at_down))
            .collect();
        rows.push(
            ring.into_iter()
                .map(|at| cloth.point(at, cut.gap, ARMS[side]))
                .collect(),
        );
    }
    rows
}

/// The part of the way around at which a column of the trunk is. `share` is the part of a quarter that a half of the front
/// has.
fn part_of(column: usize, share: f32) -> f32 {
    let quarter = 0.25;
    let turn = column / (ROUND / 2);
    let inner = column % (ROUND / 2);
    let front = quarter * share;
    let part = if inner <= HALF {
        front * real(inner) / real(HALF)
    } else if inner <= HALF + UNDER {
        front + (0.5 - 2.0 * front) * real(inner - HALF) / real(UNDER)
    } else {
        0.5 - front + front * real(inner - HALF - UNDER) / real(HALF)
    };
    // The last point is the first one again, a turn later.
    if column == ROUND {
        0.999_99
    } else {
        real(turn) * 0.5 + part
    }
}

fn panels(
    cloth: &mut Cloth,
    trunk: &[Vec<u32>],
    back: &[Vec<u32>],
    [left, right]: [&[Vec<u32>]; 2],
    sleeves: &[Vec<Vec<u32>>],
) -> Panels {
    const SEAM: usize = HALF + UNDER / 2;
    let flip = |rows: &[Vec<u32>]| -> Vec<u32> { rows.iter().rev().flatten().copied().collect() };
    let below = |from: usize, to: usize| -> Vec<u32> {
        trunk
            .iter()
            .flat_map(|row| row[from..=to].to_vec())
            .collect()
    };
    // The heights on the cloth count from the row below the arms, so what is above has less than 0.
    let mut pair = |rows: &[Vec<u32>], [from, to]: [usize; 2], centre: [usize; 2]| {
        let wide = rows[0].len();
        let above = cloth.panel(wide, flip(rows), centre[0], [0.0; 2]);
        let panel = &mut cloth.panels[above];
        let last = panel.flat[panel.flat.len() - 1][1];
        for flat in &mut panel.flat {
            flat[1] -= last;
        }
        [
            above,
            cloth.panel(to - from + 1, below(from, to), centre[1], [0.0; 2]),
        ]
    };
    let front_right = pair(right, [0, SEAM], [0, 0]);
    let front_left = pair(left, [ROUND - SEAM, ROUND], [HALF, SEAM]);
    let back = pair(back, [SEAM, ROUND - SEAM], [HALF, HALF + UNDER / 2]);
    let sleeves = sleeves.iter().enumerate().map(|(side, rows)| {
        // The seam is below the arm.
        let first = if side == 1 {
            2 * HOLE + UNDER / 2
        } else {
            UNDER / 2
        };
        let ids: Vec<u32> = rows
            .iter()
            .flat_map(|row| (0..=SLEEVE).map(|n| row[(first + n) % SLEEVE]))
            .collect();
        cloth.panel(SLEEVE + 1, ids, SLEEVE / 2, [0.0; 2])
    });
    Panels {
        front: [front_left, front_right],
        back,
        sleeves: sleeves.collect(),
    }
}
