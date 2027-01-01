// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the reader of changing shapes and for the shapes that it gives at a time.
//!
//! The first byte picks the mode. Even: the rest is a list of changes of 6 bytes to a sound file, each the place as a
//! little-endian `u16` and the four bytes to put there. Odd: the rest is a file.

#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use nvdata_nif::motion::{Channel, Curve, Key, Points, Spline, TangentKey, TbcKey};
use nvdata_nif::shapes::{Morph, Mover, Shapes};
use nvdata_nif::surface::Timing;

fn key(time: f32, value: f32) -> Key<1> {
    Key {
        time,
        value: [value],
    }
}

fn channel(curve: Curve<1>) -> Channel<1> {
    Channel {
        rest: Some([1.0]),
        curve: Some(curve),
    }
}

fn morph(name: &str, curve: Curve<1>, vectors: Vec<[f32; 3]>) -> Morph {
    Morph {
        name: name.to_owned(),
        weight: 0.5,
        keys: Some(channel(curve)),
        vectors,
    }
}

/// Every kind of key, in one flag of two corners.
static SOUND: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let tangent = |time| TangentKey {
        time,
        value: [time],
        forward: [1.0],
        backward: [2.0],
    };
    let tbc = |time, value| TbcKey {
        time,
        value: [value],
        tension: 0.1,
        bias: 0.2,
        continuity: 0.3,
    };
    let spline = Spline {
        start: 0.0,
        stop: 1.0,
        points: Points::Packed {
            offset: 1.0,
            half_range: 2.0,
            points: vec![[100], [2000], [-3000], [4000], [5]],
        },
    };
    let mover = Mover {
        block: 0,
        shape: "MadeFlag".to_owned(),
        timing: Timing {
            start: Some(0.0),
            stop: Some(2.0),
            ..Timing::default()
        },
        update_normals: true,
        always: true,
        relative: true,
        morphs: vec![
            morph(
                "wave",
                Curve::Linear(vec![key(0.0, 0.0), key(1.0, 1.0)]),
                vec![[2.0; 3], [1.0, 2.0, 3.0]],
            ),
            morph(
                "held",
                Curve::Step(vec![key(0.0, 0.0), key(1.0, 1.0)]),
                vec![[-2.0; 3], [0.0; 3]],
            ),
            morph(
                "bent",
                Curve::Hermite(vec![tangent(0.0), tangent(1.0)]),
                vec![[0.0; 3], [0.5; 3]],
            ),
            morph(
                "moved",
                Curve::Tbc(vec![tbc(0.0, 0.0), tbc(0.5, 1.0), tbc(1.0, 0.0)]),
                vec![[0.0; 3], [-0.5; 3]],
            ),
            morph("run", Curve::Spline(spline), vec![[0.0; 3], [1.0; 3]]),
            Morph {
                name: String::new(),
                weight: 0.25,
                keys: None,
                vectors: vec![[1.0, 2.0, 3.0], [0.0; 3]],
            },
        ],
    };
    let shapes = Shapes {
        movers: vec![mover],
        left_out: Vec::new(),
    };
    let file = shapes.to_file().and_then(|file| file.write());
    file.expect("a sound file with changing shapes")
});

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
    let Ok(mut shapes) = Shapes::read(&bytes) else {
        return;
    };
    let rest = [[0.0_f32; 3], [1.0, 2.0, 3.0]];
    for mover in &shapes.movers {
        for time in [f32::NEG_INFINITY, 0.0, 0.3, 0.5, 0.9, 2.0, f32::NAN] {
            if let Some(shape) = mover.at(&rest, time) {
                assert!(shape.iter().flatten().all(|number| number.is_finite()));
            }
            assert!(
                mover
                    .weights(time)
                    .iter()
                    .all(|number: &f32| number.is_finite())
            );
        }
    }
    shapes.left_out.clear();
    if let Ok(file) = shapes.to_file() {
        // The new file gives each shape its own place, and the mover names it.
        for (mover, root) in shapes.movers.iter_mut().zip(&file.roots) {
            mover.block = usize::try_from(*root).unwrap_or(usize::MAX);
        }
        if let Ok(again) = Shapes::of(&file) {
            assert!(again == shapes);
        }
    }
});
