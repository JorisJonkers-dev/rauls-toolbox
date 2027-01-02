// SPDX-License-Identifier: GPL-3.0-only

//! [`Limbs`]: what a limp body consists of, made from the bodies in the file of a skeleton.

use nvdata_nif::joints::{BoneBody, BoneJoint, JointedBones, Turns};
use nvdata_nif::model::Transform;
use nvdata_nif::solid::{Form, SolidShape};
use parry3d::math::{Matrix, Pose, Rotation, Vector, Vector2};

/// The most balls that stand for one part.
const BALLS: usize = 16;
/// The thinnest ball, in units. A thinner one could pass a wall within one step.
const THIN: f32 = 1.5;
/// What a part weighs of which the file says nothing, in kilograms.
const WEIGHT: f32 = 2.0;
/// How many times as heavy as the lightest part the heaviest one counts at most. Between two parts that differ by more the
/// joint gives way.
const UNEVEN: f32 = 20.0;
/// How many times as heavy as a part all that hangs on it may be, without the heaviest one of them. Eight heavy legs on one light
/// body would push it around between them, and a round of the joints would hardly settle anything.
const HANGS: f32 = 2.0;
/// How many times as hard as a part the second hardest one of its neighbours may be to turn. A small part between two large ones
/// has to pass on what the one turns the other by, and it would tremble between their limits.
const TURNS: f32 = 10.0;
/// How much of the whole resistance to turning every axis of a part has at least. A thin limb has next to none about its own
/// line, and it would whirl.
const STOUT: f32 = 0.15;
/// The pull of the Earth, for how a body in one piece tips over.
const PULL: f32 = 686.7;
/// By how much every joint can turn at least to each side, in radians: two degrees. Some files have joints that cannot turn at all.
/// Such a one is always beyond one of its ends, and what puts it right there puts it wrong at the other: a leg of three of them
/// trembled on the ground for twenty seconds.
const LOOSE: f32 = 0.04;
/// How far a joint may be from its middle beyond the greatest angle at which a sine still tells it.
const HALF_TURN: f32 = std::f32::consts::PI;

/// What a body consists of when it is limp: its parts, how heavy they are, and how far each joint lets them turn.
///
/// It follows from the file of the skeleton and from how large somebody is, so it is no state. A part is as solid as some
/// balls, which is quick to test and never catches on an edge.
#[derive(Debug, Clone, PartialEq)]
pub struct Limbs {
    pub(super) parts: Vec<Limb>,
    pub(super) joints: Vec<Joint>,
    /// Pairs of parts that must not go through each other.
    pub(super) apart: Vec<[usize; 2]>,
    /// Which one of all balls of the body is the first one of each part.
    pub(super) starts: Vec<usize>,
    /// What all of it weighs, in kilograms.
    pub(super) weight: f32,
    /// How fast it turns when a fall begins, about each axis of the skeleton. Only a body in one piece does.
    pub(super) tips: Vector,
    /// How far its lowest point is below its feet at rest. A fall begins that much higher, and not in the ground.
    pub(super) sunk: f32,
}

/// One part of a limp body. Its own space has the axes of its bone, and its middle is the middle of its weight.
#[derive(Debug, Clone, PartialEq)]
pub struct Limb {
    /// The name of its bone.
    pub bone: String,
    /// Where it is at rest, seen from the place where the person stands.
    pub(super) rest: Pose,
    /// From the space of the bone to that of the part.
    pub(super) middle: Vector,
    /// One divided by its weight.
    pub(super) light: f32,
    /// How easily it turns: the inverse of its tensor of inertia.
    pub(super) turns: Matrix,
    pub(super) balls: Vec<Ball>,
    /// How far the furthest point of it is from its middle.
    pub(super) reach: f32,
    pub(super) friction: f32,
    /// See [`BoneBody::slows`].
    pub(super) slows: [f32; 2],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Ball {
    pub at: Vector,
    pub radius: f32,
}

/// What holds two parts together.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Joint {
    pub ends: [End; 2],
    pub limits: Limits,
}

/// A joint as one of its parts sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct End {
    pub part: usize,
    pub at: Vector,
    pub along: Vector,
    pub across: Vector,
}

/// How far a joint lets its parts turn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Limits {
    Free,
    /// About one line, and within a range when there is one.
    Hinge(Option<Range>),
    Ragdoll {
        cone: Range,
        plane: Range,
        twist: Range,
    },
}

/// A range of angles, kept so that a step needs no sine: by its middle and by half of how wide it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Range {
    /// The cosine and the sine of the angle in the middle.
    pub middle: Vector2,
    /// Those of half the range.
    pub half: Vector2,
}

impl Range {
    /// From one angle to another, in radians, and made so wide that `rest` is in it, and never narrower than [`LOOSE`] allows.
    fn with(low: f32, high: f32, rest: f32) -> Self {
        let (low, high) = (low.min(rest), high.max(rest));
        let half = ((high - low) / 2.0).clamp(LOOSE, HALF_TURN);
        Self {
            middle: Vector2::from_angle(f32::midpoint(low, high)),
            half: Vector2::from_angle(half),
        }
    }

    /// How far an angle is from both ends of the range that it is in, as the sine of the way to the nearer one. Below zero when
    /// it is out of it.
    pub(super) fn within(&self, at: Vector2) -> f32 {
        let (cosine, sine) = (at.dot(self.middle), self.middle.perp_dot(at));
        cosine * self.half.y - sine.abs() * self.half.x
    }

    /// How far an angle, given by its cosine and its sine, is out of the range: above zero when it is too large, below when
    /// it is too small, and zero in between. It is the sine of the angle, and 1 at most.
    pub(super) fn beyond(&self, at: Vector2) -> f32 {
        // The angle from the middle.
        let cosine = at.dot(self.middle);
        let sine = self.middle.perp_dot(at);
        if cosine >= self.half.x {
            return 0.0;
        }
        let out = sine.abs() * self.half.x - cosine * self.half.y;
        // Beyond a right angle the sine gets smaller again.
        let is_far = cosine * self.half.x + sine.abs() * self.half.y < 0.0;
        let out = if is_far { 1.0 } else { out.max(0.0) };
        if sine < 0.0 { -out } else { out }
    }
}

impl Limbs {
    /// The limbs of a person or a creature that is so many times as large as its skeleton. Nothing when there is no body,
    /// or when the size is none.
    ///
    /// A body that no joint holds to the others is not in it: its bone goes with the one above it. No joint is tighter than
    /// it is at rest in the file, because a body that is only let go must not move by itself.
    ///
    /// Nothing when none of its bodies has a weight. A weight of 0 says that nothing can move the body, `[documented]` in claim
    /// C8 of `specs/nif/solid-shapes.md`, so whoever consists of such ones does not fall.
    #[must_use]
    pub fn of(bones: &JointedBones, size: f32) -> Option<Self> {
        if !(size > 0.01 && size < 100.0) {
            return None;
        }
        let kept = together(bones);
        if !kept.iter().any(|&at| bones.bones[at].mass > 0.0) {
            return None;
        }
        let mut parts: Vec<_> = kept
            .iter()
            .map(|&at| Limb::of(&bones.bones[at], size))
            .collect();
        let heaviest = parts
            .iter()
            .map(|part| 1.0 / part.light)
            .fold(0.0, f32::max);
        for part in &mut parts {
            part.weighs_at_least(heaviest / UNEVEN);
        }
        let number = |bone: usize| kept.iter().position(|&at| at == bone);
        let pairs = bones.joints.iter().filter_map(|joint| {
            let [one, other] = &joint.ends;
            Some([number(one.bone)?, number(other.bone)?])
        });
        for (part, carries) in carried(&parts, pairs).into_iter().enumerate() {
            parts[part].weighs_at_least(carries / HANGS);
        }
        let joints: Vec<_> = bones
            .joints
            .iter()
            .filter_map(|joint| {
                let ends = [number(joint.ends[0].bone)?, number(joint.ends[1].bone)?];
                (ends[0] != ends[1]).then(|| Joint::of(joint, ends, &parts, size))
            })
            .collect();
        for end in joints.iter().flat_map(|joint: &Joint| &joint.ends) {
            parts[end.part].reaches(end.at);
        }
        for (part, most) in between(&parts, &joints).into_iter().enumerate() {
            parts[part].resists_at_least(most / TURNS);
        }
        let apart = apart(&parts, &joints);
        let weight = parts.iter().map(|part| 1.0 / part.light).sum();
        let tips = match &parts[..] {
            [only] => only.tips(),
            _ => Vector::ZERO,
        };
        let low = |part: &Limb| {
            let bottom = |ball: &Ball| part.rest.transform_point(ball.at).z - ball.radius;
            part.balls.iter().map(bottom).fold(0.0, f32::min)
        };
        let sunk = -parts.iter().map(low).fold(0.0, f32::min);
        let mut before = 0;
        let starts = parts.iter().map(|part| {
            let start = before;
            before += part.balls.len();
            start
        });
        Some(Self {
            starts: starts.collect(),
            tips,
            sunk,
            parts,
            joints,
            apart,
            weight,
        })
    }

    /// Its parts, in the order in which [`Fallen::parts`](super::Fallen::parts) has them.
    #[must_use]
    pub fn parts(&self) -> &[Limb] {
        &self.parts
    }

    /// What all of it weighs, in kilograms.
    #[must_use]
    pub fn weight(&self) -> f32 {
        self.weight
    }

    /// How many balls all parts have together.
    pub(super) fn balls(&self) -> usize {
        self.parts.iter().map(|part| part.balls.len()).sum()
    }
}

impl Limb {
    fn of(bone: &BoneBody, size: f32) -> Self {
        let place = pose(&bone.place);
        let mut balls = Vec::new();
        for shape in &bone.shapes {
            fill(shape, &mut balls);
        }
        balls.truncate(BALLS);
        if balls.is_empty() {
            // The file has no shape for it, or one that nobody can read.
            balls.push(Ball {
                at: Vector::from_array(bone.middle),
                radius: THIN,
            });
        }
        // Up to here all of it is where the file has it.
        let middle = Vector::from_array(bone.middle);
        let near = balls.iter().any(|ball| ball.at.distance(middle) < 200.0);
        let middle = if near { middle } else { place.translation };
        let rest = Pose::from_parts(middle * size, place.rotation);
        for ball in &mut balls {
            *ball = Ball {
                at: rest.inverse_transform_point(ball.at * size),
                radius: (ball.radius * size).max(THIN),
            };
        }
        let weight = if bone.mass > 0.0 { bone.mass } else { WEIGHT };
        let reach = |ball: &Ball| ball.at.length() + ball.radius;
        let mut limb = Self {
            bone: bone.bone.clone(),
            middle: rest.inverse_transform_point(place.translation * size),
            rest,
            light: 1.0,
            turns: Matrix::IDENTITY,
            reach: balls.iter().map(reach).fold(0.0, f32::max),
            balls,
            friction: bone.friction.clamp(0.2, 1.5),
            slows: bone.slows.map(|slows| slows.clamp(0.0, 10.0)),
        };
        limb.weigh(weight);
        limb
    }

    /// How fast it has to turn at the beginning to tip over its longer side, as a turn about each axis of the skeleton in radians
    /// and seconds. A body in one piece stands as well as a chair, so somebody dead would stand there for ever. Zero for what is
    /// lower than it is wide: that lies already.
    fn tips(&self) -> Vector {
        let (low, high) = self.balls.iter().fold(
            (Vector::splat(f32::MAX), Vector::splat(f32::MIN)),
            |(low, high), ball| {
                let at = self.rest.transform_point(ball.at);
                (low.min(at - ball.radius), high.max(at + ball.radius))
            },
        );
        let half = (high - low) / 2.0;
        // It falls to the side to which it is thinner, or on its face.
        let (thin, about) = if half.x < half.y {
            (half.x, Vector::Y)
        } else {
            (half.y, Vector::NEG_X)
        };
        if half.z <= thin {
            return Vector::ZERO;
        }
        // What it takes to lift its middle over the edge, and half as much again.
        let square = half.z * half.z + thin * thin;
        let lift = square.sqrt() - half.z;
        about * (1.5 * (1.5 * PULL * lift / square).sqrt())
    }

    fn weighs_at_least(&mut self, weight: f32) {
        if self.light * weight > 1.0 {
            self.weigh(weight);
        }
    }

    /// Gives it a weight, which is spread over its balls by how large they are.
    fn weigh(&mut self, weight: f32) {
        let whole: f32 = self.balls.iter().map(Ball::volume).sum();
        let mut tensor = Matrix::ZERO;
        for ball in &self.balls {
            let weight = weight * ball.volume() / whole;
            let Vector { x, y, z } = ball.at;
            let own = 0.4 * ball.radius * ball.radius;
            let square = ball.at.length_squared() + own;
            tensor += Matrix::from_cols(
                Vector::new(square - x * x, -x * y, -x * z),
                Vector::new(-y * x, square - y * y, -y * z),
                Vector::new(-z * x, -z * y, square - z * z),
            ) * weight;
        }
        let all = tensor.x_axis.x + tensor.y_axis.y + tensor.z_axis.z;
        self.turns = (tensor + Matrix::from_diagonal(Vector::splat(all * STOUT))).inverse();
        self.light = 1.0 / weight;
    }

    /// It turns no easier than if half of its weight were as far from its middle as a joint of it.
    fn reaches(&mut self, joint: Vector) {
        self.resists_at_least(joint.length_squared() / self.light);
    }

    /// How hard it is to turn it about all three axes together.
    fn resists(&self) -> f32 {
        let tensor = self.turns.inverse();
        tensor.x_axis.x + tensor.y_axis.y + tensor.z_axis.z
    }

    fn resists_at_least(&mut self, least: f32) {
        let more = least - self.resists();
        if more > 0.0 {
            let more = Matrix::from_diagonal(Vector::splat(more / 3.0));
            self.turns = (self.turns.inverse() + more).inverse();
        }
    }

    /// Where the bone is when the part is there. Both places have the axes of the world.
    #[must_use]
    pub fn bone_at(&self, at: [f32; 3], turn: [f32; 4]) -> ([f32; 3], [f32; 4]) {
        let turn = Rotation::from_array(turn);
        let at = Vector::from_array(at) + turn * self.middle;
        (at.to_array(), turn.to_array())
    }
}

impl Ball {
    fn volume(&self) -> f32 {
        self.radius * self.radius * self.radius
    }
}

impl Joint {
    /// The bones at rest are right, because an animation begins there too. So where the two ends of a joint in the file are not
    /// in one place, or its two lines not one line, they are brought together here, and nothing is torn into place when a fall
    /// begins.
    fn of(joint: &BoneJoint, numbers: [usize; 2], parts: &[Limb], size: f32) -> Self {
        let [mut first, mut second] = joint.ends.map(|end| Seen {
            along: Vector::from_array(end.along),
            across: Vector::from_array(end.across),
        });
        if matches!(joint.turns, Turns::Hinge(_) | Turns::Round) {
            second = second.about(first.along).unwrap_or(first);
            first = first.about(first.along).unwrap_or(first);
        }
        let [one, other] = [0, 1].map(|at: usize| Vector::from_array(joint.ends[at].point));
        let point = one.midpoint(other) * size;
        let ends = [(numbers[0], first), (numbers[1], second)].map(|(part, seen)| {
            let rest = &parts[part].rest;
            End {
                part,
                at: rest.inverse_transform_point(point),
                along: rest.inverse_transform_vector(seen.along),
                across: rest.inverse_transform_vector(seen.across),
            }
        });
        let limits = match joint.turns {
            Turns::Free => Limits::Free,
            Turns::Round => Limits::Hinge(None),
            Turns::Hinge([low, high]) => {
                let rest = angle(hinge(&first, &second));
                Limits::Hinge(Some(Range::with(low, high, rest)))
            }
            Turns::Ragdoll { cone, plane, twist } => {
                let lean = angle(cone_of(&first, &second));
                Limits::Ragdoll {
                    // Leaning has no other side, so its range is the same on both.
                    cone: Range::with(-cone.max(lean), cone, lean),
                    plane: Range::with(plane[0], plane[1], angle(plane_of(&first, &second))),
                    twist: Range::with(twist[0], twist[1], angle(twist_of(&first, &second))),
                }
            }
        };
        Self { ends, limits }
    }
}

/// The directions of one end of a joint, with the axes of the world.
#[derive(Debug, Clone, Copy)]
pub(super) struct Seen {
    pub along: Vector,
    pub across: Vector,
}

impl Seen {
    /// The same end with this line, and with its `across` square to it. Nothing when the `across` lies along the line.
    fn about(&self, along: Vector) -> Option<Self> {
        let across = self.across - along * along.dot(self.across);
        let across = across.try_normalize()?;
        Some(Self { along, across })
    }
}

fn angle(at: Vector2) -> f32 {
    if at.length_squared() > 0.0 {
        at.to_angle()
    } else {
        0.0
    }
}

/// How far a hinge is turned: the angle about the line from the `across` of the second end to that of the first one, as its
/// cosine and its sine.
pub(super) fn hinge(first: &Seen, second: &Seen) -> Vector2 {
    let side = first.along.cross(first.across);
    Vector2::new(first.across.dot(second.across), -side.dot(second.across))
}

/// How far the two lines lean from each other.
pub(super) fn cone_of(first: &Seen, second: &Seen) -> Vector2 {
    let sine = first.along.cross(second.along).length();
    Vector2::new(first.along.dot(second.along), sine)
}

/// How far the first line leans towards the `across` of the second end.
pub(super) fn plane_of(first: &Seen, second: &Seen) -> Vector2 {
    let sine = first.along.dot(second.across).clamp(-1.0, 1.0);
    Vector2::new((1.0 - sine * sine).sqrt(), sine)
}

/// How far the second part is turned about its line against the first one, when the line itself is brought back the shortest
/// way.
pub(super) fn twist_of(first: &Seen, second: &Seen) -> Vector2 {
    let between = first.along + second.along;
    // One that is folded over has no shortest way back.
    let Some(between) = between.try_normalize() else {
        return Vector2::X;
    };
    let flat = |way: Vector| way - between * between.dot(way);
    let [one, other] = [flat(first.across), flat(second.across)];
    Vector2::new(one.dot(other), between.dot(one.cross(other)))
}

/// The bodies that hold each other, in their order: those of the heaviest group.
fn together(bones: &JointedBones) -> Vec<usize> {
    let mut group: Vec<usize> = (0..bones.bones.len()).collect();
    for joint in &bones.joints {
        let [one, other] = joint.ends.map(|end| group[end.bone]);
        let (low, high) = (one.min(other), one.max(other));
        for number in &mut group {
            if *number == high {
                *number = low;
            }
        }
    }
    let weight = |number: usize| -> f32 {
        let all = group.iter().zip(&bones.bones);
        all.filter(|(own, _)| **own == number)
            .map(|(_, bone)| bone.mass.max(0.1))
            .sum()
    };
    // Of two that are as heavy, the first one.
    let best = (0..group.len()).fold(None, |best: Option<(usize, f32)>, number| {
        let own = weight(number);
        match best {
            Some((_, most)) if own <= most => best,
            _ => Some((number, own)),
        }
    });
    let Some((best, _)) = best else {
        return Vec::new();
    };
    (0..group.len()).filter(|&at| group[at] == best).collect()
}

/// How hard it is to turn the second hardest one of the neighbours of each part. Nothing for a part at an end.
fn between(parts: &[Limb], joints: &[Joint]) -> Vec<f32> {
    let mut all = vec![[0.0_f32; 2]; parts.len()];
    for joint in joints {
        let [one, other] = joint.ends.map(|end| end.part);
        for (part, to) in [(one, other), (other, one)] {
            let [most, second] = all[part];
            let hard = parts[to].resists();
            all[part] = [most.max(hard), second.max(hard.min(most))];
        }
    }
    all.into_iter().map(|[_, second]| second).collect()
}

/// What hangs on each part besides the heaviest one of its neighbours, in kilograms.
fn carried(parts: &[Limb], pairs: impl Iterator<Item = [usize; 2]>) -> Vec<f32> {
    let mut all = vec![(0.0, 0.0_f32); parts.len()];
    for [one, other] in pairs {
        for (part, to) in [(one, other), (other, one)] {
            let weight = 1.0 / parts[to].light;
            let (sum, most) = &mut all[part];
            *sum += weight;
            *most = most.max(weight);
        }
    }
    all.into_iter().map(|(sum, most)| sum - most).collect()
}

/// Which parts must not go through each other: those that no joint holds together, neither directly nor over one part between
/// them, and that do not touch at rest.
fn apart(parts: &[Limb], joints: &[Joint]) -> Vec<[usize; 2]> {
    let is_held = |one: usize, other: usize| {
        let ends = |joint: &Joint| joint.ends.map(|end| end.part);
        joints
            .iter()
            .map(ends)
            .any(|ends| ends == [one, other] || ends == [other, one])
    };
    let is_near = |one: usize, other: usize| {
        is_held(one, other) || (0..parts.len()).any(|by| is_held(one, by) && is_held(by, other))
    };
    let touch = |one: &Limb, other: &Limb| {
        one.balls.iter().any(|ball| {
            let at = one.rest.transform_point(ball.at);
            other
                .balls
                .iter()
                .any(|to| at.distance(other.rest.transform_point(to.at)) < ball.radius + to.radius)
        })
    };
    let mut apart = Vec::new();
    for one in 0..parts.len() {
        for other in one + 1..parts.len() {
            if !is_near(one, other) && !touch(&parts[one], &parts[other]) {
                apart.push([one, other]);
            }
        }
    }
    apart
}

/// The place of a bone, for somebody who is so many times as large as the skeleton.
pub(super) fn place_of(bone: &Transform, size: f32) -> Pose {
    let bone = pose(bone);
    Pose::from_parts(bone.translation * size, bone.rotation)
}

fn pose(place: &Transform) -> Pose {
    let rows = place.rotation.map(Vector::from_array);
    let turn = Rotation::from_mat3(&Matrix::from_cols(rows[0], rows[1], rows[2]).transpose());
    Pose::from_parts(Vector::from_array(place.translation), turn.normalize())
}

/// Puts balls where a shape is. They are in the space of the model.
fn fill(shape: &SolidShape, into: &mut Vec<Ball>) {
    let place = |at: Vector| Vector::from_array(shape.place.point(at.to_array()));
    let scale = shape.place.scale.abs();
    match &shape.form {
        Form::Ball { radius } => into.push(Ball {
            at: place(Vector::ZERO),
            radius: radius * scale,
        }),
        Form::Capsule { ends, radius } => {
            let [from, to] = ends.map(Vector::from_array);
            row(from, to, *radius, &mut |at| {
                into.push(Ball {
                    at: place(at),
                    radius: radius * scale,
                });
            });
        }
        Form::Box { half, shell } => {
            let half = Vector::from_array(*half);
            boxed(-half, half, *shell, &mut |ball| {
                into.push(Ball {
                    at: place(ball.at),
                    radius: ball.radius * scale,
                });
            });
        }
        Form::Hull { points, shell } | Form::Mesh { points, shell, .. } => {
            let points = || points.iter().copied().map(Vector::from_array);
            let (low, high) = points().fold(
                (Vector::splat(f32::MAX), Vector::splat(f32::MIN)),
                |(low, high), point| (low.min(point), high.max(point)),
            );
            if low.x <= high.x {
                boxed(low, high, *shell, &mut |ball| {
                    into.push(Ball {
                        at: place(ball.at),
                        radius: ball.radius * scale,
                    });
                });
            }
        }
    }
}

/// Goes along a line in steps that leave no gap between balls of that radius.
fn row(from: Vector, to: Vector, radius: f32, each: &mut dyn FnMut(Vector)) {
    let gaps = (from.distance(to) / (1.5 * radius).max(THIN))
        .ceil()
        .clamp(1.0, 6.0);
    let mut at = 0.0;
    while at <= gaps {
        each(from.lerp(to, at / gaps));
        at += 1.0;
    }
}

/// Fills a box with balls that are as thick as it is at its thinnest.
fn boxed(low: Vector, high: Vector, shell: f32, each: &mut dyn FnMut(Ball)) {
    let half = (high - low) / 2.0;
    let middle = (low + high) / 2.0;
    let radius = half.min_element().max(THIN / 2.0);
    let left = (half - radius).max(Vector::ZERO);
    let ends = |way: f32| -> &[f32] {
        if way > 2.5 * radius {
            &[-1.0, 0.0, 1.0]
        } else if way > radius / 4.0 {
            &[-1.0, 1.0]
        } else {
            &[0.0]
        }
    };
    for x in ends(left.x) {
        for y in ends(left.y) {
            for z in ends(left.z) {
                let at = middle + left * Vector::new(*x, *y, *z);
                let radius = radius + shell;
                each(Ball { at, radius });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A part with these balls, at rest where it stands.
    fn limb(balls: Vec<Ball>) -> Limb {
        Limb {
            bone: String::new(),
            rest: Pose::IDENTITY,
            middle: Vector::ZERO,
            light: 1.0,
            turns: Matrix::IDENTITY,
            balls,
            reach: 0.0,
            friction: 1.0,
            slows: [0.0; 2],
        }
    }

    /// One ball at this place, with this radius.
    fn ball(at: [f32; 3], radius: f32) -> Vec<Ball> {
        vec![Ball {
            at: Vector::from_array(at),
            radius,
        }]
    }

    #[test]
    fn a_part_in_one_piece_tips_over_its_thinner_side_and_a_flat_one_does_not() {
        // Two balls of 1 on the upright line, 10 apart: half is (1, 1, 6), as thick along X as
        // along Y, so it falls on its face, about -X. The lift over the edge is sqrt(37) - 6, which
        // gives a turn of about 2.2769.
        let upright = limb(vec![
            Ball {
                at: Vector::ZERO,
                radius: 1.0,
            },
            Ball {
                at: Vector::new(0.0, 0.0, 10.0),
                radius: 1.0,
            },
        ]);
        let tips = upright.tips();
        assert_eq!((tips.y, tips.z), (0.0, 0.0));
        assert!((tips.x + 2.2769).abs() < 0.001, "{tips:?}");
        // A part that is no higher than it is wide lies already: it does not tip.
        let flat = limb(vec![
            Ball {
                at: Vector::ZERO,
                radius: 1.0,
            },
            Ball {
                at: Vector::new(0.0, 5.0, 0.0),
                radius: 1.0,
            },
        ]);
        assert_eq!(flat.tips(), Vector::ZERO);
    }

    #[test]
    fn the_angle_of_a_way_counts_from_x_and_of_no_way_it_is_zero() {
        use std::f32::consts::{FRAC_PI_2, PI};
        assert_eq!(angle(Vector2::new(1.0, 0.0)), 0.0);
        assert_eq!(angle(Vector2::new(0.0, 1.0)), FRAC_PI_2);
        assert_eq!(angle(Vector2::new(-1.0, 0.0)), PI);
        // No way has no angle, also with a negative zero, for which atan2 says half a turn.
        assert_eq!(angle(Vector2::new(-0.0, 0.0)), 0.0);
    }

    #[test]
    fn parts_that_touch_at_rest_are_not_apart_and_those_a_joint_holds_are_not_either() {
        // Two balls of 2 whose middles are 3 apart touch, and two that are 5 apart do not.
        let touching = apart(
            &[limb(ball([0.0; 3], 2.0)), limb(ball([3.0, 0.0, 0.0], 2.0))],
            &[],
        );
        assert!(touching.is_empty(), "{touching:?}");
        let far = apart(
            &[limb(ball([0.0; 3], 2.0)), limb(ball([5.0, 0.0, 0.0], 2.0))],
            &[],
        );
        assert_eq!(far, [[0, 1]]);
        // A joint holds them together, so they are not apart, however far they are.
        let end = |part| End {
            part,
            at: Vector::ZERO,
            along: Vector::X,
            across: Vector::Y,
        };
        let joint = Joint {
            ends: [end(0), end(1)],
            limits: Limits::Free,
        };
        let held = apart(
            &[limb(ball([0.0; 3], 2.0)), limb(ball([5.0, 0.0, 0.0], 2.0))],
            &[joint],
        );
        assert!(held.is_empty(), "{held:?}");
    }
}
