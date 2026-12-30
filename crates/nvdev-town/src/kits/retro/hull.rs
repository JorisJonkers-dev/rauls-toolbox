// SPDX-License-Identifier: GPL-3.0-only

//! The body of a coach or a bus: an outline seen from above that closes over a spine, with windows, doors and arches cut out of it.

use std::f32::consts::FRAC_PI_2;

use super::look;
use crate::form::{
    Build, Flat, Point, Step, Tint, WHITE, between, cloud, count, joined, places, plus,
};
use crate::kit::{Part, State, Surface, sine_and_cosine};
use crate::tools::{Edge, Tools, outside, star, trim};

/// The outline at the widest place, with the clock as seen from above, from the middle of the back to the west.
#[derive(Debug, Clone)]
pub(super) struct Hull {
    pub(super) line: Vec<Step>,
    /// The first and the last place of the line in the middle of the roof to which everything closes.
    spine: Flat,
}

/// Points of an outline with their corners made round by so much.
pub(super) fn rounded(corners: &[Flat], by: f32) -> Vec<Flat> {
    let size = corners.len();
    let toward = |a: Flat, b: Flat| {
        let way = [b[0] - a[0], b[1] - a[1]];
        let long = (way[0] * way[0] + way[1] * way[1]).sqrt().max(1e-6);
        let part = by.min(long * 0.48) / long;
        [a[0] + way[0] * part, a[1] + way[1] * part]
    };
    let one = |n: usize| {
        let [before, at, after] = [n + size - 1, n, n + 1].map(|n| corners[n % size]);
        let [first, last] = [toward(at, before), toward(at, after)];
        places(0.0, 1.0, 3).map(move |t| {
            [0, 1].map(|k| {
                let [a, b] = [between(first[k], at[k], t), between(at[k], last[k], t)];
                between(a, b, t)
            })
        })
    };
    (0..size).flat_map(one).collect()
}

/// A rectangle with round corners from its lowest corner to its highest.
pub(super) fn pane([left, low]: Flat, [right, high]: Flat, by: f32) -> Vec<Flat> {
    rounded(
        &[[left, low], [right, low], [right, high], [left, high]],
        by,
    )
}

/// Where an opening is looked at from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Side {
    /// From the east: the outline is counted to the south and up.
    Right,
    Left,
    /// From the north: to the east and up.
    Front,
    Back,
    /// From above: to the east and to the south.
    Top,
}

/// Something cut out of a body.
#[derive(Debug, Clone)]
pub(super) struct Opening {
    pub(super) side: Side,
    pub(super) outline: Vec<Flat>,
    /// Whether glass is in it.
    pub(super) glazed: bool,
}

impl Opening {
    /// Where a point is on the plane of the opening, and nothing when it is on another side of the body.
    fn seen(&self, [x, y, z]: Point) -> Option<Flat> {
        match self.side {
            Side::Right => (x > 0.35).then_some([z, y]),
            Side::Left => (x < -0.35).then_some([z, y]),
            Side::Front => (z < 0.0).then_some([x, y]),
            Side::Back => (z > 0.0).then_some([x, y]),
            Side::Top => (y > 2.0).then_some([x, z]),
        }
    }

    /// How far a point is outside.
    pub(super) fn far(&self, at: Point) -> f32 {
        self.seen(at).map_or(1.0, |at| outside(&self.outline, at))
    }

    fn middle(&self) -> Flat {
        let sum = self
            .outline
            .iter()
            .fold([0.0; 2], |sum, at| [sum[0] + at[0], sum[1] + at[1]]);
        sum.map(|n| n / count(self.outline.len()))
    }

    fn size(&self) -> f32 {
        let middle = self.middle();
        let far = |at: &Flat| {
            let [x, y] = [at[0] - middle[0], at[1] - middle[1]];
            (x * x + y * y).sqrt()
        };
        self.outline.iter().map(far).fold(0.0, f32::max)
    }
}

/// How far a point is outside all of these.
pub(super) fn free(openings: &[Opening], at: Point) -> f32 {
    openings.iter().map(|one| one.far(at)).fold(1.0, f32::min)
}

impl Hull {
    /// A body so wide to each side, between two ends. `rounds` says how far each end is round: across and along the body.
    pub(super) fn new(half: f32, ends: Flat, rounds: [Flat; 2], spine: Flat, cell: f32) -> Self {
        let corner = |[x, z]: Flat, [wide, deep]: Flat, from: f32| -> Vec<Step> {
            places(from, from + FRAC_PI_2, 9)
                .map(|angle| {
                    let [sine, cosine] = sine_and_cosine(angle);
                    let [a, b] = [cosine / wide, sine / deep];
                    let long = (a * a + b * b).sqrt();
                    Step {
                        at: [x + cosine * wide, z + sine * deep],
                        out: [a / long, b / long],
                        long: 0.0,
                    }
                })
                .collect()
        };
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a small count"
        )]
        let steps = |long: f32| ((long / cell).round() as usize).max(1);
        let flat = |from: Flat, to: Flat, out: Flat| -> Vec<Step> {
            let long = (to[0] - from[0]).abs() + (to[1] - from[1]).abs();
            if long < 1e-3 {
                return Vec::new();
            }
            let at = |t: f32| [between(from[0], to[0], t), between(from[1], to[1], t)];
            places(0.0, 1.0, steps(long))
                .map(|t| Step {
                    at: at(t),
                    out,
                    long: 0.0,
                })
                .collect()
        };
        let [[fx, fz], [bx, bz]] = rounds;
        let [front, back] = ends;
        let quarter = FRAC_PI_2;
        let all = joined(&[
            flat([0.0, back], [bx - half, back], [0.0, 1.0]),
            corner([bx - half, back - bz], [bx, bz], quarter),
            flat([-half, back - bz], [-half, front + fz], [-1.0, 0.0]),
            corner([fx - half, front + fz], [fx, fz], 2.0 * quarter),
            flat([fx - half, front], [half - fx, front], [0.0, -1.0]),
            corner([half - fx, front + fz], [fx, fz], 3.0 * quarter),
            flat([half, front + fz], [half, back - bz], [1.0, 0.0]),
            corner([half - bx, back - bz], [bx, bz], 0.0),
            flat([half - bx, back], [0.0, back], [0.0, 1.0]),
        ]);
        let mut line: Vec<Step> = Vec::new();
        for step in all {
            if line.last().is_none_or(|last| step.long - last.long > 1e-3) {
                line.push(step);
            }
        }
        // It closes at the point where it began.
        if let (Some(first), Some(last)) = (line.first().copied(), line.last_mut()) {
            last.at = first.at;
        }
        Self { line, spine }
    }

    /// The same with one of so many steps.
    pub(super) fn coarse(&self, every: usize) -> Self {
        let last = self.line.len() - 1;
        let kept = self.line.iter().enumerate();
        let kept = kept.filter(|(n, _)| n % every == 0 && n + every / 2 < last || *n == last);
        Self {
            line: kept.map(|(_, step)| *step).collect(),
            spine: self.spine,
        }
    }

    /// The point so far around, from 0 to 1, and in from the outline by a part of the way to the spine, at this height.
    pub(super) fn at(&self, around: f32, [inward, high]: Flat) -> Point {
        let size = self.line.len() - 1;
        let place = (around - around.floor()) * count(size);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a small count"
        )]
        let n = (place as usize).min(size - 1);
        let [a, b] = [self.line[n].at, self.line[n + 1].at];
        let part = place - count(n);
        self.inward([0, 1].map(|k| between(a[k], b[k], part)), [inward, high])
    }

    /// A point of the outline moved toward the spine.
    pub(super) fn inward(&self, [x, z]: Flat, [inward, high]: Flat) -> Point {
        let middle = z.clamp(self.spine[0], self.spine[1]);
        [between(x, 0.0, inward), high, between(z, middle, inward)]
    }

    /// How far to the south the front of the outline is at a place so far to the east.
    pub(super) fn nose(&self, x: f32) -> f32 {
        let pairs = self.line.windows(2).filter(|pair| pair[0].at[1] < 0.0);
        let here = pairs.map(|pair| [pair[0].at, pair[1].at]).find(|[a, b]| {
            // The front goes to the east, and the sides stand still there.
            b[0] - a[0] > 1e-4 && (a[0]..=b[0]).contains(&x)
        });
        here.map_or(self.line[0].at[1], |[a, b]| {
            between(a[1], b[1], (x - a[0]) / (b[0] - a[0]))
        })
    }

    /// The same for the back.
    pub(super) fn tail(&self, x: f32) -> f32 {
        let pairs = self.line.windows(2).filter(|pair| pair[1].at[1] > 0.0);
        let here = pairs
            .map(|pair| [pair[0].at, pair[1].at])
            .find(|[a, b]| a[0] - b[0] > 1e-4 && (b[0]..=a[0]).contains(&x));
        here.map_or(self.line[0].at[1], |[a, b]| {
            between(a[1], b[1], (x - a[0]) / (b[0] - a[0]))
        })
    }

    /// Adds the surface that goes through these: how far in, and how high, from below to above.
    pub(super) fn sheet(&self, part: &mut Part, rows: &[Flat]) {
        let last = rows.len() - 1;
        part.sheet([self.line.len() - 1, last], |around, up| {
            let place = up.clamp(0.0, 1.0) * count(last);
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a small count"
            )]
            let n = (place as usize).min(last - 1);
            let part = place - count(n);
            let row = [0, 1].map(|k| between(rows[n][k], rows[n + 1][k], part));
            self.at(around, row)
        });
    }

    /// A tube that lies on the body all around, at a height that a rule says for each place of the outline.
    pub(super) fn strip(
        &self,
        part: &mut Part,
        from: usize,
        to: usize,
        wide: f32,
        high: impl Fn(Flat) -> Flat,
    ) {
        let path: Vec<(Point, f32)> = self.line[from..=to]
            .iter()
            .map(|step| (self.inward(step.at, high(step.at)), wide))
            .collect();
        part.tube(&path, 5);
    }
}

/// Lays paint on a sheet as sun, rain and rust left it, and adds it.
pub(super) fn painted(b: &mut Build, mut sheet: Part, tint: Tint, seed: u32) {
    if sheet.triangles.is_empty() {
        return;
    }
    let much = b.by([0.0, 0.36, 0.74, 0.95]);
    sheet.shaded(|[x, y, z], [_, up, _]| {
        // Rain runs down: a stain is long and thin on what stands, and round on what lies.
        let tall = if up.abs() > 0.6 { 1.0 } else { 0.18 };
        let run = cloud([x, y * tall, z], 0.2, seed);
        let patch = cloud([x, y * 0.6, z], 0.9, seed + 1);
        let rust = ((run * 0.6 + patch * 0.7) * 1.5 - 1.42 + much * 0.78).clamp(0.0, 1.0);
        let sun = up.max(0.0) * 0.12;
        [[1.0, 0.52], [1.0, 0.33], [1.0, 0.22]]
            .map(|[paint, gone]| (paint - sun) + (gone - paint) * rust)
    });
    let surface = look::enamel(b.state);
    sheet.surface = surface;
    b.on(surface, tint, |part| part.append(&sheet));
}

/// Adds a sheet of one surface as it is.
pub(super) fn laid(b: &mut Build, sheet: &Part, surface: Surface, tint: Tint) {
    if !sheet.triangles.is_empty() {
        b.on(surface, tint, |part| part.append(sheet));
    }
}

/// The other side of a sheet, so far behind it.
pub(super) fn behind(sheet: &Part, deep: f32) -> Part {
    let mut inner = sheet.clone();
    for (at, faces) in inner.at.iter_mut().zip(&mut inner.normals) {
        *at = plus(*at, *faces, -deep);
        *faces = faces.map(|n| -n);
    }
    for three in &mut inner.triangles {
        three.swap(1, 2);
    }
    inner
}

/// Frames of steel around these edges.
pub(super) fn framed(b: &mut Build, edges: &[Edge], wide: f32) {
    b.on(look::steel(), WHITE, |part| trim(part, edges, wide));
}

/// The glass of the openings of a body: whole, with a star, or what is left of it at the frame.
pub(super) fn glazed(b: &mut Build, body: &Part, openings: &[Opening], gone: [f32; 4]) {
    let glass: Vec<Opening> = openings.iter().filter(|one| one.glazed).cloned().collect();
    let all = body.cut(|at| 0.004 - free(&glass, at), 0.0).0;
    for one in &glass {
        let teeth: Vec<f32> = (0..19).map(|_| b.dice.from(0.35, 1.0)).collect();
        let size = one.size();
        let hole = if b.gone(gone) {
            if b.is(State::Ruined) {
                continue;
            }
            size * 1.25
        } else if b.gone([0.0, 0.18, 0.5, 1.0]) {
            size * b.dice.from(0.18, 0.4)
        } else {
            0.0
        };
        let mut pane = all.cut(|at| 0.004 - one.far(at), 0.0).0;
        if hole > 0.0 {
            let middle = one.middle();
            let shift = [
                b.dice.from(-0.3, 0.3) * size * 0.5,
                b.dice.from(-0.2, 0.2) * size * 0.5,
            ];
            let from = |at: Point| {
                let [x, y] = one.seen(at).unwrap_or(middle);
                [x - middle[0] - shift[0], (y - middle[1] - shift[1]) * 1.15]
            };
            pane = pane.cut(|at| star(from(at), &teeth, hole), 0.0).0;
        }
        if pane.triangles.is_empty() {
            continue;
        }
        for n in 0..pane.at.len() {
            pane.at[n] = plus(pane.at[n], pane.normals[n], -0.016);
        }
        pane.backs(0, 0.004);
        laid(b, &pane, look::glass(b.state), WHITE);
    }
}

/// Where a body was hit: the place, how far around, and where it was pushed to.
pub(super) type Dent = (Point, f32, Point);

/// Pushes dents into everything that was made until now.
pub(super) fn dented(b: &mut Build, dents: &[Dent]) {
    let rough = b.by([0.0, 0.004, 0.012, 0.03]);
    b.bend(|at| {
        let wave = |seed| rough * (cloud(at, 0.45, seed) - 0.5);
        let mut by = [wave(31), wave(32), wave(33)];
        for (hit, around, push) in dents {
            let way = plus(at, *hit, -1.0);
            let square = way.iter().map(|n| n * n).sum::<f32>() / (around * around);
            if square < 1.0 {
                let fold = 1.0 + 0.5 * (cloud(at, 0.12, 41) - 0.5);
                by = plus(by, *push, (1.0 - square) * (1.0 - square) * fold);
            }
        }
        by
    });
}
