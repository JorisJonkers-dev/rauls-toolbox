// SPDX-License-Identifier: GPL-3.0-only

//! Lists that are based on other lists, in the commands.

use super::install::{INSTALL, empty_profile, five, with_plugin};
use super::*;

const SHOW: &[&str] = &["modlist", "show"];
const EXPORT: &[&str] = &["modlist", "export"];

/// Saves the list `mine`, which is based on `made-up`, with this rest.
fn mine(world: &World, rest: &str) -> PathBuf {
    let file = world.root().join("config/collections/mine.toml");
    let text = format!(
        "schema = \"raul-modlist/1\"\nid = \"mine\"\nname = \"Mine\"\nbased_on = [\"made-up\"]\n{rest}"
    );
    std::fs::write(&file, text).unwrap();
    file
}

/// `mine` takes `Signs` out, changes `Roads`, and adds `Lamps` behind `Alpha`.
const REST: &str = r#"
[[removes]]
mod = "signs"
why = "too many of them"
[[overrides]]
mod = "roads"
version = "2.0"
[[mods]]
id = "lamps"
after = "alpha"
name = "Lamps"
source = { type = "manual", url = "https://example.invalid/lamps" }
"#;

#[test]
fn a_list_on_another_one_is_shown_whole_with_the_list_that_each_mod_is_from() {
    let world = world_with(MODS);
    let file = mine(&world, REST);
    let done = world.ok(SHOW, json!({"list": "mine"}));
    assert_eq!(
        done.text,
        "Mine (mine): 5 Mods, 1 of them switched off by the list\n\
         needs Fallout: New Vegas\n\
         the lists that it is made of, the lowest first:\n\
         \x20 Made up (made-up): adds 5 Mods\n\
         \x20 Mine (mine): adds 1 Mods, changes roads\n\
         \x20   without Signs: too many of them\n\
         \x20  1. Alpha (from `made-up`)\n   2. Lamps\n   3. Roads 2.0 (from `made-up`)\n\
         \x20  4. Fog (from `made-up`) (switched off: does not fit the roads)\n   5. Far view (from `made-up`)"
    );
    assert_eq!(done.value["mods"][2]["changed_by"], json!(["mine"]));
    assert_eq!(done.value["mods"][0].get("changed_by"), None);
    assert_eq!(done.value["layers"][1]["based_on"], json!(["made-up"]));
    // The same from a file anywhere, and the list below stays as it is.
    let elsewhere = world.root().join("elsewhere.toml");
    std::fs::rename(&file, &elsewhere).unwrap();
    assert_eq!(world.ok(SHOW, json!({"file": elsewhere})).text, done.text);
    let below = world.ok(SHOW, json!({"list": "made-up"}));
    assert_eq!(below.value["mods"].as_array().unwrap().len(), 5);

    std::fs::rename(&elsewhere, &file).unwrap();
    let lists = world.said(&["modlist", "list"], json!({}));
    assert!(
        lists.contains("mine: Mine, 5 Mods, based on made-up"),
        "{lists}"
    );
    assert!(
        lists.contains("beautiful: Beautiful, 332 Mods, based on vanilla-plus and beautiful-lite"),
        "{lists}"
    );
    let plan = world.said(&["modlist", "plan"], json!({"list": "mine"}));
    assert!(plan.contains("3. Roads (from `made-up`): https"), "{plan}");
    assert!(plan.contains("2. Lamps: https"), "{plan}");
}

#[test]
fn a_player_puts_a_layer_on_a_list_that_raul_carries() {
    let world = world_with("");
    let file = world.root().join("own.toml");
    let text = "schema = \"raul-modlist/1\"\nid = \"own\"\nname = \"Own\"\nbased_on = [\"essentials\"]\n\
                [[removes]]\nmod = \"gone-since\"\nwhy = \"old\"\n\
                [[mods]]\nid = \"lamps\"\nname = \"Lamps\"\nsource = { type = \"manual\" }\n";
    std::fs::write(&file, text).unwrap();
    let done = world.ok(SHOW, json!({"file": file}));
    assert_eq!(done.value["mods"][48]["id"], "lamps");
    assert_eq!(done.value["mods"][0]["from"], "essentials");
    assert_eq!(done.value["ttw"], true);
    // Raul came with a newer list since, and the layer goes on.
    assert!(
        done.text.contains("takes out `gone-since`"),
        "{}",
        done.text
    );

    std::fs::write(&file, text.replace("essentials", "nobody")).unwrap();
    let why = world.refused(SHOW, json!({"file": file}));
    assert!(why.contains("is based on `nobody`"), "{why}");
}

#[test]
fn a_list_that_others_are_based_on_is_deleted_with_a_warning() {
    let world = world_with(MODS);
    mine(&world, "");
    let delete = ["modlist", "delete"];
    let plan = world.plan(&delete, json!({"list": "made-up"}));
    assert!(
        plan.changes[1].ends_with("until it is back: mine"),
        "{plan:?}"
    );
    world.ok(&delete, json!({"list": "made-up"}));
    let why = world.refused(SHOW, json!({"list": "mine"}));
    assert!(why.contains("there is no list of that name"), "{why}");
    world.ok(&["modlist", "restore"], json!({"list": "made-up"}));
    assert_eq!(world.ok(SHOW, json!({"list": "mine"})).value["id"], "mine");
}

#[test]
fn an_install_puts_the_mods_of_all_layers_in_and_says_where_each_is_from() {
    let world = empty_profile(&five());
    for name in ["Signs", "Roads", "Lamps"] {
        let file = format!("downloads/{name}.zip");
        world.write(&file, &with_plugin(name));
    }
    let rest = "[[removes]]\nmod = \"paint\"\nwhy = \"too red\"\n\
                [[mods]]\nid = \"lamps\"\nafter = \"signs\"\nname = \"Lamps\"\n\
                source = { type = \"manual\", file_name = \"Lamps.zip\" }\n";
    mine(&world, rest);
    let request = json!({"list": "mine", "no_sort": true});
    let plan = world.plan(&INSTALL, request.clone());
    let says = plan.changes.join("\n");
    assert!(
        says.contains("install 3 Mod(s)") && says.contains("bring 2 from `made-up`"),
        "{says}"
    );
    let done = world.ok(&INSTALL, request);
    let went = done.value["went_in"].as_array().unwrap();
    let went: Vec<(&str, &Value)> = went
        .iter()
        .map(|one| (one["id"].as_str().unwrap(), &one["from"]))
        .collect();
    assert_eq!(
        went,
        [
            ("signs", &json!("made-up")),
            ("lamps", &Value::Null),
            ("roads", &json!("made-up"))
        ]
    );
    assert!(
        done.text.contains("Signs (from `made-up`)"),
        "{}",
        done.text
    );
    assert!(!world.folder().join("mods").join("Paint").exists());
}

#[test]
fn a_profile_is_written_as_a_layer_on_the_list_that_it_came_from() {
    let world = world_with(MODS);
    let file = world.root().join("config/collections/layer.toml");
    let request = json!({"output": file, "id": "layer", "based_on": "made-up"});
    let plan = world.plan(EXPORT, request.clone());
    assert!(
        plan.changes[1].contains("takes out 2 Mod(s) of `made-up`"),
        "{plan:?}"
    );
    let done = world.ok(EXPORT, request);
    assert_eq!(done.value["takes_out"], json!(["Roads", "Signs"]));
    let whole = world.ok(SHOW, json!({"list": "layer"}));
    let mods = whole.value["mods"].as_array().unwrap();
    let names: Vec<&str> = mods
        .iter()
        .map(|one| one["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["Gamma", "Beta", "Alpha", "Fog", "Far view"]);
    assert_eq!(mods[2]["from"], "made-up");
    let why = world.refused(EXPORT, json!({"based_on": "made-up", "id": "made-up"}));
    assert!(why.ends_with("--id gives it another name"), "{why}");
    let why = world.refused(EXPORT, json!({"based_on": "nobody"}));
    assert!(why.contains("nobody"), "{why}");
}
