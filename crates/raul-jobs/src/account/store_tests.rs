// SPDX-License-Identifier: GPL-3.0-only

//! The commands of the store accounts against the made-up store, on a made-up machine.

use std::path::{Path, PathBuf};
use std::time::Duration;

use nvbase_jobs::{FailureKind, NoProgress};
use nvbase_keys::KeyStore;
use nvbase_time::Clock;
use raul_store::GameStore;
use raul_store_testkit::{ACCOUNT, CODE, MadeUpStores, NAME, PASSWORD, PASTED, secrets_in};
use serde_json::{Value, json};

use super::*;
use crate::instance::tests::World;
use crate::runner::{RunEvent, RunResult, Runner, StartError};
use crate::seams::Typing;

const START: i64 = MadeUpStores::START;
const DAY: i64 = 24 * 60 * 60;

/// The stores of the testkit as the jobs get them.
#[derive(Debug)]
struct MadeUp(MadeUpStores);

impl Stores for MadeUp {
    fn game_store(&self, store: Store) -> &dyn GameStore {
        self.0.store(store)
    }

    fn session(&self, store: Store) -> &dyn KeyStore {
        self.0.session(store)
    }

    fn salt(&self) -> &dyn KeyStore {
        self.0.salt()
    }

    fn clock(&self) -> &dyn Clock {
        self.0.clock()
    }
}

/// Somebody who types these lines at a terminal, and notes whether each was hidden.
#[derive(Debug)]
struct Types(Mutex<Vec<&'static str>>, Mutex<Vec<bool>>);

impl Typing for Types {
    fn line(&self, hidden: bool) -> Option<String> {
        self.1.lock().unwrap().push(hidden);
        let mut lines = self.0.lock().unwrap();
        (!lines.is_empty()).then(|| format!("{}\n", lines.remove(0)))
    }
}

struct Machine {
    world: World,
    stores: Arc<MadeUp>,
}

/// A machine with a copy of New Vegas and the Instance `main`, where nobody is signed in and the account of each store owns
/// `owned`.
fn machine(owned: &[Game]) -> Machine {
    let mut world = World::new();
    let main_file = world.game().join("Data").join("FalloutNV.esm");
    std::fs::write(main_file, "made up").unwrap();
    // The second Instance of the world was never made.
    world.env.instances.truncate(1);
    let settings = world.root().join("config");
    let stores = Arc::new(MadeUp(MadeUpStores::new(&settings, owned)));
    world.env.data = Some(world.root().join("data"));
    world.env.stores = Some(Arc::clone(&stores) as Arc<dyn Stores>);
    Machine { world, stores }
}

/// Everything that a face got of a run.
#[derive(Debug, Default)]
struct Got(Vec<(String, Value)>);

impl ProgressSink for Got {
    fn report(&mut self, _event: &Event) {}

    fn part(&mut self, part: nvbase_jobs::Part<'_>) {
        let json = serde_json::from_str(part.json).unwrap();
        self.0.push((part.text.to_owned(), json));
    }
}

impl Machine {
    fn days_later(&self, days: i64) {
        self.stores.0.later(days);
    }

    /// Runs `account login` at a terminal where these `lines` are typed.
    fn login(
        &mut self,
        request: Value,
        lines: &[&'static str],
    ) -> (Outcome<raul_job::Done, Failure>, Got, Vec<bool>) {
        let types = Arc::new(Types(Mutex::new(lines.to_vec()), Mutex::default()));
        self.world.env.typing = Some(Arc::clone(&types) as Arc<dyn Typing>);
        let mut got = Got::default();
        let job = self.world.job(&["account", "login"]);
        let outcome = job.run(request, &mut got, &CancelToken::new());
        let hidden = types.1.lock().unwrap().clone();
        (outcome, got, hidden)
    }

    fn signed_in(&mut self) {
        let (outcome, ..) = self.login(json!({"steam": true}), &[]);
        assert!(matches!(outcome, Outcome::Completed(_)), "{outcome:?}");
    }

    fn status(&self) -> raul_job::Done {
        self.world.ok(&["account", "status"], json!({}))
    }

    /// The files of this machine by name, with what is in them.
    fn files(&self) -> Vec<(PathBuf, String)> {
        fn into(folder: &Path, files: &mut Vec<(PathBuf, String)>) {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    into(&path, files);
                } else {
                    let text = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
                    files.push((path, text));
                }
            }
        }
        let mut files = Vec::new();
        into(&self.world.root(), &mut files);
        files
    }
}

#[test]
fn a_sign_in_starts_the_instance_for_thirty_days_and_is_renewed_and_ended() {
    let mut machine = machine(&[Game::NewVegas]);
    let status = machine.status();
    assert_eq!(status.verdict, Verdict::Problem);
    assert!(
        status.text.contains("raul account login --steam"),
        "{}",
        status.text
    );
    let (outcome, got, _) = machine.login(json!({"steam": true}), &[]);
    let Outcome::Completed(done) = outcome else {
        panic!("nobody is signed in: {outcome:?}");
    };
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert!(
        done.text.contains("`main` starts until 2027-02-14"),
        "{}",
        done.text
    );
    assert!(done.text.contains("started it in Steam"), "{}", done.text);
    let [(text, scan)] = got.0.as_slice() else {
        panic!("{got:?}");
    };
    assert_eq!(
        (&scan["step"], &scan["asks"]),
        (&json!("scan"), &json!(false))
    );
    assert!(
        scan["rows"].as_array().unwrap().len() > 10 && text.contains('\u{2588}'),
        "{text}"
    );

    assert_eq!(machine.status().value["due"], false);
    let renew = ["account", "renew"];
    machine.days_later(8);
    assert_eq!(machine.status().value["due"], true);
    let done = machine.world.ok(&renew, json!({"if_due": true}));
    assert_eq!(done.value["instances"][0]["valid_until"], START + 38 * DAY);
    assert_eq!(done.verdict, Verdict::Clean);

    // Offline for a month.
    machine.days_later(24);
    machine
        .stores
        .0
        .steam
        .fails(StoreError::NoConnection("made up".to_owned()));
    let done = machine.world.ok(&renew, json!({}));
    assert!(
        done.text.contains("starts it until 2027-02-22"),
        "{}",
        done.text
    );
    assert!(done.text.contains("cannot be reached"), "{}", done.text);
    machine.days_later(7);
    let status = machine.status();
    assert_eq!(status.verdict, Verdict::Problem);
    assert!(
        status.text.contains("more than 30 days old"),
        "{}",
        status.text
    );
    machine.world.ok(&renew, json!({"if_due": true}));
    assert_eq!(machine.status().verdict, Verdict::Clean);

    let logout = ["account", "logout"];
    let plan = machine.world.plan(&logout, json!({"steam": true}));
    assert_eq!(plan.changes.len(), 2, "{:?}", plan.changes);
    let done = machine.world.ok(&logout, json!({"steam": true}));
    assert_eq!(done.value["ended_at_store"], true);
    assert!(
        !machine
            .world
            .root()
            .join("config")
            .join("steam-session")
            .exists()
    );
    assert_eq!(machine.status().verdict, Verdict::Problem);
    assert_eq!(
        machine
            .world
            .plan(&logout, json!({"steam": true}))
            .changes
            .len(),
        0
    );
}

#[test]
fn a_sign_in_that_loses_the_connection_says_what_is_there_all_the_same() {
    let mut machine = machine(&[Game::NewVegas]);
    let lost = || StoreError::NoConnection("made up".to_owned());
    for (signed_in, hint) in [(false, false), (true, true)] {
        if signed_in {
            machine.signed_in();
        }
        machine.stores.0.steam.fails(lost());
        let (outcome, ..) = machine.login(json!({"steam": true}), &[]);
        let Outcome::Failed(failure) = outcome else {
            panic!("there was no connection");
        };
        assert_eq!(
            failure.summary.contains("`raul account renew` asks again"),
            hint,
            "{}",
            failure.summary
        );
    }
}

#[test]
fn what_is_typed_is_in_no_output_no_error_and_no_file() {
    let mut machine = machine(&Game::ALL);
    let lines = [NAME, PASSWORD, "wrong", CODE];
    let (outcome, got, hidden) = machine.login(json!({"steam": true, "password": true}), &lines);
    assert!(matches!(outcome, Outcome::Completed(_)), "{outcome:?}");
    assert_eq!(
        hidden,
        [false, true, false, false],
        "only the password is hidden"
    );
    let (gog, more, _) = machine.login(json!({"gog": true}), &["nonsense", PASTED]);
    assert!(matches!(gog, Outcome::Completed(_)), "{gog:?}");
    let (refused, failed, _) = machine.login(
        json!({"steam": true, "password": true}),
        &[NAME, "another made-up pass=word&1"],
    );
    let Outcome::Failed(failure) = &refused else {
        panic!("that is no password");
    };
    assert_eq!(failure.kind, FailureKind::Refused);
    let status = machine.status();
    let renewed = machine.world.ok(&["account", "renew"], json!({}));
    let plan = machine
        .world
        .plan(&["account", "logout"], json!({"gog": true}));
    let env = &machine.world.env;
    let said = format!(
        "{outcome:?} {got:?} {gog:?} {more:?} {refused:?} {failed:?} {status:?} {renewed:?} {plan:?} {env:?}"
    );
    assert_eq!(secrets_in(&said), [""; 0], "{said}");
    for (path, text) in machine.files() {
        let found = secrets_in(&text);
        let is_session = path.ends_with("steam-session") || path.ends_with("gog-session");
        if is_session {
            assert_eq!(text.lines().count(), 1, "{}", path.display());
            assert_eq!(found, [raul_store_testkit::KEPT], "{}", path.display());
        } else {
            assert_eq!(found, [""; 0], "{}", path.display());
        }
    }
    machine
        .world
        .ok(&["account", "logout"], json!({"gog": true}));
    machine
        .world
        .ok(&["account", "logout"], json!({"steam": true}));
    for (path, text) in machine.files() {
        assert_eq!(
            secrets_in(&text),
            [""; 0],
            "{} after signing out",
            path.display()
        );
    }
}

#[test]
fn an_instance_with_both_games_needs_both_and_two_stores_can_show_them() {
    let mut machine = machine(&[Game::NewVegas]);
    machine.world.write(
        "profiles/Default/plugins.txt",
        b"FalloutNV.esm\nM\xe4de up.esp\nTaleOfTwoWastelands.esm\n",
    );
    let (outcome, ..) = machine.login(json!({"steam": true}), &[]);
    let Outcome::Completed(done) = outcome else {
        panic!("nobody is signed in");
    };
    assert_eq!(done.verdict, Verdict::Problem);
    assert_eq!(
        done.value["instances"][0]["needs"],
        json!(["new-vegas", "fallout3"])
    );
    assert!(done.text.contains("(Fallout 3)"), "{}", done.text);
    machine.stores.0.gog.owns(&[Game::Fallout3]);
    let (outcome, ..) = machine.login(json!({"gog": true}), &[PASTED]);
    let Outcome::Completed(done) = outcome else {
        panic!("nobody is signed in");
    };
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
}

#[test]
fn somebody_without_an_instance_or_without_a_game_can_sign_in_and_is_told_what_is_left() {
    let mut machine = machine(&[]);
    let (outcome, ..) = machine.login(json!({"steam": true}), &[]);
    let Outcome::Completed(done) = outcome else {
        panic!("nobody is signed in");
    };
    assert_eq!(done.verdict, Verdict::Problem);
    assert!(
        done.text
            .contains("owns neither Fallout: New Vegas nor Fallout 3"),
        "{}",
        done.text
    );
    machine.stores.0.steam.owns(&[Game::NewVegas]);
    let instances = std::mem::take(&mut machine.world.env.instances);
    let (outcome, ..) = machine.login(json!({"steam": true}), &[]);
    let Outcome::Completed(done) = outcome else {
        panic!("nobody is signed in");
    };
    assert!(done.text.contains("raul setup"), "{}", done.text);
    // The Instance is made, and the check that is not due is made all the same.
    machine.world.env.instances = instances;
    assert_eq!(machine.status().verdict, Verdict::Problem);
    let done = machine
        .world
        .ok(&["account", "renew"], json!({"if_due": true}));
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
}

#[test]
fn a_request_names_one_store_and_nobody_signed_in_cannot_check_again() {
    let mut machine = machine(&[Game::NewVegas]);
    for request in [json!({}), json!({"steam": true, "gog": true})] {
        let (outcome, ..) = machine.login(request, &[]);
        let Outcome::Failed(failure) = outcome else {
            panic!("which store?");
        };
        assert_eq!(failure.kind, FailureKind::Invalid);
        assert!(failure.summary.contains("--steam or --gog"), "{failure}");
    }
    let (outcome, ..) = machine.login(json!({"gog": true, "password": true}), &[]);
    assert!(matches!(outcome, Outcome::Failed(failure) if failure.kind == FailureKind::Invalid));
    let why = machine.world.refused(&["account", "renew"], json!({}));
    assert!(why.contains("nobody is signed in"), "{why}");
    machine
        .world
        .ok(&["account", "renew"], json!({"if_due": true}));
    let nowhere = World::empty();
    let why = nowhere.refused(&["account", "renew"], json!({}));
    assert!(why.contains("no folder"), "{why}");
}

#[test]
fn a_session_that_the_store_ended_is_told_and_the_check_stays() {
    let mut machine = machine(&[Game::NewVegas]);
    machine.signed_in();
    machine.stores.0.steam.ends_the_session();
    let done = machine.world.ok(&["account", "renew"], json!({}));
    assert_eq!(done.verdict, Verdict::Problem);
    assert_eq!(done.value["stores"][0]["signed_in"], false);
    assert!(done.text.contains("ended the session"), "{}", done.text);
    assert!(done.text.contains("`main` starts until"), "{}", done.text);
}

#[test]
fn a_copy_that_is_no_game_is_told_and_costs_nobody_the_sign_in() {
    let mut machine = machine(&[Game::NewVegas]);
    std::fs::remove_file(machine.world.game().join("Data").join("FalloutNV.esm")).unwrap();
    let (outcome, ..) = machine.login(json!({"steam": true}), &[]);
    let Outcome::Completed(done) = outcome else {
        panic!("nobody is signed in");
    };
    assert!(
        done.text.contains("there is no FalloutNV.esm"),
        "{}",
        done.text
    );
    assert_eq!(done.value["games"], json!(["new-vegas"]));
}

#[test]
fn a_list_of_plugins_that_cannot_be_read_is_told_and_does_not_make_less_of_what_is_needed() {
    let mut machine = machine(&[Game::NewVegas]);
    let list = machine.world.folder().join("profiles/Default/plugins.txt");
    let _ = std::fs::remove_file(&list);
    std::fs::create_dir(&list).unwrap();
    let (outcome, ..) = machine.login(json!({"steam": true}), &[]);
    let Outcome::Completed(done) = outcome else {
        panic!("nobody is signed in");
    };
    assert_eq!(done.verdict, Verdict::Problem);
    assert!(done.text.contains("plugins.txt"), "{}", done.text);
}

#[test]
fn a_start_checks_beside_the_game_when_it_is_due_and_before_it_only_when_it_must() {
    let mut machine = machine(&[Game::NewVegas]);
    let start = |machine: &Machine| {
        let cancel = CancelToken::new();
        let (notice, mut beside) =
            before_start(&machine.world.env, "main", &mut NoProgress, &cancel);
        // The end of a short game would stop the check.
        let ended = beside.thread.take().map(|check| check.join().unwrap());
        (notice, ended.is_some())
    };
    let until = |machine: &Machine| {
        let status = machine.status();
        status.value["instances"][0]["valid_until"].clone()
    };
    assert_eq!(start(&machine), (None, false));
    assert_eq!(until(&machine), Value::Null);
    machine.signed_in();
    assert_eq!(start(&machine), (None, false));
    machine.days_later(8);
    assert_eq!(start(&machine), (None, true));
    assert_eq!(
        until(&machine),
        START + 38 * DAY,
        "the check beside the game was made"
    );
    // The start remembered the time, so an earlier clock does not make the check younger.
    machine.days_later(24);
    machine
        .stores
        .0
        .steam
        .fails(StoreError::NoConnection("made up".to_owned()));
    let (notice, _) = start(&machine);
    assert!(notice.is_some_and(|notice| notice.contains("until 2027-02-22")));
    machine.days_later(-15);
    let status = machine.status();
    assert!(
        status.text.contains("the clock of this computer"),
        "{}",
        status.text
    );
    assert_eq!(
        start(&machine),
        (None, false),
        "it was asked before the start"
    );
    assert_eq!(machine.status().verdict, Verdict::Clean);
}

/// Waits for the next step of a sign-in in the window.
fn step(events: &std::sync::mpsc::Receiver<RunEvent>, all: &mut Vec<RunEvent>) -> Option<Value> {
    loop {
        let event = events.recv_timeout(Duration::from_secs(20)).ok()?;
        all.push(event.clone());
        match event {
            RunEvent::Part { value, .. } => return Some(value),
            RunEvent::Finished { .. } => return None,
            RunEvent::Started { .. } | RunEvent::Progress { .. } => {}
        }
    }
}

#[test]
fn the_window_signs_in_with_answers_that_no_request_and_no_event_has() {
    let machine = machine(&[Game::NewVegas]);
    let runner = Runner::over(&machine.world.env).unwrap();
    let request = json!({"steam": true, "password": true});
    let (handle, answers) = runner.sign_in(&request).unwrap();
    let mut all = Vec::new();
    let mut steps = Vec::new();
    while let Some(shown) = step(handle.events(), &mut all) {
        let answer = match shown["step"].as_str().unwrap() {
            "name" => NAME,
            "password" => PASSWORD,
            _ => CODE,
        };
        steps.push((shown["step"].clone(), shown["hidden"].clone()));
        answers.give(answer);
    }
    assert_eq!(
        steps,
        [
            (json!("name"), json!(false)),
            (json!("password"), json!(true)),
            (json!("code"), json!(false)),
        ]
    );
    let Some(RunEvent::Finished {
        result: RunResult::Completed { value, .. },
    }) = all.last()
    else {
        panic!("nobody is signed in: {all:?}");
    };
    assert_eq!(value["games"], json!(["new-vegas"]));
    assert_eq!(handle.job(), "account_login");
    assert!(handle.writes());
    let sent = serde_json::to_string(&all).unwrap();
    let said = format!("{all:?} {sent} {answers:?} {handle:?} {runner:?}");
    assert_eq!(secrets_in(&said), [""; 0], "{said}");
    assert!(!said.contains(ACCOUNT));
}

#[test]
fn a_window_that_stops_or_goes_ends_the_sign_in_and_no_request_carries_an_answer() {
    let machine = machine(&[Game::NewVegas]);
    let runner = Runner::over(&machine.world.env).unwrap();
    let (stopped, _answers) = runner.sign_in(&json!({"gog": true})).unwrap();
    stopped.cancel();
    let events = stopped.finish();
    assert!(
        matches!(
            events.last(),
            Some(RunEvent::Finished {
                result: RunResult::Cancelled { .. }
            })
        ),
        "{events:?}"
    );
    let (gone, answers) = runner.sign_in(&json!({"gog": true})).unwrap();
    drop(answers);
    let events = gone.finish();
    let Some(RunEvent::Finished {
        result: RunResult::Failed { failure, .. },
    }) = events.last()
    else {
        panic!("nobody can answer: {events:?}");
    };
    assert!(failure.summary.contains("nothing was saved"), "{failure}");
    let request = json!({"steam": true, "name": NAME});
    assert!(matches!(
        runner.sign_in(&request),
        Err(StartError::BadRequest(_))
    ));
    let asked = runner.start("account_login", &json!({"steam": true}));
    assert!(
        matches!(asked, Err(StartError::UnknownJob(_))),
        "it has a call of its own"
    );
}

#[test]
fn play_remembers_the_time_and_asks_the_store_beside_the_engine_of_this_project_only() {
    let mut machine = machine(&[Game::NewVegas]);
    machine.signed_in();
    machine.days_later(24);
    let trouble = StoreError::NoConnection("made up".to_owned());
    machine.stores.0.steam.fails(trouble);
    let engine = crate::engine::tests::MadeUp::new("nvengine");
    let world = std::mem::replace(&mut machine.world, World::empty());
    (machine.world, _) = crate::engine::tests::with_nvengine(world, engine);
    let local = json!({"switch": "local-saves", "value": "on"});
    machine.world.ok(&["profile", "set"], local);
    let done = machine.world.ok(&["play"], json!({"engine": "nvengine"}));
    assert!(done.text.contains("until 2027-02-14"), "{}", done.text);
    let record = machine.world.root().join("data").join("ownership.json");
    let ownership = Ownership::from_json(&std::fs::read_to_string(record).unwrap()).unwrap();
    assert_eq!(
        ownership.latest_time_seen,
        1_800_000_000 + 24 * 24 * 60 * 60
    );
}
