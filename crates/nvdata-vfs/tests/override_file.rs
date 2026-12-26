// SPDX-License-Identifier: GPL-3.0-only

//! An archive with an `.override` file beside it, through the public interface and real folders, as the engine asks.

use std::path::Path;

use nvdata_testkit::archive::FakeArchive;
use nvdata_testkit::modfolder::ModFolder;
use nvdata_testkit::{covers, ids};
use nvdata_vfs::{ArchiveTier, OverrideRank, SourceKind, Vfs, VfsBuilder};

const FILE: &str = "textures/made/up.dds";

/// An archive with [`FILE`], named by its whole path in the folder `root`.
fn packed(root: &Path, name: &str) -> FakeArchive {
    FakeArchive::new(&root.join(name).to_string_lossy()).file("Textures\\Made\\UP.dds")
}

/// The archives of `names` in a folder with the loose `files`: each has [`FILE`] and loads in the order given, the
/// first one from the list of the settings file.
fn mounted(names: &[&str], files: &[&str]) -> (tempfile::TempDir, VfsBuilder) {
    let temp = tempfile::tempdir().unwrap();
    let folder = ModFolder::new(temp.path());
    let folder = files
        .iter()
        .fold(folder, |folder, file| folder.file(file, b""));
    let root = folder.write();
    let mut builder = VfsBuilder::new().loose_folder("Data", &root);
    for (at, name) in names.iter().enumerate() {
        let tier = if at == 0 {
            ArchiveTier::IniList
        } else {
            ArchiveTier::Plugin
        };
        builder = builder.archive(tier, &packed(&root, name));
    }
    (temp, builder)
}

/// The file names of the archives that have [`FILE`], the winner first.
fn strongest_first(vfs: &Vfs) -> Vec<String> {
    let name = |source: &str| source.rsplit(['/', '\\']).next().unwrap().to_owned();
    let providers = vfs.providers(FILE).iter().rev();
    providers.map(|p| name(&p.source)).collect()
}

fn order(names: &[&str], files: &[&str]) -> Vec<String> {
    strongest_first(&mounted(names, files).1.build())
}

#[test]
fn of_two_archives_the_one_with_the_file_wins_in_both_orders() {
    covers(&[ids::formats::archives::OVERRIDE_FILE]);
    for [first, later] in [["One.bsa", "Two.bsa"], ["Two.bsa", "One.bsa"]] {
        let none = mounted(&[first, later], &[]).1.build();
        assert_eq!(strongest_first(&none), [first, later]);
        assert!(!none.wins_by_override_file(FILE));

        let with_file = format!("{}override", later.strip_suffix("bsa").unwrap());
        let turned = mounted(&[first, later], &[&with_file]).1.build();
        assert_eq!(strongest_first(&turned), [later, first]);
        assert!(turned.wins_by_override_file(FILE));
        assert!(turned.wins_by_override_file("TEXTURES\\made\\Up.dds"));

        // The one that wins without the file does not win through it.
        let with_file = format!("{}override", first.strip_suffix("bsa").unwrap());
        let same = mounted(&[first, later], &[&with_file]).1.build();
        assert_eq!(strongest_first(&same), [first, later]);
        assert!(!same.wins_by_override_file(FILE));
    }
}

#[test]
fn among_several_with_the_file_the_order_is_turned_round_and_all_are_above_those_without() {
    covers(&[ids::formats::archives::OVERRIDE_FILE]);
    let names = ["Game.bsa", "A.bsa", "B.bsa", "C.bsa", "D.bsa"];
    let vfs = mounted(&names, &["A.override", "C.override"]).1.build();
    assert_eq!(
        strongest_first(&vfs),
        ["C.bsa", "A.bsa", "Game.bsa", "B.bsa", "D.bsa"]
    );
    let all = [
        "Game.override",
        "A.override",
        "B.override",
        "C.override",
        "D.override",
    ];
    let vfs = mounted(&names, &all).1.build();
    assert_eq!(
        strongest_first(&vfs),
        ["D.bsa", "C.bsa", "B.bsa", "A.bsa", "Game.bsa"]
    );
    assert!(vfs.wins_by_override_file(FILE));
}

#[test]
fn only_its_name_and_place_make_it_an_override_file() {
    let names = ["Game.bsa", "Pack.bsa"];
    for counts in ["Pack.override", "PACK.Override", "pack.OVERRIDE"] {
        assert_eq!(order(&names, &[counts]), ["Pack.bsa", "Game.bsa"]);
    }
    for idle in [
        // of another archive, which is not there
        "Other.override",
        "Pack - Textures.override",
        // named in another way than the documentation shows
        "Pack.bsa.override",
        // a folder with that name, and a file in a folder
        "Pack.override/inside.txt",
        "textures/Pack.override",
    ] {
        assert_eq!(order(&names, &[idle]), ["Game.bsa", "Pack.bsa"], "{idle}");
    }
}

#[test]
fn an_override_file_with_something_in_it_counts_too() {
    let temp = tempfile::tempdir().unwrap();
    let root = ModFolder::new(temp.path())
        .file("Pack.override", b"made up\r\n")
        .write();
    let vfs = VfsBuilder::new()
        .loose_folder("Data", &root)
        .archive(ArchiveTier::IniList, &packed(&root, "Game.bsa"))
        .archive(ArchiveTier::Plugin, &packed(&root, "Pack.bsa"))
        .build();
    assert_eq!(strongest_first(&vfs), ["Pack.bsa", "Game.bsa"]);
}

#[test]
fn a_loose_file_wins_over_every_archive_and_not_through_an_override_file() {
    covers(&[ids::formats::archives::OVERRIDE_FILE]);
    let names = ["Game.bsa", "Pack.bsa"];
    let vfs = mounted(&names, &["Pack.override", FILE]).1.build();
    assert_eq!(vfs.winner(FILE).unwrap().kind, SourceKind::Loose);
    assert!(!vfs.wins_by_override_file(FILE));
    assert_eq!(strongest_first(&vfs), ["Data", "Pack.bsa", "Game.bsa"]);
}

#[test]
fn the_file_counts_from_any_source_because_the_game_sees_one_folder() {
    let archives = || {
        VfsBuilder::new()
            .archive(
                ArchiveTier::Plugin,
                &FakeArchive::new("Game.bsa").file(FILE),
            )
            .archive(
                ArchiveTier::Plugin,
                &FakeArchive::new("Pack.bsa").file(FILE),
            )
    };
    let marker = || ["Pack.override".to_owned()];
    let mut views = vec![
        archives().loose_listing("another mod", marker()).build(),
        archives().overwrite_listing("overwrite", marker()).build(),
    ];
    let temp = tempfile::tempdir().unwrap();
    let written = ModFolder::new(temp.path())
        .file("Pack.override", b"")
        .write();
    views.push(archives().overwrite_folder(&written).build());
    for vfs in views {
        assert_eq!(strongest_first(&vfs), ["Pack.bsa", "Game.bsa"]);
        assert!(vfs.wins_by_override_file(FILE));
        assert!(
            vfs.winner("pack.override").is_some(),
            "it is a file like any other"
        );
    }
}

#[test]
fn the_models_of_the_settings_file_stay_with_its_archives() {
    covers(&[ids::formats::archives::OVERRIDE_FILE]);
    let models = [
        "meshes\\sky\\atmosphere.nif",
        "meshes\\sky\\clouds.nif",
        "meshes\\characters\\camerashake.nif",
        "meshes\\characters\\weaponwobbles\\made up.kf",
    ];
    let archive = |name: &str| {
        let archive = FakeArchive::new(name).file(FILE);
        let archive = models.iter().fold(archive, |a, model| a.file(model));
        archive.file("Meshes\\Sky\\Clouds.nif")
    };
    let vfs = VfsBuilder::new()
        .loose_listing("pack", ["Pack.override".to_owned()])
        .archive(ArchiveTier::IniList, &archive("Game.bsa"))
        .archive(ArchiveTier::Plugin, &archive("Pack.bsa"))
        .build();
    assert_eq!(vfs.winner(FILE).unwrap().source, "Pack.bsa");
    for model in models {
        assert_eq!(vfs.winner(model).unwrap().source, "Game.bsa", "{model}");
        assert_eq!(vfs.providers(model).len(), 2, "{model}");
        assert!(!vfs.wins_by_override_file(model), "{model}");
    }
    assert_eq!(
        vfs.problems().len(),
        2,
        "the second spelling, once an archive"
    );
}

#[test]
fn a_view_that_leaves_the_files_out_has_the_usual_order() {
    let builder = mounted(&["Game.bsa", "Pack.bsa"], &["Pack.override"]).1;
    let vfs = builder.ignore_override_files().build();
    assert_eq!(strongest_first(&vfs), ["Game.bsa", "Pack.bsa"]);
    assert!(!vfs.wins_by_override_file(FILE));
}

#[test]
fn a_rank_or_a_pin_is_above_the_file() {
    let archives = |marker: &str| {
        VfsBuilder::new()
            .loose_listing("mod", [marker.to_owned()])
            .archive(ArchiveTier::Plugin, &FakeArchive::new("One.bsa").file(FILE))
            .archive(ArchiveTier::Plugin, &FakeArchive::new("Two.bsa").file(FILE))
    };
    let rank = |only: &'static str| {
        move |name: &str, _: &_, _: &_| (name == only).then_some(OverrideRank(0))
    };
    for wins in ["One.bsa", "Two.bsa"] {
        let ranked = archives("Two.override").override_ranks(rank(wins)).build();
        assert_eq!(ranked.winner(FILE).unwrap().source, wins);
        assert!(!ranked.wins_by_override_file(FILE));
        let pinned = archives("Two.override").pin_on_top([wins.to_owned()]);
        let pinned = pinned.build();
        assert_eq!(pinned.winner(FILE).unwrap().source, wins);
        assert!(!pinned.wins_by_override_file(FILE));
    }
    // A rank on something else leaves the file what it is.
    let ranked = archives("Two.override").override_ranks(rank("nobody"));
    let ranked = ranked.build();
    assert_eq!(ranked.winner(FILE).unwrap().source, "Two.bsa");
    assert!(ranked.wins_by_override_file(FILE));
}

#[test]
fn in_a_list_of_500_archives_every_path_has_the_right_winner() {
    // Each archive has a file of its own and the shared one; every seventh has an override file.
    let marked: Vec<usize> = (0..500).filter(|at| at % 7 == 3).collect();
    let files = marked.iter().map(|at| format!("Pack {at}.override"));
    let mut builder = VfsBuilder::new().loose_listing("packs", files);
    for at in 0..500 {
        let own = format!("textures\\made\\{at}.dds");
        let archive = FakeArchive::new(&format!("Pack {at}.bsa"))
            .file(FILE)
            .file(&own);
        builder = builder.archive(ArchiveTier::Plugin, &archive);
    }
    let vfs = builder.build();
    let last = marked.last().unwrap();
    assert_eq!(vfs.winner(FILE).unwrap().source, format!("Pack {last}.bsa"));
    assert!(vfs.wins_by_override_file(FILE));
    assert_eq!(vfs.providers(FILE).len(), 500);
    for at in 0..500 {
        let own = format!("textures/made/{at}.dds");
        assert_eq!(vfs.winner(&own).unwrap().source, format!("Pack {at}.bsa"));
        assert!(!vfs.wins_by_override_file(&own));
    }
}
