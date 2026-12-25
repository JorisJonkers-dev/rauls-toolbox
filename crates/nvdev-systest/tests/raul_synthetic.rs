// SPDX-License-Identifier: GPL-3.0-only
//! Finding game copies in synthetic store layouts.
//!
//! Joins: `nvdev-synth` (installs with a readable executable version, and a library file of the kind the store keeps),
//! `nvplay-install` and the command line of `raul`. What no lower level could show: that the search reads the version of
//! a generated executable, and finds a copy in a second store library that `libraryfolders.vdf` names.

use std::path::Path;

use nvdata_testkit::TempDir;
use nvdev_synth::write::{Store, write_install, write_store_markers};
use nvdev_synth::{Game, Size, Spec, build};
use nvplay_install::{Game as FoundGame, Places, Platform, StoreKind, discover};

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
        &home.path().join("GOG Games/Fallout New Vegas"),
        Game::NewVegas,
        Store::Gog,
        3,
    );

    let found = discover(&Places::new(Platform::Linux, home.path()));
    let mut stores: Vec<_> = found
        .iter()
        .map(|install| (install.game.executable_name(), install.store))
        .collect();
    stores.sort_unstable_by_key(|(game, store)| (*game, format!("{store:?}")));
    assert_eq!(
        stores,
        [
            ("Fallout3.exe", StoreKind::Steam),
            ("FalloutNV.exe", StoreKind::Gog),
            ("FalloutNV.exe", StoreKind::Steam),
        ]
    );
    let nv = found
        .iter()
        .find(|install| install.game == FoundGame::NewVegas)
        .unwrap();
    assert_eq!(nv.version.as_deref(), Some("1.4.0.525"));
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
