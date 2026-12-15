// SPDX-License-Identifier: GPL-3.0-only
//! `raul`: finding game copies in synthetic store layouts, and `raul setup` on a synthetic New Vegas install.
//!
//! Joins: `nvdev-synth` (installs with a readable executable version, store markers, a library file of the kind
//! the store keeps, mod archives), `raul-core` (detection) and `raul-cli-legacy` (`raul setup`, in the process).
//! What no lower level could show: that detection reads the version resource of a generated executable and judges
//! it supported, finds a copy in a second store library named by `libraryfolders.vdf`, tells the storefronts apart
//! from marker files, and that a whole setup (init, profile, mod installs, staging, load order, check) runs on a
//! generated base copy and leaves that copy as it was.

use std::path::Path;

use nvdata_testkit::TempDir;
use nvdev_synth::mods::{Kind, archive};
use nvdev_synth::write::{Store, write_install, write_store_markers};
use nvdev_synth::{Game, Size, Spec, build};
use raul_core::detect::{Game as FoundGame, Platform, SearchRoots, detect};

fn install(dir: &Path, game: Game, store: Store, seed: u64) {
    let world = build(Spec::new(game, Size::Tiny, seed));
    write_install(&world, dir).unwrap();
    write_store_markers(dir, store).unwrap();
}

#[test]
fn a_steam_layout_with_a_second_library_and_a_gog_folder_are_all_found_with_their_stores() {
    let home = TempDir::new("raul-home");
    let steam = home.path().join(".local/share/Steam");
    let second = home.path().join("disk2/SteamLibrary");
    install(
        &steam.join("steamapps/common/Fallout New Vegas"),
        Game::NewVegas,
        Store::Steam,
        1,
    );
    install(
        &second.join("steamapps/common/Fallout 3 goty"),
        Game::Fallout3,
        Store::Steam,
        2,
    );
    std::fs::write(
        steam.join("steamapps/libraryfolders.vdf"),
        format!(
            "\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n\t\"1\"\n\t{{\n\t\t\"path\"\t\t\"{}\"\n\t}}\n}}\n",
            steam.display(),
            second.display()
        ),
    )
    .unwrap();
    // an appmanifest, as the store keeps next to the library
    std::fs::write(
        second.join("steamapps/appmanifest_22300.acf"),
        "\"AppState\"\n{\n\t\"appid\"\t\t\"22300\"\n\t\"installdir\"\t\t\"Fallout 3 goty\"\n}\n",
    )
    .unwrap();
    install(
        &home.path().join("Games/Fallout New Vegas"),
        Game::NewVegas,
        Store::Gog,
        3,
    );

    let found = detect(&SearchRoots::new(Platform::Linux, home.path()));
    let summary: Vec<(FoundGame, &str)> = found
        .iter()
        .map(|c| (c.game, c.storefront.as_str()))
        .collect();
    assert_eq!(found.len(), 3, "{summary:?}");
    assert!(
        summary.contains(&(FoundGame::NewVegas, "Steam")),
        "{summary:?}"
    );
    assert!(
        summary.contains(&(FoundGame::Fallout3, "Steam")),
        "{summary:?}"
    );
    assert!(
        summary.contains(&(FoundGame::NewVegas, "GOG")),
        "{summary:?}"
    );
    let nv = found
        .iter()
        .find(|c| c.game == FoundGame::NewVegas)
        .unwrap();
    assert_eq!(nv.version.as_deref(), Some("1.4.0.525"));
    assert_eq!(nv.supported_version, Some(true));
}

#[test]
fn a_new_vegas_executable_of_another_version_is_found_and_judged_unsupported() {
    let home = TempDir::new("raul-home");
    let dir = home.path().join("Games/Fallout New Vegas");
    install(&dir, Game::NewVegas, Store::Gog, 1);
    let exe = dir.join("FalloutNV.exe");
    let other = nvdata_testkit::PeBuilder::exe()
        .versions([1, 2, 0, 352], [1, 2, 0, 352])
        .build();
    std::fs::write(&exe, other).unwrap();
    let found = detect(&SearchRoots::new(Platform::Linux, home.path()));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].version.as_deref(), Some("1.2.0.352"));
    assert_eq!(found[0].supported_version, Some(false));
}

#[test]
fn raul_setup_installs_mods_on_a_synthetic_base_and_leaves_the_base_alone() {
    let dir = TempDir::new("raul-setup");
    let base = dir.path().join("base");
    install(&base, Game::NewVegas, Store::Steam, 5);
    let before = nvmod_testkit::snapshot(&base);
    let work = dir.path().join("work");
    std::fs::create_dir_all(&work).unwrap();
    let mut args: Vec<String> = ["setup", "--base", base.to_str().unwrap()]
        .map(String::from)
        .to_vec();
    let instance = dir.path().join("instance");
    let masterlist = work.join("masterlist.yaml");
    std::fs::write(
        &masterlist,
        "globals:\n  - {type: say, content: 'synthetic'}\n",
    )
    .unwrap();
    args.extend(
        [
            "--instance",
            instance.to_str().unwrap(),
            "--masterlist",
            masterlist.to_str().unwrap(),
        ]
        .map(String::from),
    );
    for name in ["SynthOne", "SynthTwo"] {
        let a = archive(Kind::Plain, name, 1);
        let path = work.join(&a.file_name);
        std::fs::write(&path, &a.bytes).unwrap();
        args.extend(["--mod".to_owned(), path.display().to_string()]);
    }
    args.extend(["--sort"].map(String::from));
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = raul_cli_legacy::run(&args, &mut out, &mut err);
    let (out, err) = (String::from_utf8_lossy(&out), String::from_utf8_lossy(&err));
    eprintln!("setup exit {code}\n{out}\n{err}");
    assert_eq!(code, 0, "{err}");
    assert!(instance.join("mods/SynthOne").is_dir() && instance.join("mods/SynthTwo").is_dir());
    assert_eq!(
        nvmod_testkit::snapshot(&base),
        before,
        "the base copy is only read"
    );
}

#[test]
fn raul_game_find_accepts_a_generated_copy_of_either_game_and_refuses_an_empty_folder() {
    let home = TempDir::new("raul-find");
    let nv = home.path().join("nv");
    let fo3 = home.path().join("fo3");
    let empty = home.path().join("empty");
    install(&nv, Game::NewVegas, Store::Steam, 1);
    install(&fo3, Game::Fallout3, Store::Gog, 2);
    std::fs::create_dir_all(&empty).unwrap();
    let find =
        |folder: &Path| raul_cli::run(["raul", "game", "find", "--path", folder.to_str().unwrap()]);
    assert_eq!(find(&nv), 0);
    assert_eq!(find(&fo3), 0);
    assert_eq!(find(&empty), 1);
}
