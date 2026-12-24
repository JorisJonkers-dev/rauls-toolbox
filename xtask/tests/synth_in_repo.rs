// SPDX-License-Identifier: GPL-3.0-only
//! A world written into the default folder of a repository (`.synth/<preset>-<seed>/`, which `.gitignore` lists)
//! changes nothing git sees, and `cargo xtask guard` stays green; the same files forced into the index are refused.
//!
//! Joins: `nvdev-synth` (the files, game types among them), this repository's own `.gitignore` and `guard.toml`,
//! and the `xtask` guard, run as a program in a scratch repository. What no lower level could show: that the
//! ignore rule and the guard's rules, as written in this repository, agree about the folder `cargo xtask synth` uses.

use std::path::{Path, PathBuf};
use std::process::Command;

use nvdev_synth::preset::{Preset, materialise};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .unwrap()
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Runs `cargo xtask guard` in `dir`, with the program that Cargo built together with this test. Starting it through
/// Cargo instead would compile `xtask` inside the test run, which took minutes on a CI runner.
fn guard(dir: &Path, args: &[&str]) -> bool {
    Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(dir)
        .arg("guard")
        .args(args)
        .status()
        .unwrap()
        .success()
}

#[test]
fn a_world_in_the_default_folder_leaves_git_clean_and_the_guard_green_and_the_guard_refuses_it_when_forced_in()
 {
    let dir = std::env::temp_dir().join(format!("nvdev-synth-repo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q"]);
    std::fs::copy(repo_root().join(".gitignore"), dir.join(".gitignore")).unwrap();
    std::fs::copy(repo_root().join("guard.toml"), dir.join("guard.toml")).unwrap();
    git(&dir, &["add", ".gitignore", "guard.toml"]);
    git(
        &dir,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "-q",
            "-m",
            "base",
        ],
    );

    let out = dir.join(".synth/ttw-demo-1");
    materialise(Preset::TtwDemo, 1, &out).unwrap();
    assert!(
        out.join("fnv/FalloutNV.exe").is_file() && out.join("fnv/Data/FalloutNV.esm").is_file()
    );

    assert_eq!(
        git(&dir, &["status", "--porcelain"]).trim(),
        "",
        "git sees nothing"
    );
    assert_eq!(
        git(&dir, &["ls-files", "--others", "--exclude-standard"]).trim(),
        ""
    );
    assert!(guard(&dir, &[]), "the guard over tracked files is green");

    // The control: the guard would refuse these files if the ignore rule did not keep them out.
    git(&dir, &["add", "-f", ".synth"]);
    assert!(
        !guard(&dir, &["--staged"]),
        "forced into the index, the guard refuses game-type files"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
