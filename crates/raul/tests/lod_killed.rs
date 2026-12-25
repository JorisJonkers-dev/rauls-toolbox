// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-cli
//! `raul lod generate` killed in the middle: the LOD that was there stays, and the next run goes on where the killed
//! one was and writes what a run writes that nobody killed.
//!
//! A stop from inside the process is shown in `lodwright-api`; only a program that is killed shows this one.
// This test starts the built binary, which is not a tool call (see clippy.toml).
#![allow(clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

use lodwright_testkit::land::Heights;
use lodwright_testkit::plugin::PluginBuilder;
use lodwright_testkit::world::{SyntheticWorld, world_group};

/// `raul lod generate` of the world in `home/data` to `home/<out>`.
fn generate(home: &Path, out: &str, more: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_raul"));
    command
        .env_clear()
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env("RAUL_CONFIG_DIR", home.join("config"))
        .args(["lod", "generate", "--yes", "--plugin", "Worlds.esm"])
        .args(["--threads", "1", "--leave-out", "land-textures"])
        .arg("--data")
        .arg(home.join("data"))
        .arg("--out")
        .arg(home.join(out))
        .args(more);
    command
}

/// Every file below `dir` with its bytes, without the manifest, which names the folder.
fn files(dir: &Path) -> BTreeMap<std::path::PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut open = vec![dir.to_path_buf()];
    while let Some(folder) = open.pop() {
        for entry in std::fs::read_dir(folder).expect("folder").flatten() {
            let path = entry.path();
            if path.is_dir() {
                open.push(path);
            } else if path.file_name().is_some_and(|name| name != "manifest.json") {
                let bytes = std::fs::read(&path).expect("file");
                let name = path.strip_prefix(dir).expect("below").to_path_buf();
                found.insert(name, bytes);
            }
        }
    }
    found
}

#[test]
fn a_killed_run_keeps_the_old_lod_and_the_next_one_goes_on() {
    let temp = tempfile::tempdir().expect("temp dir");
    let home = temp.path();
    let mut plugin = PluginBuilder::new();
    for index in 0..6_u32 {
        let mut world = SyntheticWorld::new(0x1000 + index * 0x2000, &format!("World{index}"));
        for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            world = world.cell(x, y, Heights::flat(16.0));
        }
        plugin = plugin.group(world_group(&world, false));
    }
    std::fs::create_dir_all(home.join("data")).expect("data");
    std::fs::write(home.join("data").join("Worlds.esm"), plugin.build()).expect("plugin");
    let finish = |out: &str, more: &[&str]| {
        let run = generate(home, out, more).output().expect("raul runs");
        let said = String::from_utf8_lossy(&run.stderr).into_owned();
        assert_eq!(run.status.code(), Some(0), "{said}");
        files(&home.join(out))
    };
    let whole = finish("whole", &[]);

    // A run that ends before the kill shows nothing, so there are a few tries.
    let killed = (0..5).map(|attempt| format!("lod{attempt}")).find(|out| {
        let old = finish(out, &["--world", "World0"]);
        let mut child = generate(home, out, &["--blocks", "--json"])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("raul starts");
        let mut lines = BufReader::new(child.stdout.take().expect("piped")).lines();
        for _ in 0..3 {
            lines.next().expect("a line for each block").expect("text");
        }
        let running = child.try_wait().expect("asked").is_none();
        child.kill().expect("killed");
        let ended = child.wait().expect("ended");
        if !running || ended.success() {
            return false;
        }
        assert!(files(&home.join(out)) == old, "the old LOD changed");
        true
    });
    let killed = killed.expect("a run that did not end before the kill");
    assert!(
        finish(&killed, &[]) == whole,
        "it is not the LOD of one run"
    );
}
