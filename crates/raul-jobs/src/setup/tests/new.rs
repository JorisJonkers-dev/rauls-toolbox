// SPDX-License-Identifier: GPL-3.0-only

//! `raul setup --folder`: the first Instance of a machine whose settings know none.

#[cfg(test)]
use nvbase_fetch::{FetchError, Step as Fetched};

use super::rules::source;
use super::*;
use crate::on_instance::new::tests::{listed, read_again, settings};
use crate::play::tests::with_programs;

/// A machine as [`machine`], on which Raul never ran.
fn never_seen() -> World {
    let mut world = machine();
    world.env.settings_file = Some(world.root().join("config").join("config.toml"));
    read_again(&mut world);
    world
}

/// `request`, for a new Instance `main` in the folder that [`World`] looks at.
fn new(world: &World, mut request: Value) -> Value {
    request["instance"] = json!("main");
    request["folder"] = json!(world.folder());
    request
}

fn main() -> (Vec<String>, Option<String>) {
    (vec!["main".to_owned()], Some("main".to_owned()))
}

#[test]
fn one_setup_makes_the_first_instance_and_the_game_can_be_played() {
    let mut world = never_seen();
    let mut wanted = new(&world, two_mods(&world));
    wanted["engine"] = json!("original");
    let plan = world.plan(SETUP, wanted);
    let shown = lines(&world, &plan);
    assert_eq!(
        shown[0],
        "add the Instance `main` in <root>/instances/main to the settings (<root>/config/config.toml), as the current one"
    );
    assert!(shown[1].starts_with("make the Instance `main` in <root>/instances/main "));
    let Outcome::Completed(done) = world.apply(SETUP, plan) else {
        panic!("not applied");
    };
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert_eq!(listed(&world), main());
    read_again(&mut world);
    let (world, _) = with_programs(world, Outcome::Completed(0), None);
    let to_play = lines(&world, &world.plan(&["play"], json!({})));
    let starts = |line: &String| line.starts_with("start the game with `original`");
    assert!(to_play.iter().any(starts), "{to_play:#?}");
}

#[test]
fn a_setup_that_ends_in_its_first_step_leaves_the_settings_as_they_were() {
    let world = never_seen();
    let request = new(&world, an_import(&world));
    let file = world.env.settings_file.clone().unwrap();
    let mine = "# mine\n[backup]\nautomatic = false\n";
    fs::create_dir(file.parent().unwrap()).unwrap();
    fs::write(&file, mine).unwrap();
    let in_the_first = |event: &Event| event.label.starts_with("step 1 of ") && event.done == 1;
    let (ended, _) = stop_when(&world, request.clone(), in_the_first);
    assert_eq!(ended, Outcome::Cancelled);
    assert_eq!(settings(&world), mine);
    assert!(!world.folder().exists());
    // And so does one that does not get the rules to sort by, which it needs before the first step.
    let mut without = request.clone();
    without.as_object_mut().unwrap().remove("masterlist");
    let refused = Fetched::Fails(FetchError::Refused(403));
    let job = setup_with(&world.env, &source(&world, vec![refused])).unwrap();
    let ended = job.run(without, &mut NoProgress, &CancelToken::new());
    let Outcome::Failed(failure) = ended else {
        panic!("there are no rules: {ended:?}");
    };
    assert!(failure.summary.contains("403"), "{failure}");
    assert_eq!(settings(&world), mine);
    assert!(!world.folder().exists());
    assert_eq!(world.ok(SETUP, request).verdict, Verdict::Clean);
    assert!(settings(&world).starts_with(mine), "the rest stays");
}

#[test]
fn a_setup_that_stops_later_stays_in_the_settings_and_goes_on_by_its_name() {
    let mut world = never_seen();
    let request = new(&world, two_mods(&world));
    stopped_after(&world, request.clone(), 2);
    assert_eq!(listed(&world), main());
    // The same command again says how to go on.
    let why = world.refused(SETUP, request);
    assert!(why.contains("--resume"), "{why}");
    read_again(&mut world);
    let done = world.ok(SETUP, json!({"instance": "main", "resume": true}));
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    assert_eq!(with_state(&done, "done-before").len(), 2);
}

#[test]
fn a_resume_and_a_restart_take_no_folder_and_name_none() {
    let world = never_seen();
    for more in [resume(), restart()] {
        let Outcome::Failed(failure) = world.run(SETUP, new(&world, more.clone())) else {
            panic!("there is nothing to go on with");
        };
        assert_eq!(failure.kind, FailureKind::Invalid, "{failure}");
        let why = world.refused(SETUP, with_name(more));
        assert!(!why.contains("--folder"), "{why}");
    }
    let why = world.refused(SETUP, with_name(request(&world)));
    assert!(why.contains("--instance \"main\" --folder "), "{why}");
}

fn with_name(mut request: Value) -> Value {
    request["instance"] = json!("main");
    request
}

#[test]
fn what_a_first_step_left_behind_is_no_instance_to_keep() {
    let world = never_seen();
    let left = world.env.instances.first().cloned();
    assert_eq!(left, None);
    let instance = KnownInstance {
        name: "main".to_owned(),
        folder: world.folder(),
    };
    assert!(!stays(&world.env, &instance), "there is nothing");
    NvmodInstance::create(&world.folder(), &world.game()).unwrap();
    assert!(!stays(&world.env, &instance), "no step has ended");
    let held = world.env.lock(&world.folder(), "sort").unwrap();
    assert!(stays(&world.env, &instance), "it is of another command");
    drop(held);
    assert!(!stays(&world.env, &instance));
}

#[test]
fn a_setup_of_fallout_3_is_played_by_its_own_engine_and_nv_rs_and_the_package_of_ttw_are_refused() {
    let world = machine_of(Game::Fallout3);
    let before = snapshot(&world.game());
    let mut nv_rs = two_mods(&world);
    nv_rs["engine"] = json!("nv-rs");
    let why = world.refused(SETUP, nv_rs);
    assert!(
        why.starts_with("nv-rs does not play Fallout 3") && why.contains("--engine original"),
        "{why}"
    );
    let mut ttw = request(&world);
    ttw["package"] = json!(world.root().join("made-up.mpi"));
    let Outcome::Failed(failure) = world.run(SETUP, ttw) else {
        panic!("Tale of Two Wastelands is played in New Vegas");
    };
    assert_eq!(failure.kind, FailureKind::Invalid, "{failure}");
    assert!(failure.summary.contains("--fallout3"), "{failure}");

    let done = world.ok(SETUP, two_mods(&world));
    assert_eq!(done.verdict, Verdict::Clean, "{}", done.text);
    let instance = NvmodInstance::open(&world.folder()).unwrap();
    assert_eq!(instance.game().game, Game::Fallout3);
    let status = world.ok(&["engine", "status"], json!({}));
    assert_eq!(status.value["engine"], "original");
    let order = world.text("profiles/Default/loadorder.txt");
    assert!(order.contains("Fallout3.esm\n"), "{order}");
    assert_eq!(snapshot(&world.game()), before, "the copy is only read");
}
