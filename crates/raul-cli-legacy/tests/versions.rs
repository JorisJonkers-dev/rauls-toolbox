// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul versions list|save|update|discard|revert` on a synthetic Instance: a version is made only by a save, a
//! change shows against it, and discard and revert put the files back or refuse in plain words.
// These tests start the built binary, which is not a tool call (see clippy.toml).
#![allow(clippy::disallowed_methods)]

use raul_testkit as _;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use nvdata_testkit::TempDir;
use nvmod_testkit::BaseBuilder;
use serde_json::Value;

struct Fixture {
    root: TempDir,
}

impl Fixture {
    fn new(label: &str) -> Fixture {
        let f = Fixture {
            root: TempDir::new(label),
        };
        BaseBuilder::steam()
            .exe_version([1, 4, 0, 525])
            .write(&f.path("FalloutNV"));
        let (base, inst) = (f.path("FalloutNV"), f.instance());
        for args in [
            &["init", "--base", s(&base), "--instance", s(&inst)][..],
            &["profile", "create", "--instance", s(&inst)],
            &["stage", "--instance", s(&inst), "--copy"],
        ] {
            f.ok(args);
        }
        f
    }

    fn path(&self, p: &str) -> PathBuf {
        self.root.path().join(p)
    }

    fn instance(&self) -> PathBuf {
        self.path("instance")
    }

    fn raul(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_raul-legacy"))
            .args(args)
            .env("RAUL_CONFIG_DIR", self.path("config"))
            .env("NVMOD_STATE_DIR", self.path("state"))
            .output()
            .expect("raul runs")
    }

    fn ok(&self, args: &[&str]) {
        let out = self.raul(args);
        assert!(out.status.success(), "{args:?}: {out:?}");
    }

    /// One journalled change: a new empty Mod.
    fn create(&self, name: &str) {
        self.ok(&["mods", "create", name, "--instance", s(&self.instance())]);
    }

    /// `raul versions <verb> [word] --json`: the exit code and the document.
    fn versions(&self, verb: &str, word: Option<&str>) -> (Option<i32>, Value) {
        let mut args = vec!["versions", verb];
        args.extend(word);
        let instance = self.instance();
        args.extend(["--json", "--instance", s(&instance)]);
        let out = self.raul(&args);
        let doc = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stdout)));
        (out.status.code(), doc)
    }
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn a_version_is_made_only_by_a_save_and_a_change_shows_against_it() {
    let f = Fixture::new("ver-save");
    let (code, doc) = f.versions("list", None);
    assert_eq!((code, doc["ok"].as_bool()), (Some(0), Some(true)));
    assert!(doc["current"].is_null() && doc["versions"].as_array().unwrap().is_empty());
    f.create("First");
    let (_, doc) = f.versions("list", None);
    assert!(
        doc["versions"].as_array().unwrap().is_empty(),
        "a change makes none"
    );
    let (code, doc) = f.versions("save", Some("First setup"));
    assert_eq!(code, Some(0), "{doc}");
    assert_eq!(doc["version"]["name"], "First setup");
    let (_, doc) = f.versions("list", None);
    assert_eq!(doc["current"]["name"], "First setup");
    assert_eq!(doc["changed"], false);
    f.create("Second");
    let (_, doc) = f.versions("list", None);
    assert_eq!(doc["changed"], true);
    assert_eq!(doc["differences"][0]["path"], "modlist.txt");
}

#[test]
fn a_taken_or_empty_name_is_refused_and_nothing_is_saved() {
    let f = Fixture::new("ver-name");
    assert_eq!(f.versions("save", Some("One")).0, Some(0));
    let (code, doc) = f.versions("save", Some("one"));
    assert_eq!((code, doc["code"].as_str()), (Some(2), Some("name_taken")));
    let (code, doc) = f.versions("save", Some("  "));
    assert_eq!((code, doc["code"].as_str()), (Some(2), Some("empty_name")));
    let (_, doc) = f.versions("list", None);
    assert_eq!(doc["versions"].as_array().unwrap().len(), 1);
}

#[test]
fn update_moves_the_version_and_discard_and_revert_put_the_files_back() {
    let f = Fixture::new("ver-back");
    let (code, doc) = f.versions("update", None);
    assert_eq!((code, doc["code"].as_str()), (Some(2), Some("no_version")));
    f.versions("save", Some("One"));
    f.create("Extra");
    let before =
        std::fs::read_to_string(f.instance().join("profiles/Default/modlist.txt")).unwrap();
    assert!(before.contains("Extra"));
    let (code, doc) = f.versions("discard", None);
    assert_eq!(code, Some(0), "{doc}");
    let after = std::fs::read_to_string(f.instance().join("profiles/Default/modlist.txt")).unwrap();
    assert!(!after.contains("Extra"), "the change is dropped");
    assert_eq!(f.versions("list", None).1["changed"], false);
    f.create("Again");
    assert_eq!(f.versions("update", None).0, Some(0));
    assert_eq!(f.versions("list", None).1["changed"], false);
    f.versions("save", Some("Two"));
    f.create("Later");
    let (code, doc) = f.versions("revert", Some("one"));
    assert_eq!(code, Some(0), "{doc}");
    assert_eq!(f.versions("list", None).1["current"]["name"], "One");
    let (code, doc) = f.versions("revert", Some("nope"));
    assert_eq!(
        (code, doc["code"].as_str()),
        (Some(2), Some("unknown_version"))
    );
}

#[test]
fn a_dry_run_says_what_a_revert_would_drop_and_writes_nothing() {
    let f = Fixture::new("ver-dry");
    f.versions("save", Some("One"));
    f.create("Extra");
    let before =
        std::fs::read_to_string(f.instance().join("profiles/Default/modlist.txt")).unwrap();
    let out = f.raul(&[
        "versions",
        "revert",
        "One",
        "--dry-run",
        "--json",
        "--instance",
        s(&f.instance()),
    ]);
    let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(doc["drops_changes"], true);
    assert_eq!(doc["dry_run"], true);
    let after = std::fs::read_to_string(f.instance().join("profiles/Default/modlist.txt")).unwrap();
    assert_eq!(before, after);
}

#[test]
fn wrong_use_is_a_usage_error() {
    let f = Fixture::new("ver-usage");
    let out = f.raul(&["versions"]);
    assert_eq!(out.status.code(), Some(5));
    let out = f.raul(&["versions", "save", "--instance", s(&f.instance())]);
    assert_eq!(out.status.code(), Some(5), "save needs a name");
    let out = f.raul(&["versions", "list", "--bogus"]);
    assert_eq!(out.status.code(), Some(5));
}

#[test]
fn a_version_the_profile_is_not_on_can_be_deleted_and_list_counts_each_snapshot() {
    let f = Fixture::new("ver-delete");
    f.versions("save", Some("One"));
    f.create("Extra");
    f.versions("save", Some("Two"));
    let list = f.versions("list", None).1;
    let bytes: Vec<u64> = list["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["bytes"].as_u64().unwrap())
        .collect();
    assert!(bytes.iter().all(|b| *b > 0), "{list}");
    let (code, doc) = f.versions("delete", Some("Two"));
    assert_eq!((code, doc["code"].as_str()), (Some(2), Some("is_current")));
    let (code, doc) = f.versions("delete", Some("One"));
    assert_eq!(code, Some(0), "{doc}");
    let list = f.versions("list", None).1;
    assert_eq!(list["versions"].as_array().unwrap().len(), 1);
    assert_eq!(list["current"]["name"], "Two");
    let (code, _) = f.versions("delete", Some("One"));
    assert_eq!(code, Some(2));
}

#[test]
fn list_says_what_the_profile_and_each_version_hold_mod_by_mod() {
    let f = Fixture::new("ver-contents");
    f.create("Alpha");
    f.versions("save", Some("One"));
    f.create("Beta");
    let list = f.versions("list", None).1;
    let names = |doc: &Value| -> Vec<String> {
        doc["mods"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["name"].as_str().unwrap().to_owned())
            .collect()
    };
    let live = names(&list["live"]);
    assert!(
        live.contains(&"Alpha".to_owned()) && live.contains(&"Beta".to_owned()),
        "{list}"
    );
    let current = names(&list["current_contents"]);
    assert!(
        current.contains(&"Alpha".to_owned()) && !current.contains(&"Beta".to_owned()),
        "{list}"
    );
    let version = &list["versions"][0];
    assert_eq!(version["stable"], Value::Bool(false));
    assert_eq!(version["mods"].as_u64(), Some(current.len() as u64));
    assert!(version["enabled"].as_u64().is_some() && version["plugins"].as_u64().is_some());
    assert_eq!(version["tale"], Value::Bool(false));
}
