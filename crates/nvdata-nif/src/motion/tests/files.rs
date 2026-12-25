// SPDX-License-Identifier: GPL-3.0-only
//! Files with animations: written, read, damaged and made by hand.

use super::*;
use crate::block::Body;
use crate::model::{ModelError, Why};

fn track(node: &str, movement: Option<Movement>) -> Track {
    Track {
        target: Target {
            node: node.to_owned(),
            controller: "MadeController".to_owned(),
            ..Target::default()
        },
        priority: 30,
        movement,
    }
}

type Movements = Vec<Option<Movement>>;

fn numbers() -> Vec<Key<1>> {
    vec![key(0.0, [1.0]), key(1.0, [2.0])]
}

fn packed(first: i16) -> Points<3> {
    Points::Packed {
        offset: 1.5,
        half_range: 2.5,
        points: vec![[first, 1, 2]; 5],
    }
}

fn spline<const N: usize>(points: Points<N>) -> Spline<N> {
    Spline {
        start: 0.0,
        stop: 2.0,
        points,
    }
}

/// Places of a node with every kind of curve.
fn transforms() -> Movements {
    let made = |translation, rotation, scale| {
        Some(Movement::Transform(TransformTrack {
            translation: Channel {
                rest: Some([1.0, 2.0, 3.0]),
                curve: translation,
            },
            rotation: Rotation {
                rest: None,
                curve: rotation,
            },
            scale: Channel {
                rest: Some([1.0]),
                curve: scale,
            },
        }))
    };
    let tangents = vec![TangentKey {
        time: 0.5,
        value: [1.0, 2.0, 3.0],
        forward: [4.0, 5.0, 6.0],
        backward: [7.0, 8.0, 9.0],
    }];
    let turns = || vec![key(0.0, about_z(0.0)), key(1.0, about_z(90.0))];
    let tbc = vec![
        tbc_key(0.0, about_z(0.0), [0.0; 3]),
        tbc_key(1.0, about_z(9.0), [0.1, 0.2, 0.3]),
    ];
    let angles = [
        None,
        Some(Curve::Linear(numbers())),
        Some(Curve::Step(numbers())),
    ];
    let small = Points::Packed {
        offset: 0.0,
        half_range: 1.0,
        points: vec![[9]; 5],
    };
    let whole = Points::Whole(vec![[1.0, 2.0, 3.0]; 4]);
    let whole_turn = Points::Whole(vec![about_z(3.0); 4]);
    vec![
        made(
            Some(Curve::Hermite(tangents)),
            Some(Turning::Linear(turns())),
            None,
        ),
        made(
            None,
            Some(Turning::Quadratic(turns())),
            Some(Curve::Linear(numbers())),
        ),
        made(None, Some(Turning::Tbc(tbc)), None),
        made(None, Some(Turning::Step(turns())), None),
        made(None, Some(Turning::Angles(angles)), None),
        made(None, None, None),
        made(
            Some(Curve::Spline(spline(packed(-7)))),
            None,
            Some(Curve::Spline(spline(small))),
        ),
        made(
            Some(Curve::Spline(spline(whole))),
            Some(Turning::Spline(spline(whole_turn))),
            None,
        ),
    ]
}

/// Values of the other kinds.
fn values() -> Movements {
    let tbc = Curve::Tbc(vec![tbc_key(0.0, [1.0], [0.1, 0.2, 0.3])]);
    vec![
        Some(Movement::Number(Channel {
            rest: Some([4.0]),
            curve: Some(tbc),
        })),
        Some(Movement::Point(Channel {
            rest: None,
            curve: Some(Curve::Spline(spline(packed(5)))),
        })),
        Some(Movement::Colour(Channel {
            rest: Some([1.0, 0.5, 0.25, 1.0]),
            curve: Some(Curve::Linear(vec![key(1.0, [0.0; 4])])),
        })),
        Some(Movement::Switch(Switch {
            rest: None,
            keys: vec![(0.0, true), (0.5, false)],
        })),
        Some(Movement::Switch(Switch {
            rest: Some(true),
            keys: vec![],
        })),
        None,
    ]
}

/// A sequence with every kind of value and of curve, and one with nothing.
fn everything() -> Motion {
    let movements = transforms().into_iter().chain(values());
    let mut tracks: Vec<_> = movements
        .map(|movement| track("Made Arm", movement))
        .collect();
    tracks[8].target = Target {
        node: "Made Lamp".to_owned(),
        property: "MadeProperty".to_owned(),
        controller: "MadeController".to_owned(),
        controller_id: "0-1".to_owned(),
        interpolator_id: "MadeValue".to_owned(),
    };
    let text = |time, text: &str| TextKey {
        time,
        text: text.to_owned(),
    };
    Motion {
        sequences: vec![
            Sequence {
                name: "MadeWalk".to_owned(),
                weight: 0.5,
                repeat: Repeat::Loop,
                frequency: 1.25,
                start: 0.0,
                stop: 2.0,
                accumulation_root: "Made Root".to_owned(),
                text_keys: vec![text(0.0, "begin"), text(2.0, "end\r\nmore")],
                tracks,
            },
            Sequence {
                repeat: Repeat::BackAndForth,
                ..Sequence::default()
            },
        ],
        left_out: Vec::new(),
    }
}

#[test]
fn the_animations_come_back_from_their_file_with_all_that_they_had() {
    covers(&[ids::formats::meshes_and_images::NIF_ANIMATIONS]);
    let made = everything();
    let file = made.to_file().unwrap();
    let read = Motion::read(&file.write().unwrap()).unwrap();
    assert_eq!(read, made);
    // And once more, to the byte.
    assert_eq!(read.to_file().unwrap(), file);
}

fn int(n: i32) -> Vec<u8> {
    n.to_le_bytes().to_vec()
}

fn floats(all: &[f32]) -> Vec<u8> {
    all.iter().flat_map(|n| n.to_le_bytes()).collect()
}

/// A file with these blocks and these texts, of a stream of this number.
fn file(stream: u32, blocks: &[(&str, Vec<u8>)]) -> NifFile {
    let mut file = Motion::default().to_file().unwrap();
    file.header.bethesda.as_mut().unwrap().0 = stream;
    file.header.strings = [&b"made"[..], b"arm", b"mark"].map(<[u8]>::to_vec).to_vec();
    for (kind, bytes) in blocks {
        let type_index = u16::try_from(file.blocks.len()).unwrap();
        file.header.block_types.push(kind.as_bytes().to_vec());
        let body = Body::Opaque(bytes.clone());
        file.blocks.push(crate::file::Block { type_index, body });
    }
    // A reader of bytes finds the same as one of blocks.
    let read = NifFile::read(&file.write().unwrap()).unwrap();
    assert_eq!(read, file);
    file
}

/// The fields of a sequence with one target, by the claims C15 and C16, up to its notes.
fn sequence_bytes(interpolator: i32, priority: &[u8], text_keys: i32) -> Vec<u8> {
    [
        [0, 1, 1].map(int).concat(),
        [interpolator, -1].map(int).concat(),
        priority.to_vec(),
        [1, -1, 0, -1, -1].map(int).concat(),
        floats(&[1.0]),
        int(text_keys),
        int(1),
        floats(&[1.0, 0.0, 4.0]),
        [-1, 0].map(int).concat(),
    ]
    .concat()
}

/// The bytes of files that this crate did not write, by the claims C15 to C35 of the spec.
#[test]
fn a_sequence_is_read_from_the_fields_that_the_spec_gives() {
    covers(&[ids::formats::meshes_and_images::NIF_ANIMATIONS]);
    let unset = f32::MIN;
    let sequence = [sequence_bytes(1, &[50], 4), vec![1, 0], int(5)].concat();
    // The place, the turn and the scale, and the keys. Then the numbers: first those that are whole, then the packed
    // ones, of which the first belongs to no curve.
    let interpolator = [
        floats(&[0.0, 2.0]),
        [2, 3].map(int).concat(),
        floats(&[1.0, 2.0, 3.0]),
        floats(&[unset; 4]),
        floats(&[unset]),
        [0xffff, 0xffff, 1].map(int).concat(),
        floats(&[unset.abs(); 4]),
        floats(&[1.0, 0.5]),
    ]
    .concat();
    let shorts = [99, -32_767, 0, 0, 32_767_i16]
        .map(i16::to_le_bytes)
        .concat();
    let numbers = [int(1), floats(&[7.0]), int(5), shorts].concat();
    let texts = [
        int(0),
        int(2),
        floats(&[2.0]),
        int(2),
        floats(&[1.0]),
        int(-1),
    ]
    .concat();
    let blocks = [
        ("NiControllerSequence", sequence),
        ("NiBSplineCompTransformInterpolator", interpolator),
        ("NiBSplineData", numbers),
        ("NiBSplineBasisData", int(4)),
        ("NiTextKeyExtraData", texts),
        ("BSAnimNotes", vec![0, 0]),
    ];
    let motion = Motion::of(&file(34, &blocks)).unwrap();
    let [sequence] = &motion.sequences[..] else {
        panic!("one sequence")
    };
    assert_eq!(
        (sequence.name.as_str(), sequence.repeat),
        ("made", Repeat::BackAndForth)
    );
    assert_eq!(
        (sequence.frequency, sequence.start, sequence.stop),
        (1.0, 0.0, 4.0)
    );
    assert_eq!(sequence.accumulation_root, "made");
    let marks: Vec<_> = sequence
        .text_keys
        .iter()
        .map(|one| (one.time, one.text.as_str()))
        .collect();
    assert_eq!(marks, [(2.0, "mark"), (1.0, "")]);
    let [track] = &sequence.tracks[..] else {
        panic!("one track")
    };
    assert_eq!(
        (track.target.node.as_str(), track.target.controller.as_str()),
        ("arm", "made")
    );
    assert_eq!(track.priority, 50);
    // At the middle (0.5 + 3 · 1 + 3 · 1 + 1.5) / 8.
    for (time, scale) in [(0.0, 0.5), (1.0, 1.0), (2.0, 1.5)] {
        let pose = Pose {
            translation: Some([1.0, 2.0, 3.0]),
            rotation: None,
            scale: Some(scale),
        };
        assert_eq!(track.at(time), Some(Value::Transform(pose)));
    }
    let left_out: Vec<_> = motion
        .left_out
        .iter()
        .map(|one| (one.kind.as_str(), one.why))
        .collect();
    assert_eq!(left_out, [("BSAnimNotes", Why::Unknown)]);
}

#[test]
fn an_older_stream_has_other_fields_at_the_end_of_a_sequence() {
    covers(&[ids::formats::meshes_and_images::NIF_ANIMATIONS]);
    let interpolator = ("NiFloatInterpolator", [floats(&[6.0]), int(-1)].concat());
    for (stream, priority, notes) in [
        (0, &[][..], vec![]),
        (14, &[9], vec![]),
        (24, &[9], int(-1)),
        (28, &[9], int(-1)),
    ] {
        let sequence = [sequence_bytes(1, priority, -1), notes].concat();
        let blocks = [("NiControllerSequence", sequence), interpolator.clone()];
        let motion = Motion::of(&file(stream, &blocks)).unwrap();
        let track = &motion.sequences[0].tracks[0];
        assert_eq!(
            track.priority,
            priority.first().copied().unwrap_or(0),
            "{stream}"
        );
        assert_eq!(track.at(0.0), Some(Value::Number(Some(6.0))));
    }
}

/// What is said of a sequence whose only track has this interpolator, which is block 1 and names block 2.
fn said(kind: &str, bytes: Vec<u8>, more: &[(&str, Vec<u8>)]) -> String {
    let sequence = [sequence_bytes(1, &[0], -1), vec![0, 0]].concat();
    let mut blocks = vec![("NiControllerSequence", sequence), (kind, bytes)];
    blocks.extend(more.iter().cloned());
    Motion::of(&file(34, &blocks)).unwrap_err().to_string()
}

#[test]
fn keys_that_cannot_be_are_refused_with_the_reason() {
    covers(&[ids::formats::meshes_and_images::NIF_MOTION_HOSTILE_INPUT]);
    let number = [floats(&[0.0]), int(2)].concat();
    let keys = |kind: i32, count: i32, all: &[f32]| [int(count), int(kind), floats(all)].concat();
    let cases = [
        (
            keys(1, 2, &[1.0, 0.0, 0.5, 0.0]),
            "has a key that is before the one in front of it",
        ),
        (
            keys(1, 1, &[f32::NAN, 0.0]),
            "has a time or a weight that is no number",
        ),
        (
            keys(1, 1, &[0.0, f32::NAN]),
            "has a number in a curve that is none or is too large",
        ),
        (
            keys(2, 1, &[0.0, 1.0, 1e10, 0.0]),
            "has a number in a curve that is none or is too large",
        ),
        (
            keys(4, 1, &[0.0, 1.0]),
            "has keys of a kind that is not known",
        ),
        (
            keys(0, 1, &[0.0, 1.0]),
            "has keys of a kind that is not known",
        ),
        (
            keys(1, i32::MAX, &[0.0, 1.0]),
            "does not have the fields of its type",
        ),
        (
            keys(1, -1, &[0.0, 1.0]),
            "does not have the fields of its type",
        ),
        (
            keys(1, 1, &[0.0, 1.0, 2.0]),
            "has more bytes than the fields of its type",
        ),
    ];
    for (bytes, expected) in cases {
        let said = said(
            "NiFloatInterpolator",
            number.clone(),
            &[("NiFloatData", bytes)],
        );
        assert_eq!(said, format!("block 2 {expected}"));
    }
    let wrong = [("NiPosData", keys(1, 1, &[0.0, 1.0]))];
    let expected = "block 2 is of another type than its place asks for";
    assert_eq!(
        said("NiFloatInterpolator", number.clone(), &wrong),
        expected
    );
    assert_eq!(
        said("NiFloatInterpolator", number, &[]),
        "block 1 names a block that is not there"
    );

    let place = [floats(&[0.0; 8]), int(2)].concat();
    let angles = [keys(4, 2, &[]), [0; 5].map(int).concat()].concat();
    let said = said(
        "NiTransformInterpolator",
        place,
        &[("NiTransformData", angles)],
    );
    assert_eq!(said, "block 2 has more than one set of angles");
}

#[test]
fn a_spline_that_is_not_there_is_refused_with_the_reason() {
    covers(&[ids::formats::meshes_and_images::NIF_MOTION_HOSTILE_INPUT]);
    let spline = |times: [f32; 2], links: [i32; 2], handle: i32, range: [f32; 2]| {
        let links = links.map(int).concat();
        [
            floats(&times),
            links,
            floats(&[0.0]),
            int(handle),
            floats(&range),
        ]
        .concat()
    };
    let (times, links, range) = ([0.0, 1.0], [2, 3], [0.0, 1.0]);
    let numbers = [int(0), int(5), vec![0; 10]].concat();
    let cases = [
        (
            spline(times, links, 2, range),
            4,
            "has a curve that runs past its list",
        ),
        (
            spline(times, links, -1, range),
            4,
            "has a curve that runs past its list",
        ),
        (
            spline(times, links, 0, range),
            -1,
            "has a curve that runs past its list",
        ),
        (
            spline(times, links, 0, range),
            3,
            "has a curve with fewer than four points",
        ),
        (
            spline(times, [2, -1], 0, range),
            4,
            "has a curve with fewer than four points",
        ),
        (
            spline(times, [-1, 3], 0, range),
            4,
            "has a curve and names no list for it",
        ),
        (
            spline([1.0, 0.0], links, 0, range),
            4,
            "has a curve whose times or range are no numbers",
        ),
        (
            spline([f32::NAN, 0.0], links, 0, range),
            4,
            "has a curve whose times or range are no numbers",
        ),
        (
            spline(times, links, 0, [f32::MAX, 1.0]),
            4,
            "has a curve whose times or range are no numbers",
        ),
    ];
    for (bytes, points, expected) in cases {
        let more = [
            ("NiBSplineData", numbers.clone()),
            ("NiBSplineBasisData", int(points)),
        ];
        let said = said("NiBSplineCompFloatInterpolator", bytes, &more);
        assert_eq!(said, format!("block 1 {expected}"));
    }
}

#[test]
fn a_kind_that_is_not_known_leaves_its_track_without_a_movement() {
    covers(&[ids::formats::meshes_and_images::NIF_ANIMATIONS]);
    let sequence = [sequence_bytes(1, &[0], -1), vec![0, 0]].concat();
    let blocks = [
        ("NiControllerSequence", sequence),
        ("NiPathInterpolator", vec![1, 2, 3]),
    ];
    let motion = Motion::of(&file(34, &blocks)).unwrap();
    let track = &motion.sequences[0].tracks[0];
    assert_eq!((track.target.node.as_str(), track.at(0.0)), ("arm", None));
    assert_eq!(
        (motion.left_out[0].block, motion.left_out[0].why),
        (1, Why::Unknown)
    );

    let mut later = file(34, &blocks);
    later.header.bethesda.as_mut().unwrap().0 = 83;
    assert_eq!(Motion::of(&later), Err(ModelError::LaterGame(83)));
}

#[test]
fn tracks_that_do_not_fit_a_file_are_refused() {
    fn line<const N: usize>(curve: Curve<N>) -> Channel<N> {
        Channel {
            rest: None,
            curve: Some(curve),
        }
    }
    let points = |count| Points::Whole(vec![[0.0; 3]; count]);
    let keys = Some(Turning::Linear(vec![key(0.0, about_z(0.0))]));
    let mixed = TransformTrack {
        translation: line(Curve::Spline(spline(points(4)))),
        rotation: Rotation {
            rest: None,
            curve: keys,
        },
        ..TransformTrack::default()
    };
    let uneven = TransformTrack {
        translation: line(Curve::Spline(spline(points(4)))),
        scale: line(Curve::Spline(spline(Points::Whole(vec![[1.0]; 5])))),
        ..TransformTrack::default()
    };
    let colour = Channel {
        rest: None,
        curve: Some(Curve::Spline(spline(Points::Whole(vec![[1.0; 4]; 4])))),
    };
    for movement in [
        Movement::Transform(mixed),
        Movement::Transform(uneven),
        Movement::Colour(colour),
    ] {
        let tracks = vec![track("Made Arm", Some(movement))];
        let sequences = vec![Sequence {
            tracks,
            ..Sequence::default()
        }];
        let made = Motion {
            sequences,
            left_out: Vec::new(),
        };
        assert!(made.to_file().is_err());
    }
}

#[test]
fn many_tracks_with_one_long_list_do_not_take_any_amount_of_memory() {
    covers(&[ids::formats::meshes_and_images::NIF_MOTION_HOSTILE_INPUT]);
    let long = vec![key(0.0, [1.0]); 200_000];
    let channel = Channel {
        rest: None,
        curve: Some(Curve::Linear(long)),
    };
    let tracks = vec![track("Made Arm", Some(Movement::Number(channel)))];
    let made = Motion {
        sequences: vec![Sequence {
            tracks,
            ..Sequence::default()
        }],
        left_out: Vec::new(),
    };
    let mut file = made.to_file().unwrap();
    for _ in 0..50 {
        file.blocks.push(file.blocks[2].clone());
    }
    assert!(
        Motion::of(&file)
            .unwrap_err()
            .to_string()
            .ends_with("gives the file more than is read")
    );
}

#[test]
fn a_damaged_file_never_stops_the_program_and_every_value_is_a_number() {
    covers(&[ids::formats::meshes_and_images::NIF_MOTION_HOSTILE_INPUT]);
    let whole = everything().to_file().unwrap().write().unwrap();
    // One bit of each byte, another one from byte to byte.
    for place in 0..whole.len() {
        let mut damaged = whole.clone();
        damaged[place] ^= 1 << (place % 8);
        let Ok(motion) = Motion::read(&damaged) else {
            continue;
        };
        for track in motion
            .sequences
            .iter()
            .flat_map(|sequence| &sequence.tracks)
        {
            for time in [-1.0, 0.3, 0.9, 1.0, 7.0] {
                let value = track.at(time);
                assert!(
                    value.is_none_or(|value| is_finite(&value)),
                    "byte {place}: {value:?}"
                );
            }
        }
    }
    for length in 0..whole.len() {
        assert!(Motion::read(&whole[..length]).is_err());
    }
}

fn is_finite(value: &Value) -> bool {
    let all = |numbers: Option<&[f32]>| numbers.is_none_or(|n| n.iter().all(|n| n.is_finite()));
    match value {
        Value::Transform(pose) => {
            let turn = pose.rotation.is_none_or(|turn| {
                let length: f32 = turn.iter().map(|n| n * n).sum();
                (length - 1.0).abs() < 1e-5
            });
            turn && all(pose.translation.as_ref().map(|n| &n[..]))
                && pose.scale.is_none_or(f32::is_finite)
        }
        Value::Number(number) => number.is_none_or(f32::is_finite),
        Value::Point(point) => all(point.as_ref().map(|n| &n[..])),
        Value::Colour(colour) => all(colour.as_ref().map(|n| &n[..])),
        Value::Switch(_) => true,
    }
}
