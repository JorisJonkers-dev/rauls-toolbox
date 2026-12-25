// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the reader of animations and for the values of their tracks.
//!
//! The first byte picks the mode. Even: the rest is a list of changes of 6 bytes to a sound file, each the place as a
//! little-endian `u16` and the four bytes to put there. Odd: the rest is a file.

#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use nvdata_nif::motion::{
    Channel, Curve, Key, Motion, Movement, Points, Rotation, Sequence, Spline, Switch, TangentKey,
    Target, TbcKey, TextKey, Track, TransformTrack, Turning, Value,
};

fn key<const N: usize>(time: f32, value: [f32; N]) -> Key<N> {
    Key { time, value }
}

fn tbc<const N: usize>(time: f32, value: [f32; N]) -> TbcKey<N> {
    TbcKey {
        time,
        value,
        tension: 0.1,
        bias: 0.2,
        continuity: 0.3,
    }
}

fn channel<const N: usize>(curve: Curve<N>) -> Channel<N> {
    Channel {
        rest: Some([1.0; N]),
        curve: Some(curve),
    }
}

fn packed<const N: usize>() -> Spline<N> {
    Spline {
        start: 0.0,
        stop: 1.0,
        points: Points::Packed {
            offset: 1.0,
            half_range: 2.0,
            points: vec![[100; N], [2000; N], [-3000; N], [4000; N], [5; N]],
        },
    }
}

/// Every kind of value and of curve.
static SOUND: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let turns = || {
        vec![
            key(0.0, [1.0, 0.0, 0.0, 0.0]),
            key(1.0, [0.6, 0.0, 0.8, 0.0]),
        ]
    };
    let numbers = || vec![key(0.0, [1.0]), key(0.5, [2.0]), key(1.0, [0.0])];
    let place = |translation, turning, scale| {
        Movement::Transform(TransformTrack {
            translation: channel(translation),
            rotation: Rotation {
                rest: None,
                curve: Some(turning),
            },
            scale: channel(scale),
        })
    };
    let tangent = |time| TangentKey {
        time,
        value: [time; 3],
        forward: [1.0; 3],
        backward: [2.0; 3],
    };
    let angles = [
        None,
        Some(Curve::Linear(numbers())),
        Some(Curve::Step(numbers())),
    ];
    let hermite = || Curve::Hermite(vec![tangent(0.0), tangent(1.0)]);
    let scale = || Curve::Tbc(vec![tbc(0.0, [1.0]), tbc(0.5, [2.0]), tbc(1.0, [1.0])]);
    let turn_tbc = vec![
        tbc(0.0, [1.0, 0.0, 0.0, 0.0]),
        tbc(1.0, [0.0, 1.0, 0.0, 0.0]),
    ];
    let movements = [
        place(hermite(), Turning::Linear(turns()), scale()),
        place(hermite(), Turning::Quadratic(turns()), scale()),
        place(hermite(), Turning::Tbc(turn_tbc), scale()),
        place(hermite(), Turning::Step(turns()), scale()),
        place(hermite(), Turning::Angles(angles), scale()),
        place(
            Curve::Spline(packed()),
            Turning::Spline(packed()),
            Curve::Spline(packed()),
        ),
        Movement::Number(channel(Curve::Spline(packed()))),
        Movement::Point(channel(Curve::Spline(packed()))),
        Movement::Colour(channel(Curve::Linear(vec![key(0.0, [1.0; 4])]))),
        Movement::Switch(Switch {
            rest: None,
            keys: vec![(0.0, true), (0.5, false)],
        }),
    ];
    let track = |movement| Track {
        target: Target {
            node: "Made Arm".to_owned(),
            ..Target::default()
        },
        priority: 30,
        movement: Some(movement),
    };
    let motion = Motion {
        sequences: vec![Sequence {
            name: "MadeWalk".to_owned(),
            stop: 1.0,
            text_keys: vec![TextKey {
                time: 0.0,
                text: "begin".to_owned(),
            }],
            tracks: movements.map(track).to_vec(),
            ..Sequence::default()
        }],
        left_out: Vec::new(),
    };
    let file = motion.to_file().and_then(|file| file.write());
    file.expect("a sound animation")
});

fn numbers(value: &Value) -> Vec<f32> {
    match value {
        Value::Transform(pose) => {
            let all = [
                pose.translation.map(|n| n.to_vec()),
                pose.rotation.map(|n| n.to_vec()),
                pose.scale.map(|n| vec![n]),
            ];
            all.into_iter().flatten().flatten().collect()
        }
        Value::Number(number) => number.iter().copied().collect(),
        Value::Point(point) => point.iter().flatten().copied().collect(),
        Value::Colour(colour) => colour.iter().flatten().copied().collect(),
        Value::Switch(_) => Vec::new(),
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else {
        return;
    };
    let mut bytes = rest.to_vec();
    if pick % 2 == 0 {
        bytes.clone_from(&SOUND);
        for change in rest.chunks_exact(6) {
            let at = usize::from(u16::from_le_bytes([change[0], change[1]]));
            if let Some(word) = bytes.get_mut(at..at + 4) {
                word.copy_from_slice(&change[2..]);
            }
        }
    }
    let Ok(mut motion) = Motion::read(&bytes) else {
        return;
    };
    for sequence in &motion.sequences {
        for track in &sequence.tracks {
            for time in [
                f32::NEG_INFINITY,
                sequence.start,
                0.3,
                0.5,
                0.9,
                sequence.stop,
                f32::NAN,
            ] {
                let Some(value) = track.at(time) else {
                    continue;
                };
                assert!(numbers(&value).iter().all(|number| number.is_finite()));
                if let Value::Transform(pose) = &value
                    && let Some(turn) = pose.rotation
                {
                    let length: f32 = turn.iter().map(|n| n * n).sum();
                    assert!((length - 1.0).abs() < 1e-5);
                }
                assert!(track.at(time) == Some(value));
            }
        }
    }
    motion.left_out.clear();
    // A text that is no UTF-8 becomes longer when it is read.
    if let Ok(file) = motion.to_file()
        && let Ok(again) = Motion::of(&file)
    {
        assert!(again == motion);
    }
});
