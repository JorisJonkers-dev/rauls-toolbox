// SPDX-License-Identifier: GPL-3.0-only

//! The bones of a figure, and where they are at one moment.

use std::sync::Arc;

use bevy::asset::Asset;
use bevy::reflect::TypePath;
use nvdata_nif::joints::JointedBones;

use super::names::{Found, Names};
use super::{MAX_BONES, MAX_NAME, Moves, Place};
use crate::convert::EngineAsset;

/// The bones of a figure, at rest. It has at least one, and each comes after the one above it.
#[derive(Asset, TypePath, Debug, Clone)]
pub struct Skeleton {
    bones: Vec<Bone>,
    names: Names,
    stands_in: bool,
    bodies: Option<Arc<JointedBones>>,
}

/// A bone of a [`Skeleton`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Bone {
    /// Its name, by which a model and an animation find it. It can be empty.
    pub name: String,
    /// The number of the bone above it, or nothing for one at the top.
    pub parent: Option<u16>,
    /// Where it is at rest beside the bone above it.
    pub rest: Place,
}

/// Where the bones of a figure are at one moment: one place for each, beside the bone above it.
///
/// It is made anew for each moment, from [`Skeleton::rest`] and what the animations say.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pose {
    /// The places, in the order of the bones.
    pub places: Vec<Place>,
}

impl Skeleton {
    /// A skeleton with these bones.
    ///
    /// # Errors
    ///
    /// Says what is wrong when there is no bone, there are more than [`MAX_BONES`], one comes before the
    /// one above it, a name has more than 256 bytes, or a place is no number.
    pub fn new(bones: Vec<Bone>) -> Result<Self, String> {
        if bones.is_empty() {
            return Err("the file has no bones".to_owned());
        }
        if bones.len() > MAX_BONES {
            return Err(format!("the file has more than {MAX_BONES} bones"));
        }
        for (number, bone) in (0..).zip(&bones) {
            if bone.name.len() > MAX_NAME {
                return Err(format!("the name of a bone has more than {MAX_NAME} bytes"));
            }
            if bone.parent.is_some_and(|parent| parent >= number) {
                return Err(format!("bone {number} comes before the one above it"));
            }
            if !bone.rest.is_whole() {
                return Err(format!("bone {number} is too far away"));
            }
        }
        let names = (0..).zip(bones.iter().map(|bone| bone.name.as_str()));
        Ok(Self {
            names: Names::new(names),
            bones,
            stands_in: false,
            bodies: None,
        })
    }

    /// The bones.
    #[must_use]
    pub fn bones(&self) -> &[Bone] {
        &self.bones
    }

    /// Whether this is the placeholder for a file that is missing or refused.
    #[must_use]
    pub const fn stands_in(&self) -> bool {
        self.stands_in
    }

    /// The bodies of the bones and the joints between them, with which somebody falls down. Nothing for a file without any.
    #[must_use]
    pub const fn bodies(&self) -> Option<&Arc<JointedBones>> {
        self.bodies.as_ref()
    }

    pub(crate) fn has_bodies(&mut self, bodies: JointedBones) {
        self.bodies = Some(Arc::new(bodies));
    }

    /// The bone with this name. This is the one rule by which files find each other's bones: the name as
    /// it is written, or else in another case of its Latin letters. When two bones have it, the first
    /// one counts. An empty name finds nothing.
    ///
    /// `[hypothesis]`: what the game does with a name that is there twice or in another case is not
    /// known.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<Found> {
        self.names.find(name)
    }

    /// The pose of the file.
    #[must_use]
    pub fn rest(&self) -> Pose {
        Pose {
            places: self.bones.iter().map(|bone| bone.rest).collect(),
        }
    }

    /// The pose of an animation at a time of its curves. What it does not move is at rest.
    #[must_use]
    pub fn pose(&self, moves: &Moves, time: f32) -> Pose {
        let mut pose = self.rest();
        moves.play(&mut pose, time);
        pose
    }

    /// Where each bone is in the space of the figure. A bone that the pose has no place for is at rest,
    /// and one whose place is no number is where the bone above it is.
    #[must_use]
    pub fn places(&self, pose: &Pose) -> Vec<Place> {
        let mut places: Vec<Place> = Vec::with_capacity(self.bones.len());
        for (number, bone) in self.bones.iter().enumerate() {
            let above = bone
                .parent
                .and_then(|parent| places.get(usize::from(parent)));
            let above = above.copied().unwrap_or_default();
            let place = above.after(pose.places.get(number).unwrap_or(&bone.rest));
            places.push(if place.is_whole() { place } else { above });
        }
        places
    }
}

impl Pose {
    /// Goes a part of the way to another pose of the same skeleton: none for a share of 0, all of it for
    /// 1. This is how one animation goes over into another.
    pub fn mix(&mut self, to: &Self, share: f32) {
        for (place, to) in self.places.iter_mut().zip(&to.places) {
            *place = place.mix(to, share);
        }
    }
}

impl EngineAsset for Skeleton {
    type Kind = ();
    type Needs = ();

    /// One bone without a name. A model on it finds none of its own bones, so it stands in the pose of
    /// its file.
    fn placeholder((): ()) -> Self {
        Self {
            bones: vec![Bone::default()],
            names: Names::default(),
            stands_in: true,
            bodies: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use bevy::math::{Quat, Vec3};

    use super::*;

    fn bone(name: &str, parent: Option<u16>, translation: Vec3) -> Bone {
        Bone {
            name: name.to_owned(),
            parent,
            rest: Place {
                translation,
                ..Place::default()
            },
        }
    }

    /// A hip a metre above the ground, and a knee half a metre below it.
    fn leg() -> Vec<Bone> {
        vec![
            bone("Hip", None, Vec3::Y),
            bone("Knee", Some(0), Vec3::new(0.0, -0.5, 0.0)),
        ]
    }

    #[test]
    fn a_bone_goes_with_the_one_above_it() {
        let skeleton = Skeleton::new(leg()).unwrap();
        let mut pose = skeleton.rest();
        assert_eq!(skeleton.places(&pose)[1].translation, Vec3::Y * 0.5);
        // A quarter turn about the axis that points to the right brings up to the viewer, so down goes
        // away from them.
        pose.places[0].rotation = Quat::from_rotation_x(FRAC_PI_2);
        let knee = skeleton.places(&pose)[1].translation;
        assert!(knee.distance(Vec3::new(0.0, 1.0, -0.5)) < 1e-6, "{knee}");
    }

    #[test]
    fn half_of_the_way_to_another_pose_is_in_the_middle() {
        let skeleton = Skeleton::new(leg()).unwrap();
        let mut pose = skeleton.rest();
        let mut other = skeleton.rest();
        other.places[1].translation = Vec3::X;
        pose.mix(&other, 0.5);
        assert_eq!(pose.places[1].translation, Vec3::new(0.5, -0.25, 0.0));
        assert_eq!(pose.places[0], skeleton.bones()[0].rest);
    }

    #[test]
    fn a_pose_of_another_skeleton_and_a_place_that_is_no_number_do_no_harm() {
        let skeleton = Skeleton::new(leg()).unwrap();
        let rest = skeleton.places(&skeleton.rest());
        assert_eq!(skeleton.places(&Pose::default()), rest);
        let mut pose = skeleton.rest();
        pose.places[1].scale = f32::NAN;
        let places = skeleton.places(&pose);
        assert_eq!(places[1], places[0]);
    }

    #[test]
    fn bones_that_are_no_skeleton_are_refused() {
        let refused = |bones| Skeleton::new(bones).unwrap_err();
        assert_eq!(refused(Vec::new()), "the file has no bones");
        let many = vec![Bone::default(); MAX_BONES + 1];
        assert_eq!(refused(many), "the file has more than 1024 bones");
        assert!(Skeleton::new(vec![Bone::default(); MAX_BONES]).is_ok());
        let mut turned = leg();
        turned[0].parent = Some(1);
        assert_eq!(refused(turned), "bone 0 comes before the one above it");
        let mut far = leg();
        far[1].rest.translation.x = f32::INFINITY;
        assert_eq!(refused(far), "bone 1 is too far away");
        let long = vec![bone(&"a".repeat(MAX_NAME + 1), None, Vec3::ZERO)];
        assert!(refused(long).contains("256 bytes"));
    }
}
