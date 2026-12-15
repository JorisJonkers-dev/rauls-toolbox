// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! A profile made by `profile create` has no Staging tree. `raul sort` and the LOD commands build it first, under the
//! Instance lock, and refuse in their own words when they cannot. The game is synthetic and every folder is a
//! temporary one, with a configuration of its own; nothing outside them is read or written.
// These tests start the built binary, which is not a tool call (see clippy.toml).
#![allow(clippy::disallowed_methods)]

use raul_testkit as _;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use nvdata_testkit::plugin_builder::PluginBuilder;
use nvdata_testkit::{TempDir, write_file};
use nvmod_testkit::BaseBuilder;

const PROFILE: &str = "Made";
const MASTERLIST: &str =
    "globals:\n  - {type: say, content: 'Masterlist for tests'}\nplugins: []\n";

/// A synthetic game and an Instance made by `init`, with one profile made by `profile create` and no Staging tree.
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
            .write(&f.base());
        write_file(
            &f.base(),
            "Data/FalloutNV.esm",
            &PluginBuilder::master().build(),
        );
        std::fs::write(f.path("masterlist.yaml"), MASTERLIST).unwrap();
        let (base, instance) = (f.base(), f.instance());
        f.expect_ok(&["init", "--base", s(&base), "--instance", s(&instance)]);
        f.expect_ok(&[
            "profile",
            "create",
            "--instance",
            s(&instance),
            "--name",
            PROFILE,
        ]);
        // The test sandbox is inside the repository, where LOD is refused unless the Profile allows it.
        std::fs::write(
            instance
                .join("profiles")
                .join(PROFILE)
                .join("raul-lod.toml"),
            "allow_in_repo = true\n",
        )
        .unwrap();
        assert!(!f.staging().exists(), "the fixture starts unstaged");
        f
    }

    fn path(&self, p: &str) -> PathBuf {
        self.root.path().join(p)
    }

    fn base(&self) -> PathBuf {
        self.path("FalloutNV")
    }

    fn instance(&self) -> PathBuf {
        self.path("instance")
    }

    /// The Staging tree of the profile, as `raul` lays it out.
    fn staging(&self) -> PathBuf {
        self.instance().join("staging").join(PROFILE)
    }

    fn raul(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_raul-legacy"))
            .args(args)
            .env("RAUL_CONFIG_DIR", self.path("config"))
            .env("NVMOD_STATE_DIR", self.path("state"))
            .output()
            .expect("raul runs")
    }

    fn expect_ok(&self, args: &[&str]) {
        let out = self.raul(args);
        assert!(out.status.success(), "{args:?}: {out:?}");
    }

    /// `raul sort` of the fixture's Instance and profile, with the fixture's masterlist and no fetch.
    fn sort(&self, extra: &[&str]) -> Output {
        let (instance, masterlist) = (self.instance(), self.path("masterlist.yaml"));
        let (inst, masterlist) = (s(&instance), s(&masterlist));
        let mut args = vec![
            "sort",
            "--instance",
            inst,
            "--profile",
            PROFILE,
            "--masterlist",
            masterlist,
        ];
        args.extend_from_slice(extra);
        self.raul(&args)
    }
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn a_sort_of_a_profile_without_a_staging_tree_builds_it_and_applies() {
    let f = Fixture::new("staging-sort-apply");
    let out = f.sort(&["--apply"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(f.staging().join("data").is_dir());
}

#[test]
fn a_sort_proposal_for_a_profile_without_a_staging_tree_builds_it() {
    let f = Fixture::new("staging-sort-proposal");
    let out = f.sort(&[]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(f.staging().join("data").is_dir());
}

#[test]
fn a_sort_of_a_profile_that_is_not_there_builds_nothing() {
    let f = Fixture::new("staging-sort-unknown");
    let out = f.sort(&["--profile", "Nope"]);
    assert_ne!(out.status.code(), Some(0), "{out:?}");
    assert!(!f.instance().join("staging").join("Nope").exists());
}

#[test]
fn a_sort_of_a_folder_that_is_not_an_instance_builds_nothing() {
    let f = Fixture::new("staging-sort-plain");
    let plain = f.path("plain");
    std::fs::create_dir_all(&plain).unwrap();
    let masterlist = f.path("masterlist.yaml");
    let masterlist = s(&masterlist);
    let out = f.raul(&[
        "sort",
        "--instance",
        s(&plain),
        "--masterlist",
        masterlist,
        "--apply",
    ]);
    assert_ne!(out.status.code(), Some(0), "{out:?}");
    assert!(!plain.join("staging").exists());
}

#[test]
fn a_sort_whose_staging_fails_says_why_and_changes_nothing() {
    let f = Fixture::new("staging-sort-broken");
    std::fs::remove_dir_all(f.base()).unwrap();
    let out = f.sort(&["--apply"]);
    // The Toolbox's FAILED code, which is nvmod's ROLLED_BACK.
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.starts_with("raul sort: "), "{err}");
    assert!(!f.staging().exists());
}

#[test]
fn an_estimate_of_a_profile_without_a_staging_tree_builds_it() {
    let f = Fixture::new("staging-estimate");
    let instance = f.instance();
    let inst = s(&instance);
    let profile = PROFILE;
    let out = f.raul(&[
        "lod",
        "estimate",
        "--json",
        "--instance",
        inst,
        "--profile",
        profile,
    ]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(f.staging().join("data").is_dir());
}

#[test]
fn a_plan_whose_staging_fails_is_refused_with_the_reason() {
    let f = Fixture::new("staging-plan-broken");
    std::fs::remove_dir_all(f.base()).unwrap();
    let instance = f.instance();
    let inst = s(&instance);
    let profile = PROFILE;
    let out = f.raul(&[
        "lod",
        "plan",
        "--json",
        "--instance",
        inst,
        "--profile",
        profile,
    ]);
    assert_ne!(out.status.code(), Some(0), "{out:?}");
    assert!(!f.staging().exists());
}
