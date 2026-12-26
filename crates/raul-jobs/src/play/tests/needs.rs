// SPDX-License-Identifier: GPL-3.0-only

//! What a Profile needs before the game starts, and how a game is ended from another terminal, on a made-up Instance.

#[cfg(test)]
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use nvbase_jobs::{CancelToken, Failure, Outcome};
use nvplay_contract::game::Game;
use raul_core::instance_lock::stop::Holding;
use raul_drivers::addons::{Addon, known, plugin::synthetic_plugin};
use raul_job::Verdict;
use serde_json::json;

use super::with_programs;
use crate::engine::tests::{MadeUp, with_nvengine};
use crate::instance::tests::World;
use crate::seams::{Held, InstanceLocks, Program, Programs};

const PLAY: &[&str] = &["play"];

/// A made-up Instance whose game does nothing and ends.
fn world() -> World {
    let world = World::new();
    world.ok(
        &["profile", "set"],
        json!({"switch": "local-saves", "value": "on"}),
    );
    with_programs(world, Outcome::Completed(0), None).0
}

/// Gives the Mod `Alpha` the plugin `name` and turns it on.
fn plugin(world: &World, name: &str, bytes: &[u8]) {
    world.write(&format!("mods/Alpha/{name}"), bytes);
    world.ok(&["plugins", "enable"], json!({"plugins": [name]}));
}

/// The lines of the plan to play that have `words`.
fn planned(world: &World, words: &str) -> Vec<String> {
    let lines = world.plan(PLAY, json!({})).changes;
    lines
        .into_iter()
        .filter(|line| line.contains(words))
        .collect()
}

#[cfg(not(windows))]
#[test]
fn a_profile_with_ttw_gets_its_settings_and_the_players_own_stay() {
    /// A made-up `Fallout.ini` with the values that the game starts with, and one line of the player's.
    const INI: &str = "[General]\r\nSCharGenQuest=00102037\r\nuGridsToLoad=7\r\n[BackgroundLoad]\r\nbBackgroundLoadLipFiles=0\r\n";

    let world = world();
    let own = "profiles/Default/fallout.ini";
    world.write(own, INI.as_bytes());
    world.ok(
        &["profile", "set"],
        json!({"switch": "local-settings", "value": "on"}),
    );
    let (ttw, master) = ("Tale of Two Wastelands", "TaleOfTwoWastelands.esm");
    assert_eq!(
        planned(&world, ttw),
        <[&str; 0]>::default(),
        "a plain Profile"
    );
    plugin(&world, master, b"made up");
    let lines = planned(&world, ttw);
    assert!(
        lines.len() == 1 && lines[0].contains("are not set: there is no Fallout.ini yet"),
        "without a prefix nothing is placed: {lines:?}"
    );

    std::fs::create_dir_all(
        world
            .folder()
            .join("compatdata/pfx/drive_c/users/steamuser"),
    )
    .unwrap();
    let lines = planned(&world, ttw);
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert_eq!(
        lines[0],
        "for Tale of Two Wastelands: Fallout.ini [General] SCharGenQuest: 00102037 -> 001FFFF8"
    );
    let done = world.ok(PLAY, json!({}));
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert_eq!(done.value["changed"], json!(lines));
    let text = world.text(own);
    assert!(
        text.contains("SCharGenQuest=001FFFF8\nuGridsToLoad=7\n")
            && text.contains("bBackgroundLoadLipFiles=1"),
        "they are in the Profile after the game: {text}"
    );
    assert_eq!(planned(&world, ttw).len(), 0, "they are right now");

    // The player takes one back, and Raul leaves it.
    world.write(own, text.replace("LipFiles=1", "LipFiles=0").as_bytes());
    let lines = planned(&world, ttw);
    assert!(
        lines.len() == 1 && lines[0].contains("LipFiles stays 0, which is your own value"),
        "{lines:?}"
    );
    world.ok(PLAY, json!({}));
    assert!(world.text(own).contains("bBackgroundLoadLipFiles=0"));

    // Without Tale of Two Wastelands what Raul set goes back.
    world.ok(&["mods", "disable"], json!({"mods": ["Alpha"]}));
    assert_eq!(planned(&world, "without Tale of Two Wastelands: ").len(), 2);
    world.ok(PLAY, json!({}));
    assert!(
        world
            .text(own)
            .contains("SCharGenQuest=00102037\nuGridsToLoad=7\n")
    );
}

#[test]
fn an_engine_is_told_which_game_it_plays() {
    let (world, engine) = with_nvengine(world(), MadeUp::new("nvengine"));
    let played = || {
        world.ok(PLAY, json!({"engine": "nvengine"}));
        let (_, launch) = engine.asked.lock().unwrap().pop().unwrap();
        assert_eq!(launch.problems(), []);
        launch.games
    };
    assert_eq!(played(), [Game::NewVegas]);
    plugin(&world, "TaleOfTwoWastelands.esm", b"made up");
    assert_eq!(played(), [Game::NewVegas, Game::Fallout3]);
    world.ok(&["mods", "disable"], json!({"mods": ["Alpha"]}));
    assert_eq!(played(), [Game::NewVegas], "its Mod is off");

    let program = |game: Game| world.game().join(game.executable_name());
    std::fs::rename(program(Game::NewVegas), program(Game::Fallout3)).unwrap();
    assert_eq!(played(), [Game::Fallout3]);

    let refused = || {
        let Outcome::Failed(failure) = world.run(PLAY, json!({"engine": "nvengine"})) else {
            panic!("the game was played")
        };
        assert_eq!(
            engine.asked.lock().unwrap().len(),
            0,
            "the engine is not asked"
        );
        failure.summary
    };
    // Both in one runs with the program of New Vegas, so the other one is the wrong copy.
    world.ok(&["mods", "enable"], json!({"mods": ["Alpha"]}));
    let why = "TaleOfTwoWastelands.esm is active and needs FalloutNV.exe, but the copy of the game has only Fallout3.exe";
    assert!(refused().contains(why), "{}", refused());

    // Without a program nobody guesses.
    std::fs::remove_file(program(Game::Fallout3)).unwrap();
    let why = "the copy of the game has no FalloutNV.exe and no Fallout3.exe, so Raul cannot tell which game it is";
    assert!(refused().contains(why), "{}", refused());
}

#[test]
fn nv_rs_is_refused_for_fallout_3_with_the_same_reason_as_when_it_is_chosen() {
    let mut world = World::of(Game::Fallout3);
    world.env.data = Some(world.root().join("data"));
    let nv_rs = || json!({"engine": "nv-rs"});
    assert_eq!(
        world.refused(PLAY, nv_rs()),
        world.refused(&["engine", "use"], nv_rs())
    );
}

/// Makes `addon` one that the Profile needs.
fn needs(world: &World, addon: &Addon) {
    let model = addon.records[0].model.as_str();
    let bytes = synthetic_plugin(
        &["FalloutNV.esm"],
        &[("ACTI", 0x0100_0801, "MadeUp", model)],
    );
    plugin(world, &addon.trigger_plugin, &bytes);
}

#[test]
fn an_add_on_is_brought_up_to_date_before_the_game_starts() {
    let (world, addon) = (world(), known().remove(0));
    needs(&world, &addon);
    let line = format!(
        "bring `{}` up to date with `{}` in the Profile `Default`",
        addon.name, addon.trigger_plugin
    );
    assert_eq!(world.plan(PLAY, json!({})).changes[0], line);
    let done = world.ok(PLAY, json!({}));
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert!(
        !done.value["changed"].as_array().unwrap().is_empty(),
        "{}",
        done.text
    );
    assert!(done.text.contains("\nbefore the start: "), "{}", done.text);
    assert!(
        world
            .folder()
            .join("mods")
            .join(&addon.name)
            .join(&addon.plugin)
            .is_file()
    );
    // The game got it: the tree, whose names have small letters, was built after it.
    let staged = nvmod_testkit::snapshot(&world.folder());
    let there =
        |file: &String| !file.starts_with("mods") && file.ends_with(&addon.plugin.to_lowercase());
    assert!(staged.keys().any(there), "{:?}", staged.keys());
    assert_eq!(planned(&world, "up to date with").len(), 0);
}

#[test]
fn an_add_on_that_fails_never_stops_the_start() {
    let addon = known().remove(0);
    let (world, programs) = with_programs(world(), Outcome::Completed(0), None);
    plugin(&world, &addon.trigger_plugin, b"made up");
    world.write(&format!("mods/{}/own.txt", addon.name), b"the player's");
    let done = world.ok(PLAY, json!({}));
    assert_eq!(done.value["ended"], "quit");
    assert_eq!(programs.asked.lock().unwrap().len(), 1);
    assert_eq!(done.verdict, Verdict::Problem);
    let warning = format!("\nwarning: the add-on `{}` failed: ", addon.name);
    assert!(done.text.contains(&warning), "{}", done.text);
}

/// Locks of which some are held by the games of other processes, and a request that this process stops.
#[derive(Debug, Default)]
struct Games {
    running: Mutex<Vec<(PathBuf, Holding)>>,
    asked: Mutex<Vec<Holding>>,
    /// Whether a game ends when it is asked.
    obeys: bool,
    /// Whether somebody asked this process.
    me: AtomicBool,
}

impl InstanceLocks for Games {
    fn lock(&self, _: &Path, _: &str) -> Result<Box<dyn Held>, Failure> {
        Ok(Box::new(()))
    }

    fn holding(&self, folder: &Path) -> Result<Option<Holding>, Failure> {
        if folder.ends_with("doubt") {
            return Err(Failure::failed("made-up doubt"));
        }
        let running = self.running.lock().unwrap();
        let found = running.iter().find(|(at, _)| at == folder);
        Ok(found.map(|(_, holding)| holding.clone()))
    }

    fn ask_to_stop(&self, folder: &Path, holding: &Holding) -> Result<(), Failure> {
        self.asked.lock().unwrap().push(holding.clone());
        if self.obeys {
            self.running.lock().unwrap().retain(|(at, _)| at != folder);
        }
        Ok(())
    }

    fn stop_asked(&self, _: &Path) -> bool {
        self.me.load(Ordering::SeqCst)
    }
}

fn holding(pid: u32, mark: &str, command: &str) -> Holding {
    Holding {
        pid,
        mark: mark.to_owned(),
        command: command.to_owned(),
        since: 100,
    }
}

/// A machine whose Instances `main` and `second` are held by `main` and `second`.
fn with_games(main: Option<Holding>, second: Option<Holding>) -> (World, Arc<Games>) {
    let mut world = World::empty();
    let folder = |name: &str| world.root().join("instances").join(name);
    let running = [("main", main), ("second", second)]
        .into_iter()
        .filter_map(|(name, holding)| Some((folder(name), holding?)));
    let games = Arc::new(Games {
        running: Mutex::new(running.collect()),
        obeys: true,
        ..Games::default()
    });
    world.env.locks = Some(games.clone());
    (world, games)
}

#[test]
fn stop_ends_every_game_or_the_named_one_and_nothing_else() {
    let games = || with_games(Some(holding(7, "a", "play")), Some(holding(8, "b", "play")));
    let (world, asked) = games();
    let plan = world.plan(PLAY, json!({"stop": true}));
    assert_eq!(
        plan.changes,
        [
            "end the game of the Instance `main`, as Ctrl+C does in its terminal (process 7)",
            "end the game of the Instance `second`, as Ctrl+C does in its terminal (process 8)"
        ]
    );
    assert_eq!(asked.asked.lock().unwrap().len(), 0, "a plan asks nobody");
    let done = world.ok(PLAY, json!({"stop": true}));
    assert_eq!(done.verdict, Verdict::Clean);
    assert_eq!(
        done.value["stopped"][1],
        json!({"instance": "second", "ended": true})
    );
    assert_eq!(asked.asked.lock().unwrap().len(), 2);

    let (world, asked) = games();
    let done = world.ok(PLAY, json!({"stop": true, "instance": "second"}));
    assert_eq!(done.text, "the game of the Instance `second` has ended");
    assert_eq!(
        asked
            .asked
            .lock()
            .unwrap()
            .iter()
            .map(|h| h.pid)
            .collect::<Vec<_>>(),
        [8]
    );
    assert_eq!(asked.running.lock().unwrap().len(), 1);

    // A sort holds an Instance as well, and it is no game.
    let (world, asked) = with_games(Some(holding(7, "a", "sort")), None);
    let plan = world.plan(PLAY, json!({"stop": true}));
    assert!(
        plan.changes.is_empty(),
        "nobody is asked to agree to nothing"
    );
    let done = world.ok(PLAY, json!({"stop": true}));
    assert_eq!(done.text, "no game that Raul started runs");
    assert_eq!(asked.asked.lock().unwrap().len(), 0);
}

#[test]
fn stop_leaves_a_game_alone_that_was_started_after_the_plan() {
    let (world, games) = with_games(Some(holding(7, "a", "play")), None);
    let plan = world.plan(PLAY, json!({"stop": true}));
    // The same number, and another start.
    games.running.lock().unwrap()[0].1 = holding(7, "later", "play");
    let Outcome::Completed(done) = world.apply(PLAY, plan) else {
        panic!("not applied");
    };
    assert_eq!(
        done.value["stopped"][0]["ended"], true,
        "the one of the plan has"
    );
    assert_eq!(games.asked.lock().unwrap().len(), 0);
    assert_eq!(games.running.lock().unwrap().len(), 1);
}

#[test]
fn stop_asks_nobody_when_one_of_the_games_is_in_doubt_since_the_plan() {
    let (mut world, games) =
        with_games(Some(holding(7, "a", "play")), Some(holding(8, "b", "play")));
    let plan = world.plan(PLAY, json!({"stop": true}));
    world.env.instances[1].folder = world.root().join("doubt");
    let Outcome::Failed(failure) = world.apply(PLAY, plan) else {
        panic!("not refused");
    };
    assert!(failure.summary.contains("made-up doubt"), "{failure}");
    assert_eq!(games.asked.lock().unwrap().len(), 0);
}

#[test]
fn stop_refuses_what_it_cannot_be_sure_of_and_options_of_a_start() {
    let (mut world, _) = with_games(None, None);
    world.env.instances[0].folder = world.root().join("doubt");
    let why = world.refused(PLAY, json!({"stop": true}));
    assert!(
        why.contains("is not certain: made-up doubt. Nothing was stopped"),
        "{why}"
    );
    let why = world.refused(PLAY, json!({"stop": true, "profile": "Default"}));
    assert!(why.contains("--stop goes with --instance only"), "{why}");
}

/// A game that runs until it is cancelled. Somebody asks it to stop as soon as it runs: earlier, the whole job would
/// be cancelled on a machine that needs long to prepare the game.
#[derive(Debug)]
struct Endless(Arc<Games>);

impl Programs for Endless {
    fn run(
        &self,
        _: &Program,
        _: &mut dyn FnMut(&str),
        cancel: &CancelToken,
    ) -> Outcome<i32, Failure> {
        self.0.me.store(true, Ordering::SeqCst);
        while !cancel.is_cancelled() {
            std::thread::sleep(Duration::from_millis(5));
        }
        Outcome::Cancelled
    }
}

#[test]
fn the_raul_that_waits_for_a_game_hears_that_it_has_to_stop() {
    let mut world = world();
    let games = Arc::new(Games::default());
    world.env.programs = Some(Arc::new(Endless(games.clone())));
    world.env.locks = Some(games);
    let done = world.ok(PLAY, json!({}));
    assert_eq!(done.value["ended"], "stopped");
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
}
