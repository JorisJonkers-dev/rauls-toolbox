// SPDX-License-Identifier: GPL-3.0-only

//! The jobs of the Mod lists on a made-up Instance.

use std::path::PathBuf;

use nvdata_testkit::plugin_builder::PluginBuilder;
use raul_modlist::ModList;
use raul_modlist::library::write_text;
use serde_json::{Value, json};

use crate::instance::tests::World;

/// The start of a list, and one Mod of it.
const HEAD: &str = r#"
schema = "raul-modlist/1"
id = "made-up"
name = "Made up"
game = "fnv"
target = "vanilla"
plugins = "loot"
requires = ["fnv"]
"#;

/// A world that knows the list `made-up`, with these Mods.
fn world_with(mods: &str) -> World {
    let mut world = World::new();
    world.env.settings_file = Some(world.root().join("config/config.toml"));
    world.save_list(mods);
    world
}

impl World {
    /// Saves the list `made-up` with these Mods, as `raul modlist nexus --save` does.
    fn save_list(&self, mods: &str) -> PathBuf {
        let folder = self.root().join("config/collections");
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("made-up.toml");
        let list = ModList::parse(&format!("{HEAD}{mods}")).unwrap();
        write_text(&file, &list.to_text()).unwrap();
        file
    }

    /// What the command prints for a person.
    fn said(&self, path: &[&str], request: Value) -> String {
        self.ok(path, request).text
    }
}

/// The Mods of the world, a Mod that is not there with a page, one by hand, one that is switched off and one that a tool
/// makes.
const MODS: &str = r#"
[[groups]]
id = "looks"
title = "Looks"

[[mods]]
id = "alpha"
name = "Alpha"
source = { type = "manual" }

[[mods]]
id = "roads"
name = "Roads"
group = "looks"
version = "1.2"
plugins = ["Roads.esm"]
how = "take the main file"
source = { type = "nexus", game = "newvegas", mod = 7, file = 70, file_name = "Roads-7-1-2.zip" }

[[mods]]
id = "signs"
name = "Signs"
source = { type = "manual", note = "on an old disc" }

[[mods]]
id = "fog"
name = "Fog"
enabled = false
why_off = "does not fit the roads"
source = { type = "manual" }

[[mods]]
id = "far"
name = "Far view"
source = { type = "generated", tool = "lodwright" }
"#;

#[test]
fn the_lists_of_the_machine_are_shown_and_a_broken_one_says_why() {
    let world = world_with(MODS);
    let broken = world.root().join("config/collections/broken.toml");
    std::fs::write(broken, "schema = 1").unwrap();
    let done = world.ok(&["modlist", "list"], json!({}));
    let lists = done.value["lists"].as_array().unwrap();
    assert!(lists.len() > 2 && lists[0]["bundled"] == true);
    assert!(
        done.text.contains("made-up: Made up, 5 Mods"),
        "{}",
        done.text
    );
    assert!(
        done.text.contains("broken: cannot be read"),
        "{}",
        done.text
    );
    assert_eq!(done.verdict, raul_job::Verdict::Clean);
}

#[test]
fn a_list_is_shown_in_its_order_with_what_it_switches_off() {
    let world = world_with(MODS);
    let done = world.ok(&["modlist", "show"], json!({"list": "made-up"}));
    assert_eq!(done.value["mods"][1]["group"], "Looks");
    assert_eq!(
        done.text,
        "Made up (made-up): 5 Mods, 1 of them switched off by the list\n\
         needs Fallout: New Vegas\n   1. Alpha\n   2. Roads 1.2\n   3. Signs\n\
         \x20  4. Fog (switched off: does not fit the roads)\n   5. Far view"
    );
}

#[test]
fn a_list_is_found_by_its_name_or_in_a_file() {
    let world = world_with(MODS);
    let file = world.root().join("config/collections/made-up.toml");
    let show = ["modlist", "show"];
    let by_file = world.ok(&show, json!({"file": file}));
    assert_eq!(by_file, world.ok(&show, json!({"list": "made-up"})));
    let why = world.refused(&show, json!({"list": "made-up", "file": file}));
    assert!(why.contains("not both"), "{why}");
    let why = world.refused(&show, json!({}));
    assert!(why.contains("raul modlist list"), "{why}");
    let why = world.refused(&show, json!({"list": "lists/made-up.toml"}));
    assert!(
        why.contains("use --file") && why.contains("known: beautiful"),
        "{why}"
    );
    let why = world.refused(&show, json!({"list": "nothing"}));
    assert!(!why.contains("--file"), "{why}");
}

#[test]
fn a_plan_says_what_is_there_and_where_to_get_the_rest() {
    let world = world_with(MODS);
    let request = json!({"list": "made-up"});
    let done = world.ok(&["modlist", "plan"], request);
    assert_eq!(
        done.value["counts"],
        json!({"present": 1, "missing": 3, "skipped": 1})
    );
    assert_eq!(done.value["mods"][1]["state"], "missing");
    let get = &done.value["mods"][1]["get"];
    assert_eq!(
        (&get["how"], &get["file_id"]),
        (&json!("nexus"), &json!("70"))
    );
    assert_eq!(done.value["mods"][1]["id"], "roads");
    assert_eq!(
        done.text,
        "the Profile `Default` has 1 of the Mods of `made-up` and lacks 3; the list switches 1 off\n\
         \x20  2. Roads: https://www.nexusmods.com/newvegas/mods/7?tab=files&file_id=70, the file Roads-7-1-2.zip\n\
         \x20     take the main file\n\
         \x20  3. Signs: find it yourself; the list knows no page (on an old disc)\n\
         \x20  5. Far view: lodwright makes it when the other Mods are in"
    );
}

#[test]
fn a_master_that_is_not_there_is_named_with_the_mod_that_brings_it() {
    let world = world_with(MODS);
    let masters = ["modlist", "masters"];
    let clean = world.ok(&masters, json!({}));
    assert_eq!(clean.verdict, raul_job::Verdict::Clean, "{}", clean.text);
    let plugin = PluginBuilder::new().requires("Roads.esm").build();
    world.write("mods/Alpha/Alpha.esp", &plugin);
    let found = world.ok(&masters, json!({"list": "made-up"}));
    assert_eq!(found.verdict, raul_job::Verdict::Problem);
    assert_eq!(
        found.value["missing"],
        json!([{"master": "Roads.esm", "plugins": ["Alpha.esp"], "brought_by": "Roads"}])
    );
    assert_eq!(found.value["plugins"][0]["from"], "Alpha");
    let text = world.said(&masters, json!({}));
    assert!(text.contains("Roads.esm: needed by Alpha.esp"), "{text}");
    assert!(!text.contains("brings it"), "{text}");
}
