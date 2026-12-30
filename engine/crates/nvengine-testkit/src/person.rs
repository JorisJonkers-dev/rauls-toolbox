// SPDX-License-Identifier: GPL-3.0-only

//! SYNTHETIC. A made-up person: 18 bones, a body of tubes that they move, and how the bones stand in a walk and a run. Code
//! makes all of it. No bone has the name of one of any game, and no number is measured on one.
//!
//! All distances are in metres with the axes of `nvengine_world::axes`, and the person looks along -Z.

mod body;
mod motion;

use std::f32::consts::TAU;

use bevy::math::{Affine3A, EulerRot, Quat, Vec3};
use nvdata_nif::figure::{Figure, Node};
use nvdata_nif::model::Transform;
use nvengine_render::{FigureState, SkinState};
use nvengine_world::axes::to_plugin;
use nvsim_testkit::limbs;

pub use body::{Clothes, body, body_with, plain};
pub use motion::{RUNS, STANDS, WALKS, animations, head};

use crate::models::File;

/// Where the file of the bones is.
pub const SKELETON: &str = "meshes/made/skeleton.nif";

/// The bones that stand for the middle of the person.
pub const HIP: usize = 1;
pub(crate) const SPINE: usize = 2;
pub(crate) const CHEST: usize = 3;
pub(crate) const NECK: usize = 4;
/// The head.
pub const HEAD: usize = 5;
/// The upper part of the left and of the right arm. The lower part and the hand are the two bones after it.
pub const ARMS: [usize; 2] = [6, 9];
/// The upper part of the left and of the right leg. The lower part and the foot are the two bones after it.
pub const LEGS: [usize; 2] = [12, 15];

/// The name of each bone, the number of the one above it, and where it is beside that one.
const BONES: [(&str, usize, Vec3); 18] = [
    ("Made Root", 0, Vec3::ZERO),
    ("Made Hip", 0, Vec3::new(0.0, 0.95, 0.0)),
    ("Made Spine", HIP, Vec3::new(0.0, 0.12, 0.0)),
    ("Made Chest", SPINE, Vec3::new(0.0, 0.2, 0.0)),
    ("Made Neck", CHEST, Vec3::new(0.0, 0.24, 0.0)),
    ("Made Head", NECK, Vec3::new(0.0, 0.09, 0.0)),
    ("Made Left Arm", CHEST, Vec3::new(-0.205, 0.17, 0.0)),
    ("Made Left Elbow", 6, Vec3::new(0.0, -0.28, 0.0)),
    ("Made Left Hand", 7, Vec3::new(0.0, -0.25, 0.0)),
    ("Made Right Arm", CHEST, Vec3::new(0.205, 0.17, 0.0)),
    ("Made Right Elbow", 9, Vec3::new(0.0, -0.28, 0.0)),
    ("Made Right Hand", 10, Vec3::new(0.0, -0.25, 0.0)),
    ("Made Left Leg", HIP, Vec3::new(-0.095, -0.03, 0.0)),
    ("Made Left Knee", 12, Vec3::new(0.0, -0.42, 0.0)),
    ("Made Left Foot", 13, Vec3::new(0.0, -0.41, 0.0)),
    ("Made Right Leg", HIP, Vec3::new(0.095, -0.03, 0.0)),
    ("Made Right Knee", 15, Vec3::new(0.0, -0.42, 0.0)),
    ("Made Right Foot", 16, Vec3::new(0.0, -0.41, 0.0)),
];

/// How a made-up person stands at one moment: a turn for each bone, beside its place at rest.
#[derive(Debug, Clone, PartialEq)]
pub struct Stance {
    turns: [Quat; BONES.len()],
    /// How much higher the hip is than at rest.
    up: f32,
}

impl Default for Stance {
    /// Upright, with the arms down.
    fn default() -> Self {
        Self {
            turns: [Quat::IDENTITY; BONES.len()],
            up: 0.0,
        }
    }
}

/// A turn about the axis that points to the right. Above 0 it swings a leg or an arm that hangs down to the front.
fn swing(angle: f32) -> Quat {
    Quat::from_rotation_x(angle)
}

impl Stance {
    /// The same with one bone turned. The turn takes the place of the one that it had.
    #[must_use]
    pub fn with(mut self, bone: usize, turn: Quat) -> Self {
        self.turns[bone] = turn;
        self
    }

    /// Somebody who stands around. `along` goes from 0 to 1 and gives another one each time.
    #[must_use]
    pub fn stands(along: f32) -> Self {
        let lean = (along * TAU).sin();
        let mut stance = Self::default()
            .with(HIP, Quat::from_rotation_z(0.03 * lean))
            .with(SPINE, Quat::from_rotation_z(-0.05 * lean))
            .with(HEAD, Quat::from_rotation_y(0.5 * (along * 2.0 * TAU).sin()));
        for (side, (arm, leg)) in [-1.0, 1.0].into_iter().zip(ARMS.into_iter().zip(LEGS)) {
            stance = stance
                .with(
                    arm,
                    Quat::from_rotation_z(0.09 * side) * swing(0.05 * lean * side),
                )
                .with(arm + 1, swing(0.2 + 0.1 * along))
                .with(leg, Quat::from_rotation_z(0.05 * side))
                .with(leg + 2, Quat::from_rotation_y(-0.15 * side));
        }
        stance.on_the_ground()
    }

    /// Somebody who walks, at this part of two steps, from 0 to 1.
    #[must_use]
    pub fn walks(along: f32) -> Self {
        Self::goes(along, &WALK).on_the_ground()
    }

    /// Somebody who runs, at this part of two steps, from 0 to 1. Twice in it both feet are in the air.
    #[must_use]
    pub fn runs(along: f32) -> Self {
        let mut stance = Self::goes(along, &RUN).on_the_ground();
        stance.up += 0.07 * (along * 2.0 * TAU).cos().max(0.0);
        stance
    }

    fn goes(along: f32, gait: &Gait) -> Self {
        let turn = (along * TAU).sin();
        let mut stance = Self::default()
            .with(HIP, Quat::from_rotation_y(-0.12 * turn))
            .with(SPINE, swing(-gait.lean))
            .with(CHEST, Quat::from_rotation_y(0.25 * turn))
            .with(HEAD, swing(gait.lean));
        for (side, (arm, leg)) in [0.0, 0.5].into_iter().zip(ARMS.into_iter().zip(LEGS)) {
            let (sine, cosine) = ((along + side) * TAU).sin_cos();
            let out = if side == 0.0 { -0.08 } else { 0.08 };
            let thigh = gait.thigh * sine + gait.ahead;
            // The knee bends while the leg comes to the front.
            let knee = gait.knee[0] + gait.knee[1] * cosine.max(0.0).powi(2);
            stance = stance
                .with(leg, swing(thigh))
                .with(leg + 1, swing(-knee))
                .with(leg + 2, swing(0.6 * (knee - thigh)))
                .with(arm, Quat::from_rotation_z(out) * swing(-gait.arm * sine))
                .with(arm + 1, swing(gait.elbow - 0.25 * sine));
        }
        stance
    }

    /// The same with the lower foot on the ground.
    fn on_the_ground(mut self) -> Self {
        self.up -= self.lowest();
        self
    }

    /// How high the lowest part of both soles is.
    fn lowest(&self) -> f32 {
        let bones = self.places();
        // The sole at the heel and at the toes.
        let soles = [Vec3::new(0.0, -0.09, 0.05), Vec3::new(0.0, -0.09, -0.17)];
        let high = LEGS.into_iter().flat_map(|leg| {
            let foot = bones[leg + 2];
            soles.map(|sole| foot.transform_point3(sole).y)
        });
        high.fold(f32::MAX, f32::min)
    }

    /// Where each bone is in the figure, in the order of the file.
    #[must_use]
    pub fn places(&self) -> Vec<Affine3A> {
        let mut places: Vec<Affine3A> = Vec::with_capacity(BONES.len());
        for (number, (_, above, rest)) in BONES.into_iter().enumerate() {
            let up = if number == HIP { self.up } else { 0.0 };
            let own = Affine3A::from_rotation_translation(self.turns[number], rest + Vec3::Y * up);
            let above = places.get(above).copied().unwrap_or_default();
            places.push(above * own);
        }
        places
    }
}

/// How somebody goes. All of it are angles.
struct Gait {
    /// How far the legs go to both sides of the middle, and where the middle is.
    thigh: f32,
    ahead: f32,
    /// How far the knee is always bent, and how much more when the leg comes to the front.
    knee: [f32; 2],
    arm: f32,
    elbow: f32,
    lean: f32,
}

const WALK: Gait = Gait {
    thigh: 0.42,
    ahead: 0.08,
    knee: [0.1, 0.9],
    arm: 0.45,
    elbow: 0.35,
    lean: 0.05,
};

const RUN: Gait = Gait {
    thigh: 0.75,
    ahead: 0.3,
    knee: [0.35, 1.5],
    arm: 0.75,
    elbow: 1.5,
    lean: 0.22,
};

/// The name of a bone.
#[must_use]
pub const fn bone(number: usize) -> &'static str {
    BONES[number].0
}

/// The file of the bones, with the bodies on them that hold somebody together who falls.
///
/// # Panics
///
/// Never: its numbers are always the same.
#[must_use]
pub fn skeleton() -> File {
    let figure = Figure {
        nodes: nodes(),
        ..Figure::default()
    };
    let mut names = BONES.into_iter().map(|(name, ..)| name);
    let bones = rest()
        .into_iter()
        .map(|rest| (names.next().unwrap_or_default(), to_plugin(rest)));
    let bones: Vec<_> = bones.collect();
    let bones = bones.try_into().expect("the bodies are for as many bones");
    let file = limbs(&bones).to_file_with(&figure);
    let bytes = file.and_then(|file| file.write());
    (SKELETON.to_owned(), bytes.expect("the bones are sound"))
}

/// A made-up person in the scene, with the skin of these models. `towards` is the direction in which they look, in radians
/// from north over the west.
#[must_use]
pub fn person(feet: Vec3, towards: f32, models: &[&str], stance: &Stance) -> FigureState {
    FigureState {
        place: feet,
        rotation: Quat::from_euler(EulerRot::YXZ, towards, 0.0, 0.0),
        plain: plain(),
        skin: Some(SkinState {
            skeleton: SKELETON.into(),
            models: models.iter().map(|model| (*model).into()).collect(),
            bones: stance.places().into(),
        }),
    }
}

/// Where each bone is at rest in the figure.
fn rest() -> Vec<Vec3> {
    let places = Stance::default().places();
    places
        .iter()
        .map(|place| place.translation.into())
        .collect()
}

fn nodes() -> Vec<Node> {
    let node = |(number, (name, above, rest)): (usize, (&str, usize, Vec3))| Node {
        name: name.to_owned(),
        parent: (number > 0).then_some(above),
        transform: Transform {
            translation: to_plugin(rest),
            ..Transform::default()
        },
        hidden: false,
    };
    BONES.into_iter().enumerate().map(node).collect()
}

fn file(path: &str, figure: &Figure) -> File {
    let bytes = figure.to_file().and_then(|file| file.write());
    (path.to_owned(), bytes.expect("the figure is sound"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_walks_has_a_foot_on_the_ground_and_who_runs_has_none_twice() {
        let is_at = |stance: &Stance, high: f32| (stance.lowest() - high).abs() < 1e-5;
        for along in (0..20_u8).map(|part| f32::from(part) / 20.0) {
            assert!(is_at(&Stance::walks(along), 0.0), "{along}");
            assert!(is_at(&Stance::stands(along), 0.0), "{along}");
        }
        // Off the ground at the start and in the middle of the way, and on it between them.
        for (along, high) in [(0.0, 0.07), (0.25, 0.0), (0.5, 0.07), (0.75, 0.0)] {
            assert!(is_at(&Stance::runs(along), high), "{along}");
        }
        // The legs change places after half of the time.
        let feet = |along: f32| {
            let places = Stance::walks(along).places();
            LEGS.map(|leg| places[leg + 2].translation.y)
        };
        let [left, right] = feet(0.2);
        let [other_right, other_left] = feet(0.7);
        assert!((left - other_left).abs() < 1e-3 && (right - other_right).abs() < 1e-3);
    }
}
