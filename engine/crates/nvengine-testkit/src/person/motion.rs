// SPDX-License-Identifier: GPL-3.0-only

//! The animations of the made-up person, as files that the engine reads like any other.

use bevy::math::{Quat, Vec3};
use nvdata_nif::motion::{
    Channel, Curve, Key, Motion, Movement, Repeat, Rotation, Sequence, Target, Track,
    TransformTrack, Turning,
};
use nvengine_world::axes::to_plugin;

use super::{BONES, HEAD, HIP, Stance};
use crate::models::File;

/// The animation of somebody who stands around.
pub const STANDS: &str = "meshes/made/stands.kf";
/// That of somebody who walks ahead.
pub const WALKS: &str = "meshes/made/walks.kf";
/// That of somebody who runs ahead.
pub const RUNS: &str = "meshes/made/runs.kf";

/// The name of the bone of the head, which turns to where a person looks.
#[must_use]
pub const fn head() -> &'static str {
    BONES[HEAD].0
}

/// How many keys an animation has besides its last.
const KEYS: u8 = 24;

/// The files of the animations.
#[must_use]
pub fn animations() -> [File; 3] {
    // Whoever stands goes back to where they began, because the last stance is another one than the first.
    let there_and_back = |along: f32| Stance::stands(1.0 - (2.0 * along - 1.0).abs());
    [
        file(STANDS, &sequence(8.0, 0.0, there_and_back)),
        file(WALKS, &sequence(1.0, 1.4, Stance::walks)),
        file(RUNS, &sequence(0.7, 2.6, Stance::runs)),
    ]
}

/// An animation that repeats and goes so many metres ahead in one run. `stance` says how the person stands at each part of
/// it, from 0 to 1.
fn sequence(seconds: f32, metres: f32, stance: impl Fn(f32) -> Stance) -> Sequence {
    let parts = (0..=KEYS).map(|key| f32::from(key) / f32::from(KEYS));
    let stances: Vec<_> = parts.map(|part| (part, stance(part))).collect();
    let bone = |(number, (name, _, rest)): (usize, (&str, usize, Vec3))| {
        let turns = stances.iter().map(|(part, stance)| Key {
            time: part * seconds,
            value: to_file(stance.turns[number]),
        });
        let ways = stances.iter().map(|(part, stance)| Key {
            time: part * seconds,
            value: to_plugin(rest + Vec3::Y * stance.up + Vec3::NEG_Z * metres * *part),
        });
        let translation = Channel {
            rest: None,
            curve: (number == HIP).then(|| Curve::Linear(ways.collect())),
        };
        let movement = TransformTrack {
            translation,
            rotation: Rotation {
                rest: None,
                curve: Some(Turning::Linear(turns.collect())),
            },
            ..TransformTrack::default()
        };
        Track {
            target: Target {
                node: name.to_owned(),
                ..Target::default()
            },
            movement: Some(Movement::Transform(movement)),
            ..Track::default()
        }
    };
    Sequence {
        frequency: 1.0,
        repeat: Repeat::Loop,
        stop: seconds,
        accumulation_root: BONES[HIP].0.to_owned(),
        tracks: BONES.into_iter().enumerate().skip(1).map(bone).collect(),
        ..Sequence::default()
    }
}

/// A turn as a file has it: its real part first, and the axes of a file.
fn to_file(turn: Quat) -> [f32; 4] {
    [turn.w, turn.x, -turn.z, turn.y]
}

fn file(path: &str, sequence: &Sequence) -> File {
    let motion = Motion {
        sequences: vec![sequence.clone()],
        ..Motion::default()
    };
    let bytes = motion.to_file().and_then(|file| file.write());
    (path.to_owned(), bytes.expect("the animation is sound"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_animation_can_be_read_and_ends_as_it_began_but_for_the_way() {
        for ((path, bytes), way) in animations().into_iter().zip([0.0, 1.4, 2.6]) {
            let motion = Motion::read(&bytes).unwrap();
            let [sequence] = &motion.sequences[..] else {
                panic!("{path} has {} sequences", motion.sequences.len());
            };
            assert_eq!(sequence.tracks.len(), BONES.len() - 1);
            for track in &sequence.tracks {
                let Some(Movement::Transform(track)) = &track.movement else {
                    panic!("{path} moves something else than a bone");
                };
                let [first, last] = [0.0, sequence.stop].map(|time| track.at(time));
                let [from, to] = [first, last].map(|pose| pose.rotation.unwrap());
                for (from, to) in from.into_iter().zip(to) {
                    assert!((from - to).abs() < 1e-3, "{path}: {from} {to}");
                }
                if let (Some(from), Some(to)) = (first.translation, last.translation) {
                    assert!((to[1] - from[1] - way * 70.0).abs() < 1e-3);
                }
            }
        }
    }
}
