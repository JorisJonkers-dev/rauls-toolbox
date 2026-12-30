// SPDX-License-Identifier: GPL-3.0-only

//! What lies on the asphalt: dirt and tar in the cracks, weeds, sand, oil, rubber and crumbs.

use super::super::net::{
    Flat, Look, Net, Point, Strip, apart, lump, mix, parts, push, scatter, shade, steps, tuft, wave,
};
use super::super::section::{LANE, LONG};
use super::{Begins, DIRT, Making, SAND, TAR, on_dust, on_sand};
use crate::kit::{Part, State};
use crate::map::noise::smooth;

impl Making<'_> {
    /// Sand that the wind left: a thin film over all of it, and a drift at the edges. A ruin lies below it.
    pub(super) fn sand(&mut self, loose: &mut Part, nets: &[Net]) {
        let bed = self.bed;
        if self.state == State::Ruined {
            let [first, last] = bed.long;
            let [left, right] = [bed.bands[0][0], bed.bands[bed.bands.len() - 1][1]];
            let (from, to) = ([first, left], [last, right]);
            let count = [steps((last - first) / 0.41), steps((right - left) / 0.46)];
            let mut points = scatter(from, to, count, &mut self.dice);
            points.retain(|at| (bed.within)(*at) && (bed.edge)(*at) > -1e-3);
            points.extend((bed.arcs)());
            let covered = |x: f32| match self.begins {
                Begins::Within => 1.0,
                Begins::Here => smooth(x, 0.5, LONG - 0.6),
            };
            let thick = |at: Flat| {
                let [thin, _] = bed.sand(at);
                let near = 1.0 - smooth((bed.edge)(at), 0.0, 1.7);
                let free = (bed.inner)(at);
                let hills = 0.055 * wave(at, 1.6, self.seed + 31) + 0.02 * wave(at, 0.5, self.seed);
                let deep = 0.028 + 0.075 * near + free * hills;
                mix(thin + 0.004, deep, covered(at[0]))
            };
            let up = |at: Flat| (bed.section)(at) + thick(at);
            let net = Net::over(&points, up, bed.within);
            let look = |at: Point| {
                let at = [at[0], at[2]];
                let solid = smooth(thick(at), -0.012, 0.014);
                let solid = mix(bed.sand(at)[1], solid, covered(at[0]));
                Look {
                    uv: on_sand(at),
                    tint: shade(SAND, 0.93 + 0.07 * wave(at, 1.1, self.seed + 3), solid),
                }
            };
            net.draw(loose, look, |_| true, |_| None);
            return;
        }
        let much = match self.state {
            State::Kept => 0.7,
            State::Worn => 1.0,
            _ => 1.2,
        };
        for net in nets {
            let thick = |at: Flat| {
                let hills = 1.0 + 0.7 * (bed.inner)(at) * wave(at, 0.9, self.seed + 31);
                let feet = self
                    .cracks
                    .iter()
                    .map(|crack| 0.5 * crack.step * crack.below(at));
                0.004 + bed.sand(at)[0] * hills + feet.fold(0.0, f32::max)
            };
            let solid = |at: Flat| {
                let free = (bed.inner)(at);
                let cloud = wave(at, 1.5, self.seed + 33) + 0.5 * wave(at, 0.5, self.seed + 34);
                let base = bed.sand(at)[1];
                let wide = base * (1.0 + 0.55 * cloud) + 0.20 * cloud.max(0.0);
                let feet = self.cracks.iter().map(|crack| crack.below(at));
                let foot = feet.fold(0.0, f32::max) * (0.95 + 0.4 * cloud);
                mix(base, (much * wide).max(foot), free).clamp(0.0, 1.0)
            };
            let mut sheet = net.clone();
            for at in &mut sheet.at {
                at[1] += thick([at[0], at[2]]);
            }
            let open = |at: Point| {
                let at = [at[0], at[2]];
                solid(at) > 0.05 && self.holes.iter().all(|hole| hole.part(at) > 1.0)
            };
            // A film in the middle, and a drift with its grain at the edge.
            let edge = |at: Point| (bed.edge)([at[0], at[2]]) < 1.15 * bed.drift[1];
            for drift in [false, true] {
                let look = |at: Point| {
                    let at = [at[0], at[2]];
                    Look {
                        uv: if drift { on_sand(at) } else { on_dust(at) },
                        tint: shade(SAND, 0.94, solid(at)),
                    }
                };
                sheet.draw(loose, look, |at| open(at) && edge(at) == drift, |_| None);
            }
        }
    }

    /// Fills the cracks with tar or with dirt, and lets weeds grow in them and in the gutter.
    pub(super) fn fill(&mut self, film: &mut Part, weeds: &mut Part, height: &dyn Fn(Flat) -> f32) {
        let dice = &mut self.dice;
        let bad = matches!(self.state, State::Broken | State::Ruined);
        let high = if bad { 0.24 } else { 0.13 };
        for crack in &self.cracks {
            // Of a crack that lifts the road one sees the broken edge.
            if crack.step == 0.0 {
                let (half, seed) = (crack.half, self.seed + 51);
                let joint = crack.way[0][0] <= self.bed.long[0];
                let wide = |part: f32| {
                    let rough = 1.0 + 0.75 * wave([part * 90.0, half * 900.0], 1.0, seed);
                    // A joint goes on in the next piece, and a crack gets thin and ends.
                    let ends = smooth(part, 0.0, 0.2) * (1.0 - smooth(part, 0.75, 1.0));
                    half * rough * if joint { 1.0 } else { ends }
                };
                let strip = Strip {
                    way: &crack.way,
                    half: &wide,
                    soft: if crack.sealed { 1.2 } else { 2.2 },
                    above: 0.007,
                    tint: shade(if crack.sealed { TAR } else { DIRT }, 1.0, 0.85),
                };
                strip.draw(film, height, on_sand);
            }
            let long = apart(crack.way[0], crack.way[crack.way.len() - 1]);
            for _ in 0..steps(long * crack.weeds + 1.0) - 1 {
                let number = usize::from(dice.below(steps(long * 5.0)));
                let Some(on) = crack.way.get(number) else {
                    continue;
                };
                if self.holes.iter().any(|hole| hole.part(*on) < 1.0) {
                    continue;
                }
                let tall = high * dice.between(0.35, 1.0);
                let blades = 5 + dice.below(if bad { 9 } else { 5 });
                tuft(weeds, [on[0], height(*on), on[1]], tall, blades, dice);
            }
        }
        let count = match self.state {
            State::Kept => 1,
            State::Worn => 4,
            State::Broken => 7,
            State::Ruined => 5,
        };
        for number in 0..count {
            let side = if number % 2 == 0 { 1.0 } else { -1.0 };
            let [first, last] = self.bed.long;
            let across = side * (self.bed.half - dice.between(0.02, 0.22));
            let on = [dice.between(first + 0.1, last - 0.1), across];
            if !(self.bed.within)(on) {
                continue;
            }
            let tall = high * dice.between(0.5, 1.2);
            let blades = 6 + dice.below(7);
            tuft(weeds, [on[0], height(on), on[1]], tall, blades, dice);
        }
    }

    /// Rubber that braking wheels left before a stop line, darker to its end.
    pub(super) fn skids(&mut self, loose: &mut Part, height: &dyn Fn(Flat) -> f32) {
        let dice = &mut self.dice;
        for number in 0..2_u8 {
            let [end, long] = [dice.between(1.1, 1.9), dice.between(1.6, 2.7)];
            let middle = -dice.between(1.35, 2.05);
            let aside = dice.between(-0.25, 0.25);
            let dark = if number == 0 { 0.62 } else { 0.34 };
            for wheel in [-0.74, 0.74] {
                let mut before: Option<[u32; 4]> = None;
                for part in parts(9) {
                    let x = end + long * part;
                    let z = middle + wheel + aside * part * part;
                    let solid = dark * (1.0 - smooth(part, 0.25, 1.0)) * smooth(part, 0.0, 0.06);
                    let solid = solid * (0.85 + 0.25 * wave([x, z], 0.3, self.seed + 61));
                    let row = [(-0.085, 0.0), (-0.055, 1.0), (0.055, 1.0), (0.085, 0.0)];
                    let row = row.map(|(by, thick)| {
                        let at = [x, z + by];
                        let look = Look {
                            uv: on_sand(at),
                            tint: shade([0.10, 0.10, 0.11], 1.0, solid * thick),
                        };
                        push(
                            loose,
                            [x, height(at) + 0.0068, z + by],
                            [0.0, 1.0, 0.0],
                            look,
                        )
                    });
                    if let Some(old) = before {
                        for n in 0..3 {
                            loose.triangles.push([old[n], old[n + 1], row[n + 1]]);
                            loose.triangles.push([old[n], row[n + 1], row[n]]);
                        }
                    }
                    before = Some(row);
                }
            }
        }
    }

    /// Spots of oil under the middle of cars that waited.
    pub(super) fn drips(&mut self, film: &mut Part, height: &dyn Fn(Flat) -> f32) {
        let dice = &mut self.dice;
        let count = if self.state == State::Ruined {
            0
        } else {
            1 + dice.below(3)
        };
        let [first, last] = self.bed.long;
        for number in 0..count {
            let side = if dice.part() < 0.5 { 1.0 } else { -1.0 };
            let across = side * 0.5 * LANE + dice.between(-0.28, 0.28);
            let middle = [dice.between(first + 0.6, last - 0.6), across];
            let (large, dark) = (dice.between(0.07, 0.30), dice.between(0.35, 0.75));
            if !(self.bed.within)(middle) || self.holes.iter().any(|hole| hole.part(middle) < 1.6) {
                continue;
            }
            let look = |at: Flat, solid: f32| Look {
                uv: on_sand(at),
                tint: shade([0.13, 0.12, 0.115], 1.0, solid),
            };
            let lies = |at: Flat| [at[0], height(at) + 0.0072, at[1]];
            let up = [0.0, 1.0, 0.0];
            let centre = push(film, lies(middle), up, look(middle, dark));
            let mut before: Option<[u32; 2]> = None;
            for part in parts(14) {
                let turn = if part < 1.0 {
                    part * std::f32::consts::TAU
                } else {
                    0.0
                };
                let [sine, cosine] = crate::kit::sine_and_cosine(turn);
                let rough = 1.0
                    + 0.45
                        * wave(
                            [cosine * 2.0, sine * 2.0],
                            0.9,
                            self.seed + 71 + u32::from(number),
                        );
                let ring = [(0.5, dark), (1.0, 0.0)].map(|(far, solid)| {
                    // Longer the way that cars go.
                    let far = far * large * rough;
                    let at = [middle[0] + 1.35 * cosine * far, middle[1] + sine * far];
                    push(film, lies(at), up, look(at, solid))
                });
                if let Some(old) = before {
                    film.triangles.extend([
                        [centre, ring[0], old[0]],
                        [old[0], ring[0], ring[1]],
                        [old[0], ring[1], old[1]],
                    ]);
                }
                before = Some(ring);
            }
        }
    }

    /// Crumbs of asphalt around the holes and at the edges.
    pub(super) fn stones(&mut self, top: &mut Part, height: &dyn Fn(Flat) -> f32) {
        let dice = &mut self.dice;
        for hole in &self.holes {
            for _ in 0..5 {
                let angle = dice.between(0.0, std::f32::consts::TAU);
                let [sine, cosine] = crate::kit::sine_and_cosine(angle);
                let on = hole.place([cosine, sine], dice.between(0.3, 1.7));
                let size = dice.between(0.018, 0.055);
                let light = dice.between(0.65, 0.95);
                lump(top, [on[0], height(on), on[1]], size, light, dice);
            }
        }
    }
}
