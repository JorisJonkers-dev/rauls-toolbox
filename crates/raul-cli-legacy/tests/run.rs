// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! `raul-legacy run` on made-up data: a stand-in program plays the part of nv-rs. It starts in the run folder with the
//! Mods and the Profile in place, its output goes to the run log, and its end is the end of the run.
// These tests start the built binary, which is not a tool call (see clippy.toml).
#![allow(clippy::disallowed_methods)]

use raul_testkit::{covers, ids};
use std::path::{Path, PathBuf};
use std::process::Command;

use nvdata_testkit::TempDir;
use nvmod_testkit::{BaseBuilder, snapshot};

mod world;

struct Run {
    t: TempDir,
    instance: PathBuf,
}

impl Run {
    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_raul-legacy"));
        command
            .args(args)
            .env("RAUL_CONFIG_DIR", self.t.path().join("config"))
            .env("NVMOD_STATE_DIR", self.t.path().join("state"))
            .env("XDG_STATE_HOME", self.t.path().join("xdg-state"))
            .env("LOCALAPPDATA", self.t.path().join("local-app-data"))
            .env("HOME", self.t.path().join("home"))
            .env("USERPROFILE", self.t.path().join("home"))
            .env_remove("NV_VIEWER");
        command
    }

    fn raul(&self, args: &[&str]) -> (i32, String, String) {
        let out = self.command(args).output().unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    /// An Instance with one Mod over a made-up copy of the game, that is played with nv-rs.
    fn new(label: &str) -> Run {
        let run = Run::with_the_engine_of_the_game(label);
        world::choose_nv_rs(&run.instance);
        run
    }

    fn with_the_engine_of_the_game(label: &str) -> Run {
        let t = TempDir::new(label);
        let base = t.path().join("base");
        BaseBuilder::steam().write(&base);
        let instance = t.path().join("instance");
        world::instance(&base, &instance);
        world::add_mod(&instance, "Made");
        nvdata_testkit::write_file(&instance, "mods/Made/textures/a.dds", b"made up");
        Run { t, instance }
    }

    /// A program that says it started, with its first argument, and ends with `code`.
    fn stand_in(&self, code: i32) -> PathBuf {
        let dir = self.t.path().join("viewer");
        std::fs::create_dir_all(&dir).unwrap();
        #[cfg(unix)]
        let (name, text) = (
            "stand-in-viewer",
            format!(
                "#!/bin/sh\necho \"stand-in started in $(pwd) with $# argument(s)\"\nexit {code}\n"
            ),
        );
        #[cfg(windows)]
        let (name, text) = (
            "stand-in-viewer.cmd",
            format!("@echo off\r\necho stand-in started in %CD% with %* \r\nexit /b {code}\r\n"),
        );
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        path
    }

    fn play(&self, viewer: &Path) -> (i32, String, String) {
        // On Windows the run starts in the folder of the engine in the Instance, which its install makes.
        std::fs::create_dir_all(self.instance.join("nv-rs")).unwrap();
        let i = self.instance.to_string_lossy().into_owned();
        let v = viewer.to_string_lossy().into_owned();
        self.raul(&["run", "game", "--instance", &i, "--viewer", &v, "--wait"])
    }

    /// What every run log under the test's own folders holds, as text: where the log goes depends on the system
    /// (`XDG_STATE_HOME`, `~/Library/Application Support`, `%LOCALAPPDATA%`), and all of them are inside the folder.
    fn logs(&self) -> String {
        fn walk(dir: &Path, text: &mut String) {
            for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, text);
                } else if path.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                    n.starts_with("run-") && path.extension().is_some_and(|e| e == "log")
                }) {
                    text.push_str(&std::fs::read_to_string(&path).unwrap_or_default());
                }
            }
        }
        let mut text = String::new();
        walk(&self.t.path().join("home"), &mut text);
        walk(&self.t.path().join("xdg-state"), &mut text);
        walk(&self.t.path().join("local-app-data"), &mut text);
        text
    }
}

#[test]
fn the_game_starts_through_the_launcher_in_the_run_folder_and_its_output_is_logged() {
    covers(&[ids::play::launch::RUN_FOLDER]);
    let run = Run::new("legacy-run-ok");
    let (code, out, err) = run.play(&run.stand_in(0));
    assert_eq!(code, 0, "{out}\n{err}");
    assert!(
        out.contains("stand-in-viewer"),
        "the plan names the program it starts: {out}"
    );
    // On Windows there is no run folder, and the plan names no log.
    if !out.contains("log:") {
        return;
    }
    let logs = run.logs();
    assert!(
        logs.contains("stand-in started") && logs.contains("Default"),
        "it started in the run folder of the Profile, and what it said is in the log: {logs:?}"
    );
    // The game's files are links, and the Profile is where the engine looks for it.
    let folder = run.instance.join("run").join("Default");
    for name in ["Data", "FalloutNV.exe"] {
        assert!(folder.join(name).is_symlink(), "{name}");
    }
    assert!(folder.join("Data/textures/a.dds").is_file());
    let lists = folder.join("userdata/AppData/Local/FalloutNV");
    assert!(lists.join("plugins.txt").is_file());
}

#[test]
fn a_game_that_ends_badly_ends_the_run_badly() {
    covers(&[ids::play::launch::BAD_EXIT]);
    let run = Run::new("legacy-run-fail");
    let (code, out, err) = run.play(&run.stand_in(3));
    assert_eq!(code, 3, "{out}\n{err}");
}

#[test]
fn a_run_that_cannot_start_is_refused_with_the_reason_and_starts_nothing() {
    covers(&[ids::play::launch::MISSING_VIEWER]);
    let run = Run::new("legacy-run-missing");
    let (code, _, err) = run.play(&run.t.path().join("no-such-viewer"));
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("no-such-viewer"), "{err}");
    let instance = run.instance.to_string_lossy().into_owned();
    let (code, _, err) = run.raul(&["run", "nv-rs", "--instance", &instance]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("--viewer"), "{err}");
    assert_eq!(run.logs(), "");

    let vanilla = Run::with_the_engine_of_the_game("legacy-run-vanilla");
    let (code, _, err) = vanilla.play(&vanilla.stand_in(0));
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("`raul play`"), "{err}");
    assert!(!vanilla.instance.join("staging").exists());
}

#[test]
fn a_dry_run_shows_the_plan_and_changes_nothing() {
    let run = Run::new("legacy-run-dry");
    let viewer = run.stand_in(0);
    let before = snapshot(&run.instance);
    let (instance, viewer) = (run.instance.to_string_lossy(), viewer.to_string_lossy());
    let line = [
        "run",
        "game",
        "--instance",
        &*instance,
        "--viewer",
        &*viewer,
    ];
    let (code, out, err) = run.raul(&[&line[..], &["--dry-run", "--json"]].concat());
    assert_eq!(code, 0, "{err}");
    let plan: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(plan["kind"], "nv-rs");
    assert_eq!(snapshot(&run.instance), before);
}

/// The game outlives the command that starts it, so the lock of the Instance is the game's.
#[cfg(unix)]
#[test]
fn a_run_in_the_background_keeps_the_instance_locked_until_the_game_ends() {
    use nvbase_process::{HostProcesses, PidCheck, find_pid};
    let run = Run::new("legacy-run-detached");
    let gate = run.t.path().join("gate");
    nvmod_testkit::write_script(
        &run.t.path().join("viewer"),
        "waits",
        &format!("while [ ! -e '{}' ]; do sleep 0.05; done", gate.display()),
    );
    let viewer = run.t.path().join("viewer").join("waits");
    let (instance, viewer) = (run.instance.to_string_lossy(), viewer.to_string_lossy());
    let line = [
        "run",
        "game",
        "--instance",
        &*instance,
        "--viewer",
        &*viewer,
    ];
    let (code, out, err) = run.raul(&line);
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("stays locked"), "{out}");
    let (code, _, err) = run.raul(&line);
    std::fs::write(&gate, b"").unwrap();
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("run nv-rs (program)"), "{err}");
    let pid = out.split("(pid ").nth(1).unwrap();
    let pid: u32 = pid[..pid.find(')').unwrap()].parse().unwrap();
    let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while find_pid(&HostProcesses, pid) == PidCheck::Running {
        assert!(std::time::Instant::now() < end, "the game never ended");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(nvmod_plan::InstanceLock::acquire(&run.instance, "test").is_ok());
}
