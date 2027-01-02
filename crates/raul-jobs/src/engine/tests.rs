// SPDX-License-Identifier: GPL-3.0-only

//! The choice of the engine, on a made-up Instance and with a made-up engine.

#[cfg(test)]
use std::path::Path;
use std::sync::{Arc, Mutex};

use nvbase_jobs::{CancelToken, ProgressSink};
use nvmod_instance::Game;
use nvplay_contract::describe::Description;
use nvplay_contract::events::{Event, Level};
use nvplay_contract::plan::LaunchPlan;
use nvplay_contract::protocol::Verb;
use raul_engine::{Ended, EngineAdapter, EngineError};
use raul_job::Verdict;
use serde_json::json;

use crate::instance::tests::World;
use crate::seams::Engines;

/// What a made-up engine answers, and what it was asked.
#[derive(Debug)]
pub(crate) struct MadeUp {
    /// What it says about itself.
    pub description: Result<Description, EngineError>,
    /// How a check ends.
    pub check: Result<Ended, EngineError>,
    /// How a game ends.
    pub play: Result<Ended, EngineError>,
    /// A file that the game writes while it runs.
    pub writes: Option<std::path::PathBuf>,
    /// The verbs that took a plan, each with its plan.
    pub asked: Mutex<Vec<(Verb, LaunchPlan)>>,
}

impl MadeUp {
    /// An engine called `name` that can do everything.
    pub fn new(name: &str) -> Self {
        Self {
            description: Ok(Description::new(name, "1.2.3")),
            check: Ok(Ended::Done),
            play: Ok(Ended::Done),
            writes: None,
            asked: Mutex::default(),
        }
    }

    /// nvengine as it is today: it checks a plan and starts no game.
    pub fn today() -> Self {
        let mut engine = Self::new("nvengine");
        engine.description.as_mut().unwrap().verbs = vec![Verb::Describe, Verb::Check];
        engine.check = Err(EngineError::NotOwned(vec![
            "nobody checked the made-up game".to_owned(),
        ]));
        engine
    }
}

/// The seam: the same made-up engine at every program.
#[derive(Debug)]
pub(crate) struct Always(pub Arc<MadeUp>);

impl Engines for Always {
    fn at(&self, _: &Path, _: &Path) -> Box<dyn EngineAdapter> {
        Box::new(Asked(Arc::clone(&self.0)))
    }
}

struct Asked(Arc<MadeUp>);

impl EngineAdapter for Asked {
    fn describe(&self) -> Result<Description, EngineError> {
        self.0.description.clone()
    }

    fn check(
        &self,
        plan: &LaunchPlan,
        _: &mut dyn ProgressSink<Event>,
        _: &CancelToken,
    ) -> Result<Ended, EngineError> {
        let mut asked = self.0.asked.lock().unwrap();
        asked.push((Verb::Check, plan.clone()));
        self.0.check.clone()
    }

    fn play(
        &self,
        plan: &LaunchPlan,
        progress: &mut dyn ProgressSink<Event>,
        _: &CancelToken,
    ) -> Result<Ended, EngineError> {
        progress.report(&Event::Log {
            level: Level::Info,
            message: "the made-up game runs".to_owned(),
        });
        if let Some(file) = &self.0.writes {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "made up").unwrap();
        }
        let mut asked = self.0.asked.lock().unwrap();
        asked.push((Verb::Play, plan.clone()));
        self.0.play.clone()
    }
}

/// `world` with nvengine installed, which is `engine`.
pub(crate) fn with_nvengine(mut world: World, engine: MadeUp) -> (World, Arc<MadeUp>) {
    let data = world.root().join("data");
    let program = raul_core::engine::nvengine_program(&data);
    std::fs::create_dir_all(program.parent().unwrap()).unwrap();
    std::fs::write(program, "made up").unwrap();
    let engine = Arc::new(engine);
    world.env.data = Some(data);
    world.env.engines = Some(Arc::new(Always(Arc::clone(&engine))));
    (world, engine)
}

const USE: &[&str] = &["engine", "use"];
const STATUS: &[&str] = &["engine", "status"];

#[test]
fn nv_rs_does_not_play_fallout_3_and_says_so_before_anyone_chooses_it() {
    let mut world = World::of(Game::Fallout3);
    world.env.data = Some(world.root().join("data"));
    let why = world.refused(USE, json!({"engine": "nv-rs"}));
    assert!(why.contains("nv-rs") && why.contains("Fallout 3"), "{why}");
    let done = world.ok(STATUS, json!({}));
    assert_eq!(done.value["engine"], "original");
    let engines = done.value["engines"].as_array().unwrap();
    let line = |name: &str| engines.iter().find(|line| line["engine"] == name).unwrap();
    assert_eq!(line("nv-rs")["ready"], false);
    assert_eq!(line("nv-rs")["note"], json!(why));
    assert_eq!(line("original")["ready"], true, "{}", done.text);
}

#[test]
fn a_new_instance_is_played_with_the_original_engine_and_the_others_are_not_installed() {
    let mut world = World::new();
    world.env.data = Some(world.root().join("data"));
    let done = world.ok(STATUS, json!({}));
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert_eq!(done.value["engine"], "original");
    assert_eq!(done.value["plugins"], 3);
    let engines = done.value["engines"].as_array().unwrap();
    let ready: Vec<_> = engines.iter().map(|e| e["ready"].clone()).collect();
    assert_eq!(ready, [json!(false), json!(false), json!(true)]);
    assert_eq!(engines[2]["plugin_limit"], 255);
    let lines: Vec<&str> = done.text.lines().collect();
    assert_eq!(
        lines[0],
        "the Instance `main` is played with `original`; 3 plugins are active"
    );
    assert!(
        lines[1].starts_with(
            "  nvengine  not ready: it is not installed; `raul engine install nvengine` downloads it"
        ),
        "{}",
        lines[1]
    );
    assert_eq!(lines[2], "  nv-rs  not ready: it is not installed");
    assert!(
        lines[3].starts_with("* original  ready, takes 255 plugins at most"),
        "{}",
        lines[3]
    );
}

#[test]
fn use_writes_the_engine_into_the_instance_and_says_how_to_go_back() {
    let (world, _) = with_nvengine(World::new(), MadeUp::new("nvengine"));
    let plan = world.plan(USE, json!({"engine": "nvengine"}));
    assert_eq!(
        plan.changes,
        ["play the Instance `main` with `nvengine` instead of `original`"]
    );
    let done = world.ok(USE, json!({"engine": "nvengine"}));
    assert_eq!(
        done.text,
        "the Instance `main` is played with `nvengine` now\nundo with `raul engine use original`"
    );
    assert!(
        world
            .text("nvmod-instance.json")
            .contains("\"target\": \"nvengine\"")
    );
    let state = world.ok(STATUS, json!({}));
    assert_eq!(state.verdict, Verdict::Clean);
    assert!(
        state.text.contains("* nvengine  ready, version 1.2.3"),
        "{}",
        state.text
    );
    // The same again changes nothing, and the plan has no line, so nobody is asked.
    let plan = world.plan(USE, json!({"engine": "nvengine"}));
    assert_eq!(plan.changes, <[&str; 0]>::default());
    let done = world.ok(USE, json!({"engine": "nvengine"}));
    assert!(done.text.ends_with("already; nothing changed"));
    // A plan that another choice came before is out of date.
    let plan = world.plan(USE, json!({"engine": "original"}));
    world.ok(USE, json!({"engine": "nv-rs"}));
    assert!(world.out_of_date(USE, plan));
}

#[test]
fn an_engine_that_cannot_play_can_be_chosen_and_the_answer_says_so() {
    let (world, _) = with_nvengine(World::new(), MadeUp::today());
    let done = world.ok(USE, json!({"engine": "nvengine"}));
    let note = "note: `nvengine` is not ready: it does not check yet that you own the game, and it starts no game \
                without that";
    assert!(done.text.ends_with(note), "{}", done.text);
    let state = world.ok(STATUS, json!({}));
    assert_eq!(state.verdict, Verdict::Problem);
}

#[test]
fn an_engine_that_does_not_speak_the_contract_is_shown_with_the_reason() {
    let mut engine = MadeUp::new("nvengine");
    engine.description = Err(EngineError::Contract("made up".to_owned()));
    let (world, _) = with_nvengine(World::new(), engine);
    let state = world.ok(STATUS, json!({}));
    let line = &state.value["engines"][0];
    assert_eq!(line["ready"], false);
    assert_eq!(
        line["note"],
        "Raul and this engine do not understand each other: made up"
    );
}

#[test]
fn an_engine_nobody_knows_and_a_folder_that_is_no_instance_are_refused() {
    let world = World::new();
    let answer = world.run(USE, json!({"engine": "another"}));
    assert!(
        matches!(answer, nvbase_jobs::Outcome::Failed(_)),
        "{answer:?}"
    );
    let empty = World::empty();
    empty.refused(STATUS, json!({}));
    empty.refused(USE, json!({"engine": "original"}));
}
