// SPDX-License-Identifier: GPL-3.0-only
//! Finding game copies in synthetic store layouts, and the whole life of an Instance of each game.
//!
//! Joins: `nvdev-synth` (installs with a readable executable version, and a library file of the kind the store keeps),
//! `nvplay-install` and the command line of `raul`. What no lower level could show: that the search reads the version of
//! a generated executable, and finds a copy in a second store library that `libraryfolders.vdf` names; and that the
//! same commands take a New Vegas and a Fallout 3 through set up, install, sort, deploy, play and undo.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use nvbase_jobs::{CancelToken, Failure, Outcome};
use nvdata_testkit::{PeBuilder, TempDir, write_file};
use nvdev_synth::mods::{Kind, archive, needing};
use nvdev_synth::write::{Store, write_install, write_store_markers};
use nvdev_synth::{Game, Size, Spec, build};
use nvmod_testkit::snapshot;
use nvplay_install::{Game as FoundGame, Places, Platform, StoreKind, discover};
use raul_cli::Console;
use raul_jobs::{Env, Held, InstanceLocks, KnownInstance, Program, Programs};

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

/// A game that is not started: it writes one save, as a player does.
#[derive(Debug)]
struct Plays {
    save: PathBuf,
    asked: Mutex<Vec<Program>>,
}

impl Programs for Plays {
    fn run(
        &self,
        program: &Program,
        _: &mut dyn FnMut(&str),
        _: &CancelToken,
    ) -> Outcome<i32, Failure> {
        std::fs::write(&self.save, b"made up").unwrap();
        self.asked.lock().unwrap().push(program.clone());
        Outcome::Completed(0)
    }
}

/// Locks that nobody else asks for: the Instance of a test is its own.
#[derive(Debug)]
struct Alone;

impl InstanceLocks for Alone {
    fn lock(&self, _: &Path, _: &str) -> Result<Box<dyn Held>, Failure> {
        Ok(Box::new(()))
    }
}

/// Runs `raul WORDS` on `instance`, with `programs` for a game that is played. Its standard output; it ends well.
fn raul(instance: &Path, programs: &Arc<Plays>, words: &[&str]) -> String {
    let env = Env {
        instances: vec![KnownInstance {
            name: "main".to_owned(),
            folder: instance.to_path_buf(),
        }],
        current_instance: Some("main".to_owned()),
        locks: Some(Arc::new(Alone)),
        programs: Some(programs.clone()),
        ..Env::default()
    };
    let registry = raul_jobs::registry(&env).expect("the registry of raul is sound");
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let args = ["raul"].iter().chain(words);
    let code = raul_cli::run_to(args, &registry, Console::new(&mut out, &mut err));
    let (out, err) = (
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    );
    assert_eq!(code, 0, "{words:?}: {out}{err}");
    out
}

/// The Instance of `game` from its first command to its last undo. Every step is the same for both games.
fn a_whole_life(game: Game) {
    let home = TempDir::new("raul-life");
    let base = home.path().join("base");
    install(&base, game, Store::Steam, 7);
    // The script extender of the game, as the player puts it there.
    let (loader, library) = match game {
        Game::NewVegas => ("nvse_loader.exe", "nvse_1_4.dll"),
        Game::Fallout3 => ("fose_loader.exe", "fose_1_7.dll"),
    };
    write_file(&base, loader, b"made up");
    write_file(&base, library, &PeBuilder::dll().build());
    let copy = snapshot(&base);
    let instance = home.path().join("instance");
    let saves = instance.join("profiles").join("Default").join("saves");
    let plays = Arc::new(Plays {
        save: saves.join("Save 1.fos"),
        asked: Mutex::default(),
    });
    let read = |words: &[&str]| raul(&instance, &plays, words);
    let ok = |words: &[&str]| read(&[words, &["--yes"]].concat());
    let profile = instance.join("profiles").join("Default");
    let order = || {
        let list = std::fs::read_to_string(profile.join("loadorder.txt")).unwrap();
        let lines = list.lines().filter(|line| !line.starts_with('#'));
        lines.map(str::to_owned).collect::<Vec<_>>()
    };

    // Set up.
    ok(&["instance", "init", "--game", base.to_str().unwrap()]);
    ok(&["profile", "create"]);
    ok(&["profile", "set", "local-saves", "on"]);
    assert_eq!(order(), [game.master_name()]);

    // Install two Mods that need the main file of the game, and one with files.
    let needs = |name| needing(game.master_name(), name);
    for a in [
        needs("SynthPatch"),
        needs("SynthRoads"),
        archive(Kind::Plain, "SynthTrees", 1),
    ] {
        let path = home.path().join(&a.file_name);
        std::fs::write(&path, &a.bytes).unwrap();
        ok(&["mods", "install", path.to_str().unwrap()]);
    }
    let installed = [
        game.master_name(),
        "SynthPatch.esp",
        "SynthRoads.esp",
        "SynthTrees.esp",
    ];
    assert_eq!(order(), installed);

    // Sort: the rules want the patch last.
    let rules = home.path().join("rules.yaml");
    let after = "plugins:\n  - {name: 'SynthPatch.esp', after: [SynthTrees.esp, SynthRoads.esp]}\n";
    std::fs::write(&rules, after).unwrap();
    ok(&["sort", "--masterlist", rules.to_str().unwrap()]);
    let sorted = order();
    assert_eq!(sorted.first().map(String::as_str), Some(game.master_name()));
    assert_eq!(sorted.last().map(String::as_str), Some("SynthPatch.esp"));

    // Deploy, and nothing is wrong with it.
    ok(&["profile", "stage"]);
    let tree = instance.join("staging").join("Default").join("data");
    assert!(tree.join("synthpatch.esp").is_file());
    assert!(tree.join("meshes").join("synth").join("part.nif").is_file());
    let report = read(&["doctor"]);
    assert!(
        report.contains(&format!("executable: {} ", game.exe_name())),
        "{report}"
    );
    let other = match game {
        Game::NewVegas => Game::Fallout3,
        Game::Fallout3 => Game::NewVegas,
    };
    assert!(!report.contains(other.exe_name()), "{report}");

    // Play.
    std::fs::create_dir_all(&saves).unwrap();
    ok(&["play"]);
    {
        // The loader of its extender, itself on Windows and through Proton elsewhere.
        let asked = plays.asked.lock().unwrap();
        let [program] = asked.as_slice() else {
            panic!("{asked:?}");
        };
        let started = program
            .args
            .last()
            .map_or(program.file.as_path(), Path::new);
        let loader = base.join(loader).canonicalize().unwrap();
        assert_eq!(started.canonicalize().unwrap(), loader);
    }
    assert!(read(&["saves", "list"]).contains("Save 1.fos"));

    // Undo: the sort, then the last Mod.
    ok(&["instance", "undo"]);
    ok(&["instance", "undo"]);
    assert_eq!(order(), installed[..3]);
    assert!(!instance.join("mods").join("SynthTrees").exists());
    assert_eq!(snapshot(&base), copy, "the copy of the game is only read");
}

#[test]
fn an_instance_of_each_game_is_set_up_filled_sorted_deployed_played_and_undone_with_the_same_steps()
{
    a_whole_life(Game::NewVegas);
    a_whole_life(Game::Fallout3);
}
