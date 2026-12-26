// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask affected`: which crates a change can affect, across the root workspace, the engine, Raul's window
//! (docs/PLAN.md, section 11).
//!
//! A changed file marks the crate that holds it; every crate that depends on a marked crate is
//! marked too, across the workspace boundary. Some paths mark everything, and some mark
//! nothing.

use std::collections::BTreeSet;
use std::io::Write as _;

use anyhow::{Context, Result};
use clap::Args;

use crate::{fuzz, git, meta};

/// Path prefixes whose change can affect every crate.
const EVERYTHING: &[&str] = &[
    ".github/",
    ".cargo/",
    ".config/",
    "rust-toolchain.toml",
    "mise.toml",
    "Cargo.toml",
    "xtask/",
];

/// What a change affects.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Affected {
    /// Every crate of every workspace is affected.
    pub everything: bool,
    /// The affected crates, by name.
    pub crates: BTreeSet<String>,
    /// A manifest, a lock file or `deny.toml` changed.
    pub deny: bool,
}

/// Works out what a set of changed paths affects.
pub fn affected(workspaces: &[meta::Workspace], changed: &[String]) -> Affected {
    let mut result = Affected::default();
    let members: Vec<&meta::Member> = workspaces
        .iter()
        .flat_map(|workspace| &workspace.members)
        .collect();
    for path in changed {
        let name = path.rsplit('/').next().unwrap_or(path);
        if matches!(name, "Cargo.toml" | "Cargo.lock" | "deny.toml") {
            result.deny = true;
        }
        if EVERYTHING
            .iter()
            .any(|prefix| path == prefix || (prefix.ends_with('/') && path.starts_with(prefix)))
        {
            result.everything = true;
            continue;
        }
        if let Some(workspace) = workspaces.iter().find(|workspace| {
            *path == join(workspace.dir, "Cargo.lock") || *path == join(workspace.dir, "Cargo.toml")
        }) {
            result
                .crates
                .extend(workspace.members.iter().map(|member| member.name.clone()));
            continue;
        }
        // The crate with the longest folder that holds the path owns it.
        let owner = members
            .iter()
            .filter(|member| {
                path.strip_prefix(member.dir.as_str())
                    .is_some_and(|rest| rest.starts_with('/'))
            })
            .max_by_key(|member| member.dir.len());
        if let Some(member) = owner {
            result.crates.insert(member.name.clone());
        }
    }
    let dependents = meta::dependents(workspaces);
    let mut queue: Vec<String> = result.crates.iter().cloned().collect();
    while let Some(name) = queue.pop() {
        for dependent in dependents.get(name.as_str()).into_iter().flatten() {
            if result.crates.insert((*dependent).to_owned()) {
                queue.push((*dependent).to_owned());
            }
        }
    }
    if result.everything {
        result.crates = members.iter().map(|member| member.name.clone()).collect();
    }
    result
}

fn join(dir: &str, file: &str) -> String {
    if dir.is_empty() {
        file.to_owned()
    } else {
        format!("{dir}/{file}")
    }
}

/// The nextest filterset that selects the affected crates of one workspace, or `None` when
/// none of its crates is affected.
pub fn filterset(workspace: &meta::Workspace, affected: &Affected) -> Option<String> {
    if affected.everything {
        return Some("all()".to_owned());
    }
    let parts: Vec<String> = workspace
        .members
        .iter()
        .filter(|member| affected.crates.contains(&member.name))
        .map(|member| format!("package({})", member.name))
        .collect();
    (!parts.is_empty()).then(|| parts.join(" | "))
}

/// Whether the fuzz job has work: a fuzz folder changed, or a crate a fuzz workspace fuzzes is
/// affected (or everything is).
pub fn fuzz_affected(fuzzed: &BTreeSet<String>, changed: &[String], affected: &Affected) -> bool {
    affected.everything
        || changed.iter().any(|path| fuzz::is_fuzz_path(path))
        || affected.crates.iter().any(|name| fuzzed.contains(name))
}

/// The folder of the front end. It is no crate, so nothing of Cargo knows it.
const FRONT_END: &str = "apps/raul-ui/";

/// Whether the front end job has work: a file of the front end changed, or the program `raul` is
/// affected (or everything is), because the front end keeps a copy of what `raul schema` prints.
pub fn front_end_affected(changed: &[String], affected: &Affected) -> bool {
    affected.everything
        || affected.crates.contains("raul")
        || changed.iter().any(|path| path.starts_with(FRONT_END))
}

/// The page of the library for Python. The tests of the library run its examples.
const PYTHON_PAGE: &str = "docs/features/python-library.md";

/// Whether the job of the library for Python has work: a file of the library or its page changed, or a crate that it is
/// built from is affected (or everything is).
pub fn python_affected(
    workspaces: &[meta::Workspace],
    changed: &[String],
    affected: &Affected,
) -> bool {
    changed.iter().any(|path| path == PYTHON_PAGE)
        || workspaces
            .iter()
            .any(|one| one.dir == meta::PYTHON && filterset(one, affected).is_some())
}

/// Folders whose change never takes the fast path even though no crate owns them: the catalogues
/// are checked by `tally` in CI, and `workspace-hack/` changes what every build resolves.
const NEVER_FAST: &[&str] = &["catalogue/", "workspace-hack/"];

/// Whether a pull request takes the fast path: no crate, no manifest, no lock file, no workflow
/// or tooling file and no fuzz folder is affected, so only the guard and the documentation checks
/// need to run. The `Pipeline Complete` check counts the jobs the plan skips as passed.
pub fn fast_path(changed: &[String], result: &Affected) -> bool {
    !result.everything
        && !result.deny
        && result.crates.is_empty()
        && !changed.iter().any(|path| {
            fuzz::is_fuzz_path(path) || NEVER_FAST.iter().any(|prefix| path.starts_with(prefix))
        })
}

/// Arguments of `cargo xtask affected`.
#[derive(Debug, Args)]
pub struct AffectedArgs {
    /// Compare with the merge base of this revision.
    #[arg(long, value_name = "REV")]
    base: String,
    /// Append the result to the file named by `GITHUB_OUTPUT`, as `key=value` lines.
    #[arg(long)]
    github_output: bool,
}

/// Prints what a change affects.
pub fn run(args: &AffectedArgs) -> Result<()> {
    let root = git::root()?;
    let workspaces = meta::load_every(&root)?;
    let changed = git::all_changed_paths(&root, &args.base)?;
    let result = affected(&workspaces, &changed);
    let filter = |dir: &str| {
        workspaces
            .iter()
            .find(|workspace| workspace.dir == dir)
            .and_then(|workspace| filterset(workspace, &result))
    };
    let (root_filter, engine_filter) = (filter(""), filter("engine"));
    let fuzz = fuzz_affected(&fuzz::all_fuzzed_crates(&root)?, &changed, &result);
    let front_end = front_end_affected(&changed, &result);
    let window = filter(meta::WINDOW).is_some();
    let python = python_affected(&workspaces, &changed, &result);
    let fast = fast_path(&changed, &result);
    let lines = [
        format!("fast_path={fast}"),
        format!("rust={}", root_filter.is_some() || engine_filter.is_some()),
        format!("root={}", root_filter.is_some()),
        format!("engine={}", engine_filter.is_some()),
        format!("root_filter={}", root_filter.unwrap_or_default()),
        format!("engine_filter={}", engine_filter.unwrap_or_default()),
        format!("deny={}", result.deny),
        format!("fuzz={fuzz}"),
        format!("front_end={front_end}"),
        format!("window={window}"),
        format!("python={python}"),
    ];
    if args.github_output {
        let path = std::env::var_os("GITHUB_OUTPUT").context("GITHUB_OUTPUT is not set")?;
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)?;
        for line in &lines {
            writeln!(file, "{line}")?;
        }
    }
    for line in &lines {
        println!("{line}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(name: &str, dir: &str, deps: &[&str]) -> meta::Member {
        meta::Member {
            name: name.to_owned(),
            dir: dir.to_owned(),
            internal_deps: deps.iter().map(|dep| (*dep).to_owned()).collect(),
        }
    }

    fn workspaces() -> Vec<meta::Workspace> {
        vec![
            meta::Workspace {
                dir: "",
                members: vec![
                    member("nvbase-schema", "crates/base/nvbase-schema", &[]),
                    member(
                        "nvplay-contract",
                        "crates/play/nvplay-contract",
                        &["nvbase-schema"],
                    ),
                    member("raul-cli", "crates/raul/raul-cli", &[]),
                    member("raul", "crates/raul/raul", &["raul-cli"]),
                ],
                resolved: BTreeSet::new(),
            },
            meta::Workspace {
                dir: "engine",
                members: vec![member(
                    "nvengine",
                    "engine/crates/nvengine",
                    &["nvplay-contract"],
                )],
                resolved: BTreeSet::new(),
            },
            meta::Workspace {
                dir: meta::WINDOW,
                members: vec![member("raul-desktop", meta::WINDOW, &["raul-cli"])],
                resolved: BTreeSet::new(),
            },
            meta::Workspace {
                dir: meta::PYTHON,
                members: vec![member("raul-python", meta::PYTHON, &["nvbase-schema"])],
                resolved: BTreeSet::new(),
            },
        ]
    }

    fn names(result: &Affected) -> Vec<&str> {
        result.crates.iter().map(String::as_str).collect()
    }

    #[test]
    fn a_change_marks_its_crate_and_its_dependents_only() {
        let result = affected(
            &workspaces(),
            &["crates/raul/raul-cli/src/lib.rs".to_owned()],
        );
        assert_eq!(names(&result), ["raul", "raul-cli", "raul-desktop"]);
        let all = workspaces();
        assert_eq!(
            filterset(&all[0], &result).as_deref(),
            Some("package(raul-cli) | package(raul)")
        );
        assert_eq!(filterset(&all[1], &result), None);
    }

    #[test]
    fn a_root_change_reaches_the_engine_workspace() {
        let result = affected(
            &workspaces(),
            &["crates/base/nvbase-schema/src/lib.rs".to_owned()],
        );
        assert_eq!(
            names(&result),
            [
                "nvbase-schema",
                "nvengine",
                "nvplay-contract",
                "raul-python"
            ]
        );
    }

    #[test]
    fn the_window_is_reached_through_its_own_files_its_crates_and_their_manifests_only() {
        let run = |path: &str| {
            let all = workspaces();
            filterset(&all[2], &affected(&all, &[path.to_owned()])).is_some()
        };
        for path in [
            "apps/raul-desktop/src/machine.rs",
            "apps/raul-desktop/Cargo.lock",
            "crates/raul/raul-cli/Cargo.toml",
            "Cargo.lock",
            ".github/workflows/pr.yml",
        ] {
            assert!(run(path), "{path}");
        }
        for path in [
            "crates/raul/raul/src/main.rs",
            "engine/crates/nvengine/src/lib.rs",
            "apps/raul-desktop-notes.md",
            "docs/PLAN.md",
        ] {
            assert!(!run(path), "{path}");
        }
    }

    #[test]
    fn the_library_for_python_is_reached_through_its_own_files_its_page_and_its_crates_only() {
        let run = |path: &str| {
            let (all, changed) = (workspaces(), [path.to_owned()]);
            python_affected(&all, &changed, &affected(&all, &changed))
        };
        for path in [
            "python/src/module.rs",
            "python/rauls_toolbox.pyi",
            "python/Cargo.lock",
            "docs/features/python-library.md",
            "crates/base/nvbase-schema/src/lib.rs",
        ] {
            assert!(run(path), "{path}");
        }
        for path in ["crates/raul/raul-cli/src/lib.rs", "docs/features/lod.md"] {
            assert!(!run(path), "{path}");
        }
    }

    #[test]
    fn a_docs_only_change_marks_nothing() {
        let result = affected(
            &workspaces(),
            &["docs/PLAN.md".to_owned(), "README.md".to_owned()],
        );
        assert_eq!(result, Affected::default());
    }

    #[test]
    fn fuzz_runs_for_a_fuzzed_crate_a_fuzz_folder_or_everything() {
        let fuzzed: BTreeSet<String> = ["nvbase-schema".to_owned()].into();
        let run = |changed: &[&str]| {
            let changed: Vec<String> = changed.iter().map(|path| (*path).to_owned()).collect();
            fuzz_affected(&fuzzed, &changed, &affected(&workspaces(), &changed))
        };
        // A fuzzed crate, and a crate that depends on one, are affected through the crate itself.
        assert!(run(&["crates/base/nvbase-schema/src/lib.rs"]));
        // A crate nobody fuzzes does not start the job; neither does a document.
        assert!(!run(&["crates/raul/raul-cli/src/lib.rs", "docs/PLAN.md"]));
        // A fuzz folder does, with no crate changed.
        assert!(run(&["fuzz/loot/seeds/condition/00"]));
        assert!(run(&["crates/raul-cli/fuzz/fuzz_targets/a.rs"]));
        // A workflow change affects everything, fuzzing included.
        assert!(run(&[".github/workflows/pr.yml"]));
    }

    #[test]
    fn the_front_end_job_runs_for_its_folder_the_program_raul_or_everything() {
        let run = |changed: &[&str]| {
            let changed: Vec<String> = changed.iter().map(|path| (*path).to_owned()).collect();
            front_end_affected(&changed, &affected(&workspaces(), &changed))
        };
        assert!(run(&["apps/raul-ui/src/service/jobs.json"]));
        // What `raul` is built from can change what `raul schema` prints.
        assert!(run(&["crates/raul/raul-cli/src/lib.rs"]));
        assert!(run(&[".github/actions/front-end/action.yml"]));
        // A crate that `raul` does not use, a document, and a folder with a similar name do not start it.
        assert!(!run(&[
            "crates/play/nvplay-contract/src/lib.rs",
            "docs/PLAN.md",
            "apps/raul-ui-notes.md"
        ]));
    }

    fn takes_fast_path(changed: &[&str]) -> bool {
        let changed: Vec<String> = changed.iter().map(|path| (*path).to_owned()).collect();
        let result = affected(&workspaces(), &changed);
        fast_path(&changed, &result)
    }

    #[test]
    fn a_docs_or_specs_change_takes_the_fast_path() {
        assert!(takes_fast_path(&["docs/PLAN.md", "README.md"]));
        assert!(takes_fast_path(&[
            "specs/loot/spec.md",
            "docs/features/INDEX.md"
        ]));
        assert!(takes_fast_path(&["GLOSSARY.md"]));
        assert!(takes_fast_path(&[]));
    }

    #[test]
    fn a_crate_change_never_takes_the_fast_path() {
        assert!(!takes_fast_path(&["crates/raul/raul-cli/src/lib.rs"]));
        assert!(!takes_fast_path(&[
            "docs/PLAN.md",
            "crates/base/nvbase-schema/src/lib.rs"
        ]));
        // A crate's own manifest changes its crate.
        assert!(!takes_fast_path(&["crates/raul/raul-cli/Cargo.toml"]));
    }

    #[test]
    fn a_workflow_or_xtask_change_never_takes_the_fast_path() {
        assert!(!takes_fast_path(&[".github/workflows/pr.yml"]));
        assert!(!takes_fast_path(&[".github/ISSUE_TEMPLATE/task.yml"]));
        assert!(!takes_fast_path(&["xtask/src/affected.rs"]));
    }

    #[test]
    fn a_manifest_or_tooling_change_never_takes_the_fast_path() {
        assert!(!takes_fast_path(&["Cargo.toml"]));
        assert!(!takes_fast_path(&["engine/Cargo.toml"]));
        assert!(!takes_fast_path(&["mise.toml"]));
        assert!(!takes_fast_path(&["rust-toolchain.toml"]));
        assert!(!takes_fast_path(&[".config/nextest.toml"]));
        assert!(!takes_fast_path(&[".cargo/config.toml"]));
    }

    #[test]
    fn a_lock_or_deny_change_never_takes_the_fast_path() {
        assert!(!takes_fast_path(&["Cargo.lock"]));
        assert!(!takes_fast_path(&["engine/Cargo.lock"]));
        assert!(!takes_fast_path(&["deny.toml"]));
    }

    #[test]
    fn a_fuzz_change_never_takes_the_fast_path() {
        assert!(!takes_fast_path(&["fuzz/loot/seeds/condition/00"]));
        assert!(!takes_fast_path(&[
            "crates/raul-cli/fuzz/fuzz_targets/a.rs"
        ]));
    }

    #[test]
    fn a_catalogue_or_workspace_hack_change_never_takes_the_fast_path() {
        assert!(!takes_fast_path(&["catalogue/loot/ref/condition.tsv"]));
        assert!(!takes_fast_path(&[
            "docs/PLAN.md",
            "catalogue/nvdata/rows.toml"
        ]));
        assert!(!takes_fast_path(&["workspace-hack/Cargo.toml"]));
    }

    #[test]
    fn a_workflow_change_marks_everything_and_a_lock_change_its_workspace() {
        let result = affected(&workspaces(), &[".github/workflows/pr.yml".to_owned()]);
        assert!(result.everything);
        assert_eq!(result.crates.len(), 7);
        let result = affected(&workspaces(), &["engine/Cargo.lock".to_owned()]);
        assert!(!result.everything && result.deny);
        assert_eq!(names(&result), ["nvengine"]);
    }
}
