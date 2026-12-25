// SPDX-License-Identifier: GPL-3.0-only
//! The seeds of the fuzz target `model`.

use std::path::Path;

/// One input for each file. What it does is in the target: a word of a sound file is changed, at six places in it.
fn seeds() -> Vec<Vec<u8>> {
    let changes = (2_u16..8).flat_map(|at| {
        let place = (at * 96).to_le_bytes();
        [[0xff; 4], [2, 0, 0, 0]].map(|word| [&[0], &place[..], &word].concat())
    });
    // One without a change, and one that is no file.
    let others = [vec![0, 0], vec![1, 0, 1, 2, 3]];
    others.into_iter().chain(changes).collect()
}

/// `UPDATE_GOLDEN=1` writes them.
#[test]
fn the_committed_fuzz_seeds_are_the_generated_ones() {
    let mut folder = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
    folder.extend(["fuzz", "seeds", "model"]);
    for (number, bytes) in seeds().iter().enumerate() {
        let path = folder.join(format!("{number:02}"));
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(&path, bytes).unwrap();
        }
        assert!(std::fs::read(&path).unwrap() == *bytes, "{number:02}");
    }
}
