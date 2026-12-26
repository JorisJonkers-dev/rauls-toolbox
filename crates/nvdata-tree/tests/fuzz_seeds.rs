// SPDX-License-Identifier: GPL-3.0-only
//! The seeds of the fuzz target: made-up trees, one as older files are, and three that are damaged.

use std::path::Path;

use nvdata_tree::section::write;

#[path = "../src/tests/made.rs"]
mod made;

fn seeds() -> Vec<Vec<u8>> {
    let old = write(&made::old_tree()).unwrap();
    let early = old[..old.len() / 2].to_vec();
    let [mut number, mut length] = [old.clone(), old.clone()];
    number[24] = 0xff;
    length[28] = 0xff;
    vec![write(&made::tree()).unwrap(), old, early, number, length]
}

/// `UPDATE_GOLDEN=1` writes them.
#[test]
fn the_committed_fuzz_seeds_are_the_generated_ones() {
    let mut folder = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
    folder.extend(["fuzz", "seeds", "tree_file"]);
    for (number, bytes) in seeds().iter().enumerate() {
        let path = folder.join(format!("{number:02}"));
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(&path, bytes).unwrap();
        }
        assert!(std::fs::read(&path).unwrap() == *bytes, "{number:02}");
    }
}
