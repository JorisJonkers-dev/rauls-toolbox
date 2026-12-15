// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul stable record|show|revert` on a synthetic Instance: a passed test remembers the journal position, and a
//! revert undoes the changes after it, newest first, or refuses in plain words.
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

    fn mod_exists(&self, name: &str) -> bool {
        self.instance().join("mods").join(name).exists()
    }

    /// `raul stable <verb> --json`: the exit code and the document.
    fn stable(&self, verb: &str) -> (Option<i32>, Value) {
        let out = self.raul(&["stable", verb, "--json", "--instance", s(&self.instance())]);
        let doc = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stdout)));
        (out.status.code(), doc)
    }
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn revert_undoes_the_changes_after_the_stable_point_and_keeps_the_ones_before() {
    let f = Fixture::new("stable-revert");
    f.create("Before");
    let (code, doc) = f.stable("record");
    assert_eq!(code, Some(0), "{doc}");
    f.create("After one");
    f.create("After two");

    let (code, doc) = f.stable("show");
    assert_eq!(code, Some(0), "{doc}");
    assert_eq!(doc["would_undo"], 2);

    let (code, doc) = f.stable("revert");
    assert_eq!(code, Some(0), "{doc}");
    assert_eq!(doc["undone"].as_array().unwrap().len(), 2);
    assert!(f.mod_exists("Before"));
    assert!(!f.mod_exists("After one"));
    assert!(!f.mod_exists("After two"));

    // Already there: nothing to undo, still a success.
    let (code, doc) = f.stable("revert");
    assert_eq!(code, Some(0), "{doc}");
    assert_eq!(doc["undone"].as_array().unwrap().len(), 0);
}

#[test]
fn a_point_taken_before_any_change_takes_everything_back() {
    let f = Fixture::new("stable-empty");
    f.stable("record");
    f.create("One");
    let (code, doc) = f.stable("revert");
    assert_eq!(code, Some(0), "{doc}");
    assert!(!f.mod_exists("One"));
}

#[test]
fn no_stable_point_is_refused_in_plain_words_and_changes_nothing() {
    let f = Fixture::new("stable-none");
    f.create("Keep");
    let (code, doc) = f.stable("revert");
    assert_eq!(code, Some(2), "{doc}");
    assert_eq!(doc["code"], "no_stable_point");
    assert!(doc["summary"].as_str().unwrap().contains("no stable point"));
    assert!(f.mod_exists("Keep"));
    let (code, doc) = f.stable("show");
    assert_eq!(code, Some(2), "{doc}");
}

#[test]
fn a_point_the_journal_no_longer_reaches_is_refused() {
    let f = Fixture::new("stable-unreachable");
    f.create("One");
    f.stable("record");
    // Undo the change the point stands on with the ordinary undo.
    f.ok(&["rollback", "--instance", s(&f.instance())]);
    let (code, doc) = f.stable("revert");
    assert_eq!(code, Some(2), "{doc}");
    assert_eq!(doc["code"], "cannot_reach");
    assert!(doc["summary"].as_str().unwrap().contains("undone"), "{doc}");
}

#[test]
fn the_plain_text_forms_and_a_bad_command_line() {
    let f = Fixture::new("stable-text");
    f.create("One");
    let inst = f.instance();
    let out = f.raul(&["stable", "record", "--instance", s(&inst)]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("recorded as stable"));
    f.create("Two");
    let out = f.raul(&["stable", "revert", "--instance", s(&inst)]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("1 change(s) undone"));
    let out = f.raul(&["stable", "bogus"]);
    assert_eq!(out.status.code(), Some(i32::from(raul_cli_legacy::USAGE)));
    let out = f.raul(&["stable", "show", "--wat"]);
    assert_ne!(out.status.code(), Some(0));
    let f2 = Fixture::new("stable-text-none");
    let out = f2.raul(&["stable", "revert", "--instance", s(&f2.instance())]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("no stable point"));
}
