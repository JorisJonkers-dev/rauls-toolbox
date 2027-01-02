// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask check <component>`: format, lint and test the crates of one component (the crates
//! that share a name prefix), so that a change to one component is checked by one command and
//! nothing else is built. `--changed` takes the crates from `cargo xtask affected` for the working
//! tree instead of a name. The format step reads every Rust file that git knows, in every
//! workspace and in the fuzz folders, also a file that only a `#[path]` attribute reaches.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use clap::{Args, ValueEnum};

use crate::{affected, deps, git, lint, meta};

/// One of the steps of a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Step {
    /// `rustfmt --check` over every tracked Rust file.
    Fmt,
    /// `cargo clippy` with warnings as errors.
    Clippy,
    /// `cargo nextest run`.
    Test,
    /// `cargo xtask lint` and `cargo xtask deps`, over the whole repository.
    Rules,
}

/// The options of `cargo xtask check`.
#[derive(Debug, Args)]
pub struct CheckArgs {
    /// The component: the name prefix of its crates (`nvmod`, `loot`, `raul`, ...), `engine` for every crate of the
    /// engine workspace, `raul-desktop` for the window, or `raul-python` for the library for Python. Leave out to list the components,
    /// or with `--only fmt` to check the format of every tracked Rust file.
    component: Option<String>,
    /// Check exactly the crates `cargo xtask affected` computes for the working tree (committed,
    /// staged, unstaged and new files) against `--base`, in the workspace each belongs to.
    /// Does nothing when no crate is affected.
    #[arg(long, conflicts_with = "component")]
    changed: bool,
    /// The revision `--changed` compares with; its merge base with `HEAD` is used.
    #[arg(long, value_name = "REF", default_value = "main", requires = "changed")]
    base: String,
    /// Run only this step. Repeat for several. Without it, every step runs.
    #[arg(long, value_enum)]
    only: Vec<Step>,
    /// Arguments passed on to `cargo nextest run`, after `--`.
    #[arg(last = true)]
    nextest: Vec<String>,
}

/// The component a package belongs to, as the name `check` takes: the text of the package name
/// before its first `-`, or the whole name when it has none (`raul`, `nvengine`). The tooling
/// packages `xtask` and `workspace-hack` belong to no component.
#[must_use]
pub fn component_of(package: &str) -> Option<String> {
    if matches!(package, "xtask" | "workspace-hack") {
        return None;
    }
    Some(package.split('-').next().unwrap_or(package).to_owned())
}

/// Every component with its workspace folder and its crates. The window and the library for Python are components of their
/// own, `raul-desktop` and `raul-python`: their crates stand in other workspaces than the other crates of `raul`.
#[must_use]
pub fn components(workspaces: &[meta::Workspace]) -> BTreeMap<String, (&'static str, Vec<String>)> {
    let mut found: BTreeMap<String, (&'static str, Vec<String>)> = BTreeMap::new();
    for workspace in workspaces {
        for member in &workspace.members {
            let component = if meta::APART.contains(&workspace.dir) {
                Some(member.name.clone())
            } else {
                component_of(&member.name)
            };
            if let Some(component) = component {
                found
                    .entry(component)
                    .or_insert_with(|| (workspace.dir, Vec::new()))
                    .1
                    .push(member.name.clone());
            }
        }
    }
    found
}

/// The crates a name selects: one component, or every crate of the engine workspace for `engine`.
pub fn select(
    all: &BTreeMap<String, (&'static str, Vec<String>)>,
    name: &str,
) -> Result<(&'static str, Vec<String>), String> {
    if name == "engine" {
        let crates: Vec<String> = all
            .values()
            .filter(|(workspace, _)| *workspace == "engine")
            .flat_map(|(_, crates)| crates.clone())
            .collect();
        if !crates.is_empty() {
            return Ok(("engine", crates));
        }
    }
    all.get(name).cloned().ok_or_else(|| {
        format!(
            "no component `{name}`; the components are: {}",
            all.keys().cloned().collect::<Vec<_>>().join(", ")
        )
    })
}

/// The crates `cargo xtask affected` marks, grouped by workspace folder, in workspace order.
/// A workspace with no affected crate is left out; the generated `workspace-hack` crate holds
/// no code and is never selected.
#[must_use]
pub fn changed_selection(
    workspaces: &[meta::Workspace],
    result: &affected::Affected,
) -> Vec<(&'static str, Vec<String>)> {
    workspaces
        .iter()
        .filter_map(|workspace| {
            let crates: Vec<String> = workspace
                .members
                .iter()
                .filter(|member| {
                    member.name != "workspace-hack" && result.crates.contains(&member.name)
                })
                .map(|member| member.name.clone())
                .collect();
            (!crates.is_empty()).then_some((workspace.dir, crates))
        })
        .collect()
}

/// The cargo arguments of one step for a set of crates in one workspace. `Fmt` and `Rules` run no
/// cargo command. Only the root workspace has a nextest configuration, so the others read that one.
#[must_use]
pub fn cargo_args(
    step: Step,
    workspace: &str,
    crates: &[String],
    nextest: &[String],
) -> Vec<String> {
    let packages = crates
        .iter()
        .flat_map(|name| ["-p".to_owned(), name.clone()]);
    let words = |list: &[&str]| list.iter().map(|&word| word.to_owned()).collect::<Vec<_>>();
    match step {
        Step::Clippy => {
            let mut args = words(&["clippy", "--locked", "--all-targets"]);
            args.extend(packages);
            args.extend(words(&["--", "-D", "warnings"]));
            args
        }
        Step::Test => {
            // `--tests` selects the same test binaries as the default but does not build the examples
            // (`cargo test` does). Nextest never runs doctests, so none can run twice.
            let mut args = words(&["nextest", "run", "--locked", "--tests", "--no-tests=pass"]);
            if !workspace.is_empty() {
                let up = "../".repeat(workspace.split('/').count());
                args.extend([
                    "--config-file".to_owned(),
                    format!("{up}.config/nextest.toml"),
                ]);
            }
            args.extend(packages);
            args.extend(nextest.iter().cloned());
            args
        }
        Step::Fmt | Step::Rules => Vec::new(),
    }
}

fn cargo(root: &Path, workspace: &str, args: &[String]) -> Result<()> {
    eprintln!("check: cargo {}", args.join(" "));
    let status = Command::new("cargo")
        .current_dir(root.join(workspace))
        .args(args)
        .status()
        .context("cannot run cargo")?;
    if !status.success() {
        bail!("cargo {} failed", args.first().map_or("", String::as_str));
    }
    Ok(())
}

/// Longest file names, in characters, that go to one `rustfmt` call: Windows refuses a command
/// line of 32,767 characters or more.
const MAX_NAME_CHARS: usize = 16_000;

/// The format check: `rustfmt --check` on every tracked Rust file, each one read on its own, so
/// that a file that only a `#[path]` attribute reaches is read too. Returns one line per file
/// that is not formatted, with the command that repairs it.
pub fn format_problems(root: &Path) -> Result<Vec<String>> {
    let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let mut by_edition: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in git::tracked_paths(&root)? {
        let is_rust = Path::new(&path)
            .extension()
            .is_some_and(|kind| kind == "rs");
        if is_rust && root.join(&path).is_file() {
            by_edition
                .entry(edition_of(&root, &path))
                .or_default()
                .push(path);
        }
    }
    let mut problems = Vec::new();
    for (edition, files) in &by_edition {
        for portion in portions(files) {
            problems.extend(check_portion(&root, edition, portion)?);
        }
    }
    Ok(problems)
}

/// The edition of the package a file belongs to: that of its nearest manifest, or the one its
/// workspace sets. Without one, as in a made-up test folder, 2024 is used.
fn edition_of(root: &Path, file: &str) -> String {
    let mut dir = root.join(file);
    while dir.pop() && dir.starts_with(root) {
        let Ok(text) = std::fs::read_to_string(dir.join("Cargo.toml")) else {
            continue;
        };
        let Ok(manifest) = toml::from_str::<toml::Value>(&text) else {
            continue;
        };
        let inherited = manifest
            .get("workspace")
            .and_then(|workspace| workspace.get("package"));
        let own = manifest.get("package");
        if let Some(edition) = own
            .and_then(|package| package.get("edition"))
            .and_then(toml::Value::as_str)
            .or_else(|| {
                inherited
                    .and_then(|package| package.get("edition"))
                    .and_then(toml::Value::as_str)
            })
        {
            return edition.to_owned();
        }
    }
    "2024".to_owned()
}

/// Splits the names of one edition into portions that fit in one command line.
fn portions(files: &[String]) -> Vec<&[String]> {
    let mut portions = Vec::new();
    let (mut start, mut length) = (0, 0);
    for (index, file) in files.iter().enumerate() {
        let size = file.chars().count() + 1;
        if index > start && length + size > MAX_NAME_CHARS {
            portions.push(&files[start..index]);
            (start, length) = (index, 0);
        }
        length += size;
    }
    if start < files.len() {
        portions.push(&files[start..]);
    }
    portions
}

/// Runs `rustfmt --check` on one portion and describes each file it refuses.
fn check_portion(root: &Path, edition: &str, files: &[String]) -> Result<Vec<String>> {
    let output = Command::new("rustfmt")
        .current_dir(root)
        .args([
            "--check",
            "--files-with-diff",
            "--edition",
            edition,
            "--config",
            "skip_children=true",
        ])
        .args(files)
        .output()
        .context("cannot run rustfmt")?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.trim().is_empty() {
        bail!("rustfmt --edition {edition} failed: {}", stderr.trim());
    }
    let problems: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let path = relative_to(root, line);
            format!(
                "{path}: not formatted; repair it with `rustfmt --edition {edition} --config skip_children=true {path}`"
            )
        })
        .collect();
    if problems.is_empty() && !output.status.success() {
        bail!(
            "rustfmt --edition {edition} failed on {} file(s)",
            files.len()
        );
    }
    Ok(problems)
}

/// `line`, a path that `rustfmt` printed, as a path below `root`, with forward slashes.
fn relative_to(root: &Path, line: &str) -> String {
    let path = Path::new(line);
    let relative = path.strip_prefix(root).unwrap_or(path);
    relative.to_string_lossy().replace('\\', "/")
}

/// Runs the format check over every tracked Rust file and says how to repair each that fails.
pub fn format_check(root: &Path) -> Result<()> {
    eprintln!("check: rustfmt --check over every tracked Rust file");
    let problems = format_problems(root)?;
    if problems.is_empty() {
        return Ok(());
    }
    for problem in &problems {
        eprintln!("refused: {problem}");
    }
    bail!("{} file(s) are not formatted", problems.len())
}

/// Runs the steps for each workspace and its crates; the format and rules steps run once, over
/// everything.
fn run_steps(
    root: &Path,
    steps: &[Step],
    selection: &[(&'static str, Vec<String>)],
    nextest: &[String],
) -> Result<()> {
    for step in steps {
        match step {
            Step::Rules => {
                eprintln!("check: cargo xtask lint, cargo xtask deps");
                lint::run()?;
                deps::run()?;
            }
            Step::Fmt => format_check(root)?,
            Step::Clippy | Step::Test => {
                for (workspace, crates) in selection {
                    cargo(
                        root,
                        workspace,
                        &cargo_args(*step, workspace, crates, nextest),
                    )?;
                }
            }
        }
    }
    Ok(())
}

/// Runs the check.
pub fn run(args: &CheckArgs) -> Result<()> {
    let root = git::root()?;
    let workspaces = meta::load_every(&root)?;
    let steps: &[Step] = if args.only.is_empty() {
        &[Step::Fmt, Step::Clippy, Step::Test, Step::Rules]
    } else {
        &args.only
    };
    if args.changed {
        let changed = git::working_tree_changed_paths(&root, &args.base)?;
        let selection = changed_selection(&workspaces, &affected::affected(&workspaces, &changed));
        if selection.is_empty() {
            println!(
                "check --changed: no crate is affected by the changes against `{}`; nothing to check",
                args.base
            );
            return Ok(());
        }
        for (workspace, crates) in &selection {
            let place = if workspace.is_empty() {
                "root"
            } else {
                workspace
            };
            eprintln!("check: {place} workspace: {}", crates.join(" "));
        }
        return run_steps(&root, steps, &selection, &args.nextest);
    }
    let all = components(&workspaces);
    let Some(name) = &args.component else {
        if args.only == [Step::Fmt] {
            return format_check(&root);
        }
        for (component, (_, crates)) in &all {
            println!("{component}: {}", crates.join(" "));
        }
        return Ok(());
    };
    let (workspace, crates) = select(&all, name).map_err(anyhow::Error::msg)?;
    run_steps(&root, steps, &[(workspace, crates)], &args.nextest)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::agents::testdir::TestDir;

    /// Stages paths in a fresh repository in `root`.
    fn stage(root: &Path, paths: &[&str]) {
        let init = Command::new("git")
            .current_dir(root)
            .args(["init", "-q"])
            .status()
            .unwrap();
        assert!(init.success());
        let add = Command::new("git")
            .current_dir(root)
            .args(["add", "--"])
            .args(paths)
            .status()
            .unwrap();
        assert!(add.success());
    }

    fn workspace(dir: &'static str, crates: &[(&str, &str)]) -> meta::Workspace {
        meta::Workspace {
            dir,
            members: crates
                .iter()
                .map(|(name, dir)| meta::Member {
                    name: (*name).to_owned(),
                    dir: (*dir).to_owned(),
                    internal_deps: BTreeSet::new(),
                })
                .collect(),
            resolved: BTreeSet::new(),
        }
    }

    fn both() -> Vec<meta::Workspace> {
        vec![
            workspace(
                "",
                &[
                    ("nvmod-core", "crates/nvmod-core"),
                    ("nvmod-deploy", "crates/nvmod-deploy"),
                    ("loot-api", "crates/loot-api"),
                    ("loot-core", "crates/loot-core"),
                    ("raul", "crates/raul"),
                    ("raul-cli", "crates/raul-cli"),
                    ("workspace-hack", "workspace-hack"),
                    ("xtask", "xtask"),
                ],
            ),
            workspace(
                "engine",
                &[
                    ("nvengine", "engine/crates/nvengine"),
                    ("nvengine-codemod", "engine/crates/nvengine-codemod"),
                ],
            ),
            workspace(meta::WINDOW, &[("raul-desktop", meta::WINDOW)]),
            workspace(meta::PYTHON, &[("raul-python", meta::PYTHON)]),
        ]
    }

    #[test]
    fn a_package_name_gives_its_component() {
        assert_eq!(component_of("nvmod-parts-x").as_deref(), Some("nvmod"));
        assert_eq!(component_of("loot-api").as_deref(), Some("loot"));
        assert_eq!(component_of("raul").as_deref(), Some("raul"));
        assert_eq!(component_of("raul-cli").as_deref(), Some("raul"));
        assert_eq!(component_of("nvengine").as_deref(), Some("nvengine"));
        assert_eq!(
            component_of("nvengine-codemod").as_deref(),
            Some("nvengine")
        );
        assert_eq!(component_of("xtask"), None);
        assert_eq!(component_of("workspace-hack"), None);
    }

    #[test]
    fn a_component_selects_its_crates_and_its_workspace() {
        let workspaces = both();
        let all = components(&workspaces);
        assert_eq!(
            select(&all, "nvmod").unwrap(),
            ("", vec!["nvmod-core".to_owned(), "nvmod-deploy".to_owned()])
        );
        assert_eq!(
            select(&all, "loot").unwrap(),
            ("", vec!["loot-api".to_owned(), "loot-core".to_owned()])
        );
        assert_eq!(select(&all, "raul").unwrap().1, ["raul", "raul-cli"]);
        assert_eq!(
            select(&all, "raul-desktop").unwrap(),
            (meta::WINDOW, vec!["raul-desktop".to_owned()])
        );
        assert_eq!(
            select(&all, "raul-python").unwrap(),
            (meta::PYTHON, vec!["raul-python".to_owned()])
        );
        assert_eq!(select(&all, "nvengine").unwrap().0, "engine");
        let engine = select(&all, "engine").unwrap();
        assert_eq!(engine.0, "engine");
        assert_eq!(engine.1, ["nvengine", "nvengine-codemod"]);
        assert!(select(&all, "xtask").is_err());
        assert!(select(&all, "nope").unwrap_err().contains("loot"));
    }

    #[test]
    fn each_step_names_only_the_component_crates() {
        let crates = vec!["a".to_owned(), "b".to_owned()];
        assert_eq!(
            cargo_args(Step::Clippy, "", &crates, &[]).join(" "),
            "clippy --locked --all-targets -p a -p b -- -D warnings"
        );
        assert_eq!(
            cargo_args(
                Step::Test,
                "",
                &crates,
                &["-E".to_owned(), "test(x)".to_owned()]
            )
            .join(" "),
            "nextest run --locked --tests --no-tests=pass -p a -p b -E test(x)"
        );
        assert_eq!(
            cargo_args(Step::Test, "engine", &crates, &[]).join(" "),
            "nextest run --locked --tests --no-tests=pass --config-file ../.config/nextest.toml -p a -p b"
        );
        assert!(
            cargo_args(Step::Test, meta::WINDOW, &crates, &[])
                .contains(&"../../.config/nextest.toml".to_owned())
        );
    }

    fn marked(names: &[&str]) -> affected::Affected {
        affected::Affected {
            crates: names.iter().map(|name| (*name).to_owned()).collect(),
            ..affected::Affected::default()
        }
    }

    #[test]
    fn changed_selects_exactly_the_affected_crates_of_each_workspace() {
        let workspaces = both();
        assert_eq!(
            changed_selection(&workspaces, &marked(&["nvmod-core", "nvengine", "raul"])),
            [
                ("", vec!["nvmod-core".to_owned(), "raul".to_owned()]),
                ("engine", vec!["nvengine".to_owned()]),
            ]
        );
        // A workspace with nothing affected is left out.
        assert_eq!(
            changed_selection(&workspaces, &marked(&["nvengine-codemod"])),
            [("engine", vec!["nvengine-codemod".to_owned()])]
        );
        assert_eq!(
            changed_selection(&workspaces, &marked(&["raul-desktop"])),
            [(meta::WINDOW, vec!["raul-desktop".to_owned()])]
        );
    }

    #[test]
    fn changed_selects_nothing_for_a_change_that_marks_nothing() {
        let workspaces = both();
        assert_eq!(
            changed_selection(&workspaces, &affected::Affected::default()).len(),
            0
        );
        // The generated crate holds no code and is never checked alone.
        assert_eq!(
            changed_selection(&workspaces, &marked(&["workspace-hack"])).len(),
            0
        );
    }

    #[test]
    fn a_file_behind_a_path_attribute_with_two_empty_lines_is_refused() {
        let dir = TestDir::new("check-fmt-path");
        dir.write(
            "src/lib.rs",
            "mod outer {\n    #[path = \"behind.rs\"]\n    mod behind;\n}\n",
        );
        dir.write("src/behind.rs", "fn first() {}\n\n\nfn second() {}\n");
        stage(dir.path(), &["src/lib.rs", "src/behind.rs"]);
        let problems = format_problems(dir.path()).unwrap();
        assert!(
            problems
                .iter()
                .any(|problem| problem.contains("src/behind.rs")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_file_that_git_does_not_know_is_not_read() {
        let dir = TestDir::new("check-fmt-untracked");
        dir.write("src/lib.rs", "fn main() {}\n");
        stage(dir.path(), &["src/lib.rs"]);
        dir.write("src/untracked.rs", "fn first() {}\n\n\nfn second() {}\n");
        let problems = format_problems(dir.path()).unwrap();
        assert!(problems.is_empty(), "{problems:?}");
    }

    #[test]
    fn changed_follows_the_dependents_that_affected_computes() {
        let mut workspaces = both();
        workspaces[0].members[2]
            .internal_deps
            .insert("nvmod-core".to_owned());
        let changed = ["crates/nvmod-core/src/lib.rs".to_owned()];
        let result = affected::affected(&workspaces, &changed);
        assert_eq!(
            changed_selection(&workspaces, &result),
            [("", vec!["nvmod-core".to_owned(), "loot-api".to_owned()])]
        );
        // A change to a root file that every crate depends on selects every crate but the hack.
        let everything = affected::affected(&workspaces, &[".config/nextest.toml".to_owned()]);
        let all = changed_selection(&workspaces, &everything);
        assert_eq!(all[0].1.len(), 7);
        assert_eq!(all[1].1.len(), 2);
    }
}
