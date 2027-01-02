// SPDX-License-Identifier: GPL-3.0-only

//! The masterlist that a setup gets by itself.

#[cfg(test)]
use std::time::Duration;

use nvbase_fetch::{FetchError, ScriptedFetcher, Step as Fetched};
use nvbase_time::FixedClock;
use raul_core::pinned::MasterlistPin;

use super::*;

/// The SHA-256 of [`RULES`].
const SUM: &str = "60e267b3e279fec8354c7505479c47a42ecac7abf53b5ad7f8a9f5de41597b81";

/// The rules of these tests as the ones that Raul pins, and what a fetch of them gets.
pub(super) fn source(world: &World, script: Vec<Fetched>) -> Source {
    let lock = world.root().join("tools.toml");
    let text = format!(
        "schema_version = 1\n[[tool]]\nname = \"loot-masterlist-falloutnv\"\nversion = \"v1\"\nkind = \"third-party\"\n\
         [tool.assets.any]\nurl = \"https://example.test/v1.yaml\"\nsha256 = \"{SUM}\"\n"
    );
    fs::write(&lock, text).unwrap();
    Source {
        pin: MasterlistPin {
            game: Game::NewVegas,
            lock: Some(lock),
            store: Some(world.root().join("store")),
            retry_delay: Some(Duration::ZERO),
        },
        fetcher: Some(Arc::new(ScriptedFetcher::new(script))),
        data: Some(world.root().join("data")),
        clock: Arc::new(FixedClock(1_000_000)),
    }
}

fn rules() -> Vec<Fetched> {
    vec![Fetched::file(RULES.as_bytes())]
}

fn run(source: &Source, world: &World, request: Value) -> Outcome<Done, Failure> {
    let job = setup_with(&world.env, source).unwrap();
    job.run(request, &mut NoProgress, &CancelToken::new())
}

/// A setup with one Mod and without a masterlist of its own.
fn pinned(world: &World) -> Value {
    json!({"game": world.game(), "mod": [archive(world, "One")]})
}

#[test]
fn the_plan_names_the_pinned_rules_and_the_run_fetches_them_before_its_first_step() {
    let world = machine();
    let source = source(&world, rules());
    let request = pinned(&world);
    let job = setup_with(&world.env, &source).unwrap();
    let before = snapshot(&world.root());
    let Outcome::Completed(plan) = job.plan(request, &mut NoProgress, &CancelToken::new()) else {
        panic!("no plan");
    };
    assert_eq!(snapshot(&world.root()), before, "a plan downloads nothing");
    let line = plan.changes.last().unwrap();
    assert!(
        line.contains("the LOOT rules that Raul pins, version v1"),
        "{line}"
    );
    let mut labels = Vec::new();
    let mut progress = |event: &Event| labels.push(event.label.clone());
    let ended = job.apply(plan, &mut progress, &CancelToken::new());
    let Outcome::Completed(done) = ended else {
        panic!("did not end: {ended:?}");
    };
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    let at = |start: &str| labels.iter().position(|label| label.starts_with(start));
    assert!(at("sort.rules.fetching").unwrap() < at("step 1 of ").unwrap());
}

#[test]
fn a_fetch_that_fails_leaves_nothing_behind() {
    let world = machine();
    let request = pinned(&world);
    let source = source(&world, vec![Fetched::Fails(FetchError::Refused(403))]);
    let ended = run(&source, &world, request);
    assert!(matches!(ended, Outcome::Failed(_)), "{ended:?}");
    assert!(!world.folder().exists());
}

#[test]
fn a_program_that_fetches_nothing_says_so_in_the_plan() {
    let world = machine();
    let request = pinned(&world);
    let source = Source {
        fetcher: None,
        ..source(&world, rules())
    };
    let ended = run(&source, &world, request);
    let Outcome::Failed(why) = ended else {
        panic!("no refusal: {ended:?}");
    };
    assert_eq!(why.kind, FailureKind::Refused);
    assert!(!world.folder().exists());
}

#[test]
fn a_resume_takes_the_rules_from_the_store_and_fetches_them_again_when_they_are_gone() {
    let world = machine();
    let request = pinned(&world);
    let source = source(&world, rules().into_iter().chain(rules()).collect());
    let job = setup_with(&world.env, &source).unwrap();
    let stop = |request: Value, label: &'static str| {
        let cancel = CancelToken::new();
        let mut progress = |event: &Event| {
            if event.label.starts_with(label) {
                cancel.cancel();
            }
        };
        assert_eq!(job.run(request, &mut progress, &cancel), Outcome::Cancelled);
    };
    stop(request, "step 3 of ");
    stop(resume(), "step 4 of ");
    fs::remove_dir_all(world.root().join("store")).unwrap();
    let ended = run(&source, &world, resume());
    let Outcome::Completed(done) = ended else {
        panic!("did not end: {ended:?}");
    };
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert!(world.root().join("store").is_dir());
}
