// SPDX-License-Identifier: GPL-3.0-only
//! The seeds of the fuzz target: made-up files, each with the byte in front that says its kind, and the same with a
//! damaged word.

use std::path::Path;

use nvdata_face::tri::Texture;

#[path = "../src/tests/made.rs"]
mod made;

fn seeds() -> Vec<Vec<u8>> {
    let files = [
        (0, made::mesh(Texture::None).write()),
        (0, made::mesh(made::of_vertices()).write()),
        (0, made::mesh(made::of_corners()).write()),
        (1, made::shapes().write()),
        (2, made::colours().write()),
        (3, made::controls(false).write()),
        (3, made::controls(true).write()),
    ];
    let both = files.into_iter().flat_map(|(kind, file)| {
        let sound = [vec![kind], file.unwrap()].concat();
        let mut damaged = sound.clone();
        damaged[14] = 0x7f;
        [sound, damaged]
    });
    both.collect()
}

/// `UPDATE_GOLDEN=1` writes them.
#[test]
fn the_committed_fuzz_seeds_are_the_generated_ones() {
    let mut folder = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
    folder.extend(["fuzz", "seeds", "face_files"]);
    for (number, bytes) in seeds().iter().enumerate() {
        let path = folder.join(format!("{number:02}"));
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(&path, bytes).unwrap();
        }
        assert!(std::fs::read(&path).unwrap() == *bytes, "{number:02}");
    }
}
