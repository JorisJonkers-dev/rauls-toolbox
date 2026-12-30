// SPDX-License-Identifier: GPL-3.0-only

//! A body as a tailor has it before him: where its joints are, how wide it is at each height, and what moves each spot.

use std::f32::consts::TAU;

use super::field::{Field, Near};
use super::math::{V, apart, around, between, cross, less, plus, real, unit};
use crate::kit::Body;

/// What belongs to what on a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Limb {
    /// The trunk with the neck and both legs.
    Trunk,
    /// The arm at -X, with its hand.
    Left,
    /// The arm at +X, with its hand.
    Right,
    /// The head.
    Head,
}

/// A body with fewer points is a rough one: a stand-in has less than half of them, and a real one more than twice as many.
const FINE: usize = 6_000;

/// The two sides of a body: -1 is the left one, at -X.
pub(super) const SIDES: [f32; 2] = [-1.0, 1.0];

/// The joints of one side.
#[derive(Debug, Clone, Copy)]
pub(super) struct Joints {
    pub(super) arm: V,
    pub(super) elbow: V,
    pub(super) hand: V,
    pub(super) leg: V,
    pub(super) knee: V,
    pub(super) foot: V,
}

/// The weights of a spot of the skin on all bones.
pub(super) type Weights = [(u8, f32); 4];

/// A body, measured.
pub(super) struct Form {
    pub(super) body: Body,
    /// The left side and the right side.
    pub(super) sides: [Joints; 2],
    pub(super) neck: V,
    pub(super) hip: V,
    /// Whether it is made of a few tubes. Nobody looks for fine folds there.
    pub(super) rough: bool,
    trunk: Field,
    arms: [Field; 2],
    head: Field,
}

impl Form {
    pub(super) fn new(body: Body) -> Self {
        let bone = |name: &str| {
            let found = body.bones.iter().find(|bone| bone.name == name);
            found.map_or([0.0; 3], |bone| bone.at)
        };
        let side = |name: &str| {
            let of = |joint: &str| bone(&format!("{name} {joint}"));
            Joints {
                arm: of("Arm"),
                elbow: of("Elbow"),
                hand: of("Hand"),
                leg: of("Leg"),
                knee: of("Knee"),
                foot: of("Foot"),
            }
        };
        let skin = body.surface.skin.as_ref();
        let limb = |point: u32| {
            let four = skin.map_or([(0, 1.0); 4], |skin| skin.weights[point as usize]);
            let most = four
                .iter()
                .copied()
                .fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
            limb_of(skin.map_or("", |skin| skin.bones[usize::from(most.0)]))
        };
        let all = || body.surface.triangles.iter().copied();
        let whole = Field::new(&body.surface, all());
        let field = |of: Limb| {
            // A triangle on the border belongs to both, so no field has a gap there.
            let own = all().filter(|three| three.iter().any(|point| limb(*point) == of));
            let mut field = Field::new(&body.surface, own);
            field.within(&whole, |point| limb(point) == of);
            field
        };
        Self {
            sides: ["Left", "Right"].map(side),
            neck: bone("Neck"),
            hip: bone("Hip"),
            rough: body.surface.at.len() < FINE,
            trunk: field(Limb::Trunk),
            arms: [field(Limb::Left), field(Limb::Right)],
            head: field(Limb::Head),
            body,
        }
    }

    fn field(&self, limb: Limb) -> &Field {
        match limb {
            Limb::Trunk => &self.trunk,
            Limb::Left => &self.arms[0],
            Limb::Right => &self.arms[1],
            Limb::Head => &self.head,
        }
    }

    /// How far a point is from the nearest of these limbs, and the way out of it, when one of them comes nearer than
    /// `gap`. What is surely at least `gap` away is left out: it cannot be the nearest when another one is nearer.
    pub(super) fn push(&self, limbs: &[Limb], at: V, gap: f32) -> Option<(f32, V)> {
        let near = limbs.iter().filter_map(|limb| self.field(*limb).push(at, gap));
        near.fold(None, |best: Option<(f32, V)>, one| match best {
            Some((far, _)) if one.0 >= far => best,
            _ => Some(one),
        })
    }

    /// How far a point is from the nearest of these limbs, and the way out.
    pub(super) fn far(&self, limbs: &[Limb], at: V) -> (f32, V) {
        let all = limbs.iter().map(|limb| self.field(*limb).far(at));
        all.fold(
            (f32::MAX, [0.0, 1.0, 0.0]),
            |a, b| {
                if b.0 < a.0 { b } else { a }
            },
        )
    }

    /// What moves the spot of the skin of these limbs that is nearest to a point.
    pub(super) fn weights(&self, limbs: &[Limb], at: V) -> Weights {
        let near = limbs
            .iter()
            .filter_map(|limb| self.field(*limb).nearest(at));
        let near = near.min_by(|a, b| a.far.abs().total_cmp(&b.far.abs()));
        match (near, self.body.surface.skin.as_ref()) {
            (Some(Near { of, .. }), Some(skin)) => heaviest(of.iter().flat_map(|(point, part)| {
                skin.weights[*point as usize].map(|(bone, weight)| (bone, weight * part))
            })),
            _ => [(0, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)],
        }
    }

    /// How much of what moves a spot is an arm with its hand.
    pub(super) fn on_arm(&self, weights: &Weights) -> f32 {
        let arm = |bone: u8| {
            ["Arm", "Elbow", "Hand"]
                .iter()
                .any(|word| self.body.bones[usize::from(bone)].name.contains(word))
        };
        weights
            .iter()
            .filter(|(bone, weight)| *weight > 0.0 && arm(*bone))
            .map(|(_, weight)| weight)
            .sum::<f32>()
            .min(1.0)
    }

    /// Whether a bone is one of a leg.
    pub(super) fn of_a_leg(&self, bone: u8) -> bool {
        ["Leg", "Knee", "Foot", "Toes"]
            .iter()
            .any(|word| self.body.bones[usize::from(bone)].name.contains(word))
    }

    /// The number of a bone.
    pub(super) fn bone(&self, name: &str) -> u8 {
        let found = self.body.bones.iter().position(|bone| bone.name == name);
        found
            .and_then(|found| u8::try_from(found).ok())
            .unwrap_or(0)
    }

    /// How far from `from` one gets along `way` until one is `gap` before the skin of these limbs, looking back from `most`.
    /// Nothing when there is no skin on the way.
    pub(super) fn reach(
        &self,
        limbs: &[Limb],
        from: V,
        way: V,
        most: f32,
        gap: f32,
    ) -> Option<f32> {
        let mut at = most;
        while at > 0.0 {
            let (far, _) = self.far(limbs, plus(from, way, at));
            if far <= gap + 0.0005 {
                return Some(at);
            }
            // Never further than the skin is away, and never so little that it takes for ever.
            at -= (far - gap).max(0.0008);
        }
        None
    }

    /// A line around the trunk or the legs at a height, as a band lies that is pulled tight.
    pub(super) fn band(&self, y: f32, gap: f32) -> Band {
        const RAYS: usize = 64;
        let middle = [0.0, y, self.middle(y)];
        let mut points: Vec<[f32; 2]> = Vec::with_capacity(RAYS);
        for ray in 0..RAYS {
            let way = around(real(ray) / real(RAYS) * TAU);
            if let Some(reach) = self.reach(&[Limb::Trunk], middle, way, 0.34, gap) {
                points.push([way[0] * reach, middle[2] + way[2] * reach]);
            }
        }
        Band::new(points, y, middle[2])
    }

    /// The middle of the trunk from the front to the back at a height.
    fn middle(&self, y: f32) -> f32 {
        let end = |way: f32| {
            let from = [0.0, y, 0.0];
            let side = [0.05, y, 0.0];
            let reach = |from| self.reach(&[Limb::Trunk], from, [0.0, 0.0, way], 0.34, 0.0);
            reach(from).or_else(|| reach(side)).unwrap_or(0.1) * way
        };
        f32::midpoint(end(-1.0), end(1.0))
    }

    /// The place on an arm or a leg so many metres below its first joint, the way it goes there, and the radius of a circle
    /// that has all of it.
    pub(super) fn along(&self, limb: Limb, joints: [V; 3], down: f32) -> (V, V, f32) {
        let upper = apart(joints[0], joints[1]);
        let ways = [less(joints[1], joints[0]), less(joints[2], joints[1])].map(unit);
        let at = if down <= upper {
            plus(joints[0], ways[0], down)
        } else {
            plus(joints[1], ways[1], down - upper)
        };
        // The way turns at the joint over a hand's width, as cloth does.
        let way = unit(between(
            ways[0],
            ways[1],
            super::math::smooth(upper - 0.07, upper + 0.07, down),
        ));
        let (right, front) = across(way);
        let (mut most, mut count) = (0.0_f32, 0.0);
        for ray in 0..12_u8 {
            let [sine, cosine] = crate::kit::sine_and_cosine(f32::from(ray) / 12.0 * TAU);
            let out = [0, 1, 2].map(|n| right[n] * sine + front[n] * cosine);
            if let Some(reach) = self.reach(&[limb], at, out, 0.13, 0.0) {
                most = most.max(reach);
                count += 1.0;
            }
        }
        (at, way, if count > 0.0 { most } else { 0.03 })
    }
}

/// What is to +X and what is to the front of something that goes that way, which is more or less down.
pub(super) fn across(way: V) -> (V, V) {
    let right = unit(less([1.0, 0.0, 0.0], way.map(|n| n * way[0])));
    // Down cross right is to the front: (0,-1,0) x (1,0,0) = (0,0,1) is the back, so the other way round.
    (right, cross(right, way))
}

/// The four heaviest bones of a list in which a bone may come several times, 1 together.
pub(super) fn heaviest(all: impl Iterator<Item = (u8, f32)>) -> Weights {
    let mut sums: Vec<(u8, f32)> = Vec::with_capacity(8);
    for (bone, weight) in all {
        if weight <= 0.0 {
            continue;
        }
        match sums.iter_mut().find(|(other, _)| *other == bone) {
            Some((_, sum)) => *sum += weight,
            None => sums.push((bone, weight)),
        }
    }
    sums.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    sums.resize(4, (0, 0.0));
    let sum: f32 = sums.iter().map(|(_, weight)| weight).sum();
    if sum <= 0.0 {
        return [(0, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)];
    }
    std::array::from_fn(|n| (sums[n].0, sums[n].1 / sum))
}

fn limb_of(bone: &str) -> Limb {
    let arm = ["Arm", "Elbow", "Hand", "Finger", "Thumb"];
    if arm.iter().any(|word| bone.contains(word)) {
        if bone.contains("Left") {
            Limb::Left
        } else {
            Limb::Right
        }
    } else if bone.contains("Head") {
        Limb::Head
    } else {
        Limb::Trunk
    }
}

/// A closed line around a body at one height, without a hollow.
#[derive(Debug, Clone)]
pub(super) struct Band {
    points: Vec<[f32; 2]>,
    pub(super) y: f32,
    pub(super) middle: f32,
}

impl Band {
    fn new(mut points: Vec<[f32; 2]>, y: f32, middle: f32) -> Self {
        if points.len() < 3 {
            points = (0..16)
                .map(|n| around(real(n) / 16.0 * TAU))
                .map(|way| [way[0] * 0.1, middle + way[2] * 0.1])
                .collect();
        }
        Self {
            points: hull(points),
            y,
            middle,
        }
    }

    /// How long the line is.
    pub(super) fn round(&self) -> f32 {
        self.edges()
            .map(|[a, b]| {
                let [x, z] = [b[0] - a[0], b[1] - a[1]];
                (x * x + z * z).sqrt()
            })
            .sum()
    }

    fn edges(&self) -> impl Iterator<Item = [[f32; 2]; 2]> {
        let count = self.points.len();
        (0..count).map(move |n| [self.points[n], self.points[(n + 1) % count]])
    }

    /// The radius at an angle: 0 is the front, a quarter is +X.
    pub(super) fn radius(&self, angle: f32) -> f32 {
        let way = around(angle);
        let mut most = 0.0_f32;
        for [a, b] in self.edges() {
            let [ax, az] = [a[0], a[1] - self.middle];
            let [dx, dz] = [b[0] - a[0], b[1] - a[1]];
            let under = way[0] * dz - way[2] * dx;
            if under.abs() < 1e-9 {
                continue;
            }
            let along = (ax * dz - az * dx) / under;
            let part = if dx.abs() > dz.abs() {
                (way[0] * along - ax) / dx
            } else {
                (way[2] * along - az) / dz
            };
            if along > 0.0 && (-1e-4..=1.0001).contains(&part) {
                most = most.max(along);
            }
        }
        most
    }

    /// Points on a line that goes `round` metres around, further out than this one where it is longer. Each is a part of the
    /// way around from the front over +X; the parts go up.
    pub(super) fn points(&self, round: f32, parts: &[f32]) -> Vec<V> {
        const FINE: usize = 128;
        let out = ((round - self.round()) / TAU).max(-0.02);
        let ring: Vec<V> = (0..=FINE)
            .map(|n| {
                let angle = real(n) / real(FINE) * TAU;
                let way = around(angle);
                let radius = self.radius(angle) + out;
                [way[0] * radius, self.y, self.middle + way[2] * radius]
            })
            .collect();
        let mut sums = vec![0.0];
        for pair in ring.windows(2) {
            sums.push(sums[sums.len() - 1] + apart(pair[0], pair[1]));
        }
        let all = sums[FINE];
        let place = |part: f32| {
            let there = (part - part.floor()) * all;
            let after = sums.partition_point(|sum| *sum <= there).clamp(1, FINE);
            let run = (sums[after] - sums[after - 1]).max(1e-9);
            between(
                ring[after - 1],
                ring[after],
                (there - sums[after - 1]) / run,
            )
        };
        parts.iter().map(|part| place(*part)).collect()
    }

    /// The part of the way around at which the line has this angle.
    pub(super) fn part(&self, angle: f32) -> f32 {
        const FINE: usize = 128;
        let (mut sum, mut there) = (0.0, 0.0);
        let point = |n: usize| {
            let angle = real(n) / real(FINE) * TAU;
            let way = around(angle);
            let radius = self.radius(angle);
            [way[0] * radius, 0.0, way[2] * radius]
        };
        for n in 0..FINE {
            let step = apart(point(n), point(n + 1));
            let part = (angle / TAU * real(FINE) - real(n)).clamp(0.0, 1.0);
            sum += step;
            there += step * part;
        }
        there / sum
    }
}

/// The smallest line without a hollow around these points, against the clock with X to the right and Z up.
fn hull(mut points: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    points.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let turns = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let half = |points: &mut dyn Iterator<Item = [f32; 2]>| {
        let mut line: Vec<[f32; 2]> = Vec::new();
        for point in points {
            while line.len() > 1 && turns(line[line.len() - 2], line[line.len() - 1], point) <= 1e-9
            {
                line.pop();
            }
            line.push(point);
        }
        line.pop();
        line
    };
    let mut line = half(&mut points.iter().copied());
    line.extend(half(&mut points.iter().rev().copied()));
    line
}

/// A ring around a limb: its middle, the way that the limb goes there and the radius.
pub(super) fn ring((middle, way, radius): (V, V, f32), angle: f32) -> V {
    let (right, front) = across(way);
    let [sine, cosine] = crate::kit::sine_and_cosine(angle);
    let out = [0, 1, 2].map(|n| right[n] * sine + front[n] * cosine);
    plus(middle, out, radius)
}

impl Form {
    /// The three joints of an arm.
    pub(super) fn arm(&self, side: usize) -> [V; 3] {
        let joints = self.sides[side];
        [joints.arm, joints.elbow, joints.hand]
    }

    /// The three joints of a leg.
    pub(super) fn leg(&self, side: usize) -> [V; 3] {
        let joints = self.sides[side];
        [joints.leg, joints.knee, joints.foot]
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::PI;

    use super::super::math::{dot, long};
    use super::*;
    use crate::kit::With;

    #[test]
    fn a_field_knows_how_far_the_skin_is() {
        let form = Form::new(With::plain().bodies.body(false, 0.5));
        // The trunk is a cone there: 0.16 wide at 1.32 and 0.13 at 1.14.
        for (at, far) in [([0.0, 1.32, -0.2], 0.04), ([0.0, 1.32, -0.15], -0.01)] {
            let (found, out) = form.far(&[Limb::Trunk], at);
            assert!((found - far).abs() < 0.006, "{at:?}: {found}");
            assert!(out[2] < -0.9, "{out:?}");
        }
        let round = form.band(1.32, 0.0).round();
        assert!((round - PI * 0.32).abs() < 0.03, "{round}");
        let (.., radius) = form.along(Limb::Right, form.arm(1), 0.2);
        assert!((radius - 0.045).abs() < 0.01, "{radius}");
    }

    #[test]
    fn the_front_is_to_the_front_and_the_right_to_the_right() {
        let (right, front) = across([0.0, -1.0, 0.0]);
        assert_eq!((right, front), ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]));
        assert!(dot(around(0.0), front) > 0.99);
        assert!((long(ring(([0.0; 3], [0.0, -1.0, 0.0], 2.0), 1.0)) - 2.0).abs() < 1e-5);
    }
}
