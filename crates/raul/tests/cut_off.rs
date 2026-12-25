// SPDX-License-Identifier: GPL-3.0-only
//! A change of the mods that fails halfway, or that is stopped from outside: every file is as it was before.
//!
//! Only a program of its own shows this one: the place where a change fails is named in its environment, and a signal
//! reaches a whole program.
// This test starts the built binary, which is not a tool call (see clippy.toml).
#![allow(clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, Output};

use nvmod_testkit::{BaseBuilder, Mo2Builder, ModSpec, ZipBuilder, snapshot};

/// A made-up home with an Instance of two Mods, `Alpha` above `Beta`, imported from Mod Organizer 2 and staged.
struct Home {
    temp: tempfile::TempDir,
}

impl Home {
    fn new() -> Self {
        let home = Self {
            temp: tempfile::tempdir().expect("temp dir"),
        };
        BaseBuilder::steam().write(&home.at("game"));
        let a_mod = |name: &str| {
            let own = format!("textures/{}.txt", name.to_lowercase());
            ModSpec::new(name)
                .file(&format!("{name}.esp"), b"made up")
                .file(&own, b"own")
        };
        Mo2Builder::new(&home.at("game"))
            .mod_dir(a_mod("Alpha"))
            .mod_dir(a_mod("Beta"))
            .profile(
                "Default",
                &["+Alpha", "+Beta"],
                &["FalloutNV.esm", "Alpha.esp", "Beta.esp"],
            )
            .write(&home.at("mo2"));
        let folder = |name: &str| format!("{name} = {}\n", serde_json::json!(home.at(name)));
        let settings = format!(
            "schema_version = 1\n[instances]\ncurrent = \"main\"\n[instances.folders]\n{}{}",
            folder("main"),
            folder("second")
        );
        std::fs::create_dir_all(home.at("config")).expect("config folder");
        std::fs::write(home.at("config").join("config.toml"), settings).expect("settings");
        ZipBuilder::new()
            .file("Roads.esp", b"made up")
            .write(&home.at("Roads.zip"));
        home.done(&home.import("main"));
        home.done(&words("profile stage"));
        home
    }

    fn at(&self, name: &str) -> PathBuf {
        self.temp.path().join(name)
    }

    /// The words that import the Mod Organizer 2 instance as `instance`.
    fn import(&self, instance: &str) -> Vec<String> {
        let path = |name: &str| self.at(name).display().to_string();
        let (mo2, game) = (path("mo2"), path("game"));
        ["instance", "import-mo2", "--mo2", &mo2, "--game", &game]
            .into_iter()
            .chain(["--instance", instance])
            .map(str::to_owned)
            .collect()
    }

    /// `raul` with `args`, which asks nothing and has nothing of the environment of this machine.
    fn raul(&self, args: &[String]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_raul"));
        command
            .env_clear()
            .env("HOME", self.temp.path())
            .env("USERPROFILE", self.temp.path())
            .env("RAUL_CONFIG_DIR", self.at("config"))
            .env("NVMOD_STATE_DIR", self.at("state"))
            .args(args)
            .arg("--yes");
        command
    }

    fn done(&self, args: &[String]) {
        let out = self.raul(args).output().expect("raul runs");
        assert_eq!(out.status.code(), Some(0), "{args:?}: {}", said(&out));
    }

    /// The files of the Instance without the notes of the mod manager itself: the journal, the lock,
    /// the backups and the list of what is staged.
    fn files(&self) -> BTreeMap<String, Vec<u8>> {
        let mut files = snapshot(&self.at("main"));
        let own = [".nvmod", "backups", "staging/Default.json"];
        files.retain(|file, _| !own.iter().any(|start| file.starts_with(start)));
        files
    }
}

fn said(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn words(line: &str) -> Vec<String> {
    line.split(' ').map(str::to_owned).collect()
}

/// The files that are not the same in both.
fn differ(one: &BTreeMap<String, Vec<u8>>, other: &BTreeMap<String, Vec<u8>>) -> Vec<String> {
    let missing = other.keys().filter(|file| !one.contains_key(*file));
    let changed = one
        .iter()
        .filter(|(file, bytes)| other.get(*file) != Some(*bytes));
    changed
        .map(|(file, _)| file)
        .chain(missing)
        .cloned()
        .collect()
}

#[test]
fn a_change_that_fails_at_any_step_leaves_every_file_as_it_was() {
    let home = Home::new();
    std::fs::create_dir_all(home.at("main").join("overwrite")).expect("overwrite");
    std::fs::write(home.at("main").join("overwrite").join("a.log"), b"a").expect("a log");
    home.done(&words("profile stage"));
    let install = format!("mods install {}", home.at("Roads.zip").display());
    let before = home.files();
    let mut failed = 0;
    for change in [
        install.as_str(),
        "mods remove Alpha",
        "mods rename Beta Gamma",
        "mods clone Beta --to Copy",
        "mods separator add Group --after Alpha",
        "mods overwrite create-mod Logs",
    ] {
        for step in ["mod", "lists", "stage"] {
            let mut command = home.raul(&words(change));
            let out = command.env("NVMOD_FAIL_AT", step).output().expect("raul");
            if out.status.success() {
                // This change has no such step.
                home.done(&words("instance undo"));
            } else {
                failed += 1;
                assert_eq!(out.status.code(), Some(4), "{change}: {}", said(&out));
            }
            assert_eq!(
                differ(&home.files(), &before),
                [""; 0],
                "{change} at {step}"
            );
        }
    }
    assert!(failed >= 12, "only {failed} changes failed");
}

#[test]
fn a_sweep_that_was_cut_off_gives_the_same_files_when_it_runs_again() {
    let swept = |cut_at: Option<&str>| {
        let home = Home::new();
        let tree = home.at("main").join("staging").join("Default").join("data");
        std::fs::write(tree.join("run.log"), b"log").expect("a new file");
        std::fs::remove_file(tree.join("textures").join("alpha.txt")).expect("a deleted file");
        let sweep = words("mods overwrite sweep");
        if let Some(step) = cut_at {
            let mut command = home.raul(&sweep);
            let out = command.env("NVMOD_FAIL_AT", step).output().expect("raul");
            assert_eq!(out.status.code(), Some(4), "{step}: {}", said(&out));
        }
        home.done(&sweep);
        let mut files = home.files();
        // It names the folder of this home.
        files.remove("nvmod-instance.json");
        files
    };
    let whole = swept(None);
    assert_eq!(whole["overwrite/run.log"], b"log");
    assert!(whole.contains_key("staging/Default/data/textures/alpha.txt"));
    for step in ["mod", "lists", "stage"] {
        assert_eq!(
            differ(&swept(Some(step)), &whole),
            [""; 0],
            "cut off at {step}"
        );
    }
}

/// Starts `args`, waits until it is at `step`, asks it to stop as a system does, and gives what it left.
#[cfg(unix)]
fn stopped_at(home: &Home, step: &str, args: &[String]) -> Output {
    use std::process::Stdio;
    use std::time::{Duration, Instant};
    let mark = home.at("at-step");
    let mut command = home.raul(args);
    let child = command
        .env("NVMOD_PAUSE_AT", step)
        .env("NVMOD_PAUSE_FILE", &mark)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("raul starts");
    let started = Instant::now();
    while !mark.exists() {
        assert!(started.elapsed() < Duration::from_secs(30), "no {step}");
        std::thread::sleep(Duration::from_millis(5));
    }
    std::fs::remove_file(&mark).expect("the mark");
    let sent = Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status();
    assert!(sent.expect("kill runs").success());
    child.wait_with_output().expect("raul ends")
}

#[cfg(unix)]
#[test]
fn a_change_that_is_stopped_from_outside_leaves_every_file_as_it_was() {
    let home = Home::new();
    let install = format!("mods install {}", home.at("Roads.zip").display());
    let before = home.files();
    for (step, change) in [
        ("stage", install.as_str()),
        ("stage", "mods disable Alpha"),
        ("sort-times", "plugins move Beta.esp --top"),
    ] {
        let out = stopped_at(&home, step, &words(change));
        assert_eq!(out.status.code(), Some(4), "{change}: {}", said(&out));
        assert_eq!(differ(&home.files(), &before), [""; 0], "{change}");
    }
    let out = stopped_at(&home, "import-mod", &home.import("second"));
    assert_eq!(out.status.code(), Some(4), "{}", said(&out));
    assert!(!home.at("second").exists(), "a half-made Instance is left");
}
