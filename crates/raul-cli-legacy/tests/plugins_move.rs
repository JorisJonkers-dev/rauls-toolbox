// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul plugins move` on a synthetic Instance: a plugin goes before or after another, both lists are written
//! together and `raul rollback` takes the move back; a move that puts a plugin above its master is refused in words
//! and writes nothing. No game or mod data is used.
#![allow(clippy::disallowed_methods)] // the tests run the built binary
use raul_testkit as _;

use nvdata_testkit::plugin_builder::PluginBuilder;
use nvdata_testkit::{TempDir, write_file};
use nvmod_testkit::BaseBuilder;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Fixture {
    root: TempDir,
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

impl Fixture {
    /// An Instance whose Profile `Default` lists `Base.esp`, `Patch.esp` (which needs `Base.esp`) and `Other.esp`.
    fn new() -> Fixture {
        let f = Fixture {
            root: TempDir::new("raul-plugins-move"),
        };
        let base = f.path("FalloutNV");
        BaseBuilder::steam().write(&base);
        write_file(
            &base,
            "Data/FalloutNV.esm",
            &PluginBuilder::master().build(),
        );
        let inst = f.instance();
        f.ok(&["init", "--base", s(&base), "--instance", s(&inst)]);
        f.ok(&["profile", "create", "--instance", s(&inst)]);
        for (name, plugin, bytes) in [
            ("Base", "Base.esp", PluginBuilder::new().build()),
            (
                "Patch",
                "Patch.esp",
                PluginBuilder::new().requires("Base.esp").build(),
            ),
            ("Other", "Other.esp", PluginBuilder::new().build()),
        ] {
            write_file(&f.path(&format!("src/{name}")), plugin, &bytes);
            let src = f.path(&format!("src/{name}"));
            f.ok(&["install", s(&src), "--instance", s(&inst), "--name", name]);
        }
        for plugin in ["Base.esp", "Patch.esp", "Other.esp"] {
            f.ok(&["plugins", "enable", plugin, "--instance", s(&inst)]);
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

    fn ok(&self, args: &[&str]) -> Output {
        let out = self.raul(args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        out
    }

    /// `raul plugins move <plugin> <flag> <other>` on this Instance.
    fn mv(&self, plugin: &str, flag: &str, other: &str) -> Output {
        let inst = self.instance();
        self.raul(&[
            "plugins",
            "move",
            plugin,
            flag,
            other,
            "--instance",
            s(&inst),
        ])
    }

    /// The plugins of the Profile in load order, as `loadorder.txt` lists them.
    fn order(&self, file: &str) -> Vec<String> {
        std::fs::read_to_string(self.instance().join("profiles/Default").join(file))
            .unwrap_or_default()
            .lines()
            .map(|l| l.trim().trim_start_matches('*').to_owned())
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect()
    }
}

#[test]
fn a_plugin_moves_before_or_after_another_in_both_lists_and_rollback_puts_it_back() {
    let f = Fixture::new();
    let before = f.order("loadorder.txt");
    assert_eq!(
        before,
        ["FalloutNV.esm", "Base.esp", "Patch.esp", "Other.esp"]
    );
    let out = f.mv("Other.esp", "--before", "Base.esp");
    assert!(out.status.success(), "{out:?}");
    let want = ["FalloutNV.esm", "Other.esp", "Base.esp", "Patch.esp"];
    assert_eq!(f.order("loadorder.txt"), want);
    assert_eq!(
        f.order("plugins.txt"),
        want,
        "both lists are written together"
    );
    assert!(f.mv("Other.esp", "--after", "Patch.esp").status.success());
    assert_eq!(f.order("loadorder.txt"), before);
    let inst = f.instance();
    f.ok(&["rollback", "--instance", s(&inst)]);
    assert_eq!(
        f.order("loadorder.txt"),
        want,
        "the last move is taken back"
    );
}

#[test]
fn a_move_above_the_master_is_refused_in_words_and_writes_nothing() {
    let f = Fixture::new();
    let before = f.order("loadorder.txt");
    let out = f.mv("Patch.esp", "--before", "Base.esp");
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("Base.esp"), "{err}");
    assert_eq!(f.order("loadorder.txt"), before);
    let out = f.mv("Base.esp", "--after", "Other.esp");
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert_eq!(f.order("loadorder.txt"), before);
    // A plugin that is not in the list is named, not guessed.
    let out = f.mv("Nope.esp", "--top", "x");
    assert!(!out.status.success());
}
