// SPDX-License-Identifier: GPL-3.0-only

//! A saved list is deleted and comes back.

use super::*;

const DELETE: &[&str] = &["modlist", "delete"];
const RESTORE: &[&str] = &["modlist", "restore"];
const LIST: &[&str] = &["modlist", "list"];

fn saved(world: &World, name: &str) {
    saved_as(world, name, "Made up");
}

/// The saved list `name`, that calls itself `title`.
fn saved_as(world: &World, name: &str, title: &str) {
    let text = format!(
        "schema = \"raul-modlist/1\"\nid = \"{name}\"\nname = \"{title}\"\ngame = \"fnv\"\ntarget = \"vanilla\"\n\
         plugins = \"loot\"\n"
    );
    let folder = world
        .env
        .settings_file
        .as_ref()
        .unwrap()
        .with_file_name("collections");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{name}.toml")), text).unwrap();
}
/// Whether the machine has the saved list `name`.
fn has(world: &World, name: &str) -> bool {
    let lists = world.ok(LIST, json!({})).value["lists"].clone();
    let mut lists = lists.as_array().unwrap().iter();
    lists.any(|list| list["id"] == name && list["bundled"] == false)
}

#[test]
fn a_saved_list_is_deleted_after_a_plan_and_comes_back() {
    let world = world_with("");
    saved(&world, "tiny");
    let plan = world.plan(DELETE, json!({"list": "tiny"}));
    assert_eq!(
        plan.changes,
        ["delete the saved list `tiny` (`Made up`, 0 Mods)"]
    );
    assert!(has(&world, "tiny"), "a plan deletes nothing");
    let done = world.ok(DELETE, json!({"list": "tiny"}));
    assert!(
        done.text.ends_with("`raul modlist restore tiny`"),
        "{}",
        done.text
    );
    assert!(!has(&world, "tiny"));
    let lists = world.ok(LIST, json!({}));
    assert_eq!(lists.value["deleted"], json!(["tiny"]));
    assert!(
        lists.text.ends_with("brings one back: tiny"),
        "{}",
        lists.text
    );
    let plan = world.plan(RESTORE, json!({"list": "tiny"}));
    assert_eq!(plan.changes, ["put the deleted list `tiny` back"]);
    world.ok(RESTORE, json!({"list": "tiny"}));
    assert!(has(&world, "tiny"));
}

#[test]
fn what_cannot_go_or_come_back_is_refused_and_says_why() {
    let world = world_with("");
    assert!(
        world
            .refused(DELETE, json!({"list": "essentials"}))
            .contains("Raul carries")
    );
    assert_eq!(
        world.refused(DELETE, json!({"list": "nope"})),
        "no Mod list is called `nope` (known: made-up)"
    );
    saved(&world, "tiny");
    world.ok(DELETE, json!({"list": "tiny"}));
    saved(&world, "tiny");
    assert!(
        world
            .refused(RESTORE, json!({"list": "tiny"}))
            .contains("again")
    );
    let plan = world.plan(DELETE, json!({"list": "tiny"}));
    assert_eq!(
        plan.changes.len(),
        2,
        "the earlier one goes for good, and the plan says it"
    );
    // Another list has nothing to do with it; another one of this name was never in the plan.
    saved(&world, "other");
    saved_as(&world, "tiny", "Made up later");
    assert!(world.out_of_date(DELETE, plan));
    assert!(has(&world, "tiny"));
    let plan = world.plan(DELETE, json!({"list": "tiny"}));
    saved(&world, "another");
    let done = world.apply(DELETE, plan);
    assert!(matches!(done, nvbase_jobs::Outcome::Completed(_)));
}
