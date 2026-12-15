// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul modlist install` on a synthetic Instance and a synthetic list. No game or mod data is used.
#![allow(clippy::disallowed_methods)] // the tests run the built binary
use raul_testkit::{covers, ids};

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use nvdata_testkit::plugin_builder::PluginBuilder;
use nvdata_testkit::{TempDir, write_file};
use nvmod_testkit::BaseBuilder;
use serde_json::Value;

const LIST: &str = r#"
schema = "raul-modlist/1"
id = "tiny"
name = "Tiny"
game = "fnv"
target = "vanilla"
plugins = "loot"

[[mods]]
id = "alpha"
name = "Alpha"
source = { type = "nexus", game = "newvegas", mod = 100, file = 7, file_name = "Alpha.7z" }
[[mods]]
id = "beta"
name = "Beta"
source = { type = "nexus", game = "newvegas", mod = 200, file_name = "Beta.7z", uploaded = 1700000000 }
[[mods]]
id = "gamma"
name = "Gamma"
source = { type = "manual", note = "ask the author" }
[[mods]]
id = "delta"
name = "Delta"
enabled = false
why_off = "replaced"
source = { type = "manual" }
"#;

struct Fixture {
    root: TempDir,
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

impl Fixture {
    /// An Instance with the Profile `Default` and the Mod `Alpha` installed.
    fn new(label: &str) -> Fixture {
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
        write_file(
            &f.path("src/Alpha"),
            "Alpha.esp",
            &PluginBuilder::new().build(),
        );
        f.ok(&[
            "install",
            s(&f.path("src/Alpha")),
            "--instance",
            s(&inst),
            "--name",
            "Alpha",
        ]);
        std::fs::write(f.path("tiny.toml"), LIST).unwrap();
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
}

/// Write a 7z archive of `files` at `path`, making its folder.
fn make_7z(path: &Path, files: &[(&str, &[u8])]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut writer = sevenz_rust2::ArchiveWriter::create(path).unwrap();
    for (name, data) in files {
        writer
            .push_archive_entry(sevenz_rust2::ArchiveEntry::new_file(name), Some(*data))
            .unwrap();
    }
    writer.finish().unwrap();
}

fn text(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn install(f: &Fixture, extra: &[&str]) -> Output {
    let (list, inst, dl) = (f.path("tiny.toml"), f.path("instance"), f.path("Downloads"));
    let mut args = vec![
        "modlist",
        "install",
        s(&list),
        "--instance",
        s(&inst),
        "--downloads",
        s(&dl),
        "--no-sort",
    ];
    args.extend_from_slice(extra);
    f.raul(&args)
}

fn modlist_txt(f: &Fixture) -> String {
    std::fs::read_to_string(f.path("instance/profiles/Default/modlist.txt")).unwrap_or_default()
}

#[test]
fn install_puts_the_mod_whose_archive_is_in_the_downloads_folder_into_the_profile() {
    covers(&[ids::mods::install::FROM_DOWNLOADS]);
    let f = Fixture::new("modlist-install-one");
    make_7z(&f.path("Downloads/Beta.7z"), &[("Beta.esp", b"x")]);
    let out = install(&f, &[]);
    assert!(out.status.success(), "{out:?}");
    let t = text(&out);
    assert!(t.contains("installed: Beta <- Beta.7z"), "{t}");
    assert!(t.contains("No archive for these"), "{t}");
    assert!(modlist_txt(&f).contains("Beta"), "{}", modlist_txt(&f));
    assert!(f.path("instance/.raul/modlist-state.json").is_file());
}

#[test]
fn a_dry_run_says_what_would_be_installed_and_writes_nothing() {
    covers(&[ids::mods::install::PREVIEW]);
    let f = Fixture::new("modlist-install-dry");
    make_7z(&f.path("Downloads/Beta.7z"), &[("Beta.esp", b"x")]);
    let before = modlist_txt(&f);
    let out = install(&f, &["--dry-run"]);
    assert!(out.status.success(), "{out:?}");
    assert!(text(&out).contains("would-install: Beta"), "{}", text(&out));
    assert_eq!(modlist_txt(&f), before);
    assert!(!f.path("instance/.raul/modlist-state.json").exists());
}

#[test]
fn the_json_report_names_each_step_and_its_result() {
    let f = Fixture::new("modlist-install-json");
    make_7z(&f.path("Downloads/Beta.7z"), &[("Beta.esp", b"x")]);
    let out = install(&f, &["--json"]);
    assert!(out.status.success(), "{out:?}");
    let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(doc["steps"][0]["name"], "Beta");
    assert_eq!(doc["steps"][0]["result"], "installed");
}

#[test]
fn with_progress_each_mod_has_a_line_as_it_begins_and_ends_before_the_document() {
    let f = Fixture::new("modlist-install-progress");
    make_7z(&f.path("Downloads/Beta.7z"), &[("Beta.esp", b"x")]);
    let out = install(&f, &["--json", "--progress"]);
    assert!(out.status.success(), "{out:?}");
    let t = text(&out);
    let lines: Vec<Value> = t
        .lines()
        .take_while(|l| l.contains("\"stream\":\"modlist-install\""))
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 2, "{t}");
    assert_eq!(lines[0]["event"], "mod");
    assert_eq!(lines[0]["name"], "Beta");
    assert_eq!(lines[0]["index"], 1);
    assert_eq!(lines[0]["of"], 1);
    assert_eq!(lines[1]["result"], "installed");
    assert_eq!(lines[1]["installed"], 1);
    let rest: String = t.lines().skip(2).collect::<Vec<_>>().join("\n");
    let doc: Value = serde_json::from_str(&rest).unwrap();
    assert_eq!(doc["steps"][0]["result"], "installed");
    let dry = install(&f, &["--json", "--progress", "--dry-run"]);
    assert!(
        serde_json::from_slice::<Value>(&dry.stdout).is_ok(),
        "a dry run prints only its document"
    );
}

#[test]
fn without_an_instance_the_install_is_refused() {
    let f = Fixture::new("modlist-install-none");
    let list = f.path("tiny.toml");
    let out = f.raul(&["modlist", "install", s(&list)]);
    assert_eq!(out.status.code(), Some(i32::from(raul_cli_legacy::REFUSED)));
}

/// A collection that builds Tale of Two Wastelands from the person's own files, on the TTW target.
const TTW_LIST: &str = r#"
schema = "raul-modlist/1"
id = "wasteland"
name = "Wasteland"
game = "fnv"
target = "ttw"
plugins = "loot"

[[mods]]
id = "ttw"
name = "Tale of Two Wastelands"
source = { type = "tool", tool = "ttwright" }
[[mods]]
id = "gamma"
name = "Gamma"
source = { type = "manual", note = "ask the author" }
"#;

/// The Instance of `Fixture::new` with no Profile at all: a fresh Instance before its first profile.
fn bare(label: &str) -> Fixture {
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
    f.ok(&[
        "init",
        "--base",
        s(&base),
        "--instance",
        s(&f.path("instance")),
    ]);
    std::fs::write(f.path("tiny.toml"), LIST).unwrap();
    f
}

#[test]
fn a_collection_goes_onto_a_new_profile_named_after_it_when_the_instance_has_none() {
    covers(&[ids::mods::collections::NEW_PROFILE]);
    let f = bare("modlist-install-new-profile");
    make_7z(&f.path("Downloads/Beta.7z"), &[("Beta.esp", b"x")]);
    let out = install(&f, &[]);
    assert!(out.status.success(), "{out:?}");
    let list = std::fs::read_to_string(f.path("instance/profiles/Tiny/modlist.txt"))
        .expect("the profile is made, named after the collection");
    assert!(list.contains("Beta"), "{list}");
}

#[test]
fn a_collection_that_needs_ttw_is_refused_plainly_when_the_instance_lacks_ttw() {
    covers(&[ids::mods::collections::TTW_REFUSED]);
    let f = bare("modlist-install-needs-ttw");
    std::fs::write(f.path("ttw.toml"), TTW_LIST).unwrap();
    let out = f.raul(&[
        "modlist",
        "install",
        s(&f.path("ttw.toml")),
        "--instance",
        s(&f.path("instance")),
    ]);
    assert_eq!(
        out.status.code(),
        Some(i32::from(raul_cli_legacy::REFUSED)),
        "{out:?}"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("This collection requires Tale of Two Wastelands. Install TTW first."),
        "{err}"
    );
    assert!(!err.contains("profile yet"), "{err}");
    assert!(
        !f.path("instance/profiles/Wasteland").exists(),
        "nothing is made"
    );
}

#[test]
fn ttw_installed_in_the_instance_is_enabled_in_the_profile_the_collection_goes_onto() {
    covers(&[ids::mods::collections::TTW_ENABLED]);
    let f = bare("modlist-install-ttw-enable");
    f.ok(&["profile", "create", "--instance", s(&f.path("instance"))]);
    write_file(
        &f.path("instance/mods/Tale of Two Wastelands"),
        "TTW.esm",
        &PluginBuilder::master().build(),
    );
    std::fs::write(f.path("ttw.toml"), TTW_LIST).unwrap();
    let out = f.raul(&[
        "modlist",
        "install",
        s(&f.path("ttw.toml")),
        "--instance",
        s(&f.path("instance")),
        "--no-sort",
    ]);
    assert!(out.status.success(), "{out:?}");
    let list = std::fs::read_to_string(f.path("instance/profiles/Default/modlist.txt")).unwrap();
    assert!(list.contains("Tale of Two Wastelands"), "{list}");
}

/// A collection with two groups of its own.
const GROUPED_LIST: &str = r#"
schema = "raul-modlist/1"
id = "grouped"
name = "Grouped"
game = "fnv"
target = "vanilla"
plugins = "loot"

[[groups]]
id = "essential"
title = "Essential mods"
[[groups]]
id = "fixes"
title = "Fixes"

[[mods]]
id = "alpha"
name = "Alpha"
group = "essential"
source = { type = "manual", file_name = "Alpha.7z" }
[[mods]]
id = "beta"
name = "Beta"
group = "fixes"
source = { type = "manual", file_name = "Beta.7z" }
[[mods]]
id = "gamma"
name = "Gamma"
group = "essential"
source = { type = "manual", file_name = "Gamma.7z" }
"#;

/// The groups of `modlist.txt` as the Installed page reads them: for each separator, its label and the entries
/// above it back to the previous separator (`+On`, `-Off`), in file order. Entries below the last separator are
/// returned under the label `""`.
fn groups_of(f: &Fixture) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    let mut open: Vec<String> = Vec::new();
    for line in modlist_txt(f)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
    {
        if line.starts_with('#') {
            continue;
        }
        match line[1..].strip_suffix("_separator") {
            Some(label) => out.push((label.to_owned(), std::mem::take(&mut open))),
            None => open.push(line.to_owned()),
        }
    }
    if !open.is_empty() {
        out.push((String::new(), open));
    }
    out
}

fn grouped_list(f: &Fixture) -> String {
    let path = f.path("grouped.toml");
    std::fs::write(&path, GROUPED_LIST).unwrap();
    s(&path).to_owned()
}

fn grouped(f: &Fixture, verb: &str, extra: &[&str]) -> Output {
    let (list, inst, dl) = (grouped_list(f), f.path("instance"), f.path("Downloads"));
    let mut args = vec!["modlist", verb, &list, "--instance", s(&inst)];
    if verb == "install" {
        args.extend(["--downloads", s(&dl), "--no-sort"]);
    }
    args.extend_from_slice(extra);
    f.raul(&args)
}

#[test]
fn a_one_mod_install_lands_the_mod_under_its_groups_separator() {
    let f = Fixture::new("modlist-install-only-group");
    make_7z(&f.path("Downloads/Beta.7z"), &[("Beta.esp", b"x")]);
    make_7z(&f.path("Downloads/Gamma.7z"), &[("Gamma.esp", b"x")]);
    let out = grouped(&f, "install", &["--only", "beta"]);
    assert!(out.status.success(), "{out:?}");
    let groups = groups_of(&f);
    assert!(
        groups
            .iter()
            .any(|(label, mods)| label == "Fixes" && mods == &["+Beta"]),
        "Beta sits above the Fixes separator: {groups:?}"
    );
    assert!(
        !modlist_txt(&f).contains("Gamma"),
        "only the one Mod went in: {}",
        modlist_txt(&f)
    );
}

#[test]
fn install_puts_the_mods_into_the_collections_groups_and_keeps_a_hand_placed_mod_and_group() {
    let f = Fixture::new("modlist-install-groups");
    let inst = f.path("instance");
    // The person made a group of their own and put Alpha in it.
    f.ok(&[
        "mods",
        "separator",
        "add",
        "Mine",
        "--bottom",
        "--instance",
        s(&inst),
    ]);
    f.ok(&[
        "mods",
        "reorder",
        "Alpha",
        "--before",
        "Mine_separator",
        "--instance",
        s(&inst),
    ]);
    make_7z(&f.path("Downloads/Beta.7z"), &[("Beta.esp", b"x")]);
    make_7z(&f.path("Downloads/Gamma.7z"), &[("Gamma.esp", b"x")]);
    let out = grouped(&f, "install", &[]);
    assert!(out.status.success(), "{out:?}");
    assert!(
        text(&out).contains("Groups: 2 groups made"),
        "{}",
        text(&out)
    );
    let groups = groups_of(&f);
    let labels: Vec<&str> = groups.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(labels, ["Essential mods", "Fixes", "Mine"], "{groups:?}");
    assert_eq!(groups[0].1, ["+Gamma"], "the collection's group");
    assert_eq!(groups[1].1, ["+Beta"], "the collection's other group");
    assert_eq!(
        groups[2].1,
        ["+Alpha"],
        "a mod placed by hand stays in the person's group"
    );

    // A second run changes nothing.
    let before = modlist_txt(&f);
    let again = grouped(&f, "install", &[]);
    assert!(again.status.success(), "{again:?}");
    assert_eq!(modlist_txt(&f), before);
}

#[test]
fn enable_groups_the_mods_in_no_group_and_switching_off_keeps_the_groups() {
    let f = Fixture::new("modlist-enable-groups");
    let on = grouped(&f, "enable", &["--json"]);
    assert!(on.status.success(), "{on:?}");
    let doc: Value = serde_json::from_slice(&on.stdout).unwrap();
    assert_eq!(doc["groups_made"], 1);
    assert_eq!(doc["moved"], 1);
    let groups = groups_of(&f);
    assert_eq!(
        groups,
        [("Essential mods".to_owned(), vec!["+Alpha".to_owned()])]
    );

    let off = grouped(&f, "enable", &["--off"]);
    assert!(off.status.success(), "{off:?}");
    assert!(
        text(&off).contains("1 mod(s) switched off"),
        "{}",
        text(&off)
    );
    assert_eq!(
        groups_of(&f),
        [("Essential mods".to_owned(), vec!["-Alpha".to_owned()])],
        "the group stays and its mod shows as off"
    );
    let back = grouped(&f, "enable", &[]);
    assert!(back.status.success(), "{back:?}");
    assert_eq!(
        groups_of(&f),
        [("Essential mods".to_owned(), vec!["+Alpha".to_owned()])]
    );
}

#[test]
fn enable_without_a_list_or_with_a_stray_option_is_a_usage_error() {
    let f = Fixture::new("modlist-enable-usage");
    assert!(!f.raul(&["modlist", "enable"]).status.success());
    assert!(
        !f.raul(&["modlist", "enable", "x", "--nope"])
            .status
            .success()
    );
}

#[test]
fn only_installs_the_one_mod_it_names() {
    let f = Fixture::new("modlist-install-only");
    make_7z(&f.path("Downloads/Beta.7z"), &[("Beta.esp", b"x")]);
    let out = install(&f, &["--only", "gamma"]);
    assert!(out.status.success(), "{out:?}");
    assert!(!modlist_txt(&f).contains("Beta"), "{}", modlist_txt(&f));
    let out = install(&f, &["--only", "beta"]);
    assert!(out.status.success(), "{out:?}");
    assert!(
        text(&out).contains("installed: Beta <- Beta.7z"),
        "{}",
        text(&out)
    );
    assert!(modlist_txt(&f).contains("Beta"), "{}", modlist_txt(&f));
}

#[test]
fn only_a_mod_the_list_does_not_have_is_refused() {
    let f = Fixture::new("modlist-install-only-unknown");
    let out = install(&f, &["--only", "nope"]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("`nope` is not a Mod of the list"),
        "{out:?}"
    );
}
