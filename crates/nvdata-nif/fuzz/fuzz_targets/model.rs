// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the reader of the static geometry of a model.
//!
//! The first byte picks the mode. Even: the rest is a list of changes of 6 bytes to a sound file, each the place as a
//! little-endian `u16` and the four bytes to put there. Odd: the rest is a file.

#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use nvdata_nif::model::{Alpha, AlphaTest, MAX_TRIANGLES, MAX_VERTICES, Model, ModelPart};

static SOUND: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let part = |unlit: bool| ModelPart {
        positions: vec![[0.0; 3], [8.0, 0.0, 0.0], [0.0, 8.0, 0.5]],
        normals: Some(vec![[0.0, 0.0, 1.0]; 3]),
        uv: Some(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]),
        colours: Some(vec![[1.0; 4]; 3]),
        triangles: vec![[0, 1, 2]],
        textures: vec!["textures\\made\\up.dds".to_owned()],
        unlit,
        double_sided: true,
        alpha: Alpha {
            blend: true,
            test: Some(AlphaTest {
                function: 4,
                threshold: 128,
            }),
        },
        ..ModelPart::default()
    };
    let model = Model {
        parts: vec![part(false), part(true)],
        left_out: Vec::new(),
    };
    let file = model.to_file().and_then(|file| file.write());
    file.expect("a sound model")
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
    let Ok(mut model) = Model::read(&bytes) else {
        return;
    };
    let (mut vertices, mut triangles) = (0, 0);
    for part in &model.parts {
        vertices += part.positions.len();
        triangles += part.triangles.len();
        let there = part.triangles.as_flattened().iter();
        assert!(
            there
                .copied()
                .all(|corner| usize::from(corner) < part.positions.len())
        );
        assert!(
            part.positions
                .as_flattened()
                .iter()
                .all(|number| number.is_finite())
        );
    }
    assert!(vertices <= MAX_VERTICES && triangles <= MAX_TRIANGLES);
    model.left_out.clear();
    // A text that is no UTF-8 becomes longer when it is read, and strips give more triangles than one list holds.
    if let Ok(file) = model.to_file()
        && let Ok(again) = Model::of(&file)
    {
        assert!(again == model);
    }
});
