// SPDX-License-Identifier: GPL-3.0-only

//! The jobs of `raul profile versions` and `raul profile stable` on a made-up Instance.

use nvbase_jobs::Outcome;
use serde_json::{Value, json};

use crate::instance::tests::World;

const SAVE: [&str; 3] = ["profile", "versions", "save"];
const UPDATE: [&str; 3] = ["profile", "versions", "update"];
const DISCARD: [&str; 3] = ["profile", "versions", "discard"];
const REVERT: [&str; 3] = ["profile", "versions", "revert"];
const DELETE: [&str; 3] = ["profile", "versions", "delete"];
const RECORD: [&str; 3] = ["profile", "stable", "record"];
const SHOW: [&str; 3] = ["profile", "stable", "show"];
const BACK: [&str; 3] = ["profile", "stable", "revert"];

/// The Mods of the Profile that are enabled.
fn enabled(world: &World) -> Vec<String> {
    let done = world.ok(&["mods", "list"], json!({}));
    done.value["mods"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["state"] == "enabled")
        .map(|row| row["name"].as_str().unwrap().to_owned())
        .collect()
}

fn versions(world: &World) -> Value {
    world.ok(&["profile", "versions", "list"], json!({})).value
}

fn names(world: &World) -> Vec<String> {
    versions(world)["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["name"].as_str().unwrap().to_owned())
        .collect()
}

fn disable(world: &World, name: &str) {
    world.ok(&["mods", "disable"], json!({"mods": [name]}));
}

#[test]
fn a_saved_version_is_listed_with_what_it_holds_and_with_what_changed_since() {
    let world = World::new();
    let none = world.ok(&["profile", "versions", "list"], json!({}));
    assert_eq!(
        none.text,
        "the Profile `Default` has no saved version yet; save one with `raul profile versions save <name>`"
    );
    let plan = world.plan(&SAVE, json!({"name": " First "}));
    assert_eq!(
        plan.changes,
        ["save the Profile `Default` as the version `First`"]
    );
    let Outcome::Completed(done) = world.apply(&SAVE, plan) else {
        panic!("not applied");
    };
    assert!(!done.text.contains("undo"), "{}", done.text);
    let list = versions(&world);
    assert_eq!(
        (&list["current"], &list["changed"]),
        (&json!("First"), &json!(false))
    );
    let line = &list["versions"][0];
    assert_eq!(
        (
            &line["mods"],
            &line["enabled"],
            &line["current"],
            &line["stable"]
        ),
        (&json!(3), &json!(2), &json!(true), &json!(false))
    );
    assert!(line["plugins"].as_u64() > Some(1) && line["bytes"].as_u64() > Some(0));
    disable(&world, "Beta");
    let changed = world.ok(&["profile", "versions", "list"], json!({}));
    assert!(
        changed.text.starts_with(
            "the Profile `Default` is on the version `First` and changed since: modlist.txt changed"
        ),
        "{}",
        changed.text
    );
    assert!(
        changed.text.contains("\n* First  saved 20"),
        "{}",
        changed.text
    );
}

#[test]
fn a_name_that_is_taken_empty_or_too_long_is_refused() {
    let world = World::new();
    world.ok(&SAVE, json!({"name": "First"}));
    assert_eq!(
        world.refused(&SAVE, json!({"name": "FIRST"})),
        "a version called \"FIRST\" exists already. Pick another name"
    );
    world.refused(&SAVE, json!({"name": "  "}));
    world.refused(&SAVE, json!({"name": "x".repeat(61)}));
    assert_eq!(names(&world), ["First"]);
}

#[test]
fn discard_and_revert_put_the_lists_back_and_name_the_snapshot_that_undoes_it() {
    let world = World::new();
    assert_eq!(
        world.refused(&DISCARD, json!({})),
        "the Profile is not on a saved version yet; save it as one with `raul profile versions save <name>`"
    );
    world.ok(&SAVE, json!({"name": "Both"}));
    let nothing = world.ok(&DISCARD, json!({}));
    assert_eq!(nothing.text, "nothing to change");
    world.ok(&["profile", "stage"], json!({}));
    disable(&world, "Alpha");
    let plan = world.plan(&DISCARD, json!({}));
    assert!(
        plan.changes[0].starts_with("take the Profile `Default` back to the version `Both`: ")
            && plan.changes[0].contains("modlist.txt put back"),
        "{:?}",
        plan.changes
    );
    assert_eq!(
        plan.changes[1],
        "the state of now is kept as a new snapshot first"
    );
    let Outcome::Completed(done) = world.apply(&DISCARD, plan) else {
        panic!("not applied");
    };
    assert_eq!(enabled(&world), ["Alpha", "Beta"]);
    assert_eq!(
        world.text("staging/Default/data/textures/shared.txt"),
        "from alpha",
        "the Staging tree is built again"
    );
    let before = done.value["report"]["before"].as_str().unwrap();
    assert!(
        done.text
            .contains(&format!("`raul backup restore {before}`")),
        "{}",
        done.text
    );
    world.ok(&["backup", "restore"], json!({"id": before}));
    assert_eq!(enabled(&world), ["Beta"]);

    world.ok(&SAVE, json!({"name": "One"}));
    world.ok(&["mods", "remove"], json!({"name": "Gamma"}));
    let plan = world.plan(&REVERT, json!({"name": "both"}));
    assert!(
        plan.changes[1].ends_with("so they are missing: Gamma"),
        "{:?}",
        plan.changes
    );
    world.ok(&REVERT, json!({"name": "both"}));
    assert_eq!(versions(&world)["current"], "Both");
    assert_eq!(enabled(&world), ["Alpha", "Beta"]);
    assert_eq!(
        world.refused(&REVERT, json!({"name": "Nope"})),
        "the Profile has no version `Nope`; `raul profile versions list` shows those it has"
    );
}

#[test]
fn update_moves_the_version_and_does_not_quietly_replace_the_stable_setup() {
    let world = World::new();
    world.refused(&UPDATE, json!({}));
    world.ok(&SAVE, json!({"name": "Main"}));
    assert_eq!(world.ok(&UPDATE, json!({})).text, "nothing to change");
    disable(&world, "Beta");
    let plan = world.plan(&UPDATE, json!({}));
    assert_eq!(
        plan.changes[1],
        "what the version was before is gone for good"
    );
    world.ok(&UPDATE, json!({}));
    assert_eq!(versions(&world)["changed"], false);

    // Only the plugins change now: they are a part of the setup as the Mods are.
    world.ok(&RECORD, json!({}));
    assert_eq!(versions(&world)["versions"][0]["stable"], true);
    world.ok(&["plugins", "disable"], json!({"plugins": ["Alpha.esp"]}));
    let why = world.refused(&UPDATE, json!({}));
    assert!(why.contains("--replace-stable"), "{why}");
    let plan = world.plan(&UPDATE, json!({"replace_stable": true}));
    let kept = versions(&world)["versions"][0]["id"].clone();
    assert!(plan.changes[1].starts_with("it was the stable setup; the snapshot `"));
    world.ok(&UPDATE, json!({"replace_stable": true}));
    let list = versions(&world);
    assert_eq!(list["versions"][0]["stable"], false);
    assert_eq!(list["versions"][0]["id"], kept, "it is the same version");
}

#[test]
fn delete_removes_a_version_and_refuses_the_one_that_the_profile_is_on() {
    let world = World::new();
    world.ok(&SAVE, json!({"name": "Old"}));
    world.ok(&SAVE, json!({"name": "New"}));
    let why = world.refused(&DELETE, json!({"name": "New"}));
    assert!(
        why.starts_with("the Profile is on the version `New`"),
        "{why}"
    );
    let plan = world.plan(&DELETE, json!({"name": "old"}));
    assert!(
        plan.changes[0].starts_with("delete the version `Old` of the Profile `Default` for good"),
        "{:?}",
        plan.changes
    );
    assert_eq!(names(&world), ["Old", "New"], "a plan deletes nothing");
    world.ok(&DELETE, json!({"name": "old"}));
    assert_eq!(names(&world), ["New"]);
}

#[test]
fn a_plan_is_out_of_date_when_the_profile_changed_since() {
    let world = World::new();
    world.ok(&SAVE, json!({"name": "First"}));
    let save = world.plan(&SAVE, json!({"name": "Second"}));
    disable(&world, "Beta");
    assert!(world.out_of_date(&SAVE, save));
    let discard = world.plan(&DISCARD, json!({}));
    disable(&world, "Alpha");
    assert!(world.out_of_date(&DISCARD, discard));
    let record = world.plan(&RECORD, json!({}));
    world.ok(&["mods", "enable"], json!({"mods": ["Alpha"]}));
    assert!(world.out_of_date(&RECORD, record));
    assert_eq!(names(&world), ["First"]);
}

#[test]
fn the_stable_point_shows_the_changes_since_and_revert_undoes_them() {
    let world = World::new();
    let none = world.ok(&SHOW, json!({}));
    assert_eq!(
        none.text,
        "the Profile `Default` has no stable point yet; when it runs well, `raul profile stable record` records it"
    );
    world.refused(&BACK, json!({}));
    world.ok(&RECORD, json!({}));
    assert!(
        world
            .ok(&SHOW, json!({}))
            .text
            .ends_with("\nnothing changed since")
    );
    assert_eq!(world.ok(&BACK, json!({})).text, "nothing to change");

    disable(&world, "Alpha");
    disable(&world, "Beta");
    let shown = world.ok(&SHOW, json!({}));
    assert_eq!(shown.value["since"].as_array().unwrap().len(), 2);
    assert_eq!(shown.value["same_setup"], false);
    assert!(
        shown
            .text
            .contains("\n2 change(s) since; `raul profile stable revert`")
    );
    let plan = world.plan(&BACK, json!({}));
    assert_eq!(plan.changes.len(), 4, "{:?}", plan.changes);
    assert!(
        plan.changes[1].starts_with("undo the last change of the Mod list"),
        "{:?}",
        plan.changes
    );
    let Outcome::Completed(done) = world.apply(&BACK, plan) else {
        panic!("not applied");
    };
    assert_eq!(done.value["report"]["same_setup"], true);
    assert_eq!(enabled(&world), ["Alpha", "Beta"]);
}

#[test]
fn a_change_that_no_undo_reaches_is_said_and_not_taken_for_the_stable_setup() {
    let world = World::new();
    world.ok(&SAVE, json!({"name": "Both"}));
    disable(&world, "Beta");
    world.ok(&RECORD, json!({}));
    // Going back to a version is no change of the history.
    world.ok(&REVERT, json!({"name": "Both"}));
    assert_eq!(versions(&world)["versions"][0]["stable"], false);
    let shown = world.ok(&SHOW, json!({}));
    assert!(
        shown.text.contains("\nit cannot be taken back to that: "),
        "{}",
        shown.text
    );
    let why = world.refused(&BACK, json!({}));
    assert!(why.contains("`raul backup list`"), "{why}");
}

#[test]
fn a_change_of_another_profile_since_the_stable_point_is_refused() {
    let world = World::new();
    world.ok(&["profile", "create"], json!({"name": "Other"}));
    world.ok(&RECORD, json!({"profile": "Default"}));
    world.ok(
        &["mods", "adopt"],
        json!({"profile": "Other", "name": "Alpha"}),
    );
    let why = world.refused(&BACK, json!({"profile": "Default"}));
    assert!(why.starts_with("profile Other was changed since"), "{why}");
}
