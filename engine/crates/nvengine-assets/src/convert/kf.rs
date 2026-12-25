// SPDX-License-Identifier: GPL-3.0-only

//! Animations from KF files. `nvdata-nif` reads them.

use nvdata_nif::motion::{Motion, Movement, Track};

use super::{ConvertCtx, Converter};
use crate::figure::{Animation, BoneTrack};

/// Reads `.kf` files.
///
/// Such a file has one animation. Of more than one, the first counts. Only its tracks for bones are
/// used: what else it changes, such as a colour, belongs to nothing that the engine has yet.
#[derive(Debug, Clone, Copy)]
pub struct KfConverter;

impl Converter for KfConverter {
    const EXTENSION: &'static str = "kf";
    type Out = Animation;

    fn convert(bytes: &[u8], _: &ConvertCtx<()>) -> Result<Animation, String> {
        let motion = Motion::read(bytes).map_err(|error| error.to_string())?;
        let mut sequences = motion.sequences.into_iter();
        let one = sequences.next().ok_or("the file has no animation")?;
        Ok(Animation {
            name: one.name,
            start: one.start,
            stop: one.stop,
            // `[hypothesis]`: one that does not run forward runs at the speed of its times.
            frequency: Some(one.frequency).filter(|n| *n > 0.0).unwrap_or(1.0),
            repeat: one.repeat,
            marks: one.text_keys,
            accumulation_root: one.accumulation_root,
            tracks: one.tracks.into_iter().filter_map(of_bone).collect(),
        })
    }
}

fn of_bone(track: Track) -> Option<BoneTrack> {
    match track.movement {
        Some(Movement::Transform(movement)) if track.target.property.is_empty() => {
            Some(BoneTrack {
                bone: track.target.node,
                track: movement,
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use nvdata_nif::motion::{Channel, Repeat, Sequence, Target, TextKey, TransformTrack};

    use super::*;

    fn convert(sequences: Vec<Sequence>) -> Result<Animation, String> {
        let motion = Motion {
            sequences,
            left_out: Vec::new(),
        };
        let bytes = motion.to_file().unwrap().write().unwrap();
        KfConverter::convert(&bytes, &ConvertCtx::new(()))
    }

    fn track(node: &str, property: &str, movement: Movement) -> Track {
        Track {
            target: Target {
                node: node.to_owned(),
                property: property.to_owned(),
                ..Target::default()
            },
            movement: Some(movement),
            ..Track::default()
        }
    }

    #[test]
    fn an_animation_has_its_times_its_marks_and_the_tracks_of_its_bones() {
        let place = || Movement::Transform(TransformTrack::default());
        let mark = |time, text: &str| TextKey {
            time,
            text: text.to_owned(),
        };
        let first = Sequence {
            name: "Made Wave".to_owned(),
            repeat: Repeat::BackAndForth,
            frequency: 1.5,
            start: 0.5,
            stop: 2.0,
            accumulation_root: "Made Root".to_owned(),
            text_keys: vec![mark(0.5, "made start"), mark(2.0, "made end")],
            tracks: vec![
                track("Made Hand", "", place()),
                track("Made Eye", "", Movement::Number(Channel::default())),
                track("Made Hat", "MadeProperty", place()),
            ],
            ..Sequence::default()
        };
        let marks = first.text_keys.clone();
        let animation = convert(vec![first, Sequence::default()]).unwrap();
        assert_eq!(animation.name, "Made Wave");
        assert_eq!(animation.repeat, Repeat::BackAndForth);
        let times = [animation.start, animation.stop, animation.frequency];
        assert_eq!(times, [0.5, 2.0, 1.5]);
        assert_eq!(animation.marks, marks);
        assert_eq!(animation.accumulation_root, "Made Root");
        let bones: Vec<_> = animation.tracks.iter().map(|track| &track.bone).collect();
        assert_eq!(bones, ["Made Hand"]);
    }

    #[test]
    fn an_animation_that_does_not_run_forward_runs_at_the_speed_of_its_times() {
        for frequency in [0.0, -1.0] {
            let animation = convert(vec![Sequence {
                frequency,
                ..Sequence::default()
            }]);
            assert!((animation.unwrap().frequency - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn a_file_without_an_animation_and_one_that_is_damaged_are_refused() {
        assert_eq!(
            convert(Vec::new()).unwrap_err(),
            "the file has no animation"
        );
        let damaged = KfConverter::convert(b"made up", &ConvertCtx::new(()));
        assert!(damaged.unwrap_err().contains("Gamebryo"));
    }
}
