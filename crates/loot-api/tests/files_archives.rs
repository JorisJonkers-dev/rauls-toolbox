// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! Tests of `archives`: which archives a plugin loads on disk and which files they hold.

use loot_api::archives::{archive_index, associated_archives, read_plugin_assets};
use nvdata_bsa::sorter_index::{ArchiveError, PathIds, synthetic_bsa};
use std::path::PathBuf;

fn data_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("loot-rs-archives-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create");
    dir
}

#[test]
fn a_plugin_loads_the_archives_whose_names_begin_with_its_name() {
    let dir = data_dir("find");
    for name in [
        "Mod.esp",
        "Mod.bsa",
        "mod - Textures.BSA",
        "Modern.bsa",
        "Other.bsa",
        "Mod.txt",
        "Mo.bsa",
    ] {
        std::fs::write(dir.join(name), b"x").expect("write");
    }
    std::fs::create_dir(dir.join("Mod - Folder.bsa")).expect("dir");
    let names = |paths: Vec<PathBuf>| -> Vec<String> {
        paths
            .iter()
            .map(|path| {
                path.file_name()
                    .expect("name")
                    .to_string_lossy()
                    .into_owned()
            })
            .collect()
    };
    assert_eq!(
        names(associated_archives(&dir, "MOD.ESP")),
        ["Mod.bsa", "Modern.bsa", "mod - Textures.BSA"]
    );
    assert_eq!(names(associated_archives(&dir, "Other.esm")), ["Other.bsa"]);
    assert_eq!(
        names(associated_archives(&dir, "None.esp")),
        Vec::<String>::new()
    );
    assert_eq!(
        names(associated_archives(&dir, ".esp")),
        Vec::<String>::new()
    );
    assert_eq!(
        associated_archives(&dir.join("missing"), "Mod.esp"),
        Vec::<PathBuf>::new()
    );
    std::fs::remove_dir_all(&dir).expect("remove");
}

#[test]
fn the_archives_of_a_plugin_are_merged_and_one_that_cannot_be_read_is_skipped() {
    let dir = data_dir("merge");
    let write = |name: &str, bytes: &[u8]| -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, bytes).expect("write");
        path
    };
    let one = write(
        "A - Main.bsa",
        &synthetic_bsa(104, &[("x", &["1.dds", "2.dds"])]),
    );
    let two = write(
        "A - More.bsa",
        &synthetic_bsa(104, &[("x", &["2.dds", "3.dds"])]),
    );
    let bad = write(
        "A - Bad.bsa",
        b"not an archive at all, but longer than a header....",
    );
    let missing = dir.join("A - Gone.bsa");
    let mut skipped = Vec::new();
    let mut budget = 100;
    let assets = read_plugin_assets(
        &[one.clone(), bad, two, missing],
        &PathIds::default(),
        &mut budget,
        &mut skipped,
    )
    .expect("reads");
    assert_eq!(assets.keys.len(), 3, "2.dds is in both");
    assert!(assets.keys.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(budget, 97);
    assert_eq!(skipped.len(), 2);
    assert!(
        skipped
            .iter()
            .all(|(_, error)| !error.to_string().is_empty())
    );
    let result = read_plugin_assets(&[one], &PathIds::default(), &mut 1, &mut skipped);
    assert!(matches!(result, Err(ArchiveError::TooMuch)));
    std::fs::remove_dir_all(&dir).expect("remove");
}

#[test]
fn an_index_of_several_directories_lists_each_directory_s_archives_in_order() {
    let first = loot_testkit::TempDir::new();
    let second = loot_testkit::TempDir::new();
    std::fs::write(first.path().join("Mod - Main.bsa"), b"").expect("write");
    std::fs::write(second.path().join("mod.bsa"), b"").expect("write");
    std::fs::write(second.path().join("Other.bsa"), b"").expect("write");
    std::fs::write(second.path().join("Mod.txt"), b"").expect("write");
    let index = archive_index(&[first.path(), second.path()]);
    let found = index.archives_of("Mod.esp");
    assert_eq!(
        found,
        [
            first.path().join("Mod - Main.bsa"),
            second.path().join("mod.bsa")
        ]
    );
    assert_eq!(
        associated_archives(second.path(), "Mod.esp"),
        [second.path().join("mod.bsa")]
    );
}
