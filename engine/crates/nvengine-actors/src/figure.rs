// SPDX-License-Identifier: GPL-3.0-only

//! What is drawn of a person: their skin when they have files, and always a plain figure made by code, which is seen as long
//! as the skin is not there.
//!
//! The plain figure is a body like a capsule, and a head with a nose, so that one sees where the person looks. All of it is
//! plain data with the axes and the unit of the picture: X to the right, Y up, -Z ahead, in metres.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

use bevy::app::{App, Plugin, Update};
use bevy::ecs::change_detection::{DetectChanges, Ref};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::math::{Affine3A, Quat, Vec3};
use bevy::transform::components::Transform;
use nvengine_loop::Stage;
use nvengine_render::{FigureState, Figures, InstanceId, PlainPart, Shape, SkinState};

use crate::own::Me;
use crate::person::{LooksUp, Person, PlayedBy};
use crate::pose::{PersonFiles, Posed, go_on};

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

/// The plain figure of a person in this frame: where its two parts are in the world. Whoever has a skin has it too, for as
/// long as the skin is not there.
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

/// The shapes of the two parts of a [`Figure`]. Everybody has the same ones.
#[derive(Resource, Debug, Clone)]
// state: presentation
pub struct FigureShapes {
    /// It stands on the zero of its axes.
    pub body: Arc<Shape>,
    /// The head with its nose. It turns around the zero of its axes.
    pub head: Arc<Shape>,
}

impl FigureShapes {
    /// Makes them.
    #[must_use]
    pub fn new() -> Self {
        let mut head = Shape::default();
        add(&mut head, &round(HEAD, HEAD, 0.0, 0.0), Quat::IDENTITY);
        // The nose is long and thin, and its other half is inside the head. What points up points ahead then.
        let nose = round(NOSE, NOSE_LENGTH, HEAD, HEAD);
        add(&mut head, &nose, Quat::from_rotation_x(-FRAC_PI_2));
        let mut body = Shape::default();
        let outline = round(BODY, BODY, BODY, SHOULDERS - BODY);
        add(&mut body, &outline, Quat::IDENTITY);
        let [body, head] = [body, head].map(Arc::new);
        Self { body, head }
    }

    /// The figure of somebody who looks so far up, in radians. It is the one of the last frame when that is the same.
    fn plain(&self, looks_up: f32, before: Option<Arc<[PlainPart]>>) -> Arc<[PlainPart]> {
        let turned = Quat::from_rotation_x(looks_up);
        if let Some(before) = before
            && before.last().is_some_and(|head| head.rotation == turned)
        {
            return before;
        }
        let part = |shape: &Arc<Shape>, up: f32, rotation: Quat| PlainPart {
            shape: Arc::clone(shape),
            place: Vec3::Y * up,
            rotation,
        };
        Arc::new([
            part(&self.body, 0.0, Quat::IDENTITY),
            part(&self.head, HEAD_AT, turned),
        ])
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

/// Adds what an outline makes to a shape when it goes around Y, turned like this.
fn add(shape: &mut Shape, outline: &[Outline], turned: Quat) {
    let first = shape.points.len();
    for side in 0..=SIDES {
        // The last side is the first one again, with the same points to the last bit.
        let (sine, cosine) = (TAU * f32::from(side % SIDES) / f32::from(SIDES)).sin_cos();
        for [out, up, normal_out, normal_up] in outline {
            let around = |out: f32, up: f32| turned * Vec3::new(out * cosine, up, -out * sine);
            shape.points.push(around(*out, *up));
            shape.normals.push(around(*normal_out, *normal_up));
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
                let [a, b, c] = corners.map(|corner| shape.points[usize::from(corner)]);
                // At its ends every second one has no width.
                if a != b && b != c && a != c {
                    shape.triangles.push(corners);
                }
            }
        }
    }
}

/// The skin of somebody who has files with a model. What is the same as in the last frame is not made again.
fn skin(posed: &Ref<'_, Posed>, before: Option<SkinState>) -> Option<SkinState> {
    let PersonFiles { models, size, .. } = &*posed.files;
    if models.is_empty() {
        return None;
    }
    let (skeleton, moves) = (posed.rig.skeleton(), &posed.files.moves);
    let bones = || -> Arc<[Affine3A]> {
        let places = skeleton.places(&posed.pose).into_iter();
        // Somebody who is taller is larger in every way: `[hypothesis]`, claim C17 of `specs/actors/looks-of-a-person.md`.
        let size = Affine3A::from_scale(Vec3::splat(*size));
        places.map(|place| size * place.affine()).collect()
    };
    let same = |before: &SkinState| {
        let models = Arc::ptr_eq(&before.models, models) || before.models == *models;
        *before.skeleton == *moves.skeleton && models
    };
    Some(match before.filter(same) {
        Some(before) if !posed.is_changed() => before,
        Some(before) => SkinState {
            bones: bones(),
            ..before
        },
        None => SkinState {
            skeleton: moves.skeleton.as_str().into(),
            models: Arc::clone(models),
            bones: bones(),
        },
    })
}

/// A person as [`stand`] sees them.
type Stands<'a> = (
    Entity,
    &'a PlayedBy,
    &'a Transform,
    &'a LooksUp,
    Option<&'a Figure>,
);

/// Gives a [`Figure`] to everybody but the player whose picture this is, and puts it where the person is.
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn stand(
    mut commands: Commands<'_, '_>,
    me: Res<'_, Me>,
    people: Query<'_, '_, Stands<'static>>,
) {
    for (entity, player, feet, looks_up, figure) in &people {
        if player.0 == Some(me.0) {
            commands.entity(entity).remove::<Figure>();
            continue;
        }
        let new = Figure::of(*feet, looks_up.0);
        if figure != Some(&new) {
            commands.entity(entity).insert(new);
        }
    }
}

/// A person as [`fill`] sees them.
type Seen<'a> = (&'a Person, &'a Figure, &'a LooksUp, Option<Ref<'a, Posed>>);

/// Says how everybody is drawn who has a [`Figure`].
#[expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]
pub fn fill(
    shapes: Res<'_, FigureShapes>,
    people: Query<'_, '_, Seen<'static>>,
    mut figures: ResMut<'_, Figures>,
) {
    let mut before = std::mem::take(&mut figures.0);
    let states = people.iter().map(|(person, figure, looks_up, posed)| {
        let id = InstanceId(person.0);
        let (plain, skinned) = before
            .remove(&id)
            .map_or((None, None), |before| (Some(before.plain), before.skin));
        let state = FigureState {
            place: figure.body.translation,
            rotation: figure.body.rotation,
            plain: shapes.plain(looks_up.0, plain),
            skin: posed.and_then(|posed| skin(&posed, skinned)),
        };
        (id, state)
    });
    figures.0 = states.collect();
}

/// Writes the [`Figures`] of every frame from the people who are there. The player whose picture this is does not see their
/// own body yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct FigurePlugin;

impl Plugin for FigurePlugin {
    fn build(&self, app: &mut App) {
        let systems = (stand, fill).chain().after(Stage::Mirror).after(go_on);
        app.init_resource::<Me>()
            .init_resource::<FigureShapes>()
            .init_resource::<Figures>()
            .add_systems(Update, systems.before(Stage::Present));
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

    #[test]
    fn the_head_looks_up_by_itself_and_a_figure_that_is_the_same_is_not_made_again() {
        let shapes = FigureShapes::new();
        let first = shapes.plain(FRAC_PI_2 / 2.0, None);
        assert_eq!(
            (first[0].place, first[0].rotation),
            (Vec3::ZERO, Quat::IDENTITY)
        );
        assert_eq!(first[1].place, Vec3::new(0.0, HEAD_AT, 0.0));
        let half = 0.5_f32.sqrt();
        let nose = first[1].rotation * Vec3::NEG_Z;
        assert!(nose.distance(Vec3::new(0.0, half, -half)) < 1e-5, "{nose}");
        let again = shapes.plain(FRAC_PI_2 / 2.0, Some(Arc::clone(&first)));
        assert!(Arc::ptr_eq(&first, &again));
        let other = shapes.plain(0.0, Some(first));
        assert!(!Arc::ptr_eq(&other, &again) && Arc::ptr_eq(&other[1].shape, &again[1].shape));
    }
}
