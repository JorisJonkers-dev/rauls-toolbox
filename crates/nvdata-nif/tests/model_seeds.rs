// SPDX-License-Identifier: GPL-3.0-only
//! The seeds of the fuzz targets.

use std::path::Path;

/// One input for each file. What it does is in the target: a word of a sound file is changed, at six places in it that
/// are so far from each other.
///
/// `picks` are the first bytes for the sound files that the target has.
fn seeds(apart: u16, picks: &[u8]) -> Vec<Vec<u8>> {
    let places = picks
        .iter()
        .flat_map(|pick| (2_u16..8).map(|at| (*pick, at * apart)));
    let changes = places.flat_map(|(pick, at)| {
        let place = at.to_le_bytes();
        [[0xff; 4], [2, 0, 0, 0]].map(|word| [&[pick], &place[..], &word].concat())
    });
    // One without a change, and one that is no file.
    let others = [vec![0, 0], vec![1, 0, 1, 2, 3]];
    others.into_iter().chain(changes).collect()
}

/// `UPDATE_GOLDEN=1` writes them.
#[test]
fn the_committed_fuzz_seeds_are_the_generated_ones() {
    for (target, apart, picks) in [
        ("model", 1_200, &[0][..]),
        ("figure", 180, &[0]),
        ("motion", 350, &[0]),
        ("solid", 270, &[0]),
        ("joints", 330, &[0]),
        ("shapes", 90, &[0]),
        ("particles", 1_100, &[0, 2]),
    ] {
        let mut folder = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
        folder.extend(["fuzz", "seeds", target]);
        for (number, bytes) in seeds(apart, picks).iter().enumerate() {
            let path = folder.join(format!("{number:02}"));
            if std::env::var_os("UPDATE_GOLDEN").is_some() {
                std::fs::create_dir_all(&folder).unwrap();
                std::fs::write(&path, bytes).unwrap();
            }
            assert!(
                std::fs::read(&path).unwrap() == *bytes,
                "{target} {number:02}"
            );
        }
    }
}
