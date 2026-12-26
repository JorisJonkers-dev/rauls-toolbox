// SPDX-License-Identifier: GPL-3.0-only

//! What the commands say about a list with the engine of this project. The numbers and names come from the data that Raul
//! carries, so a verdict that changes there changes here without an edit.

use nvmod_catalog::{Catalog, EngineMod, EngineMods, Verdict as Stands};

use super::*;

const SHOW: &[&str] = &["modlist", "show"];
const PLAN: &[&str] = &["modlist", "plan"];

/// A Mod of New Vegas with `verdict`, and its number at Nexus Mods.
fn known(verdict: Stands) -> (EngineMod, u64) {
    let mods = EngineMods::builtin().mods.into_iter();
    let mut mods = mods.filter(|one| one.stand.verdict == verdict);
    let found = mods.find_map(|one| {
        let number = *one.nexus.get("newvegas")?;
        Some((one, number))
    });
    found.unwrap()
}

/// A list with one Mod known by its number, one by its name, one plugin, and one that nobody knows.
fn four() -> (String, [String; 4]) {
    let (not_needed, number) = known(Stands::NotNeeded);
    let (original, _) = known(Stands::OnlyOriginal);
    let plugins = Catalog::builtin().plugins.into_iter();
    let mut plugins = plugins.filter(|one| {
        let named = EngineMods::builtin().by_name(&one.name).is_some();
        !named
            && one
                .nvengine
                .as_ref()
                .is_some_and(|stand| stand.verdict == Stands::NotNeeded)
    });
    let plugin = plugins.next().unwrap().name;
    let one = |id: &str, name: &str, source: &str| {
        format!("[[mods]]\nid = \"{id}\"\nname = \"{name}\"\nsource = {source}\n")
    };
    let nexus = format!("{{ type = \"nexus\", game = \"newvegas\", mod = {number} }}");
    let text = one("by-number", "Another name", &nexus)
        + &one("by-name", &original.name, "{ type = \"manual\" }")
        + &one("plugin", &plugin, "{ type = \"manual\" }")
        + &one("roads", "Roads", "{ type = \"manual\" }");
    let says = |stand: &nvmod_catalog::Stand| stand.says();
    let names = [
        says(&not_needed.stand),
        original.name.clone(),
        plugin,
        says(&original.stand),
    ];
    (text, names)
}

#[test]
fn each_mod_says_how_it_stands_with_our_engine_when_the_instance_is_played_with_it() {
    let (list, [not_needed, original, plugin, only_original]) = four();
    let world = world_with(&list);
    // The game of the player says nothing about it.
    let before = world.ok(SHOW, json!({"list": "made-up"}));
    assert_eq!(before.value.get("engine"), None);
    assert_eq!(before.value["mods"][0].get("engine"), None);
    assert!(!before.text.contains('['), "{}", before.text);

    world.ok(&["engine", "use"], json!({"engine": "nvengine"}));
    let done = world.ok(SHOW, json!({"list": "made-up"}));
    assert_eq!(
        done.value["engine"],
        json!({
            "engine": "nvengine",
            "counts": {"only with the original game": 1, "not needed": 2},
            "others": 1
        })
    );
    let mods = &done.value["mods"];
    assert_eq!(mods[0]["engine"]["verdict"], "not-needed");
    assert_eq!(mods[0]["engine"]["says"], json!(not_needed));
    assert_eq!(mods[1]["engine"]["verdict"], "only-original");
    assert_eq!(mods[2]["engine"]["verdict"], "not-needed");
    assert_eq!(mods[3].get("engine"), None);
    assert!(
        done.text.contains("   1. Another name [not needed]"),
        "{}",
        done.text
    );
    assert!(done.text.ends_with("   4. Roads"), "{}", done.text);

    let plan = world.ok(PLAN, json!({"list": "made-up"}));
    assert_eq!(plan.value["engine"], done.value["engine"]);
    for line in [
        "with `nvengine`, the engine of this Instance: 1 only with the original game, 2 not needed; Raul \
         knows nothing about the other 1",
        &format!("  [not needed] Another name: {not_needed}"),
        &format!("  [only with the original game] {original}: {only_original}"),
        &format!("  [not needed] {plugin}: "),
        "`raul play --engine original`",
    ] {
        assert!(plan.text.contains(line), "{line}\n{}", plan.text);
    }
}

#[test]
fn a_list_for_the_look_of_our_engine_says_which_setting_it_is_made_for() {
    let world = world_with("");
    let shown = |list: &str| world.ok(SHOW, json!({"list": list}));
    for list in ["beautiful", "beautiful-lite"] {
        let shown = shown(list);
        assert_eq!(shown.value["graphics"], json!({"style": "enhanced"}));
        assert!(
            shown.text.contains("graphics.style = enhanced"),
            "{}",
            shown.text
        );
    }
    for list in ["essentials", "vanilla-plus"] {
        assert_eq!(shown(list).value.get("graphics"), None);
    }
}

#[test]
fn an_instance_that_is_not_there_is_refused_only_when_it_was_named() {
    let mut world = world_with("");
    world.env.instances.clear();
    world.env.current_instance = None;
    assert_eq!(
        world
            .ok(SHOW, json!({"list": "essentials"}))
            .value
            .get("engine"),
        None
    );
    let why = world.refused(SHOW, json!({"list": "essentials", "instance": "nobody"}));
    assert!(why.contains("no Instance is called `nobody`"), "{why}");
}
