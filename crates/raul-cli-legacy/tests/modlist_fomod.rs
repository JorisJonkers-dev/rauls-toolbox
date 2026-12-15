// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul modlist install` with a collection's FOMOD choices (ADR-0034), on a synthetic Instance, a synthetic list and a
//! synthetic FOMOD archive. No game or mod data is used.
#![allow(clippy::disallowed_methods)] // the tests run the built binary
use raul_testkit::{covers, ids};

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use nvdata_testkit::plugin_builder::PluginBuilder;
use nvdata_testkit::{TempDir, write_file};
use nvmod_testkit::{BaseBuilder, ZipBuilder};
use serde_json::Value;

/// The installer: the step "Extras" comes first here, the list names "Look" first, so matching is by name only.
const MODULE: &[u8] = br#"<config><moduleName>Chooser</moduleName>
<installSteps order="Explicit">
 <installStep name="Extras"><optionalFileGroups order="Explicit">
  <group name="Bits" type="SelectAny"><plugins order="Explicit">
   <plugin name="Sound"><description>A sound</description>
    <files><file source="sound.txt" destination="sound.txt"/></files>
    <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
   <plugin name="Patch"><description>A patch</description>
    <files><file source="patch.txt" destination="patch.txt"/></files>
    <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
  </plugins></group>
 </optionalFileGroups></installStep>
 <installStep name="Look"><optionalFileGroups order="Explicit">
  <group name="Style" type="SelectExactlyOne"><plugins order="Explicit">
   <plugin name="Plain"><description>The plain one</description>
    <files><file source="plain.txt" destination="style.txt"/></files>
    <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
   <plugin name="Fancy"><description>The fancy one</description>
    <files><file source="fancy.txt" destination="style.txt"/></files>
    <typeDescriptor><type name="Optional"/></typeDescriptor></plugin>
  </plugins></group>
 </optionalFileGroups></installStep>
</installSteps></config>"#;

fn list(style: &str) -> String {
    format!(
        r#"
schema = "raul-modlist/1"
id = "picks"
name = "Picks"
game = "fnv"
target = "vanilla"
plugins = "loot"

[[groups]]
id = "looks"
title = "Looks"

[[mods]]
id = "chooser"
name = "Chooser"
group = "looks"
source = {{ type = "nexus", game = "newvegas", mod = 100, file = 7, file_name = "Chooser.zip" }}

[mods.fomod]
message = "Set up for the collection's look."

[[mods.fomod.choices]]
step = "Look"
group = "Style"
[[mods.fomod.choices.options]]
name = "{style}"
why = "Matches the rest."
locked = true
reason = "The collection's textures expect it."

[[mods.fomod.choices]]
step = "extras"
group = "bits"
[[mods.fomod.choices.options]]
name = "patch"

[[mods]]
id = "plain-mod"
name = "Plain Mod"
source = {{ type = "nexus", game = "newvegas", mod = 200, file = 8, file_name = "Plain Mod.zip" }}
"#
    )
}

struct Fixture {
    root: TempDir,
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

impl Fixture {
    fn new(label: &str, style: &str) -> Fixture {
        let f = Fixture {
            root: TempDir::new(label),
        };
        let base = f.path("FalloutNV");
        BaseBuilder::steam()
            .exe_version([1, 4, 0, 525])
            .write(&base);
        write_file(
            &base,
            "Data/FalloutNV.esm",
            &PluginBuilder::master().build(),
        );
        let inst = f.path("instance");
        f.ok(&["init", "--base", s(&base), "--instance", s(&inst)]);
        f.ok(&["profile", "create", "--instance", s(&inst)]);
        std::fs::create_dir_all(f.path("Downloads")).unwrap();
        ZipBuilder::new()
            .file("fomod/ModuleConfig.xml", MODULE)
            .file("plain.txt", b"plain")
            .file("fancy.txt", b"fancy")
            .file("patch.txt", b"patch")
            .file("sound.txt", b"sound")
            .write(&f.path("Downloads/Chooser.zip"));
        ZipBuilder::new()
            .file("Plain.esp", &PluginBuilder::new().build())
            .write(&f.path("Downloads/Plain Mod.zip"));
        std::fs::write(f.path("picks.toml"), list(style)).unwrap();
        f
    }

    fn path(&self, p: &str) -> PathBuf {
        self.root.path().join(p)
    }

    fn raul(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_raul-legacy"))
            .args(args)
            .env("RAUL_CONFIG_DIR", self.path("config"))
            .env("NVMOD_STATE_DIR", self.path("state"))
            .output()
            .expect("raul runs")
    }

    fn ok(&self, args: &[&str]) -> Output {
        let out = self.raul(args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        out
    }

    fn install(&self, extra: &[&str]) -> (Output, Value) {
        let (list, inst, dl) = (
            self.path("picks.toml"),
            self.path("instance"),
            self.path("Downloads"),
        );
        let mut args = vec![
            "modlist",
            "install",
            s(&list),
            "--instance",
            s(&inst),
            "--downloads",
            s(&dl),
            "--no-sort",
            "--json",
        ];
        args.extend_from_slice(extra);
        let out = self.raul(&args);
        let doc = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
        (out, doc)
    }

    /// The files of the Mod `name`, relative, sorted, without nvmod's own records.
    fn files(&self, name: &str) -> Vec<String> {
        let root = self.path("instance/mods").join(name);
        let mut out = Vec::new();
        let mut stack = vec![root.clone()];
        while let Some(dir) = stack.pop() {
            for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let p = e.path();
                let rel = p
                    .strip_prefix(&root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                if rel.starts_with(".nvmod") || rel == "meta.ini" {
                    continue;
                }
                if p.is_dir() {
                    stack.push(p);
                } else {
                    out.push(rel);
                }
            }
        }
        out.sort();
        out
    }
}

fn step<'a>(doc: &'a Value, id: &str) -> &'a Value {
    doc["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == id)
        .unwrap_or_else(|| panic!("no step {id}: {doc}"))
}

#[test]
fn the_recommended_choices_install_the_files_they_pick_without_asking() {
    covers(&[ids::mods::fomod::RECOMMENDED]);
    let f = Fixture::new("fomod-recommended", "Fancy");
    let (out, doc) = f.install(&[]);
    assert!(out.status.success(), "{out:?}");
    let chooser = step(&doc, "chooser");
    assert_eq!(chooser["result"], "installed", "{doc}");
    assert_eq!(chooser["choices"], "recommended");
    assert_eq!(step(&doc, "plain-mod")["result"], "installed");
    assert_eq!(f.files("Chooser"), ["patch.txt", "style.txt"]);
    let style = std::fs::read_to_string(f.path("instance/mods/Chooser/style.txt")).unwrap();
    assert_eq!(style, "fancy");
    let state = std::fs::read_to_string(f.path("instance/.raul/modlist-state.json")).unwrap();
    assert!(state.contains("\"choices\": \"recommended\""), "{state}");
    // Installed as recommended: the plan marks no Mod as custom.
    let plan = f.ok(&[
        "modlist",
        "plan",
        s(&f.path("picks.toml")),
        "--instance",
        s(&f.path("instance")),
        "--json",
    ]);
    let plan: Value = serde_json::from_slice(&plan.stdout).unwrap();
    assert_eq!(plan["custom_choices"], serde_json::json!([]));
}

#[test]
fn a_stale_option_asks_the_person_says_why_and_the_rest_installs() {
    covers(&[ids::mods::fomod::STALE]);
    let f = Fixture::new("fomod-stale", "Shiny");
    let (out, doc) = f.install(&[]);
    assert!(
        out.status.success(),
        "waiting for answers is not a failure: {out:?}"
    );
    let chooser = step(&doc, "chooser");
    assert_eq!(chooser["result"], "needs-answers");
    let why = chooser["why"].as_str().unwrap();
    assert!(
        why.contains("`Shiny`") && why.contains("Look/Style"),
        "{why}"
    );
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("Chooser waits for your choices"),
        "the mismatch is logged: {out:?}"
    );
    assert_eq!(step(&doc, "plain-mod")["result"], "installed");
    assert!(
        !f.path("instance/mods/Chooser").exists(),
        "nothing is guessed"
    );
}

#[test]
fn ask_leaves_every_fomod_for_the_person_and_only_with_answers_installs_one_as_custom() {
    covers(&[ids::mods::fomod::UNANSWERED]);
    let f = Fixture::new("fomod-ask", "Fancy");
    let (out, doc) = f.install(&["--fomod", "ask"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(step(&doc, "chooser")["result"], "needs-answers");
    assert!(step(&doc, "chooser")["why"].is_string());
    let answers = f.path("answers.json");
    std::fs::write(
        &answers,
        r#"{"answers":{"Look/Style":["Plain"],"Extras/Bits":["Patch"]}}"#,
    )
    .unwrap();
    let (out, doc) = f.install(&["--only", "chooser", "--answers", s(&answers)]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        doc["steps"].as_array().unwrap().len(),
        1,
        "only the one Mod"
    );
    assert_eq!(step(&doc, "chooser")["choices"], "custom");
    let style = std::fs::read_to_string(f.path("instance/mods/Chooser/style.txt")).unwrap();
    assert_eq!(style, "plain");
    // Installed through the person's own answers, the Mod still goes into its group on the Installed page.
    let modlist = std::fs::read_to_string(f.path("instance/profiles/Default/modlist.txt"))
        .unwrap_or_default();
    let lines: Vec<&str> = modlist.lines().map(str::trim).collect();
    let at = |name: &str| lines.iter().position(|l| *l == name);
    let (mod_at, sep_at) = (
        at("+Chooser"),
        at("-Looks_separator").or(at("+Looks_separator")),
    );
    assert!(
        matches!((mod_at, sep_at), (Some(m), Some(g)) if m < g
            && !lines[m + 1..g].iter().any(|l| l.ends_with("_separator"))),
        "Chooser sits right above the Looks separator:\n{modlist}"
    );
    let plan = f.ok(&[
        "modlist",
        "plan",
        s(&f.path("picks.toml")),
        "--instance",
        s(&f.path("instance")),
        "--json",
    ]);
    let plan: Value = serde_json::from_slice(&plan.stdout).unwrap();
    assert_eq!(plan["custom_choices"], serde_json::json!(["chooser"]));
    // The export carries the choices, with the collection's notes for the options still chosen.
    let exported = f.ok(&[
        "modlist",
        "export",
        "--instance",
        s(&f.path("instance")),
        "--notes",
        s(&f.path("picks.toml")),
    ]);
    let text = String::from_utf8_lossy(&exported.stdout);
    assert!(text.contains("[mods.fomod]"), "{text}");
    assert!(text.contains("name = \"Plain\""), "{text}");
    assert!(text.contains("Set up for the collection's look."), "{text}");
    assert!(
        !text.contains("locked = true"),
        "Plain was not the locked option: {text}"
    );
}

#[test]
fn a_list_with_choices_goes_through_toml_and_back() {
    let f = Fixture::new("fomod-roundtrip", "Fancy");
    let list =
        raul_modlist::ModList::parse(&std::fs::read_to_string(f.path("picks.toml")).unwrap())
            .unwrap();
    let again = raul_modlist::ModList::parse(&list.to_toml().unwrap()).unwrap();
    assert_eq!(again, list);
    let c = list.mods[0].fomod.as_ref().unwrap();
    assert!(c.choices[0].options[0].locked);
    assert!(list.mods[1].fomod.is_none());
}

impl Fixture {
    /// `raul modlist choices picks.toml ... --json` with `extra`.
    fn choices(&self, extra: &[&str]) -> (Output, Value) {
        let (list, inst, dl) = (
            self.path("picks.toml"),
            self.path("instance"),
            self.path("Downloads"),
        );
        let mut args = vec![
            "modlist",
            "choices",
            s(&list),
            "--instance",
            s(&inst),
            "--downloads",
            s(&dl),
            "--json",
        ];
        args.extend_from_slice(extra);
        let out = self.raul(&args);
        let doc = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
        (out, doc)
    }
}

#[test]
fn choices_lists_the_installer_mods_with_their_source_and_check_flags_a_missing_option() {
    covers(&[ids::mods::fomod::CHOICES]);
    let f = Fixture::new("choices-list", "Shiny");
    let (out, doc) = f.choices(&[]);
    assert!(out.status.success(), "{out:?}");
    let mods = doc["mods"].as_array().unwrap();
    assert_eq!(mods.len(), 1, "only the Mod whose installer asks: {doc}");
    assert_eq!(mods[0]["id"], "chooser");
    assert_eq!(mods[0]["state"], "baked");
    assert_eq!(mods[0]["source"], "collection");
    assert_eq!(mods[0]["message"], "Set up for the collection's look.");
    let (out, doc) = f.choices(&["--check"]);
    assert!(out.status.success(), "{out:?}");
    let problems = doc["mods"][0]["problems"].as_array().unwrap();
    assert!(
        problems
            .iter()
            .any(|p| p["kind"] == "missing-option" && p["group"] == "Look/Style"),
        "{doc}"
    );
}

#[test]
fn a_mods_steps_show_every_option_with_what_is_chosen_and_why() {
    covers(&[ids::mods::fomod::CHOICES]);
    let f = Fixture::new("choices-steps", "Fancy");
    let (out, doc) = f.choices(&["--mod", "chooser"]);
    assert!(out.status.success(), "{out:?}");
    let steps = doc["steps"].as_array().unwrap();
    let names: Vec<&str> = steps.iter().map(|s| s["step"].as_str().unwrap()).collect();
    assert_eq!(names, ["Extras", "Look"]);
    let style = &steps[1]["groups"][0];
    assert_eq!(style["source"], "baked");
    let fancy = style["options"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["name"] == "Fancy")
        .unwrap();
    assert_eq!(fancy["chosen"], true);
    assert_eq!(fancy["why"], "Matches the rest.");
    assert_eq!(fancy["lock"]["conflict"], false);
    assert_eq!(fancy["description"], "The fancy one");
}

#[test]
fn an_edit_saves_the_profiles_choice_marks_the_mod_custom_and_installs_and_reinstalls_with_it() {
    covers(&[ids::mods::fomod::EDIT]);
    let f = Fixture::new("choices-set", "Fancy");
    let before = std::fs::read_to_string(f.path("picks.toml")).unwrap();
    let answers = f.path("mine.json");
    std::fs::write(
        &answers,
        r#"{"answers":{"Extras/Bits":["Patch"],"Look/Style":["Plain"]}}"#,
    )
    .unwrap();
    let (out, doc) = f.choices(&["--mod", "chooser", "--set", s(&answers)]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(doc["custom"], true);
    assert_eq!(
        std::fs::read_to_string(f.path("picks.toml")).unwrap(),
        before,
        "the list itself is never written"
    );
    let saved =
        std::fs::read_to_string(f.path("instance/.raul/choices/Default/picks.toml")).unwrap();
    assert!(saved.contains("Owner's choice"), "{saved}");
    let (_, doc) = f.choices(&[]);
    assert_eq!(doc["mods"][0]["state"], "custom");
    assert_eq!(doc["mods"][0]["source"], "profile");

    // An install takes the Profile's choice.
    let (out, _) = f.install(&[]);
    assert!(out.status.success(), "{out:?}");
    let style = || std::fs::read_to_string(f.path("instance/mods/Chooser/style.txt")).unwrap();
    assert_eq!(style(), "plain");

    // Back to the collection's choice, and Reinstall puts it in place.
    let (out, doc) = f.choices(&["--mod", "chooser", "--clear"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(doc["cleared"], true);
    let (out, doc) = f.choices(&["--mod", "chooser", "--reinstall"]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(doc["reinstalled"], true);
    assert_eq!(style(), "fancy");
}
