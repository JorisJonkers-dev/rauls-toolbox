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
        .join("../..")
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

/// The Cargo profile this test was built with, when the folder of the test program (`target/<folder>/deps/`)
/// names one: `release`, or a profile the root manifest defines, such as `ci`. The guard is then built with the
/// same one, so that it uses what the test run has already compiled; with another profile the test compiles
/// `xtask` and all it depends on again, which outlasts the time a test may take on a slow machine. Any other
/// folder (`debug`, or the folder of a build cache) leaves Cargo's own choice.
fn profile() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let folder = exe.parent()?.parent()?.file_name()?.to_str()?.to_owned();
    let manifest = std::fs::read_to_string(repo_root().join("Cargo.toml")).ok()?;
    (folder == "release" || manifest.contains(&format!("[profile.{folder}]"))).then_some(folder)
}

fn guard(dir: &Path, args: &[&str]) -> bool {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    Command::new(cargo)
        .current_dir(dir)
        .args(["run", "--quiet", "--offline"])
        .args(profile().iter().flat_map(|p| ["--profile", p.as_str()]))
        .arg("--manifest-path")
        .arg(repo_root().join("Cargo.toml"))
        .args(["-p", "xtask", "--", "guard"])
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
