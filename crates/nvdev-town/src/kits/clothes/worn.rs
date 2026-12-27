// SPDX-License-Identifier: GPL-3.0-only

//! What somebody wears already: how thick the cloth is on each spot of a body, so that a coat lies over a shirt and its collar
//! and never cuts through them.

use std::cell::Cell;
use std::collections::BTreeMap;

use super::form::{Form, Limb, Weights};
use super::math::{V, around, dot, less, mix, plus, smooth};
use super::mesh::Mesh;

/// How far a spot of cloth has an effect, and how far it has all of it.
const FAR: f32 = 0.055;
const NEAR: f32 = 0.030;
/// The nodes between which the thickness is worked out once and kept.
const STEP: f32 = 0.022;
const NODES: [usize; 3] = [96, 94, 46];
const LOW: V = [-1.05, -0.04, -0.52];
const ALL: &[Limb] = &[Limb::Trunk, Limb::Left, Limb::Right, Limb::Head];

/// A corner of the cloth: where it is, how far from the body, and what moves it.
#[derive(Debug, Clone, Copy)]
struct Thread {
    at: V,
    far: f32,
    weights: Weights,
    /// It belongs to a sleeve.
    sleeve: bool,
}

/// The clothes below another one.
#[derive(Debug, Clone)]
pub(super) struct Worn {
    cells: BTreeMap<[i32; 3], Vec<Thread>>,
    known: Vec<Cell<f32>>,
}

fn cell(at: V) -> [i32; 3] {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "a body is a few dozen cells high"
    )]
    at.map(|n| (n / FAR).floor() as i32)
}

impl Worn {
    /// Nothing yet.
    pub(super) fn nothing() -> Self {
        let known = vec![Cell::new(f32::NAN); NODES.iter().product()];
        Self {
            cells: BTreeMap::new(),
            known,
        }
    }

    /// With this on it as well.
    pub(super) fn add(&mut self, form: &Form, mesh: &Mesh) {
        for corner in &mesh.corners {
            let (far, _) = form.far(ALL, corner.at);
            if far > 0.0 {
                let sleeve = form.on_arm(&corner.weights) > 0.5;
                let thread = Thread {
                    at: corner.at,
                    far,
                    weights: corner.weights,
                    sleeve,
                };
                self.cells.entry(cell(corner.at)).or_default().push(thread);
            }
        }
        for known in &self.known {
            known.set(f32::NAN);
        }
    }

    fn near(&self, at: V, reach: i32) -> impl Iterator<Item = &Thread> {
        let [x, y, z] = cell(at);
        let around = move |n: i32| n - reach..=n + reach;
        around(x)
            .flat_map(move |x| around(y).flat_map(move |y| around(z).map(move |z| [x, y, z])))
            .filter_map(|cell| self.cells.get(&cell))
            .flatten()
    }

    fn at_node(&self, node: [usize; 3]) -> f32 {
        let place = (node[1] * NODES[2] + node[2]) * NODES[0] + node[0];
        let known = self.known[place].get();
        if !known.is_nan() {
            return known;
        }
        let at = [0, 1, 2].map(|n| LOW[n] + super::math::real(node[n]) * STEP);
        let high = self.near(at, 1).fold(0.0_f32, |most, thread| {
            let way = less(at, thread.at);
            most.max(thread.far * (1.0 - smooth(NEAR, FAR, dot(way, way).sqrt())))
        });
        self.known[place].set(high);
        high
    }

    /// How far from the body the outermost cloth around a place is.
    pub(super) fn high(&self, at: V) -> f32 {
        if self.cells.is_empty() {
            return 0.0;
        }
        let mut cell = [0; 3];
        let mut part = [0.0; 3];
        for n in 0..3 {
            let there =
                ((at[n] - LOW[n]) / STEP).clamp(0.0, super::math::real(NODES[n] - 2) + 0.999);
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "held within the nodes"
            )]
            let whole = there as usize;
            (cell[n], part[n]) = (whole, there - super::math::real(whole));
        }
        let [x, y, z] = cell;
        let along = |y, z| {
            mix(
                self.at_node([x, y, z]),
                self.at_node([x + 1, y, z]),
                part[0],
            )
        };
        let flat = |z| mix(along(y, z), along(y + 1, z), part[1]);
        mix(flat(z), flat(z + 1), part[2])
    }

    /// Moves a place out of the cloth, until it is `gap` above it.
    pub(super) fn out(&self, form: &Form, at: V, gap: f32) -> V {
        let high = self.high(at);
        if high < 0.001 {
            return at;
        }
        let (far, way) = form.far(&[Limb::Trunk, Limb::Left, Limb::Right], at);
        if far < high + gap {
            plus(at, way, high + gap - far)
        } else {
            at
        }
    }

    /// What moves the cloth on the trunk that is nearest to a place, or else what moves the skin. An arm hangs beside the trunk,
    /// and what is tied around a waist does not go with its sleeve.
    pub(super) fn weights(&self, form: &Form, at: V) -> Weights {
        let far = |thread: &Thread| {
            let way = less(at, thread.at);
            dot(way, way)
        };
        let near = self
            .near(at, 1)
            .filter(|thread| !thread.sleeve)
            .min_by(|a, b| far(a).total_cmp(&far(b)));
        near.map_or_else(|| form.weights(&[Limb::Trunk], at), |thread| thread.weights)
    }

    /// How far along a way from a place the outermost cloth is.
    pub(super) fn reach(&self, from: V, way: V, most: f32) -> f32 {
        let mut far = 0.0_f32;
        let mut step = 0.0;
        let mut seen: Vec<[i32; 3]> = Vec::new();
        while step < most {
            let here = cell(plus(from, way, step));
            for [x, y, z] in [
                [0, 0, 0],
                [1, 0, 0],
                [-1, 0, 0],
                [0, 1, 0],
                [0, -1, 0],
                [0, 0, 1],
                [0, 0, -1],
            ] {
                let cell = [here[0] + x, here[1] + y, here[2] + z];
                if seen.contains(&cell) {
                    continue;
                }
                seen.push(cell);
                for thread in self.cells.get(&cell).into_iter().flatten() {
                    let to = less(thread.at, from);
                    let along = dot(to, way);
                    let aside = less(to, way.map(|n| n * along));
                    if along < most && dot(aside, aside) < 0.018 * 0.018 {
                        far = far.max(along);
                    }
                }
            }
            step += FAR * 0.8;
        }
        far
    }

    /// How far the cloth is from an upright line through `middle` at a height, to one side.
    pub(super) fn radius(&self, middle: V, y: f32, angle: f32) -> f32 {
        let way = around(angle);
        let mut most = 0.0_f32;
        for thread in self.cells.values().flatten() {
            let from = less(thread.at, middle);
            let along = from[0] * way[0] + from[2] * way[2];
            let aside = from[0] * way[2] - from[2] * way[0];
            if along > 0.0 && (thread.at[1] - y).abs() < 0.026 && aside.abs() < 0.03 {
                most = most.max(along);
            }
        }
        most
    }
}
