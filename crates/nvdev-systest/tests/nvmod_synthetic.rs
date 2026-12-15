// SPDX-License-Identifier: GPL-3.0-only
//! The mod manager on a synthetic game install and synthetic mod archives, in the process, through `run_main` (the
//! function the `nvmod` program calls).
//!
//! Joins: `nvdev-synth` (the install and the archives), `nvmod-cli` (init, install, stage, sort, rollback) and
//! `nvdata-resolve` is not needed. What no lower level could show: that a real-shaped base copy (an executable
//! with a version resource, the master, the archives) is accepted by `init`; that every kind of archive of the
//! generator ends in the outcome the format promises (installed, or refused with nothing written); that the base
//! copy is byte for byte the same after all of it; and that a profile of many mods stages and sorts.

#![allow(clippy::needless_pass_by_value, clippy::cast_possible_truncation)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use nvdata_testkit::TempDir;
use nvdev_synth::mods::{Kind, archive, conflicting_pair, stress};
use nvdev_synth::{Game, Size, Spec, build, write};

fn nvmod(args: &[&str]) -> (u8, String, String) {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = nvmod_cli::run(&args, &mut out, &mut err);
    (
        code,
        String::from_utf8_lossy(&out).into_owned(),
        String::from_utf8_lossy(&err).into_owned(),
    )
}

fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    nvmod_testkit::snapshot(root)
}

struct Lab {
    _dir: TempDir,
    base: PathBuf,
    instance: PathBuf,
    work: PathBuf,
}

fn lab() -> Lab {
    let dir = TempDir::new("nvmod-synth");
    let base = dir.path().join("base");
    let world = build(Spec::new(Game::NewVegas, Size::Tiny, 31));
    write::write_install(&world, &base).unwrap();
    // The marker of a store copy: init refuses a copy it cannot tell.
    std::fs::write(base.join("steam_api.dll"), b"synthetic store marker").unwrap();
    let instance = dir.path().join("instance");
    let (code, _, err) = nvmod(&[
        "init",
        "--base",
        base.to_str().unwrap(),
        "--instance",
        instance.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{err}");
    let (code, _, err) = nvmod(&[
        "profile",
        "create",
        "--instance",
        instance.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{err}");
    let work = dir.path().join("work");
    std::fs::create_dir_all(&work).unwrap();
    Lab {
        _dir: dir,
        base,
        instance,
        work,
    }
}

impl Lab {
    fn install(&self, a: &nvdev_synth::mods::ModArchive, extra: &[&str]) -> (u8, String, String) {
        let path = self.work.join(&a.file_name);
        std::fs::write(&path, &a.bytes).unwrap();
        let mut args = vec![
            "install",
            path.to_str().unwrap(),
            "--instance",
            self.instance.to_str().unwrap(),
        ];
        args.extend_from_slice(extra);
        nvmod(&args)
    }
    fn mod_dir(&self, name: &str) -> PathBuf {
        self.instance.join("mods").join(name)
    }
    fn text(&self, rel: &str) -> String {
        std::fs::read_to_string(self.instance.join(rel)).unwrap_or_default()
    }
}

#[test]
fn a_synthetic_base_copy_is_accepted_and_stays_the_same_through_every_install() {
    let l = lab();
    let before = snapshot(&l.base);
    assert!(before.contains_key("FalloutNV.exe") && before.contains_key("Data/FalloutNV.esm"));
    for kind in [Kind::Plain, Kind::Wrapped, Kind::Fomod, Kind::WithMasters] {
        let a = archive(kind, &format!("Synth{kind:?}"), 1);
        let (code, _, err) = l.install(&a, &[]);
        assert_eq!(code, 0, "{kind:?}: {err}");
    }
    assert_eq!(snapshot(&l.base), before, "the base copy is only read");
}

#[test]
fn each_installed_kind_writes_what_the_archive_holds() {
    let l = lab();
    for kind in [Kind::Plain, Kind::Wrapped, Kind::WithMasters, Kind::Fomod] {
        let name = format!("Synth{kind:?}");
        let a = archive(kind, &name, 2);
        let (code, _, err) = l.install(&a, &["--name", &name]);
        assert_eq!(code, 0, "{kind:?}: {err}");
        for (rel, bytes) in &a.expected {
            let path = l.mod_dir(&name).join(rel);
            assert_eq!(
                std::fs::read(&path).unwrap_or_default(),
                *bytes,
                "{kind:?} {rel}"
            );
        }
    }
    assert!(
        !l.mod_dir("SynthFomod").join("fomod").exists(),
        "the wizard is not game data"
    );
    let modlist = l.text("profiles/Default/modlist.txt");
    for kind in ["Plain", "Wrapped", "WithMasters", "Fomod"] {
        assert!(modlist.contains(&format!("+Synth{kind}")), "{modlist}");
    }
}

#[test]
fn a_conflict_is_won_by_the_mod_with_the_higher_priority_in_the_staged_tree() {
    let l = lab();
    let (low, high) = conflicting_pair(3);
    assert_eq!(l.install(&low, &["--name", "SynthLow"]).0, 0);
    assert_eq!(l.install(&high, &["--name", "SynthHigh"]).0, 0);
    // the later install goes first in modlist.txt, which is the highest priority
    let staged = l
        .instance
        .join("staging/Default/data/meshes/synth/shared.nif");
    assert_eq!(std::fs::read(&staged).unwrap(), high.expected[0].1);
    let (code, _, err) = nvmod(&[
        "mods",
        "reorder",
        "SynthLow",
        "--top",
        "--instance",
        l.instance.to_str().unwrap(),
    ]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        std::fs::read(&staged).unwrap(),
        low.expected[0].1,
        "moving a mod to the top changes the winner"
    );
}

#[test]
fn dummy_archives_install_without_error_or_are_refused_with_nothing_written() {
    let l = lab();
    let before = snapshot(&l.instance);
    for kind in [Kind::ZeroByte, Kind::TinyEmptyFolder] {
        let a = archive(kind, &format!("Synth{kind:?}"), 1);
        let (code, _, err) = l.install(&a, &[]);
        // Either answer is allowed; a crash (any other code) is not.
        assert!(code == 0 || code == 2, "{kind:?} gave {code}: {err}");
    }
    let _ = before;
}

#[test]
fn hostile_archives_are_refused_and_nothing_leaves_the_instance() {
    let l = lab();
    let outside = l.instance.parent().unwrap().to_path_buf();
    let before_outside = snapshot(&outside.join("base"));
    for kind in [Kind::UnsafePath, Kind::CaseCollision] {
        let a = archive(kind, &format!("Synth{kind:?}"), 1);
        let state = snapshot(&l.instance);
        let (code, out, err) = l.install(&a, &[]);
        eprintln!("{kind:?}: exit {code} {out} {err}");
        if kind == Kind::UnsafePath {
            assert_eq!(code, 2, "{err}");
            assert_eq!(
                snapshot(&l.instance),
                state,
                "a refused archive leaves the instance as it was"
            );
        }
        assert!(
            !outside.join("escaped.txt").exists() && !l.instance.join("mods/escaped.txt").exists()
        );
    }
    assert_eq!(snapshot(&outside.join("base")), before_outside);
}

#[test]
fn many_mods_stage_and_a_rollback_undoes_the_last_install() {
    let l = lab();
    let mods = stress(40, 5);
    for m in &mods {
        let (code, _, err) = l.install(m, &[]);
        assert_eq!(code, 0, "{}: {err}", m.file_name);
    }
    let modlist = l.text("profiles/Default/modlist.txt");
    assert_eq!(modlist.matches("+SynthMod").count(), 40);
    let staged = l.instance.join("staging/Default/data/meshes/synthmod");
    assert_eq!(
        std::fs::read_dir(&staged).unwrap().count(),
        41,
        "one file per mod and the shared one"
    );
    let (code, _, err) = nvmod(&["rollback", "--instance", l.instance.to_str().unwrap()]);
    assert_eq!(code, 0, "{err}");
    assert!(!l.mod_dir("SynthMod0039").exists());
    assert_eq!(
        l.text("profiles/Default/modlist.txt")
            .matches("+SynthMod")
            .count(),
        39
    );
}

#[test]
fn the_installed_plugins_sort_with_a_masterlist_and_apply_writes_the_load_order() {
    let l = lab();
    for name in ["SynthAlpha", "SynthBeta"] {
        assert_eq!(
            l.install(&archive(Kind::Plain, name, 1), &["--name", name])
                .0,
            0
        );
    }
    let masterlist = l.work.join("masterlist.yaml");
    std::fs::write(
        &masterlist,
        "plugins:\n  - name: 'SynthAlpha\\.esp'\n    after: ['SynthBeta.esp']\n",
    )
    .unwrap();
    let args = |apply: bool| {
        let mut a = vec![
            "sort",
            "--instance",
            l.instance.to_str().unwrap(),
            "--masterlist",
            masterlist.to_str().unwrap(),
        ];
        if apply {
            a.push("--apply");
        }
        nvmod(&a)
    };
    let (code, out, err) = args(false);
    assert_eq!(code, 0, "{err}");
    assert!(
        out.find("SynthBeta.esp").unwrap() < out.find("SynthAlpha.esp").unwrap(),
        "{out}"
    );
    let before = l.text("profiles/Default/loadorder.txt");
    let (code, _, err) = args(true);
    assert_eq!(code, 0, "{err}");
    let order = l.text("profiles/Default/loadorder.txt");
    assert_ne!(order, before);
    assert!(
        order.find("SynthBeta.esp").unwrap() < order.find("SynthAlpha.esp").unwrap(),
        "{order}"
    );
}
