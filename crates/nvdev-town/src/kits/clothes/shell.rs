// SPDX-License-Identifier: GPL-3.0-only

//! Things that keep their own shape: grids of points that lie on nothing, such as a shoe or a hat, and copies of a part of the
//! skin, such as a glove or a stocking.

use std::collections::BTreeMap;

use super::cloth::Spot;
use super::form::{Form, Limb, Weights, heaviest};
use super::math::{V, cross, less, mix, plus, real, unit};
use super::mesh::{Corner, Mesh, faces};

/// Rows of points from the top to the bottom. Seen from outside, the points of a row go to the left.
#[derive(Debug, Clone, Default)]
pub(super) struct Shell {
    pub(super) wide: usize,
    pub(super) at: Vec<V>,
    /// The last point of a row is the first one again.
    pub(super) closed: bool,
    pub(super) weights: Vec<Weights>,
}

impl Shell {
    pub(super) const fn new(wide: usize, closed: bool) -> Self {
        Self {
            wide,
            at: Vec::new(),
            closed,
            weights: Vec::new(),
        }
    }

    pub(super) fn row(&mut self, at: impl IntoIterator<Item = V>) {
        self.at.extend(at);
        debug_assert_eq!(self.at.len() % self.wide, 0);
    }

    pub(super) const fn high(&self) -> usize {
        self.at.len() / self.wide
    }

    /// Everything moves with the skin that is nearest to it.
    pub(super) fn on(mut self, form: &Form, limbs: &[Limb]) -> Self {
        self.weights = self.at.iter().map(|at| form.weights(limbs, *at)).collect();
        self
    }

    /// Everything moves with one bone.
    pub(super) fn with(mut self, bone: u8) -> Self {
        self.weights = vec![[(bone, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]; self.at.len()];
        self
    }

    /// Moves each point to the middle of its neighbours, so much of the way and so many times. The first and the last row stay.
    pub(super) fn relax(&mut self, much: f32, times: usize) {
        let (wide, high) = (self.wide, self.high());
        for _ in 0..times {
            let before = self.at.clone();
            for row in 1..high - 1 {
                for column in 0..wide {
                    let [right, left] = if self.closed {
                        let turn = wide - 1;
                        [(column + turn - 1) % turn, (column + 1) % turn]
                    } else if column == 0 || column == wide - 1 {
                        continue;
                    } else {
                        [column - 1, column + 1]
                    };
                    let near = [
                        row * wide + right,
                        row * wide + left,
                        (row - 1) * wide + column,
                        (row + 1) * wide + column,
                    ];
                    let middle = near
                        .iter()
                        .fold([0.0; 3], |sum, id| plus(sum, before[*id], 0.25));
                    let here = row * wide + column;
                    self.at[here] = [0, 1, 2].map(|n| mix(before[here][n], middle[n], much));
                }
            }
        }
    }

    /// Draws it. `tint` says for a row and a column what its colour is multiplied with.
    pub(super) fn draw(&self, mesh: &mut Mesh, flat: [f32; 2], tint: impl Fn(usize, usize) -> V) {
        mesh.loft(self.wide, &self.at, self.closed, flat, |row, column| {
            (tint(row, column), self.weights[row * self.wide + column])
        });
    }

    /// The spot at a row and a column, each with a part of the way to the next one.
    pub(super) fn spot(&self, row: f32, column: f32) -> Spot {
        let normals = faces(self.wide, &self.at, self.closed);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "held within the grid"
        )]
        let cell = |at: f32, count: usize| (at.max(0.0) as usize).min(count - 2);
        let [r, c] = [cell(row, self.high()), cell(column, self.wide)];
        let [y, x] = [row - real(r), column - real(c)];
        let id = |down: usize, left: usize| (r + down) * self.wide + c + left;
        let parts = [
            ((0, 0), (1.0 - x) * (1.0 - y)),
            ((0, 1), x * (1.0 - y)),
            ((1, 1), x * y),
            ((1, 0), (1.0 - x) * y),
        ];
        let sum = |of: &[V]| {
            parts.iter().fold([0.0; 3], |sum, ((down, left), part)| {
                plus(sum, of[id(*down, *left)], *part)
            })
        };
        let normal = unit(sum(&normals));
        let right = unit(less(self.at[id(0, 0)], self.at[id(0, 1)]));
        let down = unit(cross(right, normal));
        Spot {
            at: sum(&self.at),
            normal,
            right: unit(cross(normal, down)),
            down,
            hollow: 0.0,
            weights: heaviest(parts.iter().flat_map(|((down, left), part)| {
                self.weights[id(*down, *left)].map(|(bone, weight)| (bone, weight * part))
            })),
        }
    }
}

/// A spot turned on what it lies on.
pub(super) fn turned(spot: Spot, angle: f32) -> Spot {
    let [sine, cosine] = crate::kit::sine_and_cosine(angle);
    let turn = |a: V, b: V, sine: f32| [0, 1, 2].map(|n| a[n] * cosine + b[n] * sine);
    Spot {
        right: turn(spot.right, spot.down, -sine),
        down: turn(spot.down, spot.right, sine),
        ..spot
    }
}

/// A copy of the skin where `there` says so of all three corners of a triangle, `off` above it. `flat` gives its place on the
/// picture.
pub(super) fn copy(
    mesh: &mut Mesh,
    form: &Form,
    off: f32,
    tint: V,
    there: impl Fn(V, &Weights) -> bool,
    flat: impl Fn(V) -> [f32; 2],
) {
    let skin = &form.body.surface;
    let Some(moves) = &skin.skin else { return };
    let mut known: BTreeMap<u32, u32> = BTreeMap::new();
    for three in &skin.triangles {
        if !three
            .iter()
            .all(|point| there(skin.at[*point as usize], &moves.weights[*point as usize]))
        {
            continue;
        }
        let ids = three.map(|point| {
            *known.entry(point).or_insert_with(|| {
                let point = point as usize;
                mesh.add(Corner {
                    at: plus(skin.at[point], skin.normals[point], off),
                    normal: skin.normals[point],
                    flat: flat(skin.at[point]),
                    tint,
                    hollow: 0.0,
                    weights: moves.weights[point],
                })
            })
        });
        mesh.triangles.push(ids);
    }
}
