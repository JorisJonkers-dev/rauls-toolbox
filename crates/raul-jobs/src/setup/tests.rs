// SPDX-License-Identifier: GPL-3.0-only

#[cfg(test)]
use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use nvbase_jobs::{CancelToken, Event, FailureKind, NoProgress};
use nvdata_testkit::plugin_builder::PluginBuilder;
use nvdata_testkit::{PeBuilder, write_file};
use nvmod_instance::NvmodInstance;
use nvmod_testkit::{Mo2Builder, ModSpec, ZipBuilder, link_count, snapshot};
use raul_core::instance_lock::InstanceGuard;
use raul_core::instance_lock::stop::{self, Holding};
use raul_core::journal::Journal;
use raul_job::{Done, Format, Plan, Verdict, render};
use serde_json::{Value, json};

use super::*;
use crate::instance::tests::World;
use crate::seams::{Held, InstanceLocks};

mod new;
mod restart;
mod rules;
mod ttw;

const SETUP: &[&str] = &["setup"];
const RULES: &str = "globals:\n  - {type: say, content: 'made up'}\n";

/// The lock files that the program uses, which know a folder that is no Instance yet.
#[derive(Debug)]
struct LockFiles;

impl InstanceLocks for LockFiles {
    fn lock(&self, folder: &Path, command: &str) -> Result<Box<dyn Held>, Failure> {
        match InstanceGuard::acquire(folder, command) {
            Ok(guard) => Ok(Box::new(guard)),
            Err(refused) => Err(Failure::refused(refused.to_string())),
        }
    }

    fn holding(&self, folder: &Path) -> Result<Option<Holding>, Failure> {
        stop::holding(folder).map_err(Failure::failed)
    }
}

/// A machine with a copy of the game that passes the Doctor, a masterlist, and no Instance.
fn machine() -> World {
    machine_of(Game::NewVegas)
}

/// The same with a copy of `game`.
fn machine_of(game: Game) -> World {
    nvbase_files::skip_flushes();
    let mut world = World::empty_of(game);
    world.env.locks = Some(Arc::new(LockFiles));
    let folder = world.game();
    let own = values(game);
    write_file(&folder, own.extender.library, &PeBuilder::dll().build());
    write_file(
        &folder,
        &format!("Data/{}", own.main_file),
        &PluginBuilder::master().build(),
    );
    fs::write(world.root().join("rules.yaml"), RULES).unwrap();
    world
}

/// An archive with one plugin of its name.
fn archive(world: &World, name: &str) -> PathBuf {
    let path = world.root().join(format!("{name}.zip"));
    let main_file = values(game_of(&world.game())).main_file;
    let plugin = PluginBuilder::new().requires(main_file).build();
    ZipBuilder::new()
        .file(&format!("{name}.esp"), &plugin)
        .write(&path);
    path
}

fn request(world: &World) -> Value {
    json!({"game": world.game(), "masterlist": world.root().join("rules.yaml")})
}

/// `request` with more in it.
fn with(world: &World, more: &Value) -> Value {
    let mut request = request(world);
    for (name, value) in more.as_object().unwrap() {
        request[name] = value.clone();
    }
    request
}

/// A setup with two Mods: eight steps.
fn two_mods(world: &World) -> Value {
    with(
        world,
        &json!({"mod": [archive(world, "One"), archive(world, "Two")]}),
    )
}

/// A Mod Organizer 2 instance with two Mods, and a setup that imports it: six steps, one of them not needed.
fn an_import(world: &World) -> Value {
    let plugin = PluginBuilder::new().requires("FalloutNV.esm").build();
    let a_mod = |name: &str| {
        ModSpec::new(name)
            .file(&format!("{name}.esp"), &plugin)
            .file(&format!("notes/{name}.txt"), name.as_bytes())
    };
    let mo2 = world.root().join("mo2");
    Mo2Builder::new(&world.game())
        .mod_dir(a_mod("Alpha"))
        .mod_dir(a_mod("Beta"))
        .profile(
            "Mine",
            &["+Alpha", "+Beta"],
            &["FalloutNV.esm", "Beta.esp", "Alpha.esp"],
        )
        .write(&mo2);
    with(world, &json!({"mo2": mo2}))
}

/// Runs a setup, and stops it as soon as `at` says so of an event.
fn stop_when(
    world: &World,
    request: Value,
    at: impl Fn(&Event) -> bool,
) -> (Outcome<Done, Failure>, Vec<String>) {
    let cancel = CancelToken::new();
    let mut labels = Vec::new();
    let mut progress = |event: &Event| {
        labels.push(event.label.clone());
        if at(event) {
            cancel.cancel();
        }
    };
    let ended = world.job(SETUP).run(request, &mut progress, &cancel);
    (ended, labels)
}

/// Runs a setup of which `steps` steps end before it is stopped.
fn stopped_after(world: &World, request: Value, steps: usize) {
    let begun = Mutex::new(std::collections::BTreeSet::new());
    let (ended, labels) = stop_when(world, request, |event| {
        let mut begun = begun.lock().unwrap();
        if event.label.starts_with("step ") {
            begun.insert(event.label.clone());
        }
        begun.len() > steps
    });
    assert_eq!(ended, Outcome::Cancelled);
    let last = labels.last().unwrap();
    assert!(last.starts_with("stopped; "), "{labels:?}");
}

fn finished(world: &World) -> Vec<String> {
    Journal::look(&world.folder())
        .unwrap()
        .map_or_else(Vec::new, |journal| journal.finished().to_vec())
}

fn is_complete(world: &World) -> bool {
    let journal = Journal::look(&world.folder()).unwrap().unwrap();
    journal.doc().complete
}

fn states(done: &Done) -> Vec<(String, String)> {
    let word = |step: &Value, name: &str| step[name].as_str().unwrap().to_owned();
    let steps = done.value["steps"].as_array().unwrap();
    steps
        .iter()
        .map(|step| (word(step, "step"), word(step, "state")))
        .collect()
}

fn with_state(done: &Done, wanted: &str) -> Vec<String> {
    let of = states(done)
        .into_iter()
        .filter(|(_, state)| state == wanted);
    of.map(|(step, _)| step).collect()
}

fn resume() -> Value {
    json!({"resume": true})
}

fn restart() -> Value {
    json!({"restart": true})
}

/// The lines of a plan with the folder of the world as `<root>` and one kind of slash.
fn lines(world: &World, plan: &Plan) -> Vec<String> {
    let root = world.root().display().to_string();
    let clean = |line: &String| line.replace(&root, "<root>").replace('\\', "/");
    plan.changes.iter().map(clean).collect()
}

#[test]
fn a_setup_shows_every_step_and_then_makes_an_instance_that_passes() {
    let world = machine();
    let game = snapshot(&world.game());
    let mut wanted = two_mods(&world);
    wanted["profile"] = json!("Mine");
    let plan = world.plan(SETUP, wanted);
    assert_eq!(
        lines(&world, &plan),
        [
            "make the Instance `main` in <root>/instances/main for the Steam copy of the game in <root>/game",
            "make the empty Profile `Mine`",
            "play it with the engine `nv-rs`",
            "install the mod `One` from <root>/One.zip: 1 file, with One.esp",
            "install the mod `Two` from <root>/Two.zip: 1 file, with Two.esp",
            "prepare the mods of the Profile, with the add-ons of Raul that go with the mods",
            "sort the Load order by the LOOT rules in <root>/rules.yaml",
            "check the Instance, also by the LOOT rules in <root>/rules.yaml",
        ]
    );
    let Outcome::Completed(done) = world.apply(SETUP, plan) else {
        panic!("not applied");
    };
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    let steps = [
        "init",
        "profile",
        "target",
        "mod:One.zip",
        "mod:Two.zip",
        "stage",
        "sort",
        "verify",
    ];
    assert_eq!(with_state(&done, "done"), steps);
    assert_eq!(finished(&world), steps);
    assert!(is_complete(&world));
    assert_eq!(done.value["verified"], true);
    assert_eq!(done.value["profile"], "Mine");
    assert!(world.folder().join("staging/Mine").is_dir());
    assert!(world.text("profiles/Mine/plugins.txt").contains("Two.esp"));
    assert!(
        done.text
            .contains("is ready and passes the check: 8 steps done")
    );
    let next = "next: `raul engine update --instance main` downloads its engine `nv-rs` when that is not on this computer yet";
    assert!(done.text.contains(next), "{}", done.text);
    assert_eq!(snapshot(&world.game()), game, "the game is only read");
    assert!(!world.folder().join(".nvmod/lock").exists());
}

#[test]
fn a_run_that_stops_at_any_step_goes_on_with_the_next_and_repeats_none() {
    for steps in 1..8 {
        let world = machine();
        stopped_after(&world, two_mods(&world), steps);
        let before = finished(&world);
        assert_eq!(before.len(), steps);
        let mods = snapshot(&world.folder().join("mods"));
        // The plan names what is done, and then only what is left.
        let plan = world.plan(SETUP, resume());
        assert_eq!(plan.changes.len(), 1 + 8 - steps, "{:?}", plan.changes);
        assert!(
            plan.changes[0].contains(&format!(
                "{steps} of 8 steps {}",
                if steps == 1 { "is done" } else { "are done" }
            )),
            "{}",
            plan.changes[0]
        );
        let done = world.ok(SETUP, resume());
        assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
        assert_eq!(with_state(&done, "done-before"), before);
        assert_eq!(with_state(&done, "done").len(), 8 - steps);
        assert!(is_complete(&world));
        // What was installed before is the same file, not a second one.
        for (file, bytes) in mods {
            assert_eq!(snapshot(&world.folder().join("mods"))[&file], bytes);
        }
        let why = world.no_plan(SETUP, resume());
        assert!(why.contains("is finished: there is nothing"), "{why}");
    }
}

#[test]
fn an_import_that_stops_at_any_step_goes_on_with_the_next_and_repeats_none() {
    let all = ["import-mo2", "target", "stage", "stamp", "verify"];
    for steps in 1..all.len() {
        let world = machine();
        let request = an_import(&world);
        let mo2 = snapshot(&world.root().join("mo2"));
        stopped_after(&world, request, steps);
        assert_eq!(finished(&world), all[..steps]);
        let done = world.ok(SETUP, resume());
        assert_eq!(with_state(&done, "done-before"), all[..steps]);
        assert_eq!(with_state(&done, "done"), all[steps..]);
        assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
        assert_eq!(snapshot(&world.root().join("mo2")), mo2);
    }
}

#[test]
fn a_stop_inside_the_import_leaves_nothing_behind() {
    let world = machine();
    let request = an_import(&world);
    fs::create_dir(world.root().join("instances")).unwrap();
    let before = snapshot(&world.root());
    let (ended, labels) = stop_when(&world, request.clone(), |event| {
        event.label.starts_with("step 1 of ") && event.done == 1
    });
    assert_eq!(ended, Outcome::Cancelled);
    assert_eq!(labels.last().unwrap(), "stopped; nothing was made");
    assert_eq!(snapshot(&world.root()), before);
    assert_eq!(world.ok(SETUP, request).verdict, Verdict::Clean);
}

#[test]
fn an_import_shows_what_it_brings_over_and_keeps_the_order_unless_it_is_asked_to_sort() {
    let world = machine();
    let request = an_import(&world);
    let shown = lines(&world, &world.plan(SETUP, request.clone()));
    assert!(shown[0].contains("`main`"), "{shown:#?}");
    assert!(shown[1].starts_with("import 2 mod folders"), "{shown:#?}");
    assert!(
        shown
            .iter()
            .any(|line| line.starts_with("keep the Load order of Mod Organizer 2"))
    );
    assert!(
        !shown
            .iter()
            .any(|line| line.starts_with("make the empty Profile"))
    );
    let mut sorted = request;
    sorted["sort"] = json!(true);
    let shown = lines(&world, &world.plan(SETUP, sorted.clone()));
    assert!(
        shown
            .iter()
            .any(|line| line.starts_with("sort the Load order"))
    );
    let done = world.ok(SETUP, sorted);
    assert_eq!(done.value["profile"], "Mine");
    assert_eq!(with_state(&done, "not-needed").len(), 0);
    assert!(world.folder().join("staging/Mine").is_dir());
}

#[test]
fn the_instance_is_locked_from_the_moment_it_is_there_until_the_run_ends() {
    for import in [false, true] {
        let world = machine();
        let request = if import {
            an_import(&world)
        } else {
            two_mods(&world)
        };
        let folder = world.folder();
        let seen = Mutex::new((0, 0));
        let mut progress = |_: &Event| {
            if NvmodInstance::is_instance(&folder) {
                let taken = InstanceGuard::acquire(&folder, "test");
                let mut seen = seen.lock().unwrap();
                match taken {
                    Err(refused) => {
                        assert!(refused.to_string().contains("in use"), "{refused}");
                        seen.0 += 1;
                    }
                    Ok(_) => seen.1 += 1,
                }
            }
        };
        let ended = world
            .job(SETUP)
            .run(request, &mut progress, &CancelToken::new());
        assert!(matches!(ended, Outcome::Completed(_)), "{ended:?}");
        let (held, free) = seen.into_inner().unwrap();
        assert!(held > 5, "{held} events with the lock held");
        assert_eq!(free, 0, "events without the lock");
        assert!(InstanceGuard::acquire(&folder, "test").unwrap().is_held());
    }
}

#[test]
fn a_resume_holds_the_lock_and_is_refused_while_the_instance_is_in_use() {
    let world = machine();
    stopped_after(&world, two_mods(&world), 3);
    let guard = InstanceGuard::acquire(&world.folder(), "play").unwrap();
    for request in [resume(), restart()] {
        let why = world.refused(SETUP, request);
        assert!(why.contains("in use"), "{why}");
    }
    drop(guard);
    let folder = world.folder();
    let mut progress = |_: &Event| {
        assert!(InstanceGuard::acquire(&folder, "test").is_err());
    };
    let ended = world
        .job(SETUP)
        .run(resume(), &mut progress, &CancelToken::new());
    assert!(matches!(ended, Outcome::Completed(_)), "{ended:?}");
}

#[test]
fn a_failed_step_names_itself_what_is_kept_and_how_to_go_on() {
    let world = machine();
    let request = two_mods(&world);
    let two = world.root().join("Two.zip");
    // The archive goes away after the yes, in the step before it.
    let mut progress = |event: &Event| {
        if event.label.starts_with("step 4 of ") && two.exists() {
            fs::write(&two, b"no archive").unwrap();
        }
    };
    let ended = world
        .job(SETUP)
        .run(request, &mut progress, &CancelToken::new());
    let Outcome::Failed(failure) = ended else {
        panic!("did not fail: {ended:?}");
    };
    assert_eq!(failure.kind, FailureKind::Failed);
    let why = &failure.summary;
    assert!(why.contains("the step `mod:Two.zip` failed: "), "{why}");
    assert!(why.contains("4 of 8 steps are done and kept in"), "{why}");
    assert!(why.contains("init, profile, target, mod:One.zip"), "{why}");
    assert!(
        why.contains("`raul setup --instance main --resume`"),
        "{why}"
    );
    assert!(
        why.contains("`raul setup --instance main --restart`"),
        "{why}"
    );
    // The plan to go on says at once that the archive is still no archive, and goes on when it is one.
    let why = world.no_plan(SETUP, resume());
    assert!(why.starts_with("Two.zip cannot be installed: "), "{why}");
    archive(&world, "Two");
    let done = world.ok(SETUP, resume());
    assert_eq!(with_state(&done, "done")[0], "mod:Two.zip");
}

#[test]
fn an_install_that_a_crash_left_out_of_the_journal_is_named_with_its_undo() {
    let world = machine();
    stopped_after(&world, two_mods(&world), 4);
    let file = Journal::file(&world.folder());
    let mut journal: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let last = journal["finished"].as_array_mut().unwrap().pop();
    assert_eq!(last, Some(json!("mod:One.zip")));
    fs::write(&file, journal.to_string()).unwrap();
    let why = world.no_plan(SETUP, resume());
    assert!(why.contains("the mod `One`"), "{why}");
    assert!(
        why.contains("`raul instance undo --instance main`"),
        "{why}"
    );
    world.ok(&["instance", "undo"], json!({}));
    let done = world.ok(SETUP, resume());
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert!(world.folder().join("mods/One").is_dir());
}

#[test]
fn a_stop_after_the_last_look_of_the_check_does_not_hide_what_it_found() {
    // The check looks for a stop between its looks, so this one comes with the last event that it reports.
    let checked = |stop_at: usize| {
        let world = machine();
        let orphan = world.root().join("Orphan.zip");
        let plugin = PluginBuilder::new().requires("Missing.esm").build();
        ZipBuilder::new().file("Orphan.esp", &plugin).write(&orphan);
        let request = with(&world, &json!({"mod": [orphan]}));
        let seen = Mutex::new(0);
        stop_when(&world, request, |event| {
            let mut seen = seen.lock().unwrap();
            *seen += usize::from(event.label.starts_with("step 7 of 7: "));
            *seen == stop_at
        })
    };
    let (_, labels) = checked(usize::MAX);
    let events = labels
        .iter()
        .filter(|label| label.starts_with("step 7 of 7: "))
        .count();
    let (ended, _) = checked(events);
    let Outcome::Completed(done) = ended else {
        panic!("the run did not end as done: {ended:?}");
    };
    assert_eq!(done.verdict, Verdict::Unverified);
}

#[test]
fn an_instance_that_does_not_pass_is_kept_with_what_was_found() {
    let world = machine();
    let orphan = world.root().join("Orphan.zip");
    let plugin = PluginBuilder::new().requires("Missing.esm").build();
    ZipBuilder::new().file("Orphan.esp", &plugin).write(&orphan);
    let done = world.ok(SETUP, with(&world, &json!({"mod": [orphan]})));
    assert_eq!(done.verdict, Verdict::Unverified);
    assert_eq!(done.value["verified"], false);
    assert_eq!(with_state(&done, "failed"), ["verify"]);
    assert!(done.text.contains("does not pass the check: 6 steps done"));
    assert!(done.text.contains("[error] "), "{}", done.text);
    assert!(done.text.contains("Missing.esm"), "{}", done.text);
    assert!(
        done.text.contains("--resume` checks again"),
        "{}",
        done.text
    );
    assert!(!is_complete(&world));
    let plan = world.plan(SETUP, resume());
    assert_eq!(plan.changes.len(), 2, "{:?}", plan.changes);
}

#[test]
fn a_changed_archive_or_a_new_instance_makes_the_plan_out_of_date() {
    let world = machine();
    let plan = world.plan(SETUP, two_mods(&world));
    let more = PluginBuilder::new().requires("FalloutNV.esm").build();
    ZipBuilder::new()
        .file("One.esp", &more)
        .file("More.esp", &more)
        .write(&world.root().join("One.zip"));
    let before = snapshot(&world.root());
    let Outcome::Failed(why) = world.apply(SETUP, plan) else {
        panic!("a plan of another archive was applied");
    };
    assert!(why.summary.contains("out of date"), "{}", why.summary);
    assert_eq!(snapshot(&world.root()), before);

    stopped_after(&world, two_mods(&world), 3);
    let plan = world.plan(SETUP, resume());
    world.ok(SETUP, resume());
    let Outcome::Failed(why) = world.apply(SETUP, plan) else {
        panic!("a plan of a finished setup was applied");
    };
    assert!(
        why.summary.contains("nothing to go on with"),
        "{}",
        why.summary
    );
}

#[test]
fn what_no_run_can_end_well_with_is_refused_before_the_question() {
    let world = machine();
    let refuse = |more: &Value| world.no_plan(SETUP, with(&world, more));
    let gone = world.root().join("gone");
    let why = refuse(&json!({"game": gone}));
    assert_ne!(why, "");
    let why = refuse(&json!({"masterlist": gone}));
    assert!(why.starts_with("the masterlist "), "{why}");
    let why = refuse(&json!({"mod": [gone]}));
    assert!(why.starts_with("the archive "), "{why}");
    let why = refuse(&json!({"mo2": gone}));
    assert!(why.starts_with("the MO2 instance folder "), "{why}");
    let why = refuse(&json!({"engine": "nvengine"}));
    assert!(why.contains("`raul engine use nvengine`"), "{why}");
    refuse(&json!({"profile": "no/name"}));

    let bad = world.root().join("bad.yaml");
    fs::write(&bad, "plugins: {").unwrap();
    refuse(&json!({"masterlist": bad}));
    refuse(&json!({"answers": bad}));
    refuse(&json!({"catalog": bad}));
    let why = refuse(&json!({"mod": [bad]}));
    assert!(why.starts_with("bad.yaml cannot be installed: "), "{why}");

    // A second archive of the same name would be the same step, and the same Mod.
    fs::create_dir(world.root().join("more")).unwrap();
    let one = archive(&world, "One");
    let other = world.root().join("more").join("One.zip");
    fs::copy(&one, &other).unwrap();
    let why = refuse(&json!({"mod": [one, other]}));
    assert!(why.contains("One"), "{why}");

    // A copy of the game that does not verify.
    fs::remove_file(world.game().join("FalloutNV.exe")).unwrap();
    let why = refuse(&json!({}));
    assert!(why.contains("base copy"), "{why}");
}

#[test]
fn a_mod_of_the_import_and_an_archive_of_its_name_are_refused_together() {
    let world = machine();
    let mut request = an_import(&world);
    request["mod"] = json!([archive(&world, "Alpha")]);
    let why = world.no_plan(SETUP, request);
    assert!(
        why.contains("Alpha.zip would become the mod `Alpha`"),
        "{why}"
    );
}

/// A made-up installer with one question.
const ASKS: &str = r#"<config><moduleName>Paint</moduleName>
  <installSteps order="Explicit">
    <installStep name="Look"><optionalFileGroups order="Explicit">
      <group name="Style" type="SelectExactlyOne"><plugins order="Explicit">
        <plugin name="Red"><files><file source="a.txt" destination="red.txt"/></files>
          <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
        <plugin name="Blue"><files><file source="a.txt" destination="blue.txt"/></files>
          <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
      </plugins></group>
    </optionalFileGroups></installStep>
  </installSteps></config>"#;

#[test]
fn an_installer_that_asks_is_answered_in_a_file_before_anything_is_made() {
    let world = machine();
    let paint = world.root().join("Paint.zip");
    ZipBuilder::new()
        .file("fomod/ModuleConfig.xml", ASKS.as_bytes())
        .file("a.txt", b"a")
        .write(&paint);
    let mut request = with(&world, &json!({"mod": [paint]}));
    let why = world.no_plan(SETUP, request.clone());
    insta::assert_snapshot!(why, @r#"
    the installer of Paint.zip asks something first, and nothing was changed:
      Look/Style (choose one): `Red`, `Blue`
    answer in a file and name it with --answers <file>: {"answers": {"Step/Group": ["Option"]}}. One file has the answers for all installers
    "#);
    let answers = world.root().join("answers.json");
    fs::write(&answers, r#"{"answers": {"Look/Style": ["Blue"]}}"#).unwrap();
    request["answers"] = json!(answers);
    let done = world.ok(SETUP, request);
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert!(world.folder().join("mods/Paint/blue.txt").is_file());
    assert!(!world.folder().join("mods/Paint/red.txt").exists());
}

#[test]
fn the_journal_gets_paths_that_hold_in_every_folder() {
    let world = machine();
    let here = || Some(PathBuf::from("here"));
    let request = SetupRequest {
        game: here(),
        mo2: here(),
        package: here(),
        fallout3: here(),
        mods: vec![PathBuf::from("one.zip"), PathBuf::from("two.zip")],
        answers: here(),
        masterlist: here(),
        catalog: here(),
        ..SetupRequest::default()
    };
    let instance = &world.env.instances[0];
    let Asked::New(asked) = asked(&world.env, instance, &request).unwrap() else {
        panic!("no new setup");
    };
    let ttw = asked.ttw.unwrap();
    let given = [asked.import_mo2, ttw.package, asked.answers, asked.catalog];
    let paths = [asked.base, asked.masterlist, ttw.fallout3]
        .into_iter()
        .chain(given.into_iter().flatten())
        .chain(asked.mods);
    let paths: Vec<PathBuf> = paths.collect();
    assert_eq!(paths.len(), 9);
    for path in paths {
        assert!(path.is_absolute(), "{}", path.display());
    }
}

#[test]
fn options_that_do_not_go_together_are_told_apart_from_a_refusal() {
    let world = machine();
    let game = world.game();
    for (request, says) in [
        (json!({}), "--game <folder>"),
        (json!({"resume": true, "restart": true}), "give one of them"),
        (json!({"resume": true, "game": game}), "nothing else"),
        (json!({"restart": true, "sort": true}), "nothing else"),
        (json!({"game": game, "fallout3": game}), "--package <file>"),
    ] {
        let ended = world.run(SETUP, request);
        let Outcome::Failed(failure) = ended else {
            panic!("{says}: {ended:?}");
        };
        assert_eq!(failure.kind, FailureKind::Invalid, "{failure}");
        assert!(failure.summary.contains(says), "{failure}");
    }
}

#[test]
fn a_setup_for_the_engine_of_the_game_has_no_step_for_it() {
    let world = machine();
    let request = with(&world, &json!({"engine": "original", "copy": true}));
    let shown = lines(&world, &world.plan(SETUP, request.clone()));
    assert!(
        !shown.iter().any(|line| line.contains("engine")),
        "{shown:?}"
    );
    assert!(
        shown
            .iter()
            .any(|line| line.starts_with("prepare the mods of the Profile of copies"))
    );
    let done = world.ok(SETUP, request);
    let steps = ["init", "profile", "stage", "sort", "verify"];
    assert_eq!(with_state(&done, "done"), steps);
}

/// What the command line prints of a run, with the folder of the world as `<root>` and one kind of slash.
fn printed(world: &World, request: Value) -> String {
    let ended = world.run(SETUP, request);
    let shown = render(world.job(SETUP).spec(), &ended, Format::Text);
    let root = world.root().display().to_string();
    let text = format!("{}{}exit {:?}", shown.stdout, shown.stderr, shown.code);
    text.replace(&root, "<root>").replace('\\', "/")
}

#[test]
fn the_command_line_says_how_a_setup_ended_and_what_comes_next() {
    let world = machine();
    let wanted = with(&world, &json!({"engine": "original"}));
    insta::assert_snapshot!(printed(&world, wanted), @r"
    the Instance `main` in <root>/instances/main is ready and passes the check: 5 steps done
    next: `raul play --instance main` starts the game, and `raul modlist plan <list> --instance main` shows what a mod list would add
    exit Ok
    ");
    let world = machine();
    let orphan = world.root().join("Orphan.zip");
    let plugin = PluginBuilder::new().requires("Missing.esm").build();
    ZipBuilder::new().file("Orphan.esp", &plugin).write(&orphan);
    let wanted = with(&world, &json!({"engine": "original", "mod": [orphan]}));
    insta::assert_snapshot!(printed(&world, wanted), @r"
    raul setup: the Instance `main` in <root>/instances/main is made, and does not pass the check: 5 steps done
    raul setup: [error] Orphan.esp: its master Missing.esm is not in the Load order (loadorder.missing-master)
    raul setup: everything is kept: put right what the check names, and `raul setup --instance main --resume` checks again
    exit VerificationFailed
    ");
    insta::assert_snapshot!(printed(&world, restart()), @r"
    removed the Instance `main` from <root>/instances/main; `raul setup --instance main --game <folder>` starts again
    exit Ok
    ");
}
