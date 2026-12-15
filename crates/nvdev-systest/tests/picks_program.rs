// SPDX-License-Identifier: GPL-3.0-only
//! Asset groups and picks, from the command line, on the `picks-demo` mods: set a pick by command, stage, and see the
//! picked group's files come from the picked mod, the other groups stay as they were, a file the picked mod lacks falls
//! through, and the mesh and texture warning shows in `groups`. In the process, through `nvmod_cli::run`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use nvdata_testkit::TempDir;
use nvdev_synth::picks::{
    CRISP, CROSS_MESH, INSTALL_ORDER, ODD, SHARED_TEXTURE, WEATHERED, archives, files,
};
use nvdev_synth::{Game, Size, Spec, build, write};

const SEED: u64 = 5;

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

struct Lab {
    dir: TempDir,
    instance: PathBuf,
}

impl Lab {
    fn run(&self, words: &[&str]) -> (u8, String, String) {
        let mut args = words.to_vec();
        args.extend(["--instance", self.instance.to_str().unwrap()]);
        nvmod(&args)
    }

    fn staged(&self, path: &str) -> Option<Vec<u8>> {
        std::fs::read(self.instance.join("staging/Default/data").join(path)).ok()
    }

    fn stage(&self) {
        let (code, _, err) = self.run(&["stage"]);
        assert_eq!(code, 0, "{err}");
    }
}

/// A synthetic install and the three demo mods, installed in [`INSTALL_ORDER`], so `Crisp` has the highest priority and
/// `Odd` the lowest.
fn lab() -> Lab {
    let dir = TempDir::new("picks-program");
    let base = dir.path().join("base");
    write::write_install(&build(Spec::new(Game::NewVegas, Size::Tiny, 31)), &base).unwrap();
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
    let lab = Lab { dir, instance };
    assert_eq!(lab.run(&["profile", "create"]).0, 0);
    let work = lab.dir.path().join("work");
    std::fs::create_dir_all(&work).unwrap();
    for (name, archive) in INSTALL_ORDER.iter().zip(archives(SEED)) {
        let path = work.join(&archive.file_name);
        std::fs::write(&path, &archive.bytes).unwrap();
        let (code, _, err) = lab.run(&["install", path.to_str().unwrap(), "--name", name]);
        assert_eq!(code, 0, "{name}: {err}");
    }
    lab
}

fn tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut map = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if let Ok(bytes) = std::fs::read(&path) {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                map.insert(rel, bytes);
            }
        }
    }
    map
}

fn bytes_of(name: &str, path: &str) -> Vec<u8> {
    files(name, SEED)
        .into_iter()
        .find(|(p, _)| p == path)
        .unwrap_or_else(|| panic!("{name} has no {path}"))
        .1
}

const ROAD_A: &str = "textures/landscape/roads/synth_road_a.dds";
const ROAD_A_NORMAL: &str = "textures/landscape/roads/synth_road_a_n.dds";
const WALL: &str = "textures/architecture/synth_wall_a.dds";

#[test]
fn a_pick_set_by_command_changes_the_staged_files_of_its_group_only() {
    let lab = lab();
    lab.stage();
    let before = tree(&lab.instance.join("staging/Default/data"));
    // by priority Crisp wins all of it
    assert_eq!(lab.staged(ROAD_A).unwrap(), bytes_of(CRISP, ROAD_A));

    let (code, out, err) = lab.run(&["picks", "set", "roads", WEATHERED]);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("roads: now picks SynthWeathered"), "{out}");
    lab.stage();
    assert_eq!(
        lab.staged(ROAD_A).unwrap(),
        bytes_of(WEATHERED, ROAD_A),
        "the picked mod wins the roads"
    );
    assert_eq!(
        lab.staged("textures/landscape/roads/synth_road_b.dds")
            .unwrap(),
        bytes_of(WEATHERED, "textures/landscape/roads/synth_road_b.dds")
    );

    let after = tree(&lab.instance.join("staging/Default/data"));
    let outside: Vec<&String> = before
        .keys()
        .filter(|path| {
            !path.contains("/roads/")
                && before[*path] != after.get(*path).cloned().unwrap_or_default()
        })
        .collect();
    assert_eq!(
        outside,
        Vec::<&String>::new(),
        "no file outside the roads changed"
    );
    assert_eq!(lab.staged(WALL).unwrap(), bytes_of(CRISP, WALL));
    assert_eq!(
        lab.staged(SHARED_TEXTURE).unwrap(),
        bytes_of(CRISP, SHARED_TEXTURE)
    );

    // clearing restores the tree of before
    let (code, _, err) = lab.run(&["picks", "clear", "roads"]);
    assert_eq!(code, 0, "{err}");
    lab.stage();
    assert_eq!(tree(&lab.instance.join("staging/Default/data")), before);
}

#[test]
fn a_file_the_picked_mod_lacks_falls_through_to_priority() {
    let lab = lab();
    assert_eq!(lab.run(&["picks", "set", "roads", WEATHERED]).0, 0);
    lab.stage();
    // the normal map only Crisp has: it follows the road texture group, so the pick does not have it and priority decides
    assert_eq!(
        lab.staged(ROAD_A_NORMAL).unwrap(),
        bytes_of(CRISP, ROAD_A_NORMAL)
    );
    // a pick for a mod with no road file at all selects nothing and changes nothing
    assert_eq!(lab.run(&["picks", "set", "roads", ODD, "--fallback"]).0, 0);
    lab.stage();
    assert_eq!(
        lab.staged(ROAD_A).unwrap(),
        bytes_of(WEATHERED, ROAD_A),
        "Odd is the weaker pick"
    );
}

#[test]
fn the_tree_and_the_conflict_view_follow_the_pick() {
    let lab = lab();
    assert_eq!(lab.run(&["picks", "set", "roads", ODD]).0, 0);
    let (code, out, err) = lab.run(&["tree", "--json"]);
    assert_eq!(code, 0, "{err}");
    let tree: serde_json::Value = serde_json::from_str(&out).unwrap();
    let provider = tree["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["path"] == ROAD_A)
        .map(|e| e["provider"].as_str().unwrap().to_owned());
    assert_eq!(provider.as_deref(), Some(ODD));
    let (_, out, _) = lab.run(&["conflicts"]);
    assert!(out.contains(&format!("{ROAD_A}: {ODD} beats")), "{out}");
}

#[test]
fn groups_lists_the_offers_and_warns_when_a_mesh_and_its_texture_come_from_different_mods() {
    let lab = lab();
    let (code, out, err) = lab.run(&["groups"]);
    assert_eq!(code, 0, "{err}");
    for name in [CRISP, WEATHERED, ODD] {
        assert!(out.contains(name), "{out}");
    }
    assert!(!out.contains("warning ("), "no pick, no warning:\n{out}");

    // the mesh of Odd names the rock texture of Crisp
    assert!(files(ODD, SEED).iter().any(|(p, _)| p == CROSS_MESH));
    assert_eq!(lab.run(&["picks", "set", "rocks", ODD]).0, 0);
    let (code, out, err) = lab.run(&["groups", "rocks", "--json"]);
    assert_eq!(code, 0, "{err}");
    let report: serde_json::Value = serde_json::from_str(&out).unwrap();
    let kinds: Vec<&str> = report["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["kind"].as_str().unwrap())
        .collect();
    assert!(kinds.contains(&"mesh-texture-from-other-mod"), "{out}");
    assert_eq!(
        report["groups"].as_array().unwrap().len(),
        1,
        "only the group asked for"
    );
    let (_, text, _) = lab.run(&["groups", "rocks"]);
    assert!(
        text.contains("warning (mesh-texture-from-other-mod)"),
        "{text}"
    );
}

#[test]
fn a_pick_that_cannot_be_made_exits_2_and_a_bad_command_exits_5() {
    let lab = lab();
    for words in [
        vec!["picks", "set", "nothing", CRISP],
        vec!["picks", "set", "roads", "NoSuchMod"],
        vec!["groups", "nothing"],
    ] {
        assert_eq!(lab.run(&words).0, 2, "{words:?}");
    }
    assert_eq!(lab.run(&["picks", "set", "roads"]).0, 5);
    assert_eq!(nvmod(&["groups"]).0, 5);
    let record = lab.instance.join("profiles/Default/profile.json");
    assert!(
        !record.exists()
            || !std::fs::read_to_string(record)
                .unwrap()
                .contains("NoSuchMod")
    );
}
