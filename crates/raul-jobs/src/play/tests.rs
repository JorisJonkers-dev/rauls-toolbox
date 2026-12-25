// SPDX-License-Identifier: GPL-3.0-only

//! Playing and running on a made-up Instance. No program is started: what would be is written down, and what it would
//! do is done by the test.

mod needs;

#[cfg(test)]
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use nvbase_jobs::{CancelToken, Event, Failure, NoProgress, Outcome, Part, ProgressSink};
use nvplay_contract::describe::Limits;
use nvplay_contract::protocol::Verb;
use raul_engine::{Ended, EngineError};
use raul_job::{Done, Face, Verdict};
use serde_json::{Value, json};

use crate::engine::tests::{MadeUp, with_nvengine};
use crate::instance::tests::World;
use crate::seams::{Exit, Program, Programs};

const PLAY: &[&str] = &["play"];
const RUN: &[&str] = &["run"];

/// Programs that are not started.
#[derive(Debug)]
pub(crate) struct Pretend {
    ends: Outcome<i32, Failure>,
    /// A file that the program writes, relative to nothing.
    writes: Option<PathBuf>,
    pub asked: Mutex<Vec<Program>>,
}

impl Programs for Pretend {
    fn run(
        &self,
        program: &Program,
        line: &mut dyn FnMut(&str),
        _: &CancelToken,
    ) -> Outcome<i32, Failure> {
        line("a made-up line");
        if let Some(file) = &self.writes {
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, "made up").unwrap();
        }
        self.asked.lock().unwrap().push(program.clone());
        self.ends.clone()
    }

    fn run_to_exit(
        &self,
        program: &Program,
        line: &mut dyn FnMut(&str),
        cancel: &CancelToken,
    ) -> Outcome<Exit, Failure> {
        self.run(program, line, cancel).map(|code| Exit {
            code,
            first_error: Some("a made-up complaint".to_owned()),
        })
    }
}

/// A game that deletes a save.
#[derive(Debug)]
struct Deletes(PathBuf);

impl Programs for Deletes {
    fn run(&self, _: &Program, _: &mut dyn FnMut(&str), _: &CancelToken) -> Outcome<i32, Failure> {
        std::fs::remove_file(&self.0).unwrap();
        Outcome::Completed(0)
    }
}

/// `world` with programs that end with `ends` and write `writes` in the folder of the Instance.
pub(crate) fn with_programs(
    mut world: World,
    ends: Outcome<i32, Failure>,
    writes: Option<&str>,
) -> (World, Arc<Pretend>) {
    let pretend = Arc::new(Pretend {
        ends,
        writes: writes.map(|file| world.folder().join(file)),
        asked: Mutex::default(),
    });
    world.env.programs = Some(pretend.clone());
    (world, pretend)
}

/// The made-up Instance, whose Profile keeps its own saves and has one.
fn with_a_save() -> World {
    let world = World::new();
    let local = json!({"switch": "local-saves", "value": "on"});
    world.ok(&["profile", "set"], local);
    world.write("profiles/Default/saves/Save 1.fos", b"made up");
    world
}

/// Every line of `lines` with `/` between the folders, on every system.
fn slashes(lines: &[String]) -> Vec<String> {
    lines.iter().map(|line| line.replace('\\', "/")).collect()
}

fn text_of(value: &Value) -> &str {
    value.as_str().unwrap()
}

#[test]
fn play_starts_the_original_engine_and_tells_what_changed() {
    let save = "profiles/Default/saves/Save 2.fos";
    let (world, programs) = with_programs(with_a_save(), Outcome::Completed(0), Some(save));
    let before = nvmod_testkit::snapshot(&world.game());
    let plan = world.plan(PLAY, json!({}));
    let lines = slashes(&plan.changes);
    assert!(lines[0].starts_with("build the Staging tree of profile `Default`"));
    let start = lines
        .iter()
        .find(|l| l.starts_with("start the game with `original`"));
    assert!(start.unwrap().contains("/game/"), "{lines:?}");
    assert!(
        lines.contains(&"back up the saves, unless the newest backup has them all".to_owned()),
        "{lines:?}"
    );
    assert!(
        lines.last().unwrap().contains("are not in the game yet"),
        "{lines:?}"
    );

    let done = world.ok(PLAY, json!({}));
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert_eq!(done.value["ended"], "quit");
    assert_eq!(done.value["engine"], "original");
    assert!(done.value["staged"].as_u64().unwrap() > 0);
    assert_eq!(done.value["saves"][0]["name"], "Save 2.fos");
    assert_eq!(done.value["saves"][0]["change"], "added");
    let backup = text_of(&done.value["backup"]);
    assert!(
        world
            .folder()
            .join(".nvmod/saves-backup")
            .join(backup)
            .is_dir()
    );
    assert!(
        done.text
            .starts_with("played the Profile `Default` with `original` for "),
        "{}",
        done.text
    );
    assert!(done.text.contains("\nsaves: 1 new file(s), 0 changed"));
    let asked = programs.asked.lock().unwrap();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].whole_env, "the game needs the display");
    assert_eq!(asked[0].env["NVMOD_PROFILE"], "Default");
    assert_eq!(nvmod_testkit::snapshot(&world.game()), before);
}

#[test]
fn play_makes_no_backup_when_it_is_told_not_to() {
    let (world, _) = with_programs(with_a_save(), Outcome::Completed(0), None);
    let request = json!({"no_backup": true});
    let plan = world.plan(PLAY, request.clone());
    assert!(!plan.changes.iter().any(|line| line.contains("back up")));
    let done = world.ok(PLAY, request);
    assert_eq!(done.value["backup"], Value::Null);
    assert!(!world.folder().join(".nvmod/saves-backup").exists());
}

#[test]
fn a_game_that_ends_badly_is_a_problem_and_its_saves_are_still_compared() {
    let save = "profiles/Default/saves/Save 2.fos";
    let (world, _) = with_programs(with_a_save(), Outcome::Completed(3), Some(save));
    let done = world.ok(PLAY, json!({}));
    assert_eq!(done.verdict, Verdict::Problem);
    assert_eq!(done.value["ended"], "failed");
    assert!(
        done.text.contains(
            "and not because you quit: the engine crashed: it ended with the exit code 3"
        ),
        "{}",
        done.text
    );
    assert_eq!(done.value["saves"][0]["name"], "Save 2.fos");
}

#[test]
fn a_game_that_is_stopped_or_cannot_be_started_says_so() {
    let (world, _) = with_programs(with_a_save(), Outcome::Cancelled, None);
    let done = world.ok(PLAY, json!({}));
    assert_eq!(done.verdict, Verdict::Clean);
    assert_eq!(done.value["ended"], "stopped");
    assert!(
        done.text
            .starts_with("the game was stopped as asked, after ")
    );

    let failed = Outcome::Failed(Failure::failed("cannot start proton"));
    let (world, _) = with_programs(with_a_save(), failed, None);
    let done = world.ok(PLAY, json!({}));
    assert_eq!(done.verdict, Verdict::Problem);
    assert!(done.text.contains("cannot start proton"), "{}", done.text);
    let proton = done.text.contains("name its program with --proton");
    assert_eq!(proton, !cfg!(windows), "{}", done.text);
}

#[test]
fn a_save_that_goes_missing_in_a_game_is_a_warning() {
    let mut world = with_a_save();
    let save = world.folder().join("profiles/Default/saves/Save 1.fos");
    world.env.programs = Some(Arc::new(Deletes(save)));
    let done = world.ok(PLAY, json!({}));
    assert_eq!(done.verdict, Verdict::Problem);
    assert_eq!(done.value["saves"][0]["change"], "removed");
    assert!(done.text.contains("\nwarning: "), "{}", done.text);
}

#[test]
fn play_hands_the_launch_plan_to_an_engine_that_can_play() {
    let mut engine = MadeUp::new("nvengine");
    let world = with_a_save();
    engine.writes = Some(world.folder().join("profiles/Default/saves/Save 2.fos"));
    let (world, engine) = with_nvengine(world, engine);
    let request = json!({"engine": "nvengine"});
    let plan = world.plan(PLAY, request.clone());
    assert_eq!(
        plan.changes[1],
        "start the game with `nvengine` 1.2.3 and the Profile `Default`: 3 folder(s), 0 archive(s), 3 plugin(s)"
    );
    // The plugin of a Mod that is enabled is found, so nothing is left out, and nothing is staged.
    assert_eq!(plan.changes.len(), 2, "{:?}", plan.changes);
    let done = world.ok(PLAY, request);
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert_eq!(done.value["staged"], Value::Null);
    assert_eq!(done.value["saves"][0]["change"], "added");
    let asked = engine.asked.lock().unwrap();
    let [(Verb::Play, launch)] = asked.as_slice() else {
        panic!("{asked:?}");
    };
    assert_eq!(launch.problems(), []);
    let folder = |name: &str| {
        let folder = world.folder().join("mods").join(name);
        folder.display().to_string()
    };
    assert_eq!(launch.data_folders[1..], [folder("Beta"), folder("Alpha")]);
    assert_eq!(launch.plugins, ["FalloutNV.esm", "Beta.esp", "Alpha.esp"]);
    assert!(launch.saves_folder.ends_with("saves"));
    assert!(launch.ownership_record.ends_with("ownership.json"));
}

#[test]
fn nvengine_of_today_is_refused_with_its_own_reasons_and_with_what_works() {
    let (world, engine) = with_nvengine(with_a_save(), MadeUp::today());
    world.ok(&["engine", "use"], json!({"engine": "nvengine"}));
    let why = world.refused(PLAY, json!({}));
    assert_eq!(
        why,
        "the engine `nvengine` cannot start the game: it does not check yet that you own the game, and it starts no \
         game without that (the engine says: nobody checked the made-up game). Nothing was \
         started and nothing was changed; what works: `raul play --engine original` for this time, or `raul engine use \
         original` for every time"
    );
    let asked = engine.asked.lock().unwrap();
    assert!(asked.iter().all(|(verb, _)| *verb == Verb::Check));
}

#[test]
fn an_engine_of_the_instance_that_cannot_play_names_the_change_that_helps() {
    let (world, _engine) = with_nvengine(with_a_save(), MadeUp::today());
    let first = |request| match world.run(PLAY, request) {
        Outcome::Failed(failure) => failure.first,
        other => panic!("it was started: {other:?}"),
    };
    let once = first(json!({"engine": "nvengine"}));
    assert!(
        once.is_none(),
        "the engine of the Instance is another one: {once:?}"
    );
    world.ok(&["engine", "use"], json!({"engine": "nvengine"}));
    let change = first(json!({})).expect("something comes first");
    assert_eq!(change.job, "engine_use");
    world.ok(&["engine", "use"], json!(change.request));
    let after = first(json!({}));
    assert!(
        after.is_none(),
        "the engine is not in the way any longer: {after:?}"
    );
}

#[test]
fn an_engine_that_is_not_there_or_says_no_starts_nothing() {
    let mut world = with_a_save();
    world.env.data = Some(world.root().join("data"));
    let why = world.refused(PLAY, json!({"engine": "nv-rs"}));
    assert!(
        why.starts_with(
            "the engine `nv-rs` cannot start the game: it is not installed. Nothing was started"
        ),
        "{why}"
    );
    let own = json!({"engine": "original", "engine_program": "made-up"});
    assert!(world.refused(PLAY, own).contains("--engine-program is for"));

    let mut engine = MadeUp::new("nvengine");
    engine.play = Err(EngineError::StalePlan(vec!["a Mod is gone".to_owned()]));
    let (world, _) = with_nvengine(with_a_save(), engine);
    let Outcome::Failed(failure) = world.run(PLAY, json!({"engine": "nvengine"})) else {
        panic!("it was started");
    };
    assert!(
        failure.summary.contains("a Mod is gone") && failure.summary.contains("raul engine use"),
        "{failure}"
    );
}

#[test]
fn an_engine_that_is_stopped_or_crashes_is_told_apart_and_its_warnings_are_kept() {
    for (ends, ended, verdict) in [
        (Ok(Ended::Stopped), "stopped", Verdict::Clean),
        (
            Err(EngineError::Crashed("made up".to_owned())),
            "failed",
            Verdict::Problem,
        ),
    ] {
        let mut engine = MadeUp::new("nvengine");
        engine.play = ends;
        let (world, _) = with_nvengine(with_a_save(), engine);
        let done = world.ok(PLAY, json!({"engine": "nvengine"}));
        assert_eq!(done.value["ended"], ended);
        assert_eq!(done.verdict, verdict);
    }
}

#[test]
fn a_load_order_with_more_plugins_than_the_engine_takes_is_refused() {
    let mut engine = MadeUp::new("nvengine");
    engine.description.as_mut().unwrap().limits = Limits { plugins: Some(2) };
    let (world, _) = with_nvengine(with_a_save(), engine);
    let why = world.refused(PLAY, json!({"engine": "nvengine"}));
    assert!(
        why.contains("3 plugins are active, and the engine `nvengine` takes 2 at most"),
        "{why}"
    );
}

#[test]
fn a_plan_to_play_is_refused_when_the_load_order_changed_since() {
    let (world, _) = with_nvengine(with_a_save(), MadeUp::new("nvengine"));
    let plan = world.plan(PLAY, json!({"engine": "nvengine"}));
    world.ok(&["mods", "disable"], json!({"mods": ["Beta"]}));
    assert!(world.out_of_date(PLAY, plan));
}

#[test]
fn a_plan_to_start_the_original_game_or_a_program_is_out_of_date_with_the_lists_it_was_made_from() {
    let (world, programs) = with_programs(with_a_save(), Outcome::Completed(0), None);
    world.write("tool", b"made up");
    let tool = world.folder().join("tool");
    let run = json!({"program": tool, "no_stage": true});
    let (play, start) = (world.plan(PLAY, json!({})), world.plan(RUN, run));
    world.ok(&["plugins", "disable"], json!({"plugins": ["Beta.esp"]}));
    assert!(world.out_of_date(PLAY, play));
    assert!(world.out_of_date(RUN, start));
    assert_eq!(programs.asked.lock().unwrap().len(), 0);
}

#[test]
fn the_events_of_the_engine_are_the_progress() {
    #[derive(Default)]
    struct Seen(Vec<String>);
    impl ProgressSink for Seen {
        fn report(&mut self, event: &Event) {
            self.0.push(event.label.clone());
        }
    }
    let (world, _) = with_nvengine(with_a_save(), MadeUp::new("nvengine"));
    let mut seen = Seen::default();
    let ended = raul_job::run_guarded(
        world.job(PLAY).as_ref(),
        json!({"engine": "nvengine"}),
        &mut seen,
        &CancelToken::new(),
    );
    assert!(matches!(ended, Outcome::Completed(_)), "{ended:?}");
    let at = |label: &str| seen.0.iter().position(|l| l == label);
    assert!(
        at("the game runs") < at("the made-up game runs"),
        "{:?}",
        seen.0
    );
}

#[test]
fn only_a_person_names_a_path_and_starts_a_program() {
    let world = World::new();
    let play = world.job(PLAY);
    assert!(play.plans() && play.spec().faces.contains(Face::Mcp));
    for param in &play.spec().params {
        let is_path = ["engine_program", "proton"].contains(&param.name.as_str());
        assert_eq!(param.faces.contains(Face::Mcp), !is_path, "{}", param.name);
    }
    assert!(!world.job(RUN).spec().faces.contains(Face::Mcp));
}

/// Runs `request` and gives the lines that came while the program ran, with the outcome.
fn run(world: &World, request: Value) -> (Vec<String>, Done) {
    #[derive(Default)]
    struct Lines(Vec<String>);
    impl ProgressSink for Lines {
        fn report(&mut self, _: &Event) {}
        fn part(&mut self, part: Part<'_>) {
            self.0.push(format!("{} {}", part.text, part.json));
        }
    }
    let mut lines = Lines::default();
    let job = world.job(RUN);
    match raul_job::run_guarded(job.as_ref(), request, &mut lines, &CancelToken::new()) {
        Outcome::Completed(done) => (lines.0, done),
        other => panic!("{other:?}"),
    }
}

#[test]
fn run_starts_a_program_by_its_path_on_the_merged_mods_and_shows_what_it_prints() {
    let (world, programs) = with_programs(with_a_save(), Outcome::Completed(0), None);
    world.write("tool", b"made up");
    let tool = world.folder().join("tool");
    let request = json!({"program": tool, "args": ["-a", "b c"]});
    let plan = world.plan(RUN, request.clone());
    assert!(plan.changes[0].starts_with("build the Staging tree"));
    assert!(
        plan.changes.last().unwrap().contains("`NVMOD_DATA_DIR`"),
        "{:?}",
        plan.changes
    );
    let (lines, done) = run(&world, request.clone());
    assert_eq!(lines, [r#"a made-up line {"line":"a made-up line"}"#]);
    assert_eq!(done.verdict, Verdict::Clean);
    assert_eq!(done.value["exit_code"], 0);
    assert_eq!(done.value["backup"], Value::Null, "a tool makes no saves");
    let asked = programs.asked.lock().unwrap();
    assert_eq!(asked[0].file, tool);
    assert_eq!(asked[0].args, ["-a", "b c"]);
    let staged = PathBuf::from(&asked[0].env["NVMOD_DATA_DIR"]);
    assert!(staged.join("textures/shared.txt").is_file());
    // The tree is current now, so the plan has no line about it.
    let plan = world.plan(RUN, request);
    assert!(plan.changes[0].starts_with("start `"), "{:?}", plan.changes);
}

#[test]
fn run_ends_as_a_problem_when_the_program_does_and_leaves_the_tree_when_told_to() {
    let (world, _) = with_programs(with_a_save(), Outcome::Completed(7), None);
    world.write("tool", b"made up");
    let tool = world.folder().join("tool");
    let done = world.ok(RUN, json!({"program": tool, "no_stage": true}));
    assert_eq!(done.verdict, Verdict::Problem);
    assert!(
        done.text.ends_with(" with the exit code 7"),
        "{}",
        done.text
    );
    assert_eq!(done.value["staged"], Value::Null);
    let (world, _) = with_programs(world, Outcome::Cancelled, None);
    let done = world.ok(RUN, json!({"program": tool, "no_stage": true}));
    assert_eq!(done.value["exit_code"], Value::Null);
    assert!(done.text.contains("was stopped as asked"), "{}", done.text);
}

#[test]
fn run_refuses_the_game_an_unknown_title_and_a_program_that_starts_none() {
    let (world, programs) = with_programs(with_a_save(), Outcome::Completed(0), None);
    let why = world.refused(RUN, json!({"program": "Game"}));
    assert_eq!(
        why,
        "`Game` is the game and not a program of the list: `raul play --engine original` starts it"
    );
    let why = world.refused(RUN, json!({"program": "nothing"}));
    assert!(why.contains("no entry titled `nothing`"), "{why}");
    assert!(programs.asked.lock().unwrap().is_empty());
    let mut world = world;
    world.env.programs = None;
    world.write("tool", b"made up");
    let tool = world.folder().join("tool");
    let why = world.refused(RUN, json!({"program": tool}));
    assert_eq!(why, "this program starts no other programs");
    assert!(world.refused(PLAY, json!({})).contains("starts no other"));
}

#[test]
fn a_job_that_is_cancelled_before_the_start_starts_nothing() {
    let (world, programs) = with_programs(with_a_save(), Outcome::Completed(0), None);
    let cancel = CancelToken::new();
    cancel.cancel();
    let ended = raul_job::run_guarded(
        world.job(PLAY).as_ref(),
        json!({}),
        &mut NoProgress,
        &cancel,
    );
    assert!(matches!(ended, Outcome::Cancelled), "{ended:?}");
    assert!(programs.asked.lock().unwrap().is_empty());
}

#[test]
fn exec_keeps_a_list_of_programs_that_run_starts_by_their_title() {
    let (world, programs) = with_programs(with_a_save(), Outcome::Completed(0), None);
    world.write("tool", b"made up");
    let tool = world.folder().join("tool");
    let list = &["exec", "list"];
    assert_eq!(
        world.ok(list, json!({})).text,
        "no program is in the list; add one with `raul exec add`"
    );
    let add = json!({"title": "Editor", "binary": tool, "arguments": "-d \"%DATA%\""});
    let plan = world.plan(&["exec", "add"], add.clone());
    let shown = format!("`Editor`: {} -d \"%DATA%\"", tool.display());
    assert_eq!(plan.changes, [format!("add {shown}")]);
    world.ok(&["exec", "add"], add.clone());
    assert_eq!(world.ok(list, json!({})).text, shown);
    let why = world.refused(&["exec", "add"], add);
    assert!(why.contains("`Editor` exists already"), "{why}");

    let done = world.ok(RUN, json!({"program": "editor", "no_stage": true}));
    assert_eq!(done.value["program"], "Editor");
    let asked = programs.asked.lock().unwrap();
    let data = asked[0].env["NVMOD_DATA_DIR"].as_str();
    assert_eq!(asked[0].args, ["-d", data]);

    let edit = &["exec", "edit"];
    let done = world.ok(
        edit,
        json!({"title": "Editor", "new_title": "Old Editor", "arguments": "", "hidden": true}),
    );
    let now = format!("`Old Editor`: {} (hidden)", tool.display());
    assert_eq!(done.text, format!("done: change {shown} to {now}"));
    assert_eq!(
        world.ok(list, json!({})).text,
        "no program is in the list; add one with `raul exec add`\n1 hidden; --all lists them too"
    );
    assert_eq!(world.ok(list, json!({"all": true})).text, now);
    let both = json!({"title": "Old Editor", "hidden": true, "visible": true});
    assert!(world.refused(edit, both).contains("exclude each other"));

    let remove = &["exec", "remove"];
    let done = world.ok(remove, json!({"title": "old editor"}));
    assert_eq!(done.text, format!("done: take {now} off the list"));
    let why = world.refused(remove, json!({"title": "old editor"}));
    assert!(why.contains("no entry titled"), "{why}");
    assert!(tool.is_file(), "only the list changed");
}

// On Windows every drive letter is a path of this machine, so nothing is left out for its drive.
#[cfg(unix)]
#[test]
fn exec_import_adds_what_is_on_this_machine_and_names_the_rest() {
    let world = World::new();
    let why = world.refused(&["exec", "import"], json!({"mo2": world.game()}));
    assert!(why.contains("ModOrganizer.ini"), "{why}");
    let mo2 = world.root().join("mo2");
    let ini = mo2.join("ModOrganizer.ini");
    let mut text = std::fs::read_to_string(&ini).unwrap();
    text.push_str(
        "\n[customExecutables]\nsize=3\n1\\title=Far\n1\\binary=D:/far/tool.exe\n2\\title=Near\n2\\binary=Z:/near/tool.exe\n3\\title=NVEngine\n3\\binary=Z:/near/engine.exe\n",
    );
    std::fs::write(&ini, text).unwrap();
    let request = json!({"mo2": mo2});
    let plan = world.plan(&["exec", "import"], request.clone());
    assert_eq!(plan.changes.len(), 3, "{:?}", plan.changes);
    assert!(plan.changes[0].starts_with("add `Near`: "));
    assert!(plan.changes[1].starts_with("note: `Far`: the binary `D:/far/tool.exe`"));
    assert!(plan.changes[2].starts_with("note: `NVEngine`: not imported"));
    world.ok(&["exec", "import"], request.clone());
    let done = world.ok(&["exec", "list"], json!({}));
    assert_eq!(done.value["programs"][0]["title"], "Near");
    // A second import finds the title taken.
    assert_eq!(
        world.ok(&["exec", "import"], request).text,
        "nothing to change"
    );
}
