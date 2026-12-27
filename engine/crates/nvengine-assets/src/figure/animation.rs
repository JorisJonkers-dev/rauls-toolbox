// SPDX-License-Identifier: GPL-3.0-only

//! Animations: the ways of bones over time.

use std::sync::Arc;

use bevy::asset::Asset;
use bevy::math::{Quat, Vec3};
use bevy::reflect::TypePath;
use nvdata_nif::motion::{Repeat, TextKey, TransformTrack};
use nvengine_world::axes::to_bevy;

use super::place::turn;
use super::{Doubts, Pose, Skeleton};
use crate::convert::EngineAsset;

/// An animation of the game, which moves bones by their names.
///
/// The curves are those that `nvdata-nif` read, and it works out their values.
#[derive(Asset, TypePath, Debug, Clone)]
pub struct Animation {
    /// Its name in the file. It can be empty.
    pub name: String,
    /// The time at which it starts. This and every other time here is one of the curves, in seconds.
    pub start: f32,
    /// The time at which it ends.
    pub stop: f32,
    /// How fast it runs, above 0, where 1 is the speed of its times.
    pub frequency: f32,
    /// What comes after its end.
    pub repeat: Repeat,
    /// The marks in it with their times, in the order of the file. Nothing follows from them here.
    pub marks: Vec<TextKey>,
    /// The name of the bone whose movement adds up over the runs: the one that walks away with the
    /// figure. It can be empty.
    pub accumulation_root: String,
    pub(crate) tracks: Arc<[BoneTrack]>,
}

/// The way of one bone.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BoneTrack {
    pub bone: String,
    pub track: TransformTrack,
}

/// A bone that an animation moves.
#[derive(Debug, Clone, Copy)]
struct Moved {
    bone: u16,
    /// The number of its track.
    track: usize,
    /// -1 when the skeleton has the bone in a mirror, or else 1.
    side: f32,
}

/// An animation on a skeleton: which bones it moves, and how. The two are made for each other by the
/// names of the bones, so this is worked out once for each pair and not in every frame.
#[derive(Debug, Clone)]
pub struct Moves {
    tracks: Arc<[BoneTrack]>,
    /// No bone is here twice.
    bones: Vec<Moved>,
    /// The bone that carries the way and has no track, so that it stands where the figure stands.
    root: Option<u16>,
    /// The bones of the animation that do not fit.
    pub doubts: Doubts,
}

impl Animation {
    /// How long one run takes, in seconds. Back and forth are two runs.
    #[must_use]
    pub fn length(&self) -> f32 {
        (self.stop - self.start).max(0.0) / self.frequency
    }

    /// The time of the curves so many seconds after the animation began, by its speed and what comes
    /// after its end.
    #[must_use]
    pub fn time(&self, seconds: f64) -> f32 {
        let length = f64::from(self.stop) - f64::from(self.start);
        if length <= 0.0 {
            return self.start;
        }
        let along = seconds * f64::from(self.frequency);
        let along = match self.repeat {
            Repeat::Loop => along.rem_euclid(length),
            Repeat::BackAndForth => length - (along.rem_euclid(length * 2.0) - length).abs(),
            Repeat::Stay => along.clamp(0.0, length),
        };
        #[allow(clippy::cast_possible_truncation)] // between the two times
        let time = (f64::from(self.start) + along) as f32;
        time
    }

    /// Finds the bones of the animation in a skeleton, by [`Skeleton::find`]. A bone that the skeleton
    /// does not have is left out. When two tracks move one bone, the first one counts.
    #[must_use]
    pub fn fit(&self, skeleton: &Skeleton) -> Moves {
        let mut doubts = Doubts::default();
        let mut known = vec![false; skeleton.bones().len()];
        let mut bones = Vec::new();
        for (track, BoneTrack { bone: name, .. }) in self.tracks.iter().enumerate() {
            let found = skeleton.find(name);
            doubts.note(name, found);
            let Some(bone) = found.map(|found| found.bone) else {
                continue;
            };
            let number = usize::from(bone);
            if std::mem::replace(&mut known[number], true) {
                doubts.twice.insert(name.clone());
            } else {
                let side = skeleton.bones()[number].rest.scale.signum();
                bones.push(Moved { bone, track, side });
            }
        }
        if skeleton.stands_in() {
            // It has no names. The report has its file already.
            doubts = Doubts::default();
        }
        let bone = |number: u16| &skeleton.bones()[usize::from(number)];
        let root = skeleton.find(&self.accumulation_root);
        let root = root.map(|found| found.bone).filter(|root| {
            let is_below = |moved: &Moved| bone(moved.bone).parent == Some(*root);
            !known[usize::from(*root)] && bones.iter().any(is_below)
        });
        Moves {
            tracks: Arc::clone(&self.tracks),
            bones,
            root,
            doubts,
        }
    }
}

impl Moves {
    /// The numbers of the bones that the animation moves.
    pub fn bones(&self) -> impl Iterator<Item = u16> + '_ {
        self.bones.iter().map(|moved| moved.bone)
    }

    /// Puts the bones of a pose where the animation has them at a time of its curves. A bone that it does
    /// not move keeps its place, and so does a move, a turn or a scale of which its track says nothing
    /// (claim C21 of `specs/nif/skins-and-animations.md`): the one of rest, or of the animation that was
    /// played on the pose before. A bone that the skeleton has in a mirror stays in it.
    ///
    /// One bone is different: the one that carries the way of the figure. The files of both games have that way alone in its
    /// track, from the origin on, and all else in the track of the bone below it, with the height and the turn that both have
    /// together at rest. So without a track it is at the origin and not at rest: claim C39 of the same page, whose first half is
    /// `[observed]`.
    pub fn play(&self, pose: &mut Pose, time: f32) {
        if let Some(place) = self
            .root
            .and_then(|root| pose.places.get_mut(usize::from(root)))
        {
            place.translation = Vec3::ZERO;
            place.rotation = Quat::IDENTITY;
        }
        for Moved { bone, track, side } in &self.bones {
            let Some(place) = pose.places.get_mut(usize::from(*bone)) else {
                continue;
            };
            let said = self.tracks[*track].track.at(time);
            if let Some(translation) = said.translation {
                place.translation = to_bevy(translation);
            }
            if let Some(rotation) = said.rotation {
                place.rotation = turn(rotation);
            }
            if let Some(scale) = said.scale {
                place.scale = scale * side;
            }
        }
    }
}

impl EngineAsset for Animation {
    type Kind = ();
    type Needs = ();

    /// An animation that moves nothing, so a figure is at rest.
    fn placeholder((): ()) -> Self {
        Self {
            name: String::new(),
            start: 0.0,
            stop: 0.0,
            frequency: 1.0,
            repeat: Repeat::Stay,
            marks: Vec::new(),
            accumulation_root: String::new(),
            tracks: Arc::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use nvdata_nif::motion::Channel;

    use super::*;
    use crate::figure::Bone;

    fn animation(repeat: Repeat) -> Animation {
        Animation {
            start: 1.0,
            stop: 3.0,
            frequency: 2.0,
            repeat,
            ..Animation::placeholder(())
        }
    }

    #[test]
    fn the_time_runs_as_fast_as_the_file_says_and_repeats_as_it_says() {
        // Two seconds of the curves, at twice their speed.
        assert!((animation(Repeat::Stay).length() - 1.0).abs() < 1e-6);
        for (seconds, stay, again, and_back) in [
            (0.0, 1.0, 1.0, 1.0),
            (0.25, 1.5, 1.5, 1.5),
            (1.25, 3.0, 1.5, 2.5),
            (2.25, 3.0, 1.5, 1.5),
            (-0.25, 1.0, 2.5, 1.5),
        ] {
            let time = |repeat| animation(repeat).time(seconds);
            let times = [Repeat::Stay, Repeat::Loop, Repeat::BackAndForth].map(time);
            assert_eq!(times, [stay, again, and_back], "{seconds}");
        }
        // Two days later it is still smooth.
        let late = animation(Repeat::Loop).time(172_800.25);
        assert!((late - 1.5).abs() < 1e-6, "{late}");
    }

    #[test]
    fn an_animation_without_a_length_stands_at_its_start() {
        for repeat in [Repeat::Stay, Repeat::Loop, Repeat::BackAndForth] {
            for stop in [1.0, 0.0] {
                let still = Animation {
                    stop,
                    ..animation(repeat)
                };
                assert_eq!((still.time(5.0), still.length()), (1.0, 0.0));
            }
        }
    }

    /// A track that puts a bone so many units to the right.
    fn track(bone: &str, right: f32) -> BoneTrack {
        BoneTrack {
            bone: bone.to_owned(),
            track: TransformTrack {
                translation: Channel {
                    rest: Some([right, 0.0, 0.0]),
                    curve: None,
                },
                ..TransformTrack::default()
            },
        }
    }

    /// A person whose root is a metre up and turned, and does not move: it stands with the bone below it, that has all of it.
    #[test]
    fn the_bone_that_carries_the_way_has_no_height_of_its_own() {
        let bone = |name: &str, parent, metres| Bone {
            name: name.to_owned(),
            parent,
            rest: crate::figure::Place {
                translation: Vec3::Y * metres,
                rotation: Quat::from_rotation_y(metres),
                ..crate::figure::Place::default()
            },
        };
        let bones = vec![
            bone("Way", None, 1.0),
            bone("Hip", Some(0), 0.0),
            bone("Foot", Some(1), -1.0),
        ];
        let skeleton = Skeleton::new(bones).unwrap();
        let of = |bones: &[&str], root: &str| {
            let tracks = bones.iter().map(|bone| track(bone, 70.0)).collect();
            let moves = Animation {
                accumulation_root: root.to_owned(),
                tracks,
                ..animation(Repeat::Stay)
            };
            skeleton.pose(&moves.fit(&skeleton), 1.0).places[0]
        };
        let (rest, origin) = (skeleton.rest().places[0], crate::figure::Place::default());
        assert_eq!(of(&["Hip"], "Way"), origin);
        // An animation of a foot alone says nothing of where the figure is.
        assert_eq!(of(&["Foot"], "Way"), rest);
        assert_eq!(of(&["Hip"], ""), rest);
        // With a track it is where that says.
        assert_eq!(
            of(&["Way", "Hip"], "Way").translation,
            to_bevy([70.0, 0.0, 0.0])
        );
    }

    #[test]
    fn a_bone_in_a_mirror_stays_in_it() {
        let rest = crate::figure::Place {
            scale: -1.0,
            ..crate::figure::Place::default()
        };
        let bone = Bone {
            name: "Hand".to_owned(),
            rest,
            ..Bone::default()
        };
        let skeleton = Skeleton::new(vec![bone]).unwrap();
        let mut larger = track("Hand", 70.0);
        larger.track.scale.rest = Some([2.0]);
        let animation = Animation {
            tracks: Arc::new([larger]),
            ..animation(Repeat::Stay)
        };
        let pose = skeleton.pose(&animation.fit(&skeleton), 0.0);
        assert!((pose.places[0].scale + 2.0).abs() < 1e-6);
    }

    #[test]
    fn of_two_tracks_for_a_bone_the_first_counts_and_a_bone_that_is_not_there_is_left_out() {
        let bones = ["Hip", "Neck", "Hand"].map(|name| Bone {
            name: name.to_owned(),
            ..Bone::default()
        });
        let skeleton = Skeleton::new(bones.to_vec()).unwrap();
        let animation = Animation {
            tracks: Arc::new([
                track("NECK", 70.0),
                track("Tail", 70.0),
                track("Neck", 140.0),
                track("Hand", 70.0),
            ]),
            ..animation(Repeat::Stay)
        };
        let moves = animation.fit(&skeleton);
        assert_eq!(moves.bones().collect::<Vec<_>>(), [1, 2]);
        let expected = r#"not there: "Tail"; there twice: "Neck"; in another case: "NECK""#;
        assert_eq!(moves.doubts.to_string(), expected);
        let right = |pose: &Pose| -> Vec<f32> {
            let places = pose.places.iter();
            places.map(|place| place.translation.x).collect()
        };
        let pose = skeleton.pose(&moves, 0.0);
        assert_eq!(right(&pose), [0.0, 1.0, 1.0]);
        // A pose of a smaller skeleton gets what it has room for.
        let mut small = Pose {
            places: pose.places[..2].to_vec(),
        };
        moves.play(&mut small, 0.0);
        assert_eq!(right(&small), [0.0, 1.0]);
        assert!(animation.fit(&Skeleton::placeholder(())).doubts.is_empty());
    }
}
