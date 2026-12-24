// SPDX-License-Identifier: GPL-3.0-only

//! The adapter against a small engine. This test program is that engine too: started with a verb it
//! answers as one, and otherwise it runs the tests. So the tests need no script and no other program,
//! and run on every system.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode as Exit;
use std::thread;
use std::time::{Duration, Instant};

use nvbase_jobs::{CancelToken, NoProgress};
use nvplay_conformance::{EngineAnswer, assert_engine_conforms};
use nvplay_contract::describe::{Description, SettingValue};
use nvplay_contract::events::{Event, Level};
use nvplay_contract::invoke::{Invocation, STOP_FILE};
use nvplay_contract::plan::LaunchPlan;
use nvplay_contract::protocol::{ExitCode, Verb};
use raul_engine::{Ended, EngineAdapter, EngineError};
use raul_engine_nvengine::ProgramEngine;
use raul_runner::{Call, Runner};

type Test = (&'static str, fn());

const TESTS: &[Test] = &[
    ("the_small_engine_follows_the_contract", conforms),
    ("a_check_passes_the_events_on_and_ends", check_ends),
    ("the_reasons_of_the_engine_come_with_the_error", reasons),
    ("a_stopped_game_saves_first_and_leaves_nothing", saves_first),
    (
        "a_game_that_does_not_hear_the_stop_is_ended",
        ended_by_force,
    ),
    ("a_stop_before_the_start_starts_no_game", stopped_early),
    ("a_crash_is_not_a_stop", crash),
    ("a_program_that_is_not_there_is_not_started", not_there),
    ("a_program_that_is_no_engine_is_refused", no_engine),
];

fn main() -> Exit {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let words: Vec<_> = args.iter().map(|arg| arg.to_string_lossy()).collect();
    // The verbs, and what the shared tests try instead of one. The test runner always passes a name or an option.
    let first = words.first().map(AsRef::as_ref);
    if first.is_some_and(|word| word.parse::<Verb>().is_ok() || word == "no-such-verb")
        || std::env::var_os("SMALL_ENGINE").is_some()
    {
        return Exit::from(engine(args).code());
    }
    if words.iter().any(|word| word == "--list") {
        if !words.iter().any(|word| word == "--ignored") {
            for (name, _) in TESTS {
                println!("{name}: test");
            }
        }
        return Exit::SUCCESS;
    }
    let asked = |name: &str| {
        let mut names = words
            .iter()
            .filter(|word| !word.starts_with('-'))
            .peekable();
        names.peek().is_none() || names.any(|word| word == name)
    };
    for (name, test) in TESTS.iter().filter(|(name, _)| asked(name)) {
        println!("{name}");
        test();
    }
    Exit::SUCCESS
}

// The engine.

fn say(event: &Event) {
    println!("{}", event.to_line());
}

fn engine(args: Vec<OsString>) -> ExitCode {
    let (verb, plan, stop) = match Invocation::parse(args) {
        Ok(Invocation::Describe) => {
            let mut description = Description::new("small", "1");
            description.capabilities.insert(STOP_FILE.to_owned());
            println!("{}", description.to_json());
            return ExitCode::Ok;
        }
        Ok(Invocation::Check { plan }) => (Verb::Check, plan, None),
        Ok(Invocation::Play { plan, stop_file }) => (Verb::Play, plan, stop_file),
        _ => return ExitCode::Usage,
    };
    say(&Event::started(verb));
    let code = act(&plan, stop.as_deref());
    say(&Event::Finished {
        exit_code: code.code(),
    });
    code
}

fn act(plan: &Path, stop: Option<&Path>) -> ExitCode {
    let text = fs::read_to_string(plan).unwrap_or_default();
    let Ok(plan) = LaunchPlan::from_json(&text) else {
        return ExitCode::Usage;
    };
    let there = plan
        .data_folders
        .iter()
        .all(|path| Path::new(path).is_dir());
    if !plan.problems().is_empty() || !there {
        say(&Event::Log {
            level: Level::Error,
            message: "a folder is gone".to_owned(),
        });
        return ExitCode::StalePlan;
    }
    let Some(SettingValue::Text(act)) = plan.setting_overrides.get("act") else {
        return ExitCode::NotOwned;
    };
    let playing = || {
        say(&Event::Progress {
            phase: "playing".to_owned(),
            done: 1,
            total: None,
        });
    };
    match act.as_str() {
        "crash" => std::process::exit(101),
        "deaf" => {
            playing();
            thread::sleep(Duration::from_secs(60));
        }
        "play" => {
            playing();
            while !stop.is_some_and(Path::exists) {
                thread::sleep(Duration::from_millis(5));
            }
            fs::write(Path::new(&plan.saves_folder).join("saved"), "").unwrap();
        }
        _ => {}
    }
    ExitCode::Ok
}

// The tests.

struct Place(PathBuf);

impl Place {
    fn new(name: &str) -> Self {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("data")).unwrap();
        Self(folder)
    }

    fn engine(&self) -> ProgramEngine {
        ProgramEngine::new(std::env::current_exe().unwrap(), self.0.join("work"))
    }

    fn plan(&self, act: &str) -> LaunchPlan {
        let path = |name: &str| self.0.join(name).to_str().unwrap().to_owned();
        let act = SettingValue::Text(act.to_owned());
        LaunchPlan {
            data_folders: vec![path("data")],
            saves_folder: path(""),
            overwrite_folder: path("overwrite"),
            ownership_record: path("record.json"),
            setting_overrides: [("act".to_owned(), act)].into(),
            ..LaunchPlan::default()
        }
        .sealed()
    }

    /// Plays, and stops as soon as the game says that it runs.
    fn play_and_stop(&self, engine: &ProgramEngine, act: &str) -> Result<Ended, EngineError> {
        let cancel = CancelToken::new();
        let mut progress = |event: &Event| {
            if matches!(event, Event::Progress { .. }) {
                cancel.cancel();
            }
        };
        engine.play(&self.plan(act), &mut progress, &cancel)
    }

    fn assert_no_plan_is_left(&self) {
        assert_eq!(fs::read_dir(self.0.join("work")).unwrap().count(), 0);
    }
}

fn conforms() {
    let place = Place::new("conforms");
    assert_engine_conforms(&place.0, |args| {
        let mut runner = Runner::default();
        runner.env.push(("SMALL_ENGINE".into(), "1".into()));
        let program = std::env::current_exe().unwrap();
        let output = runner
            .run_any(&Call::new("engine", &program, args))
            .unwrap();
        EngineAnswer {
            code: Some(output.exit_code),
            stdout: String::from_utf8(output.stdout).unwrap(),
        }
    });
}

fn check_ends() {
    let place = Place::new("check");
    let mut seen = Vec::new();
    let mut progress = |event: &Event| seen.push(event.clone());
    let end = place
        .engine()
        .check(&place.plan("nothing"), &mut progress, &CancelToken::new());
    assert_eq!(end, Ok(Ended::Done));
    assert_eq!(seen.len(), 2, "{seen:?}");
    place.assert_no_plan_is_left();
}

fn reasons() {
    let place = Place::new("reasons");
    let plan = place.plan("nothing");
    fs::remove_dir(place.0.join("data")).unwrap();
    let end = place
        .engine()
        .check(&plan, &mut NoProgress, &CancelToken::new());
    assert_eq!(
        end,
        Err(EngineError::StalePlan(vec!["a folder is gone".to_owned()]))
    );
}

fn saves_first() {
    let place = Place::new("saves");
    let end = place.play_and_stop(&place.engine(), "play");
    assert_eq!(end, Ok(Ended::Stopped));
    assert!(place.0.join("saved").exists());
    place.assert_no_plan_is_left();
}

fn ended_by_force() {
    let place = Place::new("force");
    let mut engine = place.engine();
    engine.grace = Duration::from_millis(50);
    let started = Instant::now();
    let end = place.play_and_stop(&engine, "deaf");
    assert_eq!(end, Ok(Ended::Stopped));
    assert!(started.elapsed() < Duration::from_secs(30));
    place.assert_no_plan_is_left();
}

fn stopped_early() {
    let place = Place::new("early");
    let cancel = CancelToken::new();
    cancel.cancel();
    let mut seen = 0;
    let mut progress = |_: &Event| seen += 1;
    let end = place
        .engine()
        .play(&place.plan("play"), &mut progress, &cancel);
    assert_eq!(end, Ok(Ended::Stopped));
    assert_eq!(seen, 0);
}

fn crash() {
    let place = Place::new("crash");
    let end = place
        .engine()
        .play(&place.plan("crash"), &mut NoProgress, &CancelToken::new());
    assert!(matches!(end, Err(EngineError::Crashed(_))), "{end:?}");
}

fn not_there() {
    let place = Place::new("not-there");
    let engine = ProgramEngine::new(place.0.join("no-such-engine"), place.0.join("work"));
    let end = engine.describe();
    assert!(matches!(end, Err(EngineError::DidNotRun(_))), "{end:?}");
}

/// A program that ends well and says something else. On every system the test runner's own `cargo` is there.
fn no_engine() {
    let place = Place::new("no-engine");
    let engine = ProgramEngine::new(PathBuf::from(env!("CARGO")), place.0.join("work"));
    let end = engine.describe();
    assert!(end.is_err(), "{end:?}");
}
