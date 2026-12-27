// SPDX-License-Identifier: GPL-3.0-only

//! What is sewn on: bands, cuffs, collars, pockets, seams, buttons.

use std::f32::consts::TAU;

use super::cloth::{Cloth, Spot};
use super::form::{Form, Limb, ring};
use super::legs::{Legs, Side};
use super::math::{V, around, between, less, mix, plus, real, smooth, unit};
use super::mesh::{Mesh, Patch, steps, welt};
use super::top::Top;

/// The profile of a band around a limb: how far down, how far out, and its tint. It begins and ends inside.
pub(super) type Rim = [(f32, f32, f32)];

/// A band of doubled cloth so high and so thick, from its upper edge down.
pub(super) fn band(high: f32, thick: f32) -> [(f32, f32, f32); 7] {
    [
        (0.012, -0.001, 0.4),
        (0.0015, 0.0, 0.62),
        (0.0, thick * 0.6, 1.1),
        (0.004, thick, 1.0),
        (high - 0.004, thick, 1.0),
        (high, thick * 0.7, 0.85),
        (high + 0.001, -0.002, 0.45),
    ]
}

/// The same with an inside at its lower edge as well, for a band that hangs free there.
pub(super) fn cuff(high: f32, thick: f32) -> [(f32, f32, f32); 7] {
    [
        (-0.003, -0.002, 0.5),
        (0.0, thick * 0.7, 0.9),
        (0.005, thick, 1.0),
        (high - 0.005, thick, 1.0),
        (high, thick * 0.6, 1.12),
        (high - 0.002, -0.0005, 0.6),
        (high - 0.02, -0.001, 0.3),
    ]
}

/// A band around an arm or a leg, from `down` metres below its first joint on; `off` is how far it is from the skin.
pub(super) fn around_limb(
    mesh: &mut Mesh,
    form: &Form,
    limb: Limb,
    joints: [V; 3],
    [down, off]: [f32; 2],
    rim: &Rim,
    columns: usize,
) {
    let mut at = Vec::with_capacity(rim.len() * (columns + 1));
    let (.., radius) = form.along(limb, joints, down + rim[rim.len() / 2].0);
    for (below, out, _) in rim {
        let (middle, way, _) = form.along(limb, joints, down + below);
        at.extend((0..=columns).map(|column| {
            let angle = real(column % columns) / real(columns) * TAU;
            ring((middle, way, radius + off + out), angle)
        }));
    }
    let weights: Vec<_> = at.iter().map(|at| form.weights(&[limb], *at)).collect();
    mesh.loft(columns + 1, &at, true, [0.0; 2], |row, column| {
        ([rim[row].2; 3], weights[row * (columns + 1) + column])
    });
}

/// A band around the trunk with its upper edge at `y`.
pub(super) fn around_trunk(
    mesh: &mut Mesh,
    form: &Form,
    y: f32,
    off: f32,
    rim: &Rim,
    columns: usize,
) {
    let parts: Vec<f32> = (0..=columns)
        .map(|n| real(n % columns) / real(columns))
        .collect();
    let mut at = Vec::with_capacity(rim.len() * (columns + 1));
    for (below, out, _) in rim {
        at.extend(form.band(y - below, off + out).points(0.0, &parts));
    }
    let weights: Vec<_> = at
        .iter()
        .map(|at| form.weights(&[Limb::Trunk], *at))
        .collect();
    mesh.loft(columns + 1, &at, true, [0.0; 2], |row, column| {
        ([rim[row].2; 3], weights[row * (columns + 1) + column])
    });
}

/// The spot on a band around the trunk at an angle.
pub(super) fn on_trunk(form: &Form, y: f32, off: f32, angle: f32) -> Spot {
    let at = |angle: f32| {
        let band = form.band(y, off);
        let way = around(angle);
        let radius = band.radius(angle);
        [way[0] * radius, y, band.middle + way[2] * radius]
    };
    let right = unit(less(at(angle - 0.06), at(angle + 0.06)));
    let place = at(angle);
    Spot {
        at: place,
        // Right cross up is towards the one who looks.
        normal: super::math::cross(right, [0.0, 1.0, 0.0]),
        right,
        down: [0.0, -1.0, 0.0],
        hollow: 0.0,
        weights: form.weights(&[Limb::Trunk], place),
    }
}

/// The collar of a shirt: it stands around the neck, folds over, and its two points lie on the front. `high` is how high it
/// stands, `wide` how wide it is at the back and at its points, `apart` how far the points go to the sides.
pub(super) struct Collar {
    pub(super) high: f32,
    pub(super) wide: [f32; 2],
    pub(super) apart: f32,
    pub(super) thick: f32,
}

impl Collar {
    pub(super) fn sew(&self, mesh: &mut Mesh, form: &Form, top: &Top) {
        const FINE: usize = 2;
        let cloth = &top.cloth;
        let points: Vec<V> = top.neck.iter().map(|id| cloth.at[*id as usize]).collect();
        let near: Vec<u32> = (0..cloth.at.len())
            .filter(|id| cloth.at[*id][1] > top.under - 0.06)
            .map(|id| u32::try_from(id).unwrap_or(0))
            .collect();
        let count = (points.len() - 1) * FINE + 1;
        // Seen from outside, columns go to the left: from the right half of the front around the back.
        let along = |column: usize| {
            let (step, part) = (column / FINE, real(column % FINE) / real(FINE));
            let next = points[(step + 1).min(points.len() - 1)];
            between(points[step], next, part)
        };
        let middle = [0.0, 0.0, form.neck[2]];
        let mut lifts: Vec<f32> = Vec::with_capacity(9 * count);
        // From the inside over the fold to the edge on the outside: how high of the stand, how far of the leaf, how far out.
        let rows: [(f32, f32, f32, f32); 9] = [
            (0.05, 0.0, -0.004, 0.45),
            (0.75, 0.0, -0.005, 0.62),
            (1.06, 0.0, 0.0, 1.1),
            (1.0, 0.03, 0.006, 1.12),
            (0.9, 0.3, 0.008, 1.0),
            (0.8, 0.65, 0.008, 1.0),
            (0.7, 0.95, 0.007, 1.02),
            (0.7, 1.0, 0.005, 1.14),
            (0.7, 0.985, 0.0015, 0.5),
        ];
        let mut at = Vec::with_capacity(rows.len() * count);
        let mut weights = Vec::with_capacity(rows.len() * count);
        for (up, far, out, _) in rows {
            for column in 0..count {
                let part = real(column) / real(count - 1);
                // 0 at the back and 1 at the two ends in front.
                let front = smooth(0.45, 1.0, (part * 2.0 - 1.0).abs());
                let sign = if part < 0.5 { 1.0 } else { -1.0 };
                let base = along(column);
                let radial = unit([base[0] - middle[0], 0.0, base[2] - middle[2]]);
                let high = self.high * mix(1.0, 0.72, front);
                let wide = mix(self.wide[0], self.wide[1], front.powi(2));
                // The leaf lies down over the shoulder and falls in front.
                let fall = mix(0.62, 0.97, front);
                let flat = (1.0 - fall * fall).max(0.0).sqrt();
                let aside = [sign * self.apart * front.powi(3) * far, 0.0, 0.0];
                let mut place = plus(
                    base,
                    radial,
                    out - 0.004 * up.min(1.0) * (1.0 - far) + flat * wide * far,
                );
                place[1] += high * up - fall * wide * far - high * far * 0.4;
                place = plus(place, aside, 1.0);
                let (gap, away) = form.far(&[Limb::Trunk], place);
                if far > 0.0 {
                    let over = cloth.over(&near, place, self.thick + out * 0.35);
                    lifts.push(super::math::apart(over, place));
                } else {
                    // The stand leans to the neck.
                    let nearer = (gap - 0.009).max(0.0) * 0.75 * up.min(1.0);
                    place = plus(place, away, (0.003 - gap).max(0.0) - nearer);
                    lifts.push(0.0);
                }
                at.push(place);
                // It moves with the cloth that it is sewn to.
                let own = top.neck[(column / FINE).min(points.len() - 1)] as usize;
                weights.push(cloth.weights[own]);
            }
        }
        // What the cloth below asks for changes from point to point; a collar is stiff and follows only the most of it.
        for row in 3..rows.len() {
            let line = &lifts[row * count..(row + 1) * count];
            let most = |column: usize| -> f32 {
                let near = &line[column.saturating_sub(2)..(column + 3).min(count)];
                near.iter().copied().fold(0.0, f32::max)
            };
            let mean = |column: usize| -> f32 {
                let near: Vec<f32> = (column.saturating_sub(2)..(column + 3).min(count))
                    .map(most)
                    .collect();
                near.iter().sum::<f32>() / real(near.len())
            };
            for column in 0..count {
                let place = &mut at[row * count + column];
                let out = unit([place[0] - middle[0], 0.0, place[2] - middle[2]]);
                let part = real(column) / real(count - 1);
                let front = smooth(0.45, 1.0, (part * 2.0 - 1.0).abs());
                *place = plus(
                    *place,
                    unit([out[0], mix(1.6, 0.3, front), out[2]]),
                    mean(column),
                );
            }
        }
        mesh.loft(count, &at, false, [0.31, 0.17], |row, column| {
            let end = column == 0 || column == count - 1;
            (
                [rows[row].3 * if end { 0.8 } else { 1.0 }; 3],
                weights[row * count + column],
            )
        });
    }
}

/// The strip down the front of a shirt with its buttons, from the neck to `end` metres below the arms.
pub(super) fn placket(
    mesh: &mut Mesh,
    top: &Top,
    [from, end]: [f32; 2],
    wide: f32,
    buttons: f32,
    tint: V,
) {
    // It lies on the left half and goes over the middle, as on the clothes of men.
    let line = steps(&[[0.0, from], [0.0, end]], 0.03);
    let panels = top.panels.front[0];
    let half = wide / 2.0;
    let mut at = from + 0.012;
    let cloth = &top.cloth;
    let profile = [
        (-half, 0.0002, 0.5),
        (-half + 0.0025, 0.0026, 1.12),
        (-half + 0.007, 0.0022, 0.98),
        (half - 0.007, 0.0022, 0.98),
        (half - 0.0025, 0.0026, 1.12),
        (half, 0.0002, 0.5),
    ];
    mesh.straight(cloth, [&panels, &top.panels.front[1]], &line, &profile);
    while at < end {
        let mut spot = cloth.spot(&panels, [0.0, at]);
        spot.at = plus(spot.at, spot.normal, 0.0024);
        mesh.button(&spot, [0.0, at], 0.0058, tint);
        at += buttons;
    }
}

/// How a pocket is cut.
#[derive(Debug, Clone, Copy)]
pub(super) struct Pocket {
    /// The middle of its upper edge on the flat cloth.
    pub(super) at: [f32; 2],
    pub(super) wide: f32,
    pub(super) high: f32,
    /// How far its lower edge comes to a point.
    pub(super) point: f32,
    /// How much wider it is at the top.
    pub(super) wider: f32,
    pub(super) thick: f32,
    /// How full it is.
    pub(super) full: f32,
    /// How high its flap is, if it has one.
    pub(super) flap: Option<f32>,
    pub(super) button: Option<V>,
}

impl Pocket {
    pub(super) fn sew(&self, mesh: &mut Mesh, cloth: &Cloth, panels: &[usize]) {
        let lower = |x: f32| self.point * (1.0 - (2.0 * x - 1.0).abs());
        let outline = |x: f32, y: f32| {
            let half = self.wide / 2.0 * mix(1.0 + self.wider, 1.0, y);
            [
                self.at[0] + half * (1.0 - 2.0 * x),
                self.at[1] + y * (self.high - self.point + lower(x)),
            ]
        };
        let patch = Patch {
            outline: &outline,
            fields: [4, 5],
            thick: self.thick,
            bulge: self.full,
            mouth: if self.flap.is_some() {
                0.0
            } else {
                self.full * 0.6 + 0.001
            },
            tint: [1.0; 3],
            shift: [0.13, 0.07],
        };
        mesh.patch(cloth, panels, &patch);
        // The hem at its mouth, and a row of stitches along its sides.
        let mut button = [self.at[0], self.at[1] + 0.012];
        if let Some(flap) = self.flap {
            let outline = |x: f32, y: f32| {
                let half = self.wide / 2.0 * (1.0 + self.wider) + 0.002;
                let point = flap * 0.3 * (1.0 - (2.0 * x - 1.0).abs());
                [
                    self.at[0] + half * (1.0 - 2.0 * x),
                    self.at[1] - 0.012 + y * (flap - flap * 0.3 + point),
                ]
            };
            let patch = Patch {
                outline: &outline,
                fields: [4, 3],
                thick: self.thick * 2.0 + self.full * 0.5,
                bulge: 0.0015,
                mouth: -self.thick,
                tint: [1.0; 3],
                shift: [0.05, 0.21],
            };
            mesh.patch(cloth, panels, &patch);
            button[1] = self.at[1] - 0.012 + flap * 0.72;
        }
        if let Some(tint) = self.button {
            let mut spot = cloth.spot(panels, button);
            let high =
                self.thick * 2.0 + self.full * 0.6 + if self.flap.is_some() { 0.0022 } else { 0.0 };
            spot.at = plus(spot.at, spot.normal, high);
            mesh.button(&spot, button, 0.0056, tint);
        }
    }
}

/// The hem at the end of a sleeve or a leg: doubled cloth with an inside, along the last row of these panels.
pub(super) fn hem(mesh: &mut Mesh, cloth: &Cloth, panel: usize, wide: f32, thick: f32) {
    let last = cloth.panels[panel].high - 1;
    let (first, below) = (cloth.panels[panel].wide - 1, cloth.flat(panel, last, 0)[1]);
    let columns = 0..=first;
    let profile: [(f32, f32, f32); 6] = [
        (wide, 0.0002, 0.55),
        (wide - 0.003, thick * 0.8, 1.08),
        (0.003, thick, 1.0),
        (-0.001, thick * 0.4, 1.12),
        (0.0, -0.0015, 0.6),
        (0.03, -0.002, 0.3),
    ];
    let mut at = Vec::new();
    let mut weights = Vec::new();
    for (up, out, _) in profile {
        for column in columns.clone() {
            let right = cloth.flat(panel, last, column)[0];
            let spot = cloth.spot(&[panel], [right, below - up.max(0.0)]);
            let place = plus(plus(spot.at, spot.normal, out), spot.down, (-up).max(0.0));
            at.push(place);
            weights.push(spot.weights);
        }
    }
    let right = cloth.flat(panel, last, 0)[0];
    mesh.loft(
        first + 1,
        &at,
        false,
        [right, below - wide],
        |row, column| ([profile[row].2; 3], weights[row * (first + 1) + column]),
    );
}

/// The seams of trousers down the hips and between the legs, their waistband with loops, and the flap over the buttons.
pub(super) fn trousers(mesh: &mut Mesh, form: &Form, legs: &mut Legs, thick: f32, loops: bool) {
    let rows = legs.cloth.panels[legs.sides[0].leg[0]].high;
    // The seams themselves are in the picture of the cloth, which has one at the hip.
    let mut lines: Vec<Vec<[u32; 3]>> = legs.middle.to_vec();
    for side in legs.sides {
        lines.extend([side.upper, side.leg].map(|two| hip_line(&legs.cloth, two)));
        lines.push(inner_line(&legs.cloth, side, rows));
    }
    mesh.sewn_at(
        lines
            .iter()
            .flatten()
            .map(|three| legs.cloth.at[three[1] as usize]),
    );
    for panel in legs.sides.iter().flat_map(|side| side.leg) {
        hem(mesh, &legs.cloth, panel, 0.014, thick * 1.3);
    }
    around_trunk(mesh, form, legs.top, 0.009, &band(0.04, 0.0045), 40);
    if loops {
        for angle in [0.42, 1.25, 2.5, std::f32::consts::PI, 3.78, 5.03, 5.86] {
            let mut spot = on_trunk(form, legs.top - 0.02, 0.0135, angle);
            spot.at[1] = legs.top - 0.021;
            mesh.block(&spot, [0.05, 0.0], [0.011, 0.05, 0.004], [0.95; 3]);
        }
    }
    let mut spot = on_trunk(form, legs.top - 0.02, 0.0135, 0.02);
    spot.at[1] = legs.top - 0.02;
    mesh.button(&spot, [0.0; 2], 0.0085, [0.72, 0.6, 0.42]);
}

/// The points along the hip of two panels, the front and the back one, with what is beside them.
fn hip_line(cloth: &Cloth, [front, back]: [usize; 2]) -> Vec<[u32; 3]> {
    let [front, back] = [&cloth.panels[front], &cloth.panels[back]];
    // At the right side of the body the front has its hip at its left end; at the left side the back has.
    let first_ends = front.ids[front.wide - 1] == back.ids[0];
    let (one, two) = if first_ends {
        (front, back)
    } else {
        (back, front)
    };
    (0..one.high)
        .map(|row| {
            let end = row * one.wide + one.wide - 1;
            [one.ids[end - 1], one.ids[end], two.ids[row * two.wide + 1]]
        })
        .collect()
}

/// The points along the inside of a leg.
fn inner_line(cloth: &Cloth, side: Side, rows: usize) -> Vec<[u32; 3]> {
    let [front, back] = side.leg.map(|panel| &cloth.panels[panel]);
    let front_first = front.ids[front.wide - 1] == back.ids[0];
    let (one, two) = if front_first {
        (back, front)
    } else {
        (front, back)
    };
    (0..rows)
        .map(|row| {
            let end = row * one.wide + one.wide - 1;
            [one.ids[end - 1], one.ids[end], two.ids[row * two.wide + 1]]
        })
        .collect()
}

/// What makes trousers jeans: two pockets with a point at the back below a yoke, two cut into the front, and the double seam
/// of the flap over the buttons.
pub(super) fn five_pockets(mesh: &mut Mesh, legs: &Legs) {
    let cloth = &legs.cloth;
    for (side, sign) in legs.sides.iter().zip([1.0, -1.0]) {
        let [front, back] = [0, 1].map(|n| [side.upper[n], side.leg[n]]);
        // On the left the middle of the back is to the right of the hip, and the middle of the front to the left of it.
        let ends = |panel: usize| {
            cloth.panels[panel]
                .flat
                .iter()
                .map(|at| at[0].abs())
                .fold(0.0, f32::max)
        };
        let [wide, behind] = [ends(front[0]), ends(back[0])];
        let pocket = Pocket {
            at: [sign * behind * 0.52, 0.075],
            wide: 0.135,
            high: 0.15,
            point: 0.024,
            wider: 0.09,
            thick: 0.0018,
            full: 0.002,
            flap: None,
            button: None,
        };
        pocket.sew(mesh, cloth, &back);
        let yoke = steps(&[[0.0, 0.034], [sign * behind * 0.97, 0.066]], 0.025);
        mesh.ribbon(cloth, &back, &yoke, &welt(0.009, 0.0017));
        let bent: Vec<[f32; 2]> = (0..=7)
            .map(|n| {
                let [sine, cosine] =
                    crate::kit::sine_and_cosine(real(n) / 7.0 * std::f32::consts::FRAC_PI_2);
                [-sign * (0.012 + 0.098 * cosine), 0.004 + 0.105 * sine]
            })
            .collect();
        // The mouth of the pocket: its edge is doubled, and behind it is a dark slit.
        let mouth = [
            (-0.007, 0.0002, 0.35),
            (-0.0045, 0.0004, 0.4),
            (-0.004, 0.0022, 1.12),
            (0.006, 0.002, 1.0),
            (0.0075, 0.0002, 0.6),
        ];
        let mouth = if sign > 0.0 {
            mouth
        } else {
            [mouth[4], mouth[3], mouth[2], mouth[1], mouth[0]].map(|(a, h, t)| (-a, h, t))
        };
        mesh.ribbon(cloth, &front, &bent, &mouth);
        if sign > 0.0 {
            let middle = -wide;
            let fly = [
                [middle + 0.036, 0.0],
                [middle + 0.036, 0.1],
                [middle + 0.028, 0.13],
                [middle + 0.004, 0.155],
            ];
            mesh.ribbon(cloth, &front, &steps(&fly, 0.02), &welt(0.007, 0.0014));
        }
    }
}

/// A leather belt around the waist with a buckle: its upper edge is at `y`, `off` from the skin. The surface has the colour of
/// the buckle, and the belt a darker tint.
pub(super) fn strap(form: &Form, y: f32, off: f32) -> Mesh {
    const BROWN: V = [0.42, 0.34, 0.30];
    let mut mesh = Mesh::default();
    around_trunk(&mut mesh, form, y, off, &band(0.036, 0.0032), 40);
    mesh.dye(0, |_| BROWN);
    let middle = y - 0.018;
    // The free end goes through a loop, and lies on the belt.
    for (angle, wide, thick) in [(-0.16, 0.05, 0.0022), (-0.235, 0.008, 0.0035)] {
        let spot = on_trunk(form, middle, off + 0.0028, angle);
        let from = mesh.corners.len();
        mesh.block(&spot, [0.0; 2], [wide, 0.034 + thick, thick], [0.9; 3]);
        mesh.dye(from, |_| BROWN);
    }
    let spot = on_trunk(form, middle, off + 0.0035, 0.03);
    let frame = |right: f32, down: f32| {
        let mut one = spot;
        one.at = plus(plus(spot.at, spot.right, right), spot.down, down);
        one
    };
    for (right, down, size) in [
        (0.0, -0.0225, [0.05, 0.006, 0.005]),
        (0.0, 0.0225, [0.05, 0.006, 0.005]),
        (0.023, 0.0, [0.006, 0.047, 0.005]),
        (-0.023, 0.0, [0.006, 0.047, 0.005]),
        (0.002, 0.0, [0.046, 0.0045, 0.006]),
    ] {
        mesh.block(&frame(right, down), [0.0; 2], size, [1.0; 3]);
    }
    mesh
}

/// A spot that lies there and faces that way, with its right side level.
pub(super) fn spot_of(at: V, normal: V, weights: super::form::Weights) -> Spot {
    let side = super::math::cross([0.0, 1.0, 0.0], normal);
    let right = if super::math::long(side) < 0.1 {
        [-1.0, 0.0, 0.0]
    } else {
        unit(side)
    };
    Spot {
        at,
        normal,
        right,
        down: super::math::cross(right, normal),
        hollow: 0.0,
        weights,
    }
}
