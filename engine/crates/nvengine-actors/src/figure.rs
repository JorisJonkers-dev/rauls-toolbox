// SPDX-License-Identifier: GPL-3.0-only

//! What stands there for a person as long as nobody has a skin: a plain figure made by code.
//!
//! It is a body like a capsule, and a head with a nose, so that one sees where the person looks. All of it is plain data
//! with the axes and the unit of the picture: X to the right, Y up, -Z ahead, in metres.

use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::ecs::component::Component;
use bevy::math::{Quat, Vec3};
use bevy::transform::components::Transform;

/// How high the middle of the head is, which is also the height of the eyes of a player at first. All measures are
/// choices of this engine.
const HEAD_AT: f32 = 1.65;
const HEAD: f32 = 0.13;
const BODY: f32 = 0.25;
/// Where the round top of the body ends.
const SHOULDERS: f32 = 1.45;
const NOSE: f32 = 0.04;
/// How far the nose stands out of the head.
const NOSE_LENGTH: f32 = 0.09;
/// How many flat sides something round has, and how many rings from its middle to an end.
const SIDES: u16 = 16;
const RINGS: u16 = 5;

/// The figure of a person in this frame: where its two parts are. A skin takes its place later, and then the person has
/// this component no more.
///
/// The player whose eyes the picture is seen through has none, because nobody sees their own body yet.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
// state: presentation
pub struct Figure {
    /// The place and the turn of [`FigureShapes::body`].
    pub body: Transform,
    /// The place and the turn of [`FigureShapes::head`].
    pub head: Transform,
}

impl Figure {
    /// The figure of somebody who stands there and looks so far up, in radians.
    #[must_use]
    pub fn of(feet: Transform, looks_up: f32) -> Self {
        let neck = Transform::from_xyz(0.0, HEAD_AT, 0.0);
        let head = neck.with_rotation(Quat::from_rotation_x(looks_up));
        Self {
            body: feet,
            head: feet * head,
        }
    }
}

/// A closed surface: its points, the direction in which the surface looks at each, and three points for every triangle,
/// counterclockwise as seen from outside.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Shape {
    /// The points.
    pub points: Vec<Vec3>,
    /// One for each point, with the length 1.
    pub normals: Vec<Vec3>,
    /// The numbers of the points.
    pub triangles: Vec<[u16; 3]>,
}

/// The shapes of the two parts of a [`Figure`]. Everybody has the same ones.
#[derive(Debug, Clone, PartialEq)]
pub struct FigureShapes {
    /// It stands on the zero of its axes.
    pub body: Shape,
    /// The head with its nose. It turns around the zero of its axes.
    pub head: Shape,
}

impl FigureShapes {
    /// Makes them.
    #[must_use]
    pub fn new() -> Self {
        let mut head = Shape::default();
        head.add(&round(HEAD, HEAD, 0.0, 0.0), Quat::IDENTITY);
        // The nose is long and thin, and its other half is inside the head. What points up points ahead then.
        let nose = round(NOSE, NOSE_LENGTH, HEAD, HEAD);
        head.add(&nose, Quat::from_rotation_x(-FRAC_PI_2));
        let mut body = Shape::default();
        body.add(&round(BODY, BODY, BODY, SHOULDERS - BODY), Quat::IDENTITY);
        Self { body, head }
    }
}

impl Default for FigureShapes {
    fn default() -> Self {
        Self::new()
    }
}

/// A point of the outline of something round: how far from the axis, how far up, and the same of its normal.
type Outline = [f32; 4];

/// The outline of a tube of this radius with round ends, which are so `long`. Its straight part goes from `low` to `high`.
fn round(radius: f32, long: f32, low: f32, high: f32) -> Vec<Outline> {
    let end = |at: f32, side: f32| {
        (0..=RINGS).map(move |ring| {
            let angle = FRAC_PI_2 * f32::from(ring) / f32::from(RINGS);
            let (up, out) = angle.sin_cos();
            // The normal of a ball that was drawn out is not where the point is.
            let normal = Vec3::new(out / radius, side * up / long, 0.0).normalize();
            // Exactly on the axis at the end.
            let out = if ring == RINGS { 0.0 } else { out * radius };
            [out, at + side * up * long, normal.x, normal.y]
        })
    };
    let below: Vec<_> = end(low, -1.0).collect();
    below.into_iter().rev().chain(end(high, 1.0)).collect()
}

impl Shape {
    /// Adds what an outline makes that goes around Y, turned like this.
    fn add(&mut self, outline: &[Outline], turned: Quat) {
        let first = self.points.len();
        for side in 0..=SIDES {
            // The last side is the first one again, with the same points to the last bit.
            let (sine, cosine) = (TAU * f32::from(side % SIDES) / f32::from(SIDES)).sin_cos();
            for [out, up, normal_out, normal_up] in outline {
                let around = |out: f32, up: f32| turned * Vec3::new(out * cosine, up, -out * sine);
                self.points.push(around(*out, *up));
                self.normals.push(around(*normal_out, *normal_up));
            }
        }
        let number = |side: u16, at: usize| {
            let number = first + usize::from(side) * outline.len() + at;
            u16::try_from(number).expect("a figure has few points")
        };
        for side in 0..SIDES {
            for at in 1..outline.len() {
                let [low, high] = [number(side, at - 1), number(side, at)];
                let [next_low, next_high] = [number(side + 1, at - 1), number(side + 1, at)];
                for corners in [[low, next_low, next_high], [low, next_high, high]] {
                    let [a, b, c] = corners.map(|corner| self.points[usize::from(corner)]);
                    // At its ends every second one has no width.
                    if a != b && b != c && a != c {
                        self.triangles.push(corners);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn corners(shape: &Shape) -> impl Iterator<Item = [usize; 3]> {
        let triangles = shape.triangles.iter();
        triangles.map(|triangle| triangle.map(usize::from))
    }

    fn reach(shape: &Shape) -> [Vec3; 2] {
        let points = shape.points.iter().copied();
        [
            points.clone().reduce(Vec3::min).unwrap(),
            points.reduce(Vec3::max).unwrap(),
        ]
    }

    #[test]
    fn a_shape_is_closed_and_looks_outwards() {
        let shapes = FigureShapes::new();
        for shape in [&shapes.body, &shapes.head] {
            assert_eq!(shape.points.len(), shape.normals.len());
            let mut sides: HashMap<_, i32> = HashMap::new();
            for triangle in corners(shape) {
                let [a, b, c] = triangle.map(|corner| shape.points[corner]);
                let outwards = (b - a).cross(c - a);
                assert!(outwards.length() > 1e-6);
                for corner in triangle {
                    let normal = shape.normals[corner];
                    assert!((normal.length() - 1.0).abs() < 1e-5);
                    assert!(normal.dot(outwards) > 0.0);
                }
                // Each edge belongs to two triangles that go along it in opposite directions.
                for (from, to) in [(a, b), (b, c), (c, a)] {
                    let bits = |point: Vec3| point.to_array().map(|along| (along + 0.0).to_bits());
                    *sides.entry([bits(from), bits(to)]).or_default() += 1;
                    *sides.entry([bits(to), bits(from)]).or_default() -= 1;
                }
            }
            assert!(sides.values().all(|open| *open == 0));
        }
    }

    #[test]
    fn a_figure_is_as_tall_as_a_person_and_its_nose_is_ahead() {
        let shapes = FigureShapes::new();
        let [low, high] = reach(&shapes.body);
        assert!(low.y.abs() < 1e-6 && (high.y - SHOULDERS).abs() < 1e-6);
        assert!((high.x - BODY).abs() < 1e-6 && (low.z + BODY).abs() < 1e-6);
        let [low, high] = reach(&shapes.head);
        assert!((low.z + HEAD + NOSE_LENGTH).abs() < 1e-6);
        assert!((high.z - HEAD).abs() < 1e-6 && (high.y - HEAD).abs() < 1e-6);
    }

    #[test]
    fn the_head_goes_with_the_body_and_looks_up_by_itself() {
        // Two metres to the right and turned to the right.
        let feet =
            Transform::from_xyz(2.0, 0.0, 0.0).with_rotation(Quat::from_rotation_y(-FRAC_PI_2));
        let figure = Figure::of(feet, FRAC_PI_2 / 2.0);
        assert_eq!(figure.body, feet);
        assert!(
            figure
                .head
                .translation
                .distance(Vec3::new(2.0, HEAD_AT, 0.0))
                < 1e-5
        );
        let nose = figure.head.rotation * Vec3::NEG_Z;
        let half = 0.5_f32.sqrt();
        assert!(nose.distance(Vec3::new(half, half, 0.0)) < 1e-5, "{nose}");
    }
}
