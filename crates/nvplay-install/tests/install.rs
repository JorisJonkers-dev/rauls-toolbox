// SPDX-License-Identifier: GPL-3.0-only

//! Finding installs and verifying them, on synthetic trees in a temporary folder.

use std::fs;

use nvplay_install::{
    FolderLocator, Game, InstallLocator, Manifest, ManifestEntry, RefusedReason, StoreKind, verify,
};
use nvplay_testkit::InstallTree;

#[test]
fn a_folder_with_the_executable_next_to_data_is_an_install_and_a_data_folder_alone_is_not() {
    let temp = tempfile::tempdir().unwrap();
    let game = InstallTree::new(temp.path().join("game"))
        .data_file("Made.esm", b"made up")
        .write();
    let empty = temp.path().join("empty");
    fs::create_dir(&empty).unwrap();

    let found = FolderLocator::new()
        .candidate(&empty)
        .candidate(temp.path().join("not-there"))
        .candidate(&game.root)
        .candidate(&game.root)
        .locate();

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].store, StoreKind::Folder);
    assert_eq!(found[0].root, game.root);
    assert_eq!(found[0].data_folder, game.data_folder);
    assert_eq!(found[0].game, Game::NewVegas);
    assert_eq!(found[0].version.as_deref(), Some("1.0.0.1"));

    let data_only = InstallTree::new(temp.path().join("data-only"))
        .without_executable()
        .write();
    assert_eq!(
        FolderLocator::new().candidate(&data_only.root).locate(),
        vec![]
    );
}

#[test]
fn the_version_of_each_games_executable_is_read_from_the_file() {
    let temp = tempfile::tempdir().unwrap();
    let nv = InstallTree::new(temp.path().join("nv"))
        .executable(Game::NewVegas, [1, 4, 0, 525])
        .write();
    let three = InstallTree::new(temp.path().join("three"))
        .executable(Game::Fallout3, [1, 7, 0, 3])
        .write();
    let found = FolderLocator::new()
        .candidate(&nv.root)
        .candidate(&three.root)
        .locate();
    assert_eq!(found, vec![nv, three]);
    assert_eq!(found[0].version.as_deref(), Some("1.4.0.525"));
    assert_eq!(found[1].game, Game::Fallout3);
}

#[test]
fn the_data_folder_is_found_whatever_its_case() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("game");
    fs::create_dir_all(root.join("DATA")).unwrap();
    fs::write(
        root.join("FalloutNV.exe"),
        nvdata_testkit::PeBuilder::exe().build(),
    )
    .unwrap();
    let found = FolderLocator::new().candidate(&root).locate();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].data_folder, root.join("DATA"));
}

#[test]
fn a_file_named_data_is_not_a_data_folder() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join("Data"), b"a file").unwrap();
    assert_eq!(FolderLocator::new().candidate(temp.path()).locate(), vec![]);
}

#[test]
fn an_untouched_install_verifies_completely() {
    let temp = tempfile::tempdir().unwrap();
    let game = InstallTree::new(temp.path().join("game"))
        .without_executable()
        .root_file("Launcher.bin", b"made up launcher")
        .data_file("Made.esm", b"made up plugin")
        .data_file("sub/Deep.bin", &vec![7; 100_000])
        .write();
    let manifest = Manifest::of_folder(&game.root).unwrap();
    let paths: Vec<&str> = manifest.entries.iter().map(|e| e.path.as_str()).collect();
    assert_eq!(
        paths,
        ["Data/Made.esm", "Data/sub/Deep.bin", "Launcher.bin"]
    );

    let result = verify(&game.root, &manifest).unwrap();
    assert!(result.is_complete());
    assert_eq!(result.matched, 3);
}

#[test]
fn missing_and_changed_files_are_listed_and_extra_files_are_not() {
    let temp = tempfile::tempdir().unwrap();
    let game = InstallTree::new(temp.path().join("game"))
        .without_executable()
        .data_file("Gone.bin", b"will be deleted")
        .data_file("SameSize.bin", b"aaaa")
        .data_file("Grown.bin", b"short")
        .data_file("Kept.bin", b"kept")
        .write();
    let manifest = Manifest::of_folder(&game.root).unwrap();

    fs::remove_file(game.data_folder.join("Gone.bin")).unwrap();
    fs::write(game.data_folder.join("SameSize.bin"), b"aaab").unwrap();
    fs::write(game.data_folder.join("Grown.bin"), b"much longer").unwrap();
    fs::write(game.data_folder.join("Extra.bin"), b"a mod added this").unwrap();

    let result = verify(&game.root, &manifest).unwrap();
    assert!(!result.is_complete());
    assert_eq!(result.missing, ["Data/Gone.bin"]);
    assert_eq!(result.changed, ["Data/Grown.bin", "Data/SameSize.bin"]);
    assert_eq!(result.matched, 1);
}

#[test]
fn a_folder_in_place_of_a_file_counts_as_missing() {
    let temp = tempfile::tempdir().unwrap();
    let game = InstallTree::new(temp.path().join("game"))
        .without_executable()
        .data_file("Thing.bin", b"x")
        .write();
    let manifest = Manifest::of_folder(&game.root).unwrap();
    fs::remove_file(game.data_folder.join("Thing.bin")).unwrap();
    fs::create_dir(game.data_folder.join("Thing.bin")).unwrap();
    assert_eq!(
        verify(&game.root, &manifest).unwrap().missing,
        ["Data/Thing.bin"]
    );
}

#[test]
fn unsafe_paths_and_unknown_algorithms_are_refused_not_passed() {
    let temp = tempfile::tempdir().unwrap();
    let outside = temp.path().join("outside.bin");
    fs::write(&outside, b"outside the root").unwrap();
    let game = InstallTree::new(temp.path().join("game"))
        .without_executable()
        .data_file("Made.esm", b"x")
        .write();
    let entry = |path: &str, digest: &str| ManifestEntry {
        path: path.to_owned(),
        size: 1,
        digest: digest.to_owned(),
    };
    let manifest = Manifest {
        entries: vec![
            entry(
                "../outside.bin",
                "sha256:0000000000000000000000000000000000000000000000000000000000000000",
            ),
            entry("Data/Made.esm", "sha1:00"),
            entry("Data/Made.esm", "no-colon"),
        ],
    };
    let result = verify(&game.root, &manifest).unwrap();
    assert!(!result.is_complete());
    assert_eq!(
        result.refused,
        [
            ("../outside.bin".to_owned(), RefusedReason::UnsafePath),
            ("Data/Made.esm".to_owned(), RefusedReason::UnknownAlgorithm),
            ("Data/Made.esm".to_owned(), RefusedReason::UnknownAlgorithm),
        ]
    );
    assert_eq!(result.matched, 0);
}
