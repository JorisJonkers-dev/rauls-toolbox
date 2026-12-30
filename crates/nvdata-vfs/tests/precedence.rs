// SPDX-License-Identifier: GPL-3.0-only

//! The contract of the precedence core, through the public interface only.
//!
//! Each test names the requirement of docs/PLAN.md, section 8.6, that it holds. A seed that
//! later replaces the internals of this crate must keep every test here green.

use std::fs;

use nvdata_testkit::archive::FakeArchive;
use nvdata_testkit::modfolder::ModFolder;
use nvdata_vfs::{ArchiveTier, PathRefused, Problem, SourceKind, Vfs, VfsBuilder, WriteRefused};

fn sources(vfs: &Vfs, path: &str) -> Vec<String> {
    vfs.providers(path)
        .iter()
        .map(|provider| provider.source.clone())
        .collect()
}

fn winner(vfs: &Vfs, path: &str) -> String {
    vfs.winner(path)
        .expect("the path has a provider")
        .source
        .clone()
}

// Requirement 1: loose files by mod priority.

#[test]
fn among_loose_folders_the_one_added_last_wins() {
    let temp = tempfile::tempdir().unwrap();
    let game = ModFolder::new(temp.path().join("game"))
        .file("meshes/thing.nif", b"game")
        .file("meshes/only-game.nif", b"game")
        .write();
    let low = ModFolder::new(temp.path().join("low"))
        .file("meshes/thing.nif", b"low")
        .write();
    let high = ModFolder::new(temp.path().join("high"))
        .file("meshes/thing.nif", b"high")
        .write();
    let vfs = VfsBuilder::new()
        .loose_folder("game", &game)
        .loose_folder("low", &low)
        .loose_folder("high", &high)
        .build();

    assert_eq!(sources(&vfs, "meshes/thing.nif"), ["game", "low", "high"]);
    assert_eq!(winner(&vfs, "meshes/thing.nif"), "high");
    assert_eq!(winner(&vfs, "meshes/only-game.nif"), "game");
    assert_eq!(
        vfs.winner("meshes/thing.nif").unwrap().disk_path,
        Some(high.join("meshes").join("thing.nif"))
    );
    assert_eq!(vfs.len(), 2);
    assert_eq!(vfs.problems(), []);
}

#[test]
fn what_lies_below_a_folder_is_there_with_all_its_copies() {
    let temp = tempfile::tempdir().unwrap();
    let game = ModFolder::new(temp.path().join("game"))
        .file("Uio/Public/B.txt", b"game")
        .file("uio/public.txt", b"beside it")
        .file("uio/publicly/c.txt", b"beside it")
        .write();
    let other = ModFolder::new(temp.path().join("other"))
        .file("uio/public/b.txt", b"other")
        .file("uio/public/a/deeper.txt", b"other")
        .write();
    let vfs = VfsBuilder::new()
        .loose_folder("game", &game)
        .loose_folder("other", &other)
        .build();
    let below = |folder| -> Vec<(&str, usize)> {
        let all = vfs.below(folder);
        all.map(|(path, copies)| (path.as_str(), copies.len()))
            .collect()
    };
    assert_eq!(
        below("uio/public/"),
        [("uio/public/a/deeper.txt", 1), ("uio/public/b.txt", 2)]
    );
    assert_eq!(below("uio/").len(), 4);
    assert!(below("a/").is_empty() && below("z/").is_empty());
}

// Requirement 1: the archive loaded first wins, inside a tier and between tiers.

#[test]
fn the_archive_loaded_first_wins_whatever_order_the_tiers_are_added_in() {
    let file = "sound/made-up.wav";
    let vfs = VfsBuilder::new()
        .archive(
            ArchiveTier::Plugin,
            &FakeArchive::new("first plugin").file(file),
        )
        .archive(ArchiveTier::Patch, &FakeArchive::new("patch").file(file))
        .archive(
            ArchiveTier::IniList,
            &FakeArchive::new("ini one").file(file),
        )
        .archive(
            ArchiveTier::Plugin,
            &FakeArchive::new("second plugin").file(file),
        )
        .archive(
            ArchiveTier::IniList,
            &FakeArchive::new("ini two").file(file),
        )
        .build();
    assert_eq!(
        sources(&vfs, file),
        [
            "second plugin",
            "first plugin",
            "patch",
            "ini two",
            "ini one"
        ]
    );
    assert_eq!(winner(&vfs, file), "ini one");
    assert_eq!(
        vfs.winner(file).unwrap().kind,
        SourceKind::Archive(ArchiveTier::IniList)
    );
    assert_eq!(vfs.winner(file).unwrap().disk_path, None);
}

// Requirement 1: any loose file beats any archive.

#[test]
fn the_lowest_loose_file_beats_the_highest_archive() {
    let temp = tempfile::tempdir().unwrap();
    let game = ModFolder::new(temp.path().join("game"))
        .file("textures/thing.dds", b"loose")
        .write();
    let vfs = VfsBuilder::new()
        .loose_folder("game", &game)
        .archive(
            ArchiveTier::Plugin,
            &FakeArchive::new("plugin archive")
                .file("textures\\thing.dds")
                .file("textures\\archive-only.dds"),
        )
        .build();
    assert_eq!(
        sources(&vfs, "textures/thing.dds"),
        ["plugin archive", "game"]
    );
    assert_eq!(winner(&vfs, "textures/thing.dds"), "game");
    assert_eq!(winner(&vfs, "textures/archive-only.dds"), "plugin archive");
}

// Requirement 2: one folding rule.

#[test]
fn a_path_is_found_under_every_spelling() {
    let vfs = VfsBuilder::new()
        .loose_listing("mod", ["Textures/Made/Up.DDS".to_owned()])
        .archive(
            ArchiveTier::IniList,
            &FakeArchive::new("archive").file("textures\\made\\up.dds"),
        )
        .build();
    for spelling in [
        "textures/made/up.dds",
        "TEXTURES\\MADE\\UP.DDS",
        "./textures//made/up.dds",
    ] {
        assert_eq!(sources(&vfs, spelling), ["archive", "mod"], "{spelling}");
    }
    assert_eq!(
        vfs.winner("textures/made/up.dds").unwrap().spelling,
        "Textures/Made/Up.DDS"
    );
    assert_eq!(vfs.len(), 1);
}

// Requirement 2: case collisions inside one mod are reported.

#[test]
fn two_files_of_one_mod_that_differ_only_in_case_are_reported() {
    let vfs = VfsBuilder::new()
        .loose_listing(
            "mod",
            ["meshes/thing.nif".to_owned(), "Meshes/Thing.NIF".to_owned()],
        )
        .build();
    assert_eq!(
        vfs.problems(),
        [Problem::CaseCollision {
            source: "mod".to_owned(),
            kept: "Meshes/Thing.NIF".to_owned(),
            ignored: "meshes/thing.nif".to_owned(),
        }]
    );
    assert_eq!(vfs.providers("meshes/thing.nif").len(), 1);
}

#[test]
fn the_same_file_in_two_mods_is_a_conflict_not_a_collision() {
    let vfs = VfsBuilder::new()
        .loose_listing(
            "a",
            ["meshes/thing.nif".to_owned(), "a-only.txt".to_owned()],
        )
        .loose_listing("b", ["Meshes/Thing.NIF".to_owned()])
        .build();
    assert_eq!(vfs.problems(), []);
    let conflicts: Vec<(&str, usize)> = vfs
        .conflicts()
        .map(|(path, providers)| (path.as_str(), providers.len()))
        .collect();
    assert_eq!(conflicts, [("meshes/thing.nif", 2)]);
    let winners: Vec<(&str, &str)> = vfs
        .winners()
        .map(|(path, provider)| (path.as_str(), provider.source.as_str()))
        .collect();
    assert_eq!(winners, [("a-only.txt", "a"), ("meshes/thing.nif", "b")]);
}

// Requirement 3: untrusted input.

#[test]
fn paths_that_could_leave_their_source_are_refused_and_reported() {
    let vfs = VfsBuilder::new()
        .archive(
            ArchiveTier::Plugin,
            &FakeArchive::new("hostile")
                .file("..\\..\\outside.txt")
                .file("C:\\outside.txt")
                .file("/outside.txt")
                .file("fine.txt"),
        )
        .build();
    assert_eq!(vfs.len(), 1);
    assert_eq!(winner(&vfs, "fine.txt"), "hostile");
    let reasons: Vec<PathRefused> = vfs
        .problems()
        .iter()
        .map(|problem| match problem {
            Problem::Refused { reason, .. } => *reason,
            other => panic!("unexpected problem: {other:?}"),
        })
        .collect();
    assert_eq!(
        reasons,
        [
            PathRefused::ParentPart,
            PathRefused::Absolute,
            PathRefused::Absolute
        ]
    );
    assert_eq!(vfs.providers("../../outside.txt"), []);
    assert!(vfs.winner("/outside.txt").is_none());
}

#[cfg(unix)]
#[test]
fn a_symlink_that_leaves_the_mod_folder_is_not_mounted() {
    use std::os::unix::fs::symlink;

    let temp = tempfile::tempdir().unwrap();
    let secret = temp.path().join("secret.txt");
    fs::write(&secret, b"outside the mod").unwrap();
    let outside_folder = temp.path().join("outside");
    fs::create_dir(&outside_folder).unwrap();
    fs::write(outside_folder.join("deep.txt"), b"outside the mod").unwrap();
    let root = ModFolder::new(temp.path().join("mod"))
        .file("real.txt", b"inside")
        .file("sub/inner.txt", b"inside")
        .write();
    symlink(&secret, root.join("leak.txt")).unwrap();
    symlink(&outside_folder, root.join("leakdir")).unwrap();
    symlink(root.join("real.txt"), root.join("alias.txt")).unwrap();
    symlink(root.join("sub"), root.join("subalias")).unwrap();
    symlink(root.join("nowhere"), root.join("dangling.txt")).unwrap();

    let vfs = VfsBuilder::new().loose_folder("mod", &root).build();

    let mounted: Vec<&str> = vfs.winners().map(|(path, _)| path.as_str()).collect();
    assert_eq!(mounted, ["alias.txt", "real.txt", "sub/inner.txt"]);
    let mut problems = vfs.problems().to_vec();
    problems.sort_by_key(|problem| format!("{problem:?}"));
    let escape = |path: &str| Problem::SymlinkEscape {
        source: "mod".to_owned(),
        path: path.to_owned(),
    };
    assert_eq!(
        problems,
        [
            escape("dangling.txt"),
            escape("leak.txt"),
            escape("leakdir"),
            Problem::SymlinkFolderSkipped {
                source: "mod".to_owned(),
                path: "subalias".to_owned()
            },
        ]
    );
}

// Requirement 4: run-time writes go to the overwrite folder.

#[test]
fn a_write_lands_in_the_overwrite_folder_and_is_read_above_every_mod() {
    let temp = tempfile::tempdir().unwrap();
    let game = ModFolder::new(temp.path().join("game"))
        .file("config/made-up.ini", b"game")
        .write();
    let modded = ModFolder::new(temp.path().join("mod"))
        .file("config/made-up.ini", b"mod")
        .write();
    let overwrite = temp.path().join("overwrite");
    let build = || {
        VfsBuilder::new()
            .loose_folder("game", &game)
            .loose_folder("mod", &modded)
            .overwrite_folder(&overwrite)
            .build()
    };

    let vfs = build();
    assert_eq!(winner(&vfs, "config/made-up.ini"), "mod");
    let target = vfs.write_target("Config\\Made-Up.ini").unwrap();
    assert_eq!(target, overwrite.join("Config").join("Made-Up.ini"));
    assert!(target.starts_with(&overwrite));

    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, b"written at run time").unwrap();
    let vfs = build();
    assert_eq!(
        sources(&vfs, "config/made-up.ini"),
        ["game", "mod", "overwrite"]
    );
    assert_eq!(
        vfs.winner("config/made-up.ini").unwrap().kind,
        SourceKind::Overwrite
    );
    assert_eq!(
        fs::read(game.join("config").join("made-up.ini")).unwrap(),
        b"game"
    );
    assert_eq!(
        fs::read(modded.join("config").join("made-up.ini")).unwrap(),
        b"mod"
    );
}

#[test]
fn a_write_never_leaves_the_overwrite_folder() {
    let temp = tempfile::tempdir().unwrap();
    let vfs = VfsBuilder::new().overwrite_folder(temp.path()).build();
    assert_eq!(
        vfs.write_target("../escape.ini"),
        Err(WriteRefused::Path(PathRefused::ParentPart))
    );
    assert_eq!(
        vfs.write_target("/etc/escape.ini"),
        Err(WriteRefused::Path(PathRefused::Absolute))
    );
    assert_eq!(
        VfsBuilder::new().build().write_target("a.ini"),
        Err(WriteRefused::NoOverwriteFolder)
    );
}

// Requirement 7: native plugins in mod folders are ignored and reported.

#[test]
fn a_native_plugin_in_a_mod_folder_is_not_mounted_and_is_reported() {
    let temp = tempfile::tempdir().unwrap();
    let root = ModFolder::new(temp.path().join("mod"))
        .file("plugins/made-up.DLL", b"not code")
        .file("plugins/made-up.ini", b"settings")
        .write();
    let vfs = VfsBuilder::new().loose_folder("mod", &root).build();
    assert!(vfs.winner("plugins/made-up.dll").is_none());
    assert_eq!(winner(&vfs, "plugins/made-up.ini"), "mod");
    assert_eq!(
        vfs.problems(),
        [Problem::NativePluginIgnored {
            source: "mod".to_owned(),
            path: "plugins/made-up.DLL".to_owned(),
        }]
    );
}

// Robustness.

#[test]
fn a_mod_folder_that_does_not_exist_is_a_problem_not_a_failure() {
    let temp = tempfile::tempdir().unwrap();
    let vfs = VfsBuilder::new()
        .loose_folder("gone", &temp.path().join("gone"))
        .loose_listing("present", ["a.txt".to_owned()])
        .build();
    assert_eq!(winner(&vfs, "a.txt"), "present");
    assert!(matches!(
        vfs.problems(),
        [Problem::Unreadable { source, path, .. }] if source == "gone" && path.is_empty()
    ));
}

#[test]
fn an_empty_view_answers_every_question() {
    let vfs = VfsBuilder::new().build();
    assert!(vfs.is_empty());
    assert_eq!(vfs.len(), 0);
    assert!(vfs.winner("a.txt").is_none());
    assert_eq!(vfs.conflicts().count(), 0);
}
