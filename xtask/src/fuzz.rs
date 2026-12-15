// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask fuzz check` and `cargo xtask fuzz replay`: the parts of fuzzing that need neither
//! `cargo-fuzz` nor a nightly toolchain, so that they run on every pull request.
//!
//! A fuzz workspace is a folder with its own `Cargo.toml` and lock file, `fuzz/<component>/` or
//! `crates/<package>/fuzz/` (docs/adr/0047-flat-crates-folder.md). `check` compiles every target of
//! every workspace with the pinned toolchain. `replay` runs every committed seed file through the
//! fuzz target that owns it, once, in the target's own libFuzzer binary, and fails on a panic.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand};
use serde::Deserialize;

use crate::{fuzz_replay, git};

/// The task a skip applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// `fuzz check` leaves the workspace out.
    Check,
    /// `fuzz replay` leaves the workspace out.
    Replay,
}

impl Scope {
    fn word(self) -> &'static str {
        match self {
            Scope::Check => "check",
            Scope::Replay => "replay",
        }
    }
}

/// A fuzz workspace that is left out of one task for now, with the day it was left out and why.
#[derive(Debug, Clone, Copy)]
pub struct Skip {
    /// The workspace folder, relative to the repository root.
    pub workspace: &'static str,
    /// The task it is left out of.
    pub scope: Scope,
    /// The day the entry was added, `YYYY-MM-DD`.
    pub since: &'static str,
    /// Why, and who brings it back.
    pub reason: &'static str,
}

/// The one place where a fuzz workspace may be skipped. Each task prints its entries as a
/// warning. An entry for a workspace that now passes that task is refused, so the list cannot go
/// stale: `check` refuses an entry for a workspace that compiles, `replay` one for a workspace
/// whose targets all have seeds.
pub const SKIPPED: &[Skip] = &[];

/// What to do with fuzz.
#[derive(Debug, Args)]
pub struct FuzzArgs {
    #[command(subcommand)]
    task: FuzzTask,
}

#[derive(Debug, Subcommand)]
enum FuzzTask {
    /// Compile every target of every fuzz workspace (`cargo check --locked`), and name the
    /// workspace and target that fails.
    Check,
    /// Run every committed seed (`<workspace>/seeds/<target>/`) through its target and fail on
    /// a panic.
    Replay,
}

/// Runs a fuzz task.
pub fn run(args: &FuzzArgs) -> Result<()> {
    let root = git::root()?;
    match args.task {
        FuzzTask::Check => check(&root),
        FuzzTask::Replay => fuzz_replay::replay(&root),
    }
}

/// Every fuzz workspace of a repository, as folders relative to its root, in order.
pub fn workspaces(root: &Path) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for (parent, below) in [("fuzz", ""), ("crates", "fuzz")] {
        let Ok(entries) = std::fs::read_dir(root.join(parent)) else {
            continue;
        };
        for entry in entries {
            let name = entry?.file_name().to_string_lossy().into_owned();
            let dir = if below.is_empty() {
                format!("{parent}/{name}")
            } else {
                format!("{parent}/{name}/{below}")
            };
            if root.join(&dir).join("Cargo.toml").is_file() {
                found.push(dir);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// The problems of a skip list: an entry for a folder that is not a fuzz workspace, or twice.
#[must_use]
pub fn skip_problems(skips: &[Skip], workspaces: &[String]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for skip in skips {
        if !workspaces.iter().any(|name| name == skip.workspace) {
            problems.push(format!(
                "SKIPPED names `{}`, which is not a fuzz workspace; remove the entry",
                skip.workspace
            ));
        }
        if !seen.insert((skip.workspace, skip.scope.word())) {
            problems.push(format!(
                "SKIPPED names `{}` twice for {}",
                skip.workspace,
                skip.scope.word()
            ));
        }
    }
    problems
}

/// What a workspace's check came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// It compiles and is not skipped.
    Pass,
    /// It does not compile and is not skipped.
    Fail,
    /// It does not compile and is skipped: a warning.
    Skipped,
    /// It compiles but is on the skip list: refused, so that the entry is removed.
    StaleSkip,
}

/// Decides what a workspace's check result means given the skip list.
#[must_use]
pub fn verdict(skip: Option<&Skip>, compiles: bool) -> Verdict {
    match (skip, compiles) {
        (None, true) => Verdict::Pass,
        (None, false) => Verdict::Fail,
        (Some(_), false) => Verdict::Skipped,
        (Some(_), true) => Verdict::StaleSkip,
    }
}

pub fn skip_of(workspace: &str, scope: Scope) -> Option<&'static Skip> {
    SKIPPED
        .iter()
        .find(|skip| skip.workspace == workspace && skip.scope == scope)
}

pub fn warn_skipped(skip: &Skip) {
    eprintln!(
        "warning: fuzz {} skips `{}` since {}: {}",
        skip.scope.word(),
        skip.workspace,
        skip.since,
        skip.reason
    );
}

/// The outcome of one `cargo` run over a fuzz workspace.
#[derive(Debug, Default)]
pub struct Outcome {
    /// The cargo command succeeded.
    pub ok: bool,
    /// The targets that had a compiler error, by name.
    pub failed_targets: BTreeSet<String>,
    /// The compiler's rendered errors.
    pub rendered: Vec<String>,
    /// What cargo itself said on standard error, for failures that are not compiler errors (a
    /// stale lock file, a missing dependency).
    pub stderr: String,
}

/// Reads cargo's `--message-format json` output: the targets with errors and the rendered errors.
#[must_use]
pub fn read_messages(stdout: &str) -> Outcome {
    #[derive(Deserialize)]
    struct Target {
        name: String,
    }
    #[derive(Deserialize)]
    struct Diagnostic {
        level: String,
        rendered: Option<String>,
    }
    #[derive(Deserialize)]
    struct Line {
        reason: String,
        target: Option<Target>,
        message: Option<Diagnostic>,
    }
    let mut outcome = Outcome::default();
    for line in stdout.lines() {
        let Ok(line) = serde_json::from_str::<Line>(line) else {
            continue;
        };
        if let ("compiler-message", Some(target), Some(message)) =
            (line.reason.as_str(), line.target, line.message)
            && message.level == "error"
        {
            outcome.failed_targets.insert(target.name);
            outcome.rendered.extend(message.rendered);
        }
    }
    outcome
}

/// Runs cargo with `--locked --message-format json` over a fuzz workspace; returns whether it
/// succeeded, its standard output and its trimmed standard error.
pub fn cargo_json(
    root: &Path,
    workspace: &str,
    subcommand: &[&str],
) -> Result<(bool, String, String)> {
    let output = Command::new("cargo")
        .current_dir(root)
        .args(subcommand)
        .args(["--locked", "--message-format", "json", "--manifest-path"])
        .arg(root.join(workspace).join("Cargo.toml"))
        .output()
        .context("cannot run cargo")?;
    Ok((
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    ))
}

fn cargo(root: &Path, workspace: &str, subcommand: &[&str]) -> Result<Outcome> {
    let (ok, stdout, stderr) = cargo_json(root, workspace, subcommand)?;
    let mut outcome = read_messages(&stdout);
    outcome.ok = ok;
    outcome.stderr = stderr;
    Ok(outcome)
}

fn check(root: &Path) -> Result<()> {
    let found = workspaces(root)?;
    let mut problems = skip_problems(SKIPPED, &found);
    for workspace in &found {
        let skip = skip_of(workspace, Scope::Check);
        if skip.is_none() {
            let dir = root.join(workspace);
            let manifest = std::fs::read_to_string(dir.join("Cargo.toml"))?;
            for file in undeclared_targets(&manifest, &target_files(&dir))? {
                problems.push(format!(
                    "{workspace}: {file} has no [[bin]] in Cargo.toml, so it is never compiled"
                ));
            }
        }
        let outcome = cargo(root, workspace, &["check"])?;
        match verdict(skip, outcome.ok) {
            Verdict::Pass => eprintln!("fuzz check: {workspace}: every target compiles"),
            Verdict::Skipped => warn_skipped(skip.context("a skipped workspace has an entry")?),
            Verdict::StaleSkip => problems.push(format!(
                "{workspace} compiles now: remove its check entry from SKIPPED in xtask/src/fuzz.rs"
            )),
            Verdict::Fail => {
                for rendered in &outcome.rendered {
                    eprintln!("{rendered}");
                }
                if outcome.failed_targets.is_empty() {
                    problems.push(format!("{workspace}: {}", outcome.stderr));
                }
                for target in &outcome.failed_targets {
                    problems.push(format!("{workspace}: target `{target}` does not compile"));
                }
            }
        }
    }
    finish("fuzz check", &problems)
}

pub fn finish(task: &str, problems: &[String]) -> Result<()> {
    if problems.is_empty() {
        return Ok(());
    }
    for problem in problems {
        eprintln!("refused: {problem}");
    }
    bail!("{task}: {} problem(s)", problems.len());
}

#[derive(Deserialize)]
struct Bin {
    path: Option<String>,
}

#[derive(Deserialize)]
struct FuzzManifest {
    #[serde(default)]
    bin: Vec<Bin>,
}

/// The names of the crates of this repository that a fuzz workspace manifest depends on by path,
/// in `[dependencies]`, `[dev-dependencies]` and `[build-dependencies]`.
pub fn fuzzed_crates(manifest: &str) -> Result<BTreeSet<String>> {
    let manifest: toml::Table = toml::from_str(manifest).context("cannot read the manifest")?;
    let mut found = BTreeSet::new();
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        let Some(table) = manifest.get(section).and_then(toml::Value::as_table) else {
            continue;
        };
        for (key, value) in table {
            let Some(dependency) = value.as_table() else {
                continue;
            };
            if dependency.contains_key("path") {
                let name = dependency
                    .get("package")
                    .and_then(toml::Value::as_str)
                    .unwrap_or(key);
                found.insert(name.to_owned());
            }
        }
    }
    Ok(found)
}

/// The crates that every fuzz workspace of the repository fuzzes.
pub fn all_fuzzed_crates(root: &Path) -> Result<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    for workspace in workspaces(root)? {
        let manifest = std::fs::read_to_string(root.join(&workspace).join("Cargo.toml"))?;
        found.extend(fuzzed_crates(&manifest)?);
    }
    Ok(found)
}

/// Whether a path belongs to a fuzz workspace: `fuzz/<component>/...` or
/// `crates/<package>/fuzz/...`.
#[must_use]
pub fn is_fuzz_path(path: &str) -> bool {
    path.starts_with("fuzz/")
        || path
            .strip_prefix("crates/")
            .and_then(|rest| rest.split_once('/'))
            .is_some_and(|(_, below)| below.starts_with("fuzz/"))
}

/// Whether a tracked path is the manifest of a fuzz workspace: `fuzz/<component>/Cargo.toml` or
/// `crates/<package>/fuzz/Cargo.toml`.
#[must_use]
pub fn is_workspace_manifest(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    matches!(
        parts.as_slice(),
        ["fuzz", _, "Cargo.toml"] | ["crates", _, "fuzz", "Cargo.toml"]
    )
}

/// The files of `fuzz_targets/` that no `[[bin]]` names: cargo never compiles them, so `check`
/// would pass over a target that does not build.
pub fn undeclared_targets(manifest: &str, files: &[String]) -> Result<Vec<String>> {
    let manifest: FuzzManifest = toml::from_str(manifest).context("cannot read the manifest")?;
    let declared: BTreeSet<&str> = manifest
        .bin
        .iter()
        .filter_map(|bin| bin.path.as_deref())
        .collect();
    Ok(files
        .iter()
        .filter(|file| !declared.contains(file.as_str()))
        .cloned()
        .collect())
}

/// The `fuzz_targets/*.rs` files of a workspace, relative to it.
fn target_files(workspace: &Path) -> Vec<String> {
    let mut files: Vec<String> = std::fs::read_dir(workspace.join("fuzz_targets"))
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned()))
        .filter(|name| {
            Path::new(name)
                .extension()
                .is_some_and(|extension| extension == "rs")
        })
        .map(|name| format!("fuzz_targets/{name}"))
        .collect();
    files.sort();
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENTRY: Skip = Skip {
        workspace: "fuzz/a",
        scope: Scope::Check,
        since: "2026-01-01",
        reason: "why",
    };

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn a_skipped_workspace_that_compiles_is_refused() {
        assert_eq!(verdict(None, true), Verdict::Pass);
        assert_eq!(verdict(None, false), Verdict::Fail);
        assert_eq!(verdict(Some(&ENTRY), false), Verdict::Skipped);
        assert_eq!(verdict(Some(&ENTRY), true), Verdict::StaleSkip);
    }

    #[test]
    fn a_skip_entry_must_name_a_fuzz_workspace_once() {
        let found = names(&["fuzz/a", "fuzz/b"]);
        assert_eq!(skip_problems(&[ENTRY], &found).len(), 0);
        assert_eq!(skip_problems(&[ENTRY], &names(&["fuzz/b"])).len(), 1);
        assert_eq!(skip_problems(&[ENTRY, ENTRY], &found).len(), 1);
        let replay = Skip {
            scope: Scope::Replay,
            ..ENTRY
        };
        assert_eq!(skip_problems(&[ENTRY, replay], &found).len(), 0);
    }

    #[test]
    fn the_skip_list_entries_carry_a_date_and_a_reason() {
        for skip in SKIPPED {
            assert_eq!(
                skip.since.len(),
                10,
                "{}: the day is YYYY-MM-DD",
                skip.workspace
            );
            assert_ne!(skip.reason, "");
        }
    }

    #[test]
    fn compiler_errors_name_their_target_and_executables_are_collected() {
        let stdout = concat!(
            r#"{"reason":"compiler-message","target":{"name":"condition"},"#,
            r#""message":{"level":"error","rendered":"error: boom\n"}}"#,
            "\n",
            r#"{"reason":"compiler-message","target":{"name":"other"},"#,
            r#""message":{"level":"warning","rendered":"warning: meh\n"}}"#,
            "\n",
            "not json at all\n",
        );
        let outcome = read_messages(stdout);
        assert_eq!(
            outcome.failed_targets.into_iter().collect::<Vec<_>>(),
            ["condition"]
        );
        assert_eq!(outcome.rendered, ["error: boom\n"]);
    }

    #[test]
    fn the_fuzzed_crates_are_the_path_dependencies() {
        let manifest = "[dependencies]\nlibfuzzer-sys = \"0.4\"\na = { path = \"../../crates/a\" }\n\
                        b = { path = \"../../crates/b-real\", package = \"b\" }\n\
                        [dependencies.c]\npath = \"../../crates/c\"\n\
                        [dev-dependencies]\nd = { path = \"../../crates/d\" }\n";
        assert_eq!(
            fuzzed_crates(manifest)
                .unwrap()
                .into_iter()
                .collect::<Vec<_>>(),
            ["a", "b", "c", "d"]
        );
    }

    #[test]
    fn a_fuzz_workspace_manifest_is_found_in_the_two_accepted_places() {
        assert!(is_workspace_manifest("fuzz/loot/Cargo.toml"));
        assert!(is_workspace_manifest("crates/loot-core/fuzz/Cargo.toml"));
        assert!(!is_workspace_manifest("fuzz/Cargo.toml"));
        assert!(!is_workspace_manifest("crates/loot-core/Cargo.toml"));
        assert!(!is_workspace_manifest("fuzz/loot/seeds/Cargo.toml"));
    }

    #[test]
    fn fuzz_paths_are_the_fuzz_workspaces() {
        assert!(is_fuzz_path("fuzz/loot/seeds/condition/00"));
        assert!(is_fuzz_path("crates/loot-core/fuzz/Cargo.toml"));
        assert!(!is_fuzz_path("crates/loot-core/src/fuzzy.rs"));
        assert!(!is_fuzz_path("crates/loot-core/tests/fuzz/a.rs"));
        assert!(!is_fuzz_path("docs/fuzz/a.md"));
    }

    #[test]
    fn a_target_file_without_a_bin_entry_is_found() {
        let manifest = "[[bin]]\nname = \"a\"\npath = \"fuzz_targets/a.rs\"\n";
        let files = names(&["fuzz_targets/a.rs", "fuzz_targets/b.rs"]);
        assert_eq!(
            undeclared_targets(manifest, &files).unwrap(),
            ["fuzz_targets/b.rs"]
        );
    }
}
