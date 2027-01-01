// SPDX-License-Identifier: GPL-3.0-only

//! What is drawn of a garment: its panels, and what is sewn on them. Everything that lies on cloth follows its folds and moves
//! with the same bones.

use std::collections::BTreeSet;

use super::cloth::{Cloth, Spot};
use super::form::{Form, Weights, heaviest};
use super::math::{V, apart, cross, dot, less, mix, plus, real, smooth, unit};
use crate::kit::{Part, Skin, Surface, sine_and_cosine};

/// One corner of a triangle.
#[derive(Debug, Clone, Copy)]
pub(super) struct Corner {
    pub(super) at: V,
    pub(super) normal: V,
    /// Where it is on the flat cloth in metres: to the right and down.
    pub(super) flat: [f32; 2],
    /// What the colour is multiplied with.
    pub(super) tint: V,
    /// From -1 on a ridge to 1 in a hollow.
    pub(super) hollow: f32,
    pub(super) weights: Weights,
}

/// The triangles of a garment in one material.
#[derive(Debug, Clone, Default)]
pub(super) struct Mesh {
    pub(super) corners: Vec<Corner>,
    pub(super) triangles: Vec<[u32; 3]>,
    /// So many of the corners are those of the cloth itself. The others are sewn on it.
    pub(super) cloth: usize,
}

/// A point of the profile of a ribbon: how far to the left of its middle, how high above the cloth, and its tint.
pub(super) type Profile = [(f32, f32, f32)];

impl Mesh {
    pub(super) fn add(&mut self, corner: Corner) -> u32 {
        self.corners.push(corner);
        u32::try_from(self.corners.len() - 1).expect("a garment has few corners")
    }

    /// Adds a grid of corners, row by row, as a panel lies: rows go down, and columns to the left seen from outside.
    pub(super) fn grid(&mut self, wide: usize, corners: &[Corner]) {
        let first = u32::try_from(self.corners.len()).expect("a garment has few corners");
        self.corners.extend(corners);
        let id = |row: usize, column: usize| {
            first + u32::try_from(row * wide + column).expect("a garment has few corners")
        };
        for row in 0..corners.len() / wide - 1 {
            for column in 0..wide - 1 {
                let [a, b] = [id(row, column), id(row, column + 1)];
                let [c, d] = [id(row + 1, column + 1), id(row + 1, column)];
                self.triangles.extend([[a, b, c], [a, c, d]]);
            }
        }
    }

    /// Adds a panel of cloth as it hangs.
    pub(super) fn panel(&mut self, cloth: &Cloth, panel: usize) {
        let first = u32::try_from(self.corners.len()).expect("a garment has few corners");
        let panel = &cloth.panels[panel];
        for (id, flat) in panel.ids.iter().zip(&panel.flat) {
            let id = *id as usize;
            self.corners.push(Corner {
                at: cloth.at[id],
                normal: cloth.normals[id],
                flat: *flat,
                tint: [1.0; 3],
                hollow: cloth.hollow[id],
                weights: cloth.weights[id],
            });
        }
        for three in panel.triangles() {
            // A point that is there twice has no triangle.
            let ids = three.map(|n| panel.ids[n]);
            if ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2] {
                self.triangles
                    .push(three.map(|n| first + u32::try_from(n).unwrap_or(0)));
            }
        }
    }

    /// Adds a ribbon that lies on a panel along a line of places, given in metres on the flat cloth.
    pub(super) fn ribbon(
        &mut self,
        cloth: &Cloth,
        panels: &[usize],
        line: &[[f32; 2]],
        profile: &Profile,
    ) {
        let mut corners = Vec::with_capacity(line.len() * profile.len());
        for (number, at) in line.iter().enumerate() {
            let [before, after] = [number.saturating_sub(1), (number + 1).min(line.len() - 1)];
            let way = [0, 1].map(|n| line[after][n] - line[before][n]);
            let size = (way[0] * way[0] + way[1] * way[1]).sqrt().max(1e-6);
            // To the left of a line that goes down.
            let left = [-way[1] / size, way[0] / size];
            for (place, (aside, high, tint)) in profile.iter().enumerate() {
                let flat = [at[0] + left[0] * aside, at[1] + left[1] * aside];
                let spot = cloth.spot(panels, flat);
                let out = plus(spot.right.map(|n| n * left[0]), spot.down, left[1]);
                corners.push(Corner {
                    at: plus(spot.at, spot.normal, *high),
                    normal: lean(profile, place, spot.normal, out),
                    flat,
                    tint: [*tint; 3],
                    hollow: spot.hollow,
                    weights: spot.weights,
                });
            }
        }
        self.grid(profile.len(), &corners);
    }

    /// Adds a ribbon over the line at 0 where two rows of panels meet: what is to the left of it lies on the second ones.
    pub(super) fn straight(
        &mut self,
        cloth: &Cloth,
        panels: [&[usize]; 2],
        line: &[[f32; 2]],
        profile: &Profile,
    ) {
        let mut corners = Vec::with_capacity(line.len() * profile.len());
        for at in line {
            for (place, (aside, high, tint)) in profile.iter().enumerate() {
                let flat = [at[0] - aside, at[1]];
                let spot = cloth.spot(panels[usize::from(flat[0] < 0.0)], flat);
                corners.push(Corner {
                    at: plus(spot.at, spot.normal, *high),
                    normal: lean(profile, place, spot.normal, spot.right.map(|n| -n)),
                    flat,
                    tint: [*tint; 3],
                    hollow: spot.hollow,
                    weights: spot.weights,
                });
            }
        }
        self.grid(profile.len(), &corners);
    }

    /// Adds a button: a small round thing with a rim that lies on a spot.
    pub(super) fn button(&mut self, spot: &Spot, flat: [f32; 2], radius: f32, tint: V) {
        const SIDES: usize = 8;
        let first = u32::try_from(self.corners.len()).expect("a garment has few corners");
        let rings = [
            (1.0, 0.15, 0.9),
            (0.96, 0.42, 0.75),
            (0.7, 0.5, 0.1),
            (0.55, 0.32, -0.5),
        ];
        for (wide, high, lean) in rings {
            for turn in 0..SIDES {
                let [sine, cosine] =
                    sine_and_cosine(real(turn) / real(SIDES) * std::f32::consts::TAU);
                let out = plus(spot.right.map(|n| n * cosine), spot.down, -sine);
                self.corners.push(Corner {
                    at: plus(
                        plus(spot.at, out, radius * wide),
                        spot.normal,
                        radius * high,
                    ),
                    normal: unit(plus(spot.normal, out, lean)),
                    flat: [
                        flat[0] + cosine * radius * wide,
                        flat[1] - sine * radius * wide,
                    ],
                    tint: tint.map(|n| n * if lean < 0.0 { 0.6 } else { 1.0 }),
                    hollow: 0.0,
                    weights: spot.weights,
                });
            }
        }
        let sides = u32::try_from(SIDES).unwrap_or(0);
        for ring in 0..3 {
            for side in 0..sides {
                let [a, b] = [side, (side + 1) % sides].map(|side| first + ring * sides + side);
                self.triangles
                    .extend([[a, b, b + sides], [a, b + sides, a + sides]]);
            }
        }
        let last = first + 3 * sides;
        self.triangles
            .extend((2..sides).map(|side| [last, last + side - 1, last + side]));
    }

    /// Adds a piece of cloth that is sewn on another one. `outline` gives the place on the flat cloth for a part of its width
    /// from the right to the left and of its height from the top to the bottom, each from 0 to 1.
    pub(super) fn patch(&mut self, cloth: &Cloth, panels: &[usize], patch: &Patch) {
        let [wide, high] = patch.fields;
        // The outermost lines are its edge, which goes down to the cloth.
        let line = |n: usize, fields: usize| {
            if n == 0 {
                (0.0, true)
            } else if n == fields + 2 {
                (1.0, true)
            } else {
                (real(n - 1) / real(fields), false)
            }
        };
        let mut corners = Vec::with_capacity((wide + 3) * (high + 3));
        for row in 0..high + 3 {
            for column in 0..wide + 3 {
                let [(x, low_x), (y, low_y)] = [line(column, wide), line(row, high)];
                let flat = (patch.outline)(x, y);
                let middle = (patch.outline)(0.5, 0.5);
                let spot = cloth.spot(panels, flat);
                let edge = low_x || low_y;
                let bulge = 16.0 * x * (1.0 - x) * y * (1.0 - y) * patch.bulge;
                // Its mouth stands off a little.
                let mouth = if y < 0.02 {
                    patch.mouth * 4.0 * x * (1.0 - x)
                } else {
                    0.0
                };
                let rise = if edge { 0.0002 } else { patch.thick + bulge } + mouth;
                let away = [flat[0] - middle[0], flat[1] - middle[1]];
                let size = (away[0] * away[0] + away[1] * away[1]).sqrt().max(1e-6);
                let out = plus(
                    spot.right.map(|n| n * away[0] / size),
                    spot.down,
                    away[1] / size,
                );
                let near = |part: f32| part < 0.001 || part > 0.999;
                let rim = near(x) || near(y);
                let spread = if edge { 0.0012 } else { 0.0 };
                corners.push(Corner {
                    at: plus(plus(spot.at, spot.normal, rise), out, spread),
                    normal: unit(plus(
                        spot.normal,
                        out,
                        if edge {
                            1.1
                        } else if rim {
                            0.55
                        } else {
                            0.0
                        },
                    )),
                    flat: [flat[0] + patch.shift[0], flat[1] + patch.shift[1]],
                    tint: patch.tint.map(|n| {
                        n * if edge {
                            0.5
                        } else if rim {
                            1.12
                        } else {
                            1.0
                        }
                    }),
                    hollow: if rim { -0.5 } else { spot.hollow },
                    weights: spot.weights,
                });
            }
        }
        self.grid(wide + 3, &corners);
    }

    /// Adds rings or strips of points, row by row, that lie on nothing: a cuff, a hat, a shoe. Rows go down and columns to the
    /// left, seen from outside; with `closed` the last column is the first one again. `flat` is where the picture begins.
    pub(super) fn loft(
        &mut self,
        wide: usize,
        at: &[V],
        closed: bool,
        flat: [f32; 2],
        corner: impl Fn(usize, usize) -> (V, Weights),
    ) {
        let normals = faces(wide, at, closed);
        let mut corners = Vec::with_capacity(at.len());
        let mut down = flat[1];
        for row in 0..at.len() / wide {
            if row > 0 {
                let steps = (0..wide)
                    .map(|column| apart(at[row * wide + column], at[(row - 1) * wide + column]));
                down += steps.sum::<f32>() / real(wide);
            }
            let mut right = flat[0];
            for column in 0..wide {
                let here = row * wide + column;
                if column > 0 {
                    right -= apart(at[here], at[here - 1]);
                }
                let (tint, weights) = corner(row, column);
                corners.push(Corner {
                    at: at[here],
                    normal: normals[here],
                    flat: [right, down],
                    tint,
                    hollow: 0.0,
                    weights,
                });
            }
        }
        self.grid(wide, &corners);
    }

    /// Adds a small block that lies on a spot, `size` wide, high and thick, with a rounded edge.
    pub(super) fn block(&mut self, spot: &Spot, flat: [f32; 2], size: [f32; 3], tint: V) {
        let [wide, high, thick] = [size[0] / 2.0, size[1] / 2.0, size[2]];
        let edge = (thick * 0.6).min(wide * 0.5).min(high * 0.5);
        let line = |half: f32| {
            [
                (half, true),
                (half - edge, false),
                (edge - half, false),
                (-half, true),
            ]
        };
        let mut corners = Vec::with_capacity(16);
        for (down, low_y) in line(-high) {
            for (right, low_x) in line(wide) {
                let low = low_x || low_y;
                let out = plus(
                    spot.right.map(|n| n * right / wide * f32::from(low_x)),
                    spot.down,
                    down / high * f32::from(low_y),
                );
                let place = plus(plus(spot.at, spot.right, right), spot.down, down);
                corners.push(Corner {
                    at: plus(place, spot.normal, if low { 0.0 } else { thick }),
                    normal: unit(plus(spot.normal, out, 1.4)),
                    flat: [flat[0] + right, flat[1] + down],
                    tint: tint.map(|n| n * if low { 0.55 } else { 1.0 }),
                    hollow: if low { 0.5 } else { -0.5 },
                    weights: spot.weights,
                });
            }
        }
        self.grid(4, &corners);
    }

    /// Adds a pouch: a box with a full front that hangs at a spot, `size` wide, high and thick.
    pub(super) fn pouch(&mut self, spot: &Spot, [wide, high, thick]: [f32; 3]) {
        const FIELDS: usize = 6;
        let mut at = Vec::with_capacity((FIELDS + 1) * (FIELDS + 1));
        let line = |n: usize| [-1.0, -0.98, -0.72, 0.0, 0.72, 0.98, 1.0][n];
        for row in 0..=FIELDS {
            for column in 0..=FIELDS {
                let [down, left]: [f32; 2] = [line(row), line(column)];
                let edge = down.abs() > 0.99 || left.abs() > 0.99;
                // Full in the middle and lower down, and round at its edges.
                let full = (1.0 - 0.32 * left.powi(2)) * (1.0 - 0.3 * (down - 0.25).powi(2));
                let out = if edge { 0.0 } else { thick * full };
                let place = plus(
                    plus(spot.at, spot.right, -left * wide / 2.0),
                    spot.down,
                    down * high / 2.0,
                );
                at.push(plus(place, spot.normal, out));
            }
        }
        self.loft(FIELDS + 1, &at, false, [0.0; 2], |row, column| {
            let rim = [row, column].iter().any(|n| *n == 1 || *n == FIELDS - 1);
            let edge = [row, column].iter().any(|n| *n == 0 || *n == FIELDS);
            (
                [if edge {
                    0.5
                } else if rim {
                    1.12
                } else {
                    1.0
                }; 3],
                spot.weights,
            )
        });
    }

    /// How much each corner is worth when triangles have to go: what is sewn on more than cloth, and most of all the cloth
    /// below it, so that it does not come through.
    pub(super) fn worth(&self) -> Vec<f32> {
        const CELL: f32 = 0.016;
        #[allow(
            clippy::cast_possible_truncation,
            reason = "a garment is a few hundred cells high"
        )]
        let cell = |at: V| at.map(|n| (n / CELL).floor() as i32);
        let sewn: std::collections::HashSet<[i32; 3]> = self.corners
            [self.cloth.min(self.corners.len())..]
            .iter()
            .flat_map(|corner| {
                let [x, y, z] = cell(corner.at);
                (-1..=1).flat_map(move |dx| {
                    (-1..=1).flat_map(move |dy| (-1..=1).map(move |dz| [x + dx, y + dy, z + dz]))
                })
            })
            .collect();
        self.corners
            .iter()
            .enumerate()
            .map(|(number, corner)| {
                if number >= self.cloth {
                    12.0
                } else if sewn.contains(&cell(corner.at)) {
                    40.0
                } else {
                    1.0
                }
            })
            .collect()
    }

    /// The part that is drawn, with the bones of the body.
    pub(super) fn part(self, surface: Surface, form: &Form) -> Part {
        let mut part = Part::new(surface);
        let mut weights = Vec::with_capacity(self.corners.len());
        for corner in &self.corners {
            part.at.push(corner.at);
            part.normals.push(unit(corner.normal));
            part.uv.push(surface.uv(corner.flat[0], corner.flat[1]));
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "held between 0 and 255"
            )]
            let [r, g, b] = corner
                .tint
                .map(|n| (n * 255.0).round().clamp(0.0, 255.0) as u8);
            part.tint.push([r, g, b, 255]);
            weights.push(corner.weights);
        }
        part.triangles = self.triangles;
        part.skin = Some(Skin {
            bones: form.body.bones.iter().map(|bone| bone.name).collect(),
            weights,
        });
        part
    }

    /// Makes the weave so many times finer.
    pub(super) fn finer(&mut self, much: f32) {
        for corner in &mut self.corners {
            corner.flat = corner.flat.map(|n| n * much);
        }
    }

    /// Where a belt holds clothes they go with the hips alone, and neither garment comes through the other. When somebody sits
    /// down, a waist stays on the hips and does not go with the legs.
    pub(super) fn held_by(&mut self, form: &Form, belt: f32) {
        let hips = form.bone("Hip");
        let joint = form.sides[0].leg[1];
        for corner in &mut self.corners {
            let y = corner.at[1];
            let free = 1.0 - form.on_arm(&corner.weights);
            let stays = smooth(joint - 0.02, joint + 0.085, y) * free;
            let share = smooth(belt - 0.08, belt - 0.02, y)
                * (1.0 - smooth(belt + 0.03, belt + 0.12, y))
                * free;
            let own = corner.weights.into_iter().flat_map(|(bone, weight)| {
                let off = if form.of_a_leg(bone) {
                    weight * stays
                } else {
                    0.0
                };
                [
                    (bone, (weight - off) * (1.0 - share)),
                    (hips, off * (1.0 - share)),
                ]
            });
            corner.weights = heaviest(own.chain([(hips, share)]));
        }
    }

    /// Keeps only the triangles with a corner that one sees.
    pub(super) fn keep(&mut self, seen: impl Fn(V) -> bool) {
        let corners = &self.corners;
        self.triangles.retain(|three| {
            three
                .iter()
                .any(|corner| seen(corners[*corner as usize].at))
        });
    }

    /// Darkens the cloth where two panels are sewn together.
    pub(super) fn sewn_at(&mut self, places: impl Iterator<Item = V>) {
        let there: BTreeSet<[u32; 3]> = places.map(|at| at.map(f32::to_bits)).collect();
        for corner in &mut self.corners[..self.cloth] {
            if there.contains(&corner.at.map(f32::to_bits)) {
                corner.tint = corner.tint.map(|n| n * 0.66);
            }
        }
    }

    /// Changes the tint of all corners from this one on.
    pub(super) fn dye(&mut self, from: usize, tint: impl Fn(&Corner) -> V) {
        for corner in &mut self.corners[from..] {
            let by = tint(corner);
            corner.tint = [0, 1, 2].map(|n| corner.tint[n] * by[n]);
        }
    }
}

/// Something that is sewn on.
pub(super) struct Patch<'a> {
    pub(super) outline: &'a dyn Fn(f32, f32) -> [f32; 2],
    /// How many fields it has across and down, without its edge.
    pub(super) fields: [usize; 2],
    pub(super) thick: f32,
    /// How far its middle stands off.
    pub(super) bulge: f32,
    /// How far its upper edge stands off.
    pub(super) mouth: f32,
    pub(super) tint: V,
    /// Moves the picture, so that its cloth is another piece than the one below.
    pub(super) shift: [f32; 2],
}

/// Where a ribbon faces at a point of its profile.
fn lean(profile: &Profile, place: usize, normal: V, out: V) -> V {
    let [before, after] = [place.saturating_sub(1), (place + 1).min(profile.len() - 1)];
    let run = profile[after].0 - profile[before].0;
    let rise = profile[after].1 - profile[before].1;
    let slope = if run.abs() > 1e-9 { rise / run } else { 0.0 };
    unit(plus(normal, out, -slope.clamp(-1.4, 1.4)))
}

/// A rounded seam or hem so wide and so thick, with dirt along its edges and its ridge rubbed.
pub(super) fn welt(wide: f32, thick: f32) -> [(f32, f32, f32); 4] {
    let half = wide / 2.0;
    [
        (-half, 0.0001, 0.55),
        (-half * 0.62, thick, 1.12),
        (half * 0.62, thick, 1.12),
        (half, 0.0001, 0.55),
    ]
}

/// A line of places in metres on the flat cloth with no step longer than this.
pub(super) fn steps(line: &[[f32; 2]], most: f32) -> Vec<[f32; 2]> {
    let mut all = vec![line[0]];
    for pair in line.windows(2) {
        let far = apart([pair[0][0], pair[0][1], 0.0], [pair[1][0], pair[1][1], 0.0]);
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a garment is a few hundred steps long at most"
        )]
        let count = (far / most).ceil().max(1.0) as usize;
        for step in 1..=count {
            let part = real(step) / real(count);
            all.push([0, 1].map(|n| mix(pair[0][n], pair[1][n], part)));
        }
    }
    all
}

/// Where the corners of a grid face, by their places alone. Rows go down and columns to the left, as in a panel; `closed`
/// says that the last column is the first one again.
pub(super) fn faces(wide: usize, at: &[V], closed: bool) -> Vec<V> {
    let high = at.len() / wide;
    let id = |row: usize, column: usize| at[row * wide + column];
    let mut all = Vec::with_capacity(at.len());
    for row in 0..high {
        for column in 0..wide {
            let [up, down] = [row.saturating_sub(1), (row + 1).min(high - 1)];
            let (right, left) = if closed {
                let turn = wide - 1;
                (
                    id(row, (column + turn - 1) % turn),
                    id(row, (column + 1) % turn),
                )
            } else {
                (
                    id(row, column.saturating_sub(1)),
                    id(row, (column + 1).min(wide - 1)),
                )
            };
            let along = less(left, right);
            let below = less(id(down, column), id(up, column));
            // Left cross down faces out: (-1,0,0) x (0,-1,0) = (0,0,1), seen from +Z.
            let out = cross(along, below);
            all.push(if dot(out, out) > 0.0 {
                unit(out)
            } else {
                [0.0, 1.0, 0.0]
            });
        }
    }
    all
}
