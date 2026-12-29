// SPDX-License-Identifier: GPL-3.0-only

//! Cloth: panels of threads that do not stretch, sewn together at the points that they share, and hung on a body until they
//! lie still. The folds come from that and not from a picture: where there is more cloth than way, it buckles.

use std::collections::BTreeSet;

use super::form::{Form, Limb, Weights, heaviest};
use super::math::{V, apart, chance, cross, dot, hills, less, long, plus, real, smooth, unit};

/// A piece of cloth as it is cut: rows of points from the top to the bottom. Seen from outside, the points of a row go to the
/// left.
#[derive(Debug, Clone)]
pub(super) struct Panel {
    pub(super) wide: usize,
    pub(super) high: usize,
    /// The numbers of its points in the cloth, row by row.
    pub(super) ids: Vec<u32>,
    /// Where each point is on the flat cloth in metres: to the right and down.
    pub(super) flat: Vec<[f32; 2]>,
}

impl Panel {
    pub(super) fn id(&self, row: usize, column: usize) -> usize {
        self.ids[row * self.wide + column] as usize
    }

    /// The two triangles of each field, against the clock when seen from outside, as places in the panel.
    pub(super) fn triangles(&self) -> impl Iterator<Item = [usize; 3]> + '_ {
        let cells = (0..self.high - 1).flat_map(|row| (0..self.wide - 1).map(move |n| (row, n)));
        cells.flat_map(|(row, column)| {
            let a = row * self.wide + column;
            let [b, c, d] = [a + 1, a + self.wide + 1, a + self.wide];
            // The diagonals change from field to field, so no fold follows them all.
            if (row + column) % 2 == 0 {
                [[a, b, c], [a, c, d]]
            } else {
                [[a, b, d], [b, c, d]]
            }
        })
    }
}

/// How a cloth behaves.
#[derive(Debug, Clone, Copy)]
pub(super) struct Stuff {
    /// How much a skew field is set right in each round, from 0 to 1.
    pub(super) shear: f32,
    /// The same for a fold. Thin cotton has little, leather much.
    pub(super) bend: f32,
    /// How far it falls in each step.
    pub(super) weight: f32,
}

/// Two points that belong so far from each other.
#[derive(Debug, Clone, Copy)]
struct Link {
    a: u32,
    b: u32,
    rest: f32,
    hold: f32,
}

/// Panels that share points.
#[derive(Debug, Clone, Default)]
pub(super) struct Cloth {
    pub(super) at: Vec<V>,
    pub(super) panels: Vec<Panel>,
    /// How far each point stays from the body.
    pub(super) gap: Vec<f32>,
    /// Which limbs are in its way. The first is the one that it lies on.
    pub(super) limbs: Vec<&'static [Limb]>,
    /// How much further it stays from the others, because there is cloth on them as well.
    pub(super) extra: Vec<f32>,
    /// Where some points go, and stay.
    pub(super) pins: Vec<(u32, V)>,
    links: Vec<Link>,
    /// What moves each point, once it hangs.
    pub(super) weights: Vec<Weights>,
    pub(super) normals: Vec<V>,
    /// From -1 on a ridge to 1 in a hollow.
    pub(super) hollow: Vec<f32>,
}

/// How long a cloth hangs, and what else is in its way.
pub(super) struct Hang<'a> {
    pub(super) steps: usize,
    pub(super) stuff: Stuff,
    /// Moves a point out of something that is no body: another garment, or the other leg.
    pub(super) held: &'a dyn Fn(usize, V) -> V,
}

/// How often everything is set right in each step.
const ROUNDS: usize = 8;

impl Cloth {
    /// A new point.
    pub(super) fn point(&mut self, at: V, gap: f32, limbs: &'static [Limb]) -> u32 {
        self.at.push(at);
        self.gap.push(gap);
        self.limbs.push(limbs);
        self.extra.push(0.0);
        u32::try_from(self.at.len() - 1).expect("a garment has few points")
    }

    /// A new panel of these points, row by row. The column `centre` runs straight down on the cut cloth, `right` metres to
    /// the right of 0, and the first row is `down` metres below 0.
    pub(super) fn panel(
        &mut self,
        wide: usize,
        ids: Vec<u32>,
        centre: usize,
        [right, down]: [f32; 2],
    ) -> usize {
        let high = ids.len() / wide;
        let mut flat = vec![[0.0; 2]; ids.len()];
        let at = |row: usize, column: usize| self.at[ids[row * wide + column] as usize];
        let mut far = down;
        for row in 0..high {
            if row > 0 {
                let ways = (0..wide).map(|column| apart(at(row, column), at(row - 1, column)));
                far += ways.sum::<f32>() / real(wide);
            }
            let mut sum = right;
            flat[row * wide + centre] = [sum, far];
            for column in centre + 1..wide {
                sum -= apart(at(row, column), at(row, column - 1));
                flat[row * wide + column] = [sum, far];
            }
            sum = right;
            for column in (0..centre).rev() {
                sum += apart(at(row, column), at(row, column + 1));
                flat[row * wide + column] = [sum, far];
            }
        }
        self.panels.push(Panel {
            wide,
            high,
            ids,
            flat,
        });
        self.panels.len() - 1
    }

    /// Takes the shape that it has now as the one in which it was cut. `more` says for a place in a panel how many times
    /// longer the cloth is there, across and down.
    pub(super) fn cut(&mut self, stuff: Stuff, more: impl Fn(usize, [f32; 2]) -> [f32; 2]) {
        let mut known = BTreeSet::new();
        let mut links = Vec::new();
        for (number, panel) in self.panels.iter().enumerate() {
            let mut link = |a: usize, b: usize, hold: f32, down: f32| {
                let [one, two] = [panel.ids[a], panel.ids[b]];
                if one == two || !known.insert((one.min(two), one.max(two))) {
                    return;
                }
                let [there, here] = [panel.flat[a], panel.flat[b]];
                let middle = [0, 1].map(|n| f32::midpoint(there[n], here[n]));
                let [wider, longer] = more(number, middle);
                let rest = apart(self.at[one as usize], self.at[two as usize]);
                links.push(Link {
                    a: one,
                    b: two,
                    rest: rest * (wider + (longer - wider) * down),
                    hold,
                });
            };
            for row in 0..panel.high {
                for column in 0..panel.wide {
                    let here = row * panel.wide + column;
                    let [right, down] = [column + 1 < panel.wide, row + 1 < panel.high];
                    if right {
                        link(here, here + 1, 1.0, 0.0);
                    }
                    if down {
                        link(here, here + panel.wide, 1.0, 1.0);
                    }
                    if right && down {
                        link(here, here + panel.wide + 1, stuff.shear, 0.5);
                        link(here + 1, here + panel.wide, stuff.shear, 0.5);
                    }
                    if column + 2 < panel.wide {
                        link(here, here + 2, stuff.bend, 0.0);
                    }
                    if row + 2 < panel.high {
                        link(here, here + 2 * panel.wide, stuff.bend, 1.0);
                    }
                }
            }
        }
        self.links = links;
    }

    /// Crumples it, and lays it nearer to the body than it was cut: so much of the way, from 0 to 1. Then it has to find
    /// places for all of its cloth, and that makes the folds. `waves` says how many there are in a metre, across and down.
    /// `much` gives for a point how deep they are, and how much nearer.
    pub(super) fn crumple(
        &mut self,
        form: &Form,
        seed: u32,
        waves: [f32; 2],
        much: impl Fn(usize) -> [f32; 2],
    ) {
        let mut flat = vec![[0.0; 2]; self.at.len()];
        for (number, panel) in self.panels.iter().enumerate() {
            for (id, at) in panel.ids.iter().zip(&panel.flat) {
                flat[*id as usize] = [at[0] + real(number) * 3.7, at[1]];
            }
        }
        for (number, at) in self.at.iter_mut().enumerate() {
            let [size, nearer] = much(number);
            let (far, out) = form.far(&self.limbs[number][..1], *at);
            if far > self.gap[number] && far < 0.3 {
                *at = plus(*at, out, (self.gap[number] - far) * nearer);
            }
            let [x, y] = flat[number];
            // Folds do not run straight down: they lean, more here and less there.
            let place = [(x + 0.35 * y) * waves[0], (y - 0.2 * x) * waves[1]];
            let fold = hills(seed, place) + 0.5 * hills(seed + 1, place.map(|n| n * 2.1));
            *at = plus(*at, out, size * (fold + 0.6));
            let by = [0, 1, 2].map(|n| chance(seed, number, n) - 0.5);
            *at = plus(*at, by, size * 0.3);
        }
    }

    /// Hangs it on the body until it lies still.
    pub(super) fn hang(&mut self, form: &Form, hang: &Hang) {
        let starts: Vec<V> = self
            .pins
            .iter()
            .map(|(point, _)| self.at[*point as usize])
            .collect();
        let mut free = vec![true; self.at.len()];
        for (point, _) in &self.pins {
            free[*point as usize] = false;
        }
        let mut before = self.at.clone();
        let steps = if form.rough {
            hang.steps.div_ceil(3)
        } else {
            hang.steps
        };
        for step in 0..steps {
            let part = real(step + 1) / real(steps);
            // It is lively first and comes to rest later.
            let keeps = 0.985 - 0.25 * smooth(0.55, 1.0, part);
            for point in 0..self.at.len() {
                if free[point] {
                    let at = self.at[point];
                    let mut next = plus(at, less(at, before[point]), keeps);
                    next[1] -= hang.stuff.weight;
                    before[point] = at;
                    self.at[point] = next;
                }
            }
            let pulled = smooth(0.0, 0.4, part);
            for ((point, end), start) in self.pins.iter().zip(&starts) {
                self.at[*point as usize] = super::math::between(*start, *end, pulled);
            }
            for round in 0..ROUNDS {
                self.pull(&free);
                if round % 2 == 1 {
                    self.push_out(form, hang, &free, &mut before);
                }
            }
        }
    }

    /// Sets every link right, one after the other.
    fn pull(&mut self, free: &[bool]) {
        for link in &self.links {
            let [a, b] = [link.a as usize, link.b as usize];
            let way = less(self.at[b], self.at[a]);
            let far = long(way).max(1e-6);
            let by = (far - link.rest) / far * link.hold;
            match (free[a], free[b]) {
                (true, true) => {
                    self.at[a] = plus(self.at[a], way, by * 0.5);
                    self.at[b] = plus(self.at[b], way, by * -0.5);
                }
                (true, false) => self.at[a] = plus(self.at[a], way, by),
                (false, true) => self.at[b] = plus(self.at[b], way, -by),
                (false, false) => {}
            }
        }
    }

    /// Moves what is in the body out of it. There it rubs, and does not slide as on ice.
    fn push_out(&mut self, form: &Form, hang: &Hang, free: &[bool], before: &mut [V]) {
        for point in 0..self.at.len() {
            if !free[point] {
                continue;
            }
            let at = self.at[point];
            let mut next = (hang.held)(point, at);
            let with_extra = self.gap[point] + self.extra[point];
            let mut gap = self.gap[point];
            for limb in self.limbs[point] {
                if let Some((far, out)) = form.push(&[*limb], next, gap) {
                    if far < gap {
                        next = plus(next, out, gap - far);
                        let slid = less(next, before[point]);
                        let along = plus(slid, out, -dot(slid, out));
                        before[point] = plus(before[point], along, 0.5);
                    }
                }
                gap = with_extra;
            }
            self.at[point] = next;
        }
    }

    /// The points beside each point.
    fn beside(&self) -> Vec<Vec<u32>> {
        let mut beside: Vec<Vec<u32>> = vec![Vec::new(); self.at.len()];
        for panel in &self.panels {
            for row in 0..panel.high {
                for column in 0..panel.wide {
                    let here = panel.id(row, column);
                    for other in [
                        (column + 1 < panel.wide).then(|| panel.id(row, column + 1)),
                        (row + 1 < panel.high).then(|| panel.id(row + 1, column)),
                    ]
                    .into_iter()
                    .flatten()
                    .filter(|other| *other != here)
                    {
                        for (one, two) in [(here, other), (other, here)] {
                            let two = u32::try_from(two).expect("a garment has few points");
                            if !beside[one].contains(&two) {
                                beside[one].push(two);
                            }
                        }
                    }
                }
            }
        }
        beside
    }

    /// Finds out, once it hangs, where it faces, where it is hollow, and what moves it.
    pub(super) fn finish(
        &mut self,
        form: &Form,
        limbs: impl Fn(usize, V) -> &'static [Limb],
        rounds: usize,
    ) {
        let mut normals = vec![[0.0; 3]; self.at.len()];
        let beside = self.beside();
        for panel in &self.panels {
            for three in panel.triangles() {
                let ids = three.map(|n| panel.ids[n]);
                let [a, b, c] = ids.map(|id| self.at[id as usize]);
                let faces = cross(less(b, a), less(c, a));
                for id in ids {
                    normals[id as usize] = plus(normals[id as usize], faces, 1.0);
                }
            }
        }
        self.normals = normals.into_iter().map(unit).collect();
        let hollow: Vec<f32> = (0..self.at.len())
            .map(|point| {
                let near = &beside[point];
                let (mut middle, mut size) = ([0.0; 3], 0.0);
                for other in near {
                    let way = less(self.at[*other as usize], self.at[point]);
                    middle = plus(middle, way, 1.0 / real(near.len()));
                    size += long(way) / real(near.len());
                }
                dot(middle, self.normals[point]) / size.max(1e-6)
            })
            .collect();
        // A fold is as wide as a few points, so each asks those beside it.
        self.hollow = (0..self.at.len())
            .map(|point| {
                let near = &beside[point];
                let others: f32 = near.iter().map(|other| hollow[*other as usize]).sum();
                let mean = others / real(near.len().max(1));
                ((hollow[point] + mean) * 2.2).clamp(-1.0, 1.0)
            })
            .collect();
        self.weights = (0..self.at.len())
            .map(|point| form.weights(limbs(point, self.at[point]), self.at[point]))
            .collect();
        self.soften(rounds);
    }

    /// Each point takes a half of its weights from those beside it, so many times.
    pub(super) fn soften(&mut self, rounds: usize) {
        let beside = self.beside();
        for _ in 0..rounds {
            self.weights = (0..self.at.len())
                .map(|point| {
                    let near = &beside[point];
                    let share = 1.0 / real(near.len().max(1));
                    let others = near.iter().flat_map(|other| self.weights[*other as usize]);
                    let others = others.map(|(bone, weight)| (bone, weight * share));
                    heaviest(self.weights[point].into_iter().chain(others))
                })
                .collect();
        }
    }

    /// The place on the flat cloth of a point of a panel.
    pub(super) fn flat(&self, panel: usize, row: usize, column: usize) -> [f32; 2] {
        let panel = &self.panels[panel];
        panel.flat[row * panel.wide + column]
    }

    /// Moves a point out of the cloth, until it is `gap` above the points beside it that are in `of`.
    pub(super) fn over(&self, of: &[u32], at: V, gap: f32) -> V {
        let mut near = [(f32::MAX, 0_usize); 4];
        for id in of {
            let way = less(at, self.at[*id as usize]);
            let far = dot(way, way);
            if far < near[3].0 {
                near[3] = (far, *id as usize);
                near.sort_by(|a, b| a.0.total_cmp(&b.0));
            }
        }
        let (mut normal, mut on, mut sum) = ([0.0; 3], [0.0; 3], 0.0);
        for (far, id) in near.iter().filter(|(far, _)| *far < f32::MAX) {
            let part = 1.0 / (far + 1e-5);
            normal = plus(normal, self.normals[*id], part);
            on = plus(on, self.at[*id], part);
            sum += part;
        }
        if sum <= 0.0 {
            return at;
        }
        let normal = unit(normal);
        let high = dot(less(at, on.map(|n| n / sum)), normal);
        plus(at, normal, (gap - high).max(0.0))
    }

    /// The spot that was cut there, so many metres to the right and down, on panels that lie below each other. Beyond them it
    /// is on their edge.
    #[allow(
        clippy::many_single_char_names,
        reason = "x and y in one square of the cloth"
    )]
    pub(super) fn spot(&self, panels: &[usize], [right, down]: [f32; 2]) -> Spot {
        let ends = |panel: &&usize| {
            let flat = &self.panels[**panel].flat;
            down <= flat[flat.len() - 1][1]
        };
        let panel = panels
            .iter()
            .find(ends)
            .unwrap_or(&panels[panels.len() - 1]);
        let panel = &self.panels[*panel];
        let first = |row: usize| panel.flat[row * panel.wide][1];
        let row = (1..panel.high - 1)
            .find(|row| down < first(*row))
            .unwrap_or(panel.high - 1)
            - 1;
        let run = (first(row + 1) - first(row)).max(1e-6);
        let y = ((down - first(row)) / run).clamp(0.0, 1.0);
        let across = |column: usize| {
            let [above, below] = [row, row + 1].map(|row| panel.flat[row * panel.wide + column][0]);
            above + (below - above) * y
        };
        let last = panel.wide - 1;
        let column = (1..last)
            .find(|column| right > across(*column))
            .unwrap_or(last)
            - 1;
        let run = (across(column) - across(column + 1)).max(1e-6);
        let x = ((across(column) - right) / run).clamp(0.0, 1.0);
        // The same two triangles as in the picture, so what lies on them does not cut through them.
        let ids = [
            panel.id(row, column),
            panel.id(row, column + 1),
            panel.id(row + 1, column + 1),
            panel.id(row + 1, column),
        ];
        let parts = if (row + column) % 2 == 0 {
            if x > y {
                [1.0 - x, x - y, y, 0.0]
            } else {
                [1.0 - y, 0.0, x, y - x]
            }
        } else if x + y < 1.0 {
            [1.0 - x - y, x, 0.0, y]
        } else {
            [0.0, 1.0 - y, x + y - 1.0, 1.0 - x]
        };
        let sum = |of: &[V]| (0..4).fold([0.0; 3], |sum, n| plus(sum, of[ids[n]], parts[n]));
        let [a, b, c, d] = ids.map(|id| self.at[id]);
        let left = plus(less(b, a), less(c, d), 1.0);
        let below = plus(less(d, a), less(c, b), 1.0);
        let normal = unit(sum(&self.normals));
        let flat = |way: V| unit(plus(way, normal, -dot(way, normal)));
        Spot {
            at: sum(&self.at),
            normal,
            right: flat(left.map(|n| -n)),
            down: flat(below),
            hollow: (0..4).map(|n| self.hollow[ids[n]] * parts[n]).sum(),
            weights: heaviest((0..4).flat_map(|n| {
                self.weights[ids[n]].map(|(bone, weight)| (bone, weight * parts[n]))
            })),
        }
    }
}

/// A spot on cloth that hangs.
#[derive(Debug, Clone, Copy)]
pub(super) struct Spot {
    pub(super) at: V,
    pub(super) normal: V,
    /// To the right on the cut cloth, seen from outside.
    pub(super) right: V,
    /// Down on the cut cloth.
    pub(super) down: V,
    pub(super) hollow: f32,
    pub(super) weights: Weights,
}
