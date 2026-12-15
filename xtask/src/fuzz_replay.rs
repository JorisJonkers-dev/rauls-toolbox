// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask fuzz replay`: every committed seed, through the fuzz target that owns it.
//!
//! A seed is a small input file in `<fuzz workspace>/seeds/<target>/`. Each target is built as the
//! ordinary libFuzzer binary that `cargo fuzz` would build, with the pinned stable toolchain, and
//! run on one seed at a time with `-runs=0`: libFuzzer reads the file, calls the body of
//! `fuzz_target!` once and exits. A panic or a failed assertion aborts the process, and the replay
//! fails naming the workspace, the target and the seed. Nothing here needs `cargo-fuzz` or
//! nightly, and the code under test is the real target body, not a copy of it.
//!
//! The seeds are made by hand or generated from the testkits: empty input, one byte, a short
//! malformed header. `cargo xtask guard` refuses game data by magic bytes, so a seed never starts
//! with a game file's signature.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::fuzz::{
    SKIPPED, Scope, cargo_json, finish, read_messages, skip_of, skip_problems, warn_skipped,
    workspaces,
};

/// The `[[bin]]` names of a fuzz workspace manifest, which are its fuzz targets.
pub fn targets(manifest: &str) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Bin {
        name: String,
    }
    #[derive(Deserialize)]
    struct Manifest {
        #[serde(default)]
        bin: Vec<Bin>,
    }
    let manifest: Manifest = toml::from_str(manifest).context("cannot read the manifest")?;
    Ok(manifest.bin.into_iter().map(|bin| bin.name).collect())
}

/// The seed files of one target: every file directly in `seeds/<target>/`, in name order.
pub fn seeds(workspace: &Path, target: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(workspace.join("seeds").join(target))
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            path.is_file()
                && !path
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with('.'))
        })
        .collect();
    files.sort();
    files
}

/// The targets of a workspace that have no seed file.
#[must_use]
pub fn unseeded(workspace: &Path, targets: &[String]) -> Vec<String> {
    targets
        .iter()
        .filter(|target| seeds(workspace, target).is_empty())
        .cloned()
        .collect()
}

/// The folders under `seeds/` that belong to no target: a misspelt target name.
#[must_use]
pub fn stray_seed_folders(workspace: &Path, targets: &[String]) -> Vec<String> {
    let mut stray: Vec<String> = std::fs::read_dir(workspace.join("seeds"))
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| path.is_dir())
        .filter_map(|path| Some(path.file_name()?.to_string_lossy().into_owned()))
        .filter(|name| !targets.contains(name))
        .collect();
    stray.sort();
    stray
}

/// The executable of each binary target cargo reports building, by target name.
#[must_use]
pub fn executables(stdout: &str) -> Vec<(String, PathBuf)> {
    #[derive(Deserialize)]
    struct Target {
        name: String,
    }
    #[derive(Deserialize)]
    struct Line {
        reason: String,
        target: Option<Target>,
        executable: Option<PathBuf>,
    }
    stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<Line>(line).ok())
        .filter(|line| line.reason == "compiler-artifact")
        .filter_map(|line| Some((line.target?.name, line.executable?)))
        .collect()
}

/// Replays every seed of every fuzz workspace that is not skipped.
pub fn replay(root: &Path) -> Result<()> {
    let found = workspaces(root)?;
    let mut problems = skip_problems(SKIPPED, &found);
    let scratch = std::env::temp_dir().join(format!("raul-fuzz-replay-{}", std::process::id()));
    std::fs::create_dir_all(&scratch)?;
    for workspace in &found {
        let dir = root.join(workspace);
        let names = targets(&std::fs::read_to_string(dir.join("Cargo.toml"))?)?;
        if let Some(skip) = skip_of(workspace, Scope::Replay) {
            if unseeded(&dir, &names).is_empty() {
                problems.push(format!(
                    "{workspace}: every target has seeds now: remove its replay entry from \
                     SKIPPED in xtask/src/fuzz.rs"
                ));
            } else {
                warn_skipped(skip);
                continue;
            }
        }
        for stray in stray_seed_folders(&dir, &names) {
            problems.push(format!(
                "{workspace}/seeds/{stray}: no fuzz target has that name"
            ));
        }
        let (built, stdout, stderr) = cargo_json(root, workspace, &["build", "--bins"])?;
        if !built {
            for rendered in read_messages(&stdout).rendered {
                eprintln!("{rendered}");
            }
            problems.push(format!("{workspace}: the targets do not build: {stderr}"));
            continue;
        }
        let executables = executables(&stdout);
        let mut count = 0;
        for name in &names {
            let files = seeds(&dir, name);
            if files.is_empty() {
                problems.push(format!(
                    "{workspace}: target `{name}` has no seed in {workspace}/seeds/{name}/"
                ));
                continue;
            }
            let Some((_, executable)) = executables.iter().find(|(built, _)| built == name) else {
                problems.push(format!("{workspace}: target `{name}` was not built"));
                continue;
            };
            for file in files {
                count += 1;
                if let Err(problem) = replay_one(executable, &file, &scratch) {
                    problems.push(format!(
                        "{workspace}: target `{name}` fails on seed {}: {problem}",
                        file.strip_prefix(root).unwrap_or(&file).display()
                    ));
                }
            }
        }
        eprintln!(
            "fuzz replay: {workspace}: {count} seed(s) through {} target(s)",
            names.len()
        );
    }
    let _ = std::fs::remove_dir_all(&scratch);
    finish("fuzz replay", &problems)
}

/// Runs one seed through one target's binary. libFuzzer treats a file argument as a corpus entry
/// and, with `-runs=0`, runs just that and exits; a panic aborts the process.
fn replay_one(executable: &Path, seed: &Path, scratch: &Path) -> Result<()> {
    let mut artifacts = std::ffi::OsString::from("-artifact_prefix=");
    artifacts.push(scratch);
    artifacts.push("/");
    let output = Command::new(executable)
        .arg("-runs=0")
        .arg("-timeout=60")
        .arg(artifacts)
        .arg(seed)
        .output()
        .with_context(|| format!("cannot run {}", executable.display()))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let tail: Vec<&str> = stderr.lines().rev().take(6).collect();
    bail!(
        "{}: {}",
        output.status,
        tail.into_iter().rev().collect::<Vec<_>>().join(" | ")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn the_targets_are_the_bins_of_the_manifest() {
        let manifest = "[package]\nname = \"x\"\n\n[[bin]]\nname = \"a\"\npath = \"a.rs\"\n\n\
                        [[bin]]\nname = \"b\"\npath = \"b.rs\"\n";
        assert_eq!(targets(manifest).unwrap(), ["a", "b"]);
        assert_eq!(targets("[package]\nname = \"x\"\n").unwrap().len(), 0);
    }

    #[test]
    fn seeds_are_the_plain_files_of_the_target_folder_in_name_order() {
        let root = std::env::temp_dir().join(format!("xtask-seeds-{}", std::process::id()));
        let folder = root.join("seeds").join("t");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("b"), b"").unwrap();
        std::fs::write(folder.join("a"), b"x").unwrap();
        std::fs::write(folder.join(".keep"), b"").unwrap();
        std::fs::create_dir_all(root.join("seeds").join("typo")).unwrap();
        let found: Vec<String> = seeds(&root, "t")
            .iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(found, ["a", "b"]);
        assert_eq!(seeds(&root, "missing").len(), 0);
        assert_eq!(stray_seed_folders(&root, &names(&["t"])), ["typo"]);
        assert_eq!(
            unseeded(&root, &names(&["t", "typo", "missing"])),
            ["typo", "missing"]
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn executables_are_read_from_the_artifacts_that_have_one() {
        let stdout = concat!(
            r#"{"reason":"compiler-artifact","target":{"name":"sort_graph"},"#,
            r#""executable":"/t/sort_graph"}"#,
            "\n",
            r#"{"reason":"compiler-artifact","target":{"name":"dep"},"executable":null}"#,
            "\n",
            "not json at all\n",
        );
        assert_eq!(
            executables(stdout),
            [("sort_graph".to_owned(), PathBuf::from("/t/sort_graph"))]
        );
    }

    /// The committed fuzz workspaces, as the replay sees them: every target of a workspace that
    /// is not skipped has a seed, no seed folder is misspelt, and the skip list names real
    /// workspaces. This runs with the ordinary tests, so a new target without a seed fails the
    /// pull request before the replay is built.
    #[test]
    fn every_committed_fuzz_target_has_a_seed_unless_skipped() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let found = workspaces(&root).unwrap();
        assert_eq!(skip_problems(SKIPPED, &found), Vec::<String>::new());
        for workspace in &found {
            let dir = root.join(workspace);
            let names = targets(&std::fs::read_to_string(dir.join("Cargo.toml")).unwrap()).unwrap();
            let missing = unseeded(&dir, &names);
            match skip_of(workspace, Scope::Replay) {
                Some(_) => assert_ne!(missing.len(), 0, "{workspace}: drop the stale skip"),
                None => assert_eq!(missing.len(), 0, "{workspace}: no seed for {missing:?}"),
            }
            assert_eq!(stray_seed_folders(&dir, &names).len(), 0, "{workspace}");
        }
    }
}
