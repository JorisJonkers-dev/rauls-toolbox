// SPDX-License-Identifier: GPL-3.0-only

#[cfg(test)]
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvbase_fetch::{ScriptedFetcher, Step};
use nvbase_jobs::{Failure, FailureKind, Outcome};
use nvdata_testkit::plugin_builder::PluginBuilder;
use raul_drivers::addons::{known, plugin::synthetic_plugin};
use raul_job::{Face, Shell, Verdict};
use serde_json::{Value, json};

use crate::instance::tests::World;
use crate::play::tests::{Pretend, with_programs};
use crate::{Env, registry};

const BODY: &[u8] = b"a made-up tool";

fn sha(bytes: &[u8]) -> String {
    Sha256::of(bytes).to_hex()
}

/// The made-up Instance on a machine whose lock file pins `pinned` with a checksum and `loose` without one, which
/// fetches [`BODY`] `times` times, and whose programs end with `code`.
fn world(times: usize, code: i32) -> (World, Arc<Pretend>, Value) {
    let (mut world, programs) = with_programs(World::new(), Outcome::Completed(code), None);
    world.env.tools = Some(world.root().join("store"));
    let steps = (0..times).map(|_| Step::file(BODY));
    world.env.fetcher = Some(Arc::new(ScriptedFetcher::new(steps)));
    let lock = world.root().join("lock.toml");
    let text = format!(
        "schema_version = 1\n\
         [[tool]]\nname = \"pinned\"\nversion = \"2\"\nkind = \"third-party\"\n\
         [tool.assets.any]\nurl = \"https://example.test/pinned\"\nsha256 = \"{}\"\n\
         [[tool]]\nname = \"loose\"\nversion = \"3\"\nkind = \"third-party\"\n\
         [tool.assets.any]\nurl = \"https://example.test/loose\"\n",
        sha(BODY)
    );
    std::fs::write(&lock, text).unwrap();
    (world, programs, json!(lock))
}

/// The command that `why` offers to a person in a terminal, with the path of the lock file as `LOCK`.
fn offered(why: &Failure, lock: &Value) -> String {
    let registry = registry(&Env::default()).unwrap();
    let first = registry.first(why, Face::Cli).unwrap();
    let path = Shell::here().word(lock.as_str().unwrap()).unwrap();
    first.line(Shell::here()).unwrap().replace(&path, "LOCK")
}

#[test]
fn a_pinned_tool_is_fetched_once_and_run_with_its_checksum() {
    let (world, programs, lock) = world(1, 0);
    let fetch = &["tools", "fetch"];
    let request = json!({"tool": "pinned", "lock": lock});
    let run = json!({"tool": "pinned", "lock": lock, "args": ["--version"]});
    let Outcome::Failed(why) = world.run(&["tools", "run"], run.clone()) else {
        panic!("the run did not fail")
    };
    assert_eq!(why.summary, "pinned 2 is not downloaded yet");
    assert_eq!(offered(&why, &lock), "raul tools fetch --lock LOCK pinned");
    let plan = world.plan(fetch, request.clone());
    assert_eq!(
        plan.changes,
        ["download pinned 2 from https://example.test/pinned"]
    );
    let done = world.ok(fetch, request.clone());
    assert!(
        done.text.starts_with("downloaded: pinned 2 is at "),
        "{}",
        done.text
    );
    assert_eq!(done.value["sha256"], sha(BODY));
    // The script has one answer, so a second fetch from the network would fail the test.
    assert_eq!(world.plan(fetch, request.clone()).changes.len(), 0);
    assert_eq!(world.ok(fetch, request).value["fetched"], false);

    let ran = world.ok(&["tools", "run"], run);
    assert_eq!(ran.text, "pinned ended with exit code 0");
    let asked = programs.asked.lock().unwrap();
    assert_eq!(asked[0].args, ["--version"]);
    assert_eq!(asked[0].sha256, Some(sha(BODY)));
    assert!(!asked[0].whole_env);
}

#[test]
fn a_tool_that_ends_badly_is_a_problem_and_a_stored_file_that_changed_is_never_run() {
    let (world, programs, lock) = world(1, 7);
    let request = json!({"tool": "pinned", "lock": lock});
    let done = world.ok(&["tools", "fetch"], request.clone());
    let sound = world.ok(&["tools", "verify"], json!({"lock": lock}));
    assert_eq!(sound.verdict, Verdict::Clean, "{}", sound.text);
    let ran = world.ok(&["tools", "run"], request.clone());
    assert_eq!(ran.verdict, Verdict::Problem);
    assert_eq!(
        ran.text,
        "pinned ended with exit code 7: a made-up complaint"
    );
    std::fs::write(done.value["path"].as_str().unwrap(), b"another file").unwrap();
    let states = json!({"lock": lock});
    let list = world.ok(&["tools", "list"], states.clone());
    let verify = world.ok(&["tools", "verify"], states);
    assert_eq!(
        (list.verdict, verify.verdict),
        (Verdict::Clean, Verdict::Unverified)
    );
    assert_eq!(list.value["tools"][0]["state"], "corrupt");
    assert_eq!(list.text, verify.text);
    let Outcome::Failed(failure) = world.run(&["tools", "run"], request) else {
        panic!("a tool with another checksum was run");
    };
    assert_eq!(failure.kind, FailureKind::Corrupt);
    assert_eq!(programs.asked.lock().unwrap().len(), 1);
}

#[test]
fn a_tool_runs_as_long_as_it_takes_or_as_long_as_the_person_says() {
    let (world, programs, lock) = world(1, 0);
    let request = |limit: Option<u64>| json!({"tool": "pinned", "lock": lock, "time_limit": limit});
    world.ok(&["tools", "fetch"], json!({"tool": "pinned", "lock": lock}));
    world.ok(&["tools", "run"], request(None));
    world.ok(&["tools", "run"], request(Some(90)));
    let limits: Vec<_> = programs
        .asked
        .lock()
        .unwrap()
        .iter()
        .map(|asked| asked.time_limit)
        .collect();
    assert_eq!(limits, [None, Some(std::time::Duration::from_secs(90))]);
    let why = world.refused(&["tools", "run"], request(Some(0)));
    assert!(why.contains("so it was not started"), "{why}");
}

#[test]
fn a_tool_without_a_checksum_waits_until_a_person_confirms_one() {
    let (world, _, lock) = world(5, 0);
    let request = json!({"tool": "loose", "lock": lock});
    for word in ["fetch", "run"] {
        let Outcome::Failed(why) = world.run(&["tools", word], request.clone()) else {
            panic!("nobody confirmed a checksum")
        };
        // The person compares the checksum, so it is not given here.
        assert_eq!(offered(&why, &lock), "raul tools trust --lock LOCK loose 3");
    }
    let trust = &["tools", "trust"];
    let ask = |sha256: Option<String>| json!({"tool": "loose", "tool_version": "3", "sha256": sha256, "lock": lock});
    let shown = match world.run(trust, ask(None)) {
        Outcome::Failed(failure) => failure.summary,
        other => panic!("{other:?}"),
    };
    assert!(
        shown.contains(&format!("--sha256 {}", sha(BODY))),
        "{shown}"
    );
    assert!(!world.folder().join("tools.trust.toml").exists());
    let Outcome::Failed(wrong) = world.run(trust, ask(Some("00".repeat(32)))) else {
        panic!("another checksum was recorded");
    };
    assert_eq!(wrong.kind, FailureKind::Corrupt);
    let done = world.ok(trust, ask(Some(sha(BODY))));
    assert!(
        done.text
            .starts_with("done: recorded loose 3 with SHA-256 ")
    );
    assert!(world.text("tools.trust.toml").contains(&sha(BODY)));
    assert_eq!(
        world.ok(&["tools", "fetch"], request).value["fetched"],
        true
    );
}

#[test]
fn the_tools_of_raul_itself_are_listed_and_an_unknown_one_is_refused() {
    let (mut world, _, _) = world(0, 0);
    let listed = world.ok(&["tools", "list"], json!({}));
    assert!(listed.text.contains("loot-rs"), "{}", listed.text);
    let why = world.refused(&["tools", "fetch"], json!({"tool": "loot-rs"}));
    assert!(why.contains("is not downloaded"), "{why}");
    let why = world.refused(&["tools", "fetch"], json!({"tool": "nope"}));
    assert!(why.contains("pins no tool called `nope`"), "{why}");
    let why = world.refused(&["tools", "list"], json!({"instance": "nope"}));
    assert!(why.contains("no Instance is called `nope`"), "{why}");
    world.env.tools = None;
    world.refused(&["tools", "list"], json!({}));
}

#[test]
fn an_add_on_is_made_when_its_plugin_is_active_and_stays_off_when_it_was_turned_off() {
    let world = World::new();
    let addon = known().remove(0);
    let (list, apply) = (&["addons", "list"], &["addons", "apply"]);
    let state = |done: &raul_job::Done| done.value["addons"][0]["status"].clone();
    assert_eq!(state(&world.ok(list, json!({}))), "not_needed");
    assert_eq!(world.plan(apply, json!({})).changes.len(), 0);

    let model = addon.records[0].model.as_str();
    let plugin = synthetic_plugin(
        &["FalloutNV.esm"],
        &[("ACTI", 0x0100_0801, "MadeUp", model)],
    );
    world.write(&format!("mods/Alpha/{}", addon.trigger_plugin), &plugin);
    let names = json!({"plugins": [addon.trigger_plugin]});
    world.ok(&["plugins", "enable"], names);
    let plan = world.plan(apply, json!({}));
    assert_eq!(
        plan.changes,
        [format!(
            "bring `{}` up to date with `{}` in the Profile `Default`",
            addon.name, addon.trigger_plugin
        )]
    );
    let done = world.ok(apply, json!({}));
    assert_eq!(state(&done), "added", "{}", done.text);
    let folder = world.folder().join("mods").join(&addon.name);
    assert!(folder.join(&addon.plugin).is_file());
    assert_eq!(state(&world.ok(apply, json!({}))), "up_to_date");

    world.ok(&["mods", "disable"], json!({"mods": [addon.name]}));
    let done = world.ok(apply, json!({}));
    assert_eq!(state(&done), "turned_off", "{}", done.text);
    world.ok(&["mods", "remove"], json!({"name": addon.name}));
    assert_eq!(state(&world.ok(apply, json!({}))), "turned_off");
    assert!(!folder.exists(), "a removed one is not made again");
}

#[test]
fn an_add_on_goes_right_above_its_mod_and_its_plugin_after_the_last_master() {
    let world = World::new();
    let addon = known().remove(0);
    let trigger = addon.trigger_plugin.as_str();
    let model = addon.records[0].model.as_str();
    let plugin = synthetic_plugin(
        &["FalloutNV.esm"],
        &[("ACTI", 0x0100_0801, "MadeUp", model)],
    );
    world.write(&format!("mods/Alpha/{trigger}"), &plugin);
    let later = PluginBuilder::master().build();
    world.write("mods/Alpha/Later.esm", &later);
    let names = json!({"plugins": [trigger, "Later.esm"]});
    world.ok(&["plugins", "enable"], names);
    world.ok(
        &["plugins", "move"],
        json!({"name": "Later.esm", "after": trigger}),
    );
    world.ok(&["addons", "apply"], json!({}));
    let next = |file: &str, name: &str| {
        let file = world.folder().join("profiles").join("Default").join(file);
        let text = std::fs::read_to_string(file).unwrap();
        let mut lines = text.lines().map(|l| l.trim_start_matches(['+', '-', '*']));
        lines.find(|l| *l == name).expect("it is listed");
        lines.next().unwrap_or_default().to_owned()
    };
    assert_eq!(next("modlist.txt", &addon.name), "Alpha");
    assert_eq!(next("loadorder.txt", trigger), "Later.esm");
    assert_eq!(next("loadorder.txt", "Later.esm"), addon.plugin);
}

#[test]
fn an_add_on_follows_a_change_of_its_plugin_and_goes_off_and_on_with_it() {
    let world = World::new();
    let addon = known().remove(0);
    let trigger = addon.trigger_plugin.as_str();
    let model = addon.records[0].model.as_str();
    let write = |name: &str| {
        let plugin = synthetic_plugin(&["FalloutNV.esm"], &[("ACTI", 0x0100_0801, name, model)]);
        world.write(&format!("mods/Alpha/{trigger}"), &plugin);
    };
    let apply = || {
        let done = world.ok(&["addons", "apply"], json!({}));
        let state = &done.value["addons"][0];
        (state["status"].clone(), state["enabled"].clone())
    };
    write("MadeUp");
    let names = json!({"plugins": [trigger]});
    world.ok(&["plugins", "enable"], names.clone());
    assert_eq!(apply(), (json!("added"), json!(true)));
    write("OtherName");
    assert_eq!(apply(), (json!("updated"), json!(true)));
    assert_eq!(apply(), (json!("up_to_date"), json!(true)));
    world.ok(&["mods", "disable"], json!({"mods": ["Alpha"]}));
    assert_eq!(apply(), (json!("not_needed"), json!(false)));
    world.ok(&["mods", "enable"], json!({"mods": ["Alpha"]}));
    world.ok(&["plugins", "enable"], names);
    assert_eq!(apply(), (json!("updated"), json!(true)));
}

#[test]
fn an_add_on_that_cannot_be_made_is_a_problem_that_says_why() {
    let world = World::new();
    let addon = known().remove(0);
    world.write(&format!("mods/Alpha/{}", addon.trigger_plugin), b"made up");
    let names = json!({"plugins": [addon.trigger_plugin]});
    world.ok(&["plugins", "enable"], names);
    world.write(&format!("mods/{}/own.txt", addon.name), b"the player's");
    let done = world.ok(&["addons", "apply"], json!({}));
    assert_eq!(done.verdict, Verdict::Problem);
    assert!(
        done.text.contains("that raul did not make"),
        "{}",
        done.text
    );
}
