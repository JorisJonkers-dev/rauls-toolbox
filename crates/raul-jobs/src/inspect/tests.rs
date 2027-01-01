// SPDX-License-Identifier: GPL-3.0-only

#[cfg(test)]
use nvbase_jobs::{FailureKind, Outcome};
use nvdata_testkit::PeBuilder;
use nvdata_testkit::plugin_builder::{PluginBuilder, ScdaBuilder};
use nvmod_testkit::capabilities_json;
use serde_json::json;

use crate::instance::tests::World;

const PE: &[&str] = &["inspect", "pe"];
const USAGE: &[&str] = &["inspect", "nvse-usage"];
const CATALOG: &[&str] = &["inspect", "catalog"];

#[test]
fn pe_says_what_a_dll_is_and_a_file_that_is_none_is_damaged() {
    let world = World::new();
    world.write("made.dll", &PeBuilder::nvse_plugin().build());
    let program = PeBuilder::exe()
        .versions([1, 2, 3, 4], [5, 6, 7, 8])
        .large_address_aware(true);
    world.write("made.exe", &program.build());
    world.write("made.txt", b"made up");
    let at = |name: &str| json!({"file": world.folder().join(name)});
    let dll = world.ok(PE, at("made.dll"));
    assert_eq!(dll.value["report"]["is_dll"], true);
    let plugin = "\n  script extender plugin: query yes, load yes, version not exported\n";
    assert!(dll.text.contains(plugin), "{}", dll.text);
    let exe = world.ok(PE, at("made.exe"));
    for line in [
        "large address aware: yes",
        "file version: 1.2.3.4",
        "product version: 5.6.7.8",
        "script extender plugin: no",
    ] {
        assert!(exe.text.contains(&format!("\n  {line}\n")), "{}", exe.text);
    }
    assert!(world.refused(PE, at("none.dll")).contains("cannot be read"));
    let Outcome::Failed(failure) = world.run(PE, at("made.txt")) else {
        panic!("a text was inspected as a program");
    };
    assert_eq!(failure.kind, FailureKind::Corrupt);
}

#[test]
fn catalog_lists_what_provides_each_plugin_and_what_the_installed_nv_rs_has() {
    let mut world = World::new();
    let shown = world.ok(CATALOG, json!({}));
    assert_ne!(shown.value["plugins"], json!([]));
    assert!(
        shown
            .text
            .contains("what the installed nv-rs has is not known")
    );
    let folder = nvmod_instance::NvmodInstance::open_read_only(&world.folder()).unwrap();
    let file = folder.nv_rs_capabilities();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, capabilities_json(&[("made", "Made Up", 2, 5)])).unwrap();
    let shown = world.ok(CATALOG, json!({"instance": "main"}));
    let line = "the installed nv-rs has 2 of the 5 commands of Made Up";
    assert!(shown.text.ends_with(line), "{}", shown.text);
    world.refused(CATALOG, json!({"instance": "nope"}));
    // The catalogue is there without an Instance too.
    world.env.instances.clear();
    world.env.current_instance = None;
    assert_eq!(
        world.ok(CATALOG, json!({})).value["nv_rs_unknown"],
        json!(null)
    );
}

#[test]
fn nvse_usage_counts_the_calls_of_the_active_plugins_in_the_staging_tree() {
    let world = World::new();
    let Outcome::Failed(why) = world.run(USAGE, json!({})) else {
        panic!("the run did not fail without prepared mods")
    };
    assert_eq!(why.first.unwrap().job, "profile_stage");
    let script = ScdaBuilder::new().call(0x1401).call(0x1401).call(0x2201);
    let plugin = PluginBuilder::new().script(script.build(), "made-up text");
    world.write("mods/Alpha/Alpha.esp", &plugin.build());
    world.ok(&["profile", "stage"], json!({}));
    world.write("names.tsv", b"1401\tMadeOne\n");
    let names = world.folder().join("names.tsv");
    let done = world.ok(USAGE, json!({"names": names}));
    let calls = "0x1401 xnvse MadeOne: 2 calls, in nv-rs: unchecked, from Alpha.esp\n\
                 0x2201 jip-ln: 1 call, in nv-rs: unchecked, from Alpha.esp";
    assert!(done.text.ends_with(calls), "{}", done.text);
    assert!(!done.text.contains("made-up text"));
    assert_eq!(done.value["profile"], "Default");
    let why = world.refused(USAGE, json!({"names": world.folder().join("none.tsv")}));
    assert!(why.contains("list of names"), "{why}");
}

#[test]
fn nvse_usage_names_a_plugin_that_could_not_be_read_whole() {
    let world = World::new();
    let script = || ScdaBuilder::new().call(0x1401).build();
    let plugin = PluginBuilder::new().script(script(), "made-up text");
    let plugin = plugin.script(script(), "made-up text").build();
    world.write("mods/Alpha/Alpha.esp", &plugin[..plugin.len() - 1]);
    world.ok(&["profile", "stage"], json!({}));
    let done = world.ok(USAGE, json!({}));
    // The made-up master of the game is no whole plugin either.
    let in_part = done.value["plugins_read_in_part"].as_array().unwrap();
    let part = in_part.iter().find(|part| part["plugin"] == "Alpha.esp");
    let place = &part.unwrap()["ended_early"];
    let line = format!(
        "not read whole, so its counts are too low: Alpha.esp: the reading ended early, at byte {}: {}\n",
        place["at"],
        place["why"].as_str().unwrap()
    );
    assert!(done.text.contains(&line), "{}", done.text);
}
