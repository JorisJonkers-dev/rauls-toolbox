// SPDX-License-Identifier: GPL-3.0-only

//! The jobs of the Mod lists on a made-up Instance.

#[cfg(test)]
use std::path::PathBuf;

use nvdata_testkit::plugin_builder::PluginBuilder;
use nvmod_instance::{Game, values};
use raul_modlist::ModList;
use raul_modlist::library::{read_list, write_text};
use serde_json::{Value, json};

use crate::instance::tests::World;

mod choices;
mod engine;
mod fill;
mod get;
mod import;
mod install;
mod layers;
mod nexus;
mod shelf;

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
    nvbase_files::skip_flushes();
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

#[test]
fn a_profile_becomes_a_list_that_can_be_read_back_and_the_instance_stays_as_it_is() {
    let world = world_with(MODS);
    let meta = b"[General]\nmodid=9\nfileid=90\nversion=2.0\ninstallationFile=Alpha-9-2-0.zip\n";
    world.write("mods/Alpha/meta.ini", meta);
    let answers = br#"{"answers": {"Look/Style": ["Red"]}}"#;
    world.write("mods/Alpha/.nvmod/fomod-answers.json", answers);
    let file = world.root().join("mine.toml");
    let before = nvmod_testkit::snapshot(&world.folder());
    let export = ["modlist", "export"];

    let printed = world.said(&export, json!({}));
    assert!(printed.contains("schema = \"raul-modlist/1\""), "{printed}");
    assert_eq!(world.plan(&export, json!({})).changes, [""; 0]);

    let request = json!({"output": file, "id": "mine", "name": "Mine"});
    let plan = world.plan(&export, request.clone());
    assert!(plan.changes[0].contains("the list `mine` with 3 Mods"));
    assert!(!plan.changes[0].contains("in the place of"));
    let done = world.ok(&export, request.clone());
    assert!(done.text.contains("Beta, Gamma") || done.text.contains("Gamma, Beta"));
    assert_eq!(nvmod_testkit::snapshot(&world.folder()), before);

    let list = read_list(&file).unwrap();
    assert_eq!((list.id.as_str(), list.name.as_str()), ("mine", "Mine"));
    // The Mod with the highest priority goes in last.
    let names: Vec<&str> = list.mods.iter().map(|entry| entry.name.as_str()).collect();
    assert_eq!(names, ["Gamma", "Beta", "Alpha"]);
    assert!(!list.mods[0].enabled && list.mods[2].enabled);
    let choices = list.mods[2].fomod.as_ref().unwrap();
    assert_eq!(choices.answers()["Look/Style"], ["Red"]);
    assert_eq!(list.mods[2].version.as_deref(), Some("2.0"));

    let plan = world.plan(&export, request);
    assert!(plan.changes[0].ends_with("in the place of the file that is there"));
    let why = world.refused(&export, json!({"profile": "Nobody"}));
    assert!(why.contains("Nobody"), "{why}");
}

/// `mods.modlist.picks_in_list` and `staging.asset_groups.picks_as_rules`.
#[test]
fn an_export_carries_the_picks_as_a_group_and_a_mod_and_never_a_file() {
    let world = world_with(MODS);
    world.write("mods/Alpha/textures/landscape/made-up.dds", b"made up");
    world.ok(
        &["picks", "set"],
        json!({"group": "roads", "name": "Alpha"}),
    );
    let export = ["modlist", "export"];
    let file = world.root().join("mine.toml");
    let done = world.ok(&export, json!({"output": file}));
    assert!(
        done.text
            .contains("with 3 Mods and 1 pick(s) of a group of files"),
        "{}",
        done.text
    );
    let picks = &read_list(&file).unwrap().picks;
    assert_eq!(
        (picks[0].group.as_str(), picks[0].mod_id.as_str()),
        ("roads", "alpha")
    );
    assert_eq!(picks.len(), 1);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(!text.contains("made-up.dds"), "{text}");

    world.ok(&["mods", "remove"], json!({"name": "Alpha"}));
    let why = world.refused(&export, json!({}));
    assert!(
        why.contains("Alpha") && why.contains("raul picks clear"),
        "{why}"
    );
}

#[test]
fn an_export_of_fallout_3_is_a_list_for_fallout_3_and_other_lists_are_refused_there() {
    let mut world = World::of(Game::Fallout3);
    world.env.settings_file = Some(world.root().join("config/config.toml"));
    // A number of Nexus Mods without the game counts for the game of the Instance.
    let meta = b"[General]\nmodid=9\nfileid=90\ninstallationFile=Alpha-9-2-0.zip\n";
    world.write("mods/Alpha/meta.ini", meta);
    // Tale of Two Wastelands is played in New Vegas, so here this is only a Mod with that name.
    let mods = "profiles/Default/modlist.txt";
    let with_it = format!("+Tale of Two Wastelands\r\n{}", world.text(mods));
    world.write(mods, with_it.as_bytes());
    world.write("mods/Tale of Two Wastelands/readme.txt", b"synthetic");
    let folder = world.root().join("config").join("collections");
    std::fs::create_dir_all(&folder).unwrap();
    let mine = json!({"output": folder.join("mine.toml"), "id": "mine", "name": "Mine"});
    world.ok(&["modlist", "export"], mine);
    let list = read_list(&folder.join("mine.toml")).unwrap();
    assert_eq!(list.game.values().game, Game::Fallout3);
    assert_eq!(list.requires, ["fo3"]);
    let text = list.to_text();
    assert!(text.contains("game = \"fallout3\""), "{text}");

    world.ok(&["modlist", "plan"], json!({"list": "mine"}));
    world.save_list(MODS);
    for path in
        ["plan", "install", "enable", "fetch", "fill", "watch"].map(|verb| ["modlist", verb])
    {
        let why = world.refused(&path, json!({"list": "made-up"}));
        for game in Game::ALL {
            assert!(why.contains(values(game).name), "{path:?}: {why}");
        }
    }
}

#[test]
fn a_list_of_fallout_3_is_refused_by_an_instance_of_new_vegas() {
    let world = world_with("");
    let of_fallout3 = HEAD
        .replace("game = \"fnv\"", "game = \"fo3\"")
        .replace("id = \"made-up\"", "id = \"far\"");
    let file = world
        .root()
        .join("config")
        .join("collections")
        .join("far.toml");
    std::fs::write(file, of_fallout3).unwrap();
    let why = world.refused(&["modlist", "plan"], json!({"list": "far"}));
    assert!(
        why.starts_with(
            "the list `far` is for Fallout 3, and this Instance is one of Fallout: New Vegas."
        ),
        "{why}"
    );
}

#[test]
fn an_export_keeps_what_the_list_it_came_from_says_of_a_choice() {
    let world = world_with(
        r#"
[[mods]]
id = "alpha"
name = "Alpha"
source = { type = "manual" }
[[mods.fomod.choices]]
step = "Look"
group = "Style"
options = [{ name = "Red", why = "fits the roads" }]
"#,
    );
    let answers = br#"{"answers": {"Look/Style": ["Red"], "Look/Size": ["Big"]}}"#;
    world.write("mods/Alpha/.nvmod/fomod-answers.json", answers);
    let text = world.said(&["modlist", "export"], json!({"notes": "made-up"}));
    assert!(text.contains("why = \"fits the roads\""), "{text}");
    assert!(text.contains("name = \"Big\""), "{text}");
}

#[test]
fn an_export_says_whose_answers_it_cannot_read() {
    let world = world_with(MODS);
    world.write("mods/Alpha/.nvmod/fomod-answers.json", b"{\"answers\": {");
    let request = json!({"output": world.root().join("mine.toml")});
    let export = ["modlist", "export"];
    let plan = world.plan(&export, request.clone());
    assert!(plan.changes[0].contains("cannot be read"), "{plan:?}");
    let done = world.ok(&export, request);
    assert_eq!(done.value["damaged"], json!(["Alpha"]));
    assert!(
        done.text
            .contains("cannot be read, so the list has none for them: Alpha")
    );
}
