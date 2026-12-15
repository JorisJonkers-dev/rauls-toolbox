// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask catalogue check`: runs `tally check` (the library, in this process) on every feature catalogue under `catalogue/`
//! and fails with the name of each catalogue that does not pass.
//!
//! One catalogue is one folder `catalogue/<product>/` with a `tally.toml`. Its paths are relative
//! to the repository root, except for tally's own catalogue, whose paths are relative to the
//! tally crate. A catalogue may list evidence documents of the old repositories that were not
//! brought over in `catalogue/<product>/known-gaps.tsv`: tally still reports them, and this task
//! accepts exactly that list, so that a new gap, or a gap that was closed, fails the task.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand};

use crate::git;

/// What to do with the catalogues.
#[derive(Debug, Args)]
pub struct CatalogueArgs {
    #[command(subcommand)]
    task: CatalogueTask,
}

#[derive(Debug, Subcommand)]
enum CatalogueTask {
    /// Run `tally check` on every catalogue and name the ones that fail.
    Check {
        /// Also fail when an id of this git revision is gone without `retired` or an alias.
        #[arg(long)]
        base: Option<String>,
    },
    /// Write the files the catalogues read that a command makes (`target/contracts.json`), so
    /// that `tally report` can run.
    Prepare,
}

/// The catalogues whose paths are not relative to the repository root: the folder they are run
/// from, relative to the root.
const ROOTS: &[(&str, &str)] = &[("tally", "crates/tally")];

/// A file a catalogue reads that a command writes first, as `(catalogue, file, package, arguments)`:
/// the standard output of `cargo run --package <package> -- <arguments>` goes to the file.
const GENERATED: &[(&str, &str, &str, &[&str])] = &[(
    "ttwright",
    "target/contracts.json",
    "ttwright-cli",
    &["contracts", "--json"],
)];

/// Runs a catalogue task.
pub fn run(args: &CatalogueArgs) -> Result<()> {
    let root = git::root()?;
    match &args.task {
        CatalogueTask::Check { base } => check(&root, base.as_deref()),
        CatalogueTask::Prepare => {
            for name in catalogues(&root)? {
                generate(&root, &name)?;
            }
            Ok(())
        }
    }
}

/// The catalogues of a repository, by name, in order.
fn catalogues(root: &Path) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(root.join("catalogue")).context("cannot read catalogue/")? {
        let entry = entry?;
        if entry.path().join("tally.toml").is_file() {
            found.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    found.sort();
    Ok(found)
}

/// The arguments of `tally check` for a catalogue, after the `check` word.
fn tally_arguments(name: &str, base: Option<&str>) -> Vec<String> {
    let (from, folder) = match ROOTS.iter().find(|(product, _)| *product == name) {
        Some((_, from)) => (
            (*from).to_owned(),
            format!("{}catalogue/{name}", "../".repeat(from.split('/').count())),
        ),
        None => (".".to_owned(), format!("catalogue/{name}")),
    };
    let mut arguments = vec!["--root".to_owned(), from, "--catalogue".to_owned(), folder];
    if let Some(base) = base {
        arguments.extend(["--base".to_owned(), base.to_owned()]);
    }
    arguments
}

/// One accepted gap: an item whose evidence file is not in this repository.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Gap {
    item: String,
    path: String,
}

/// Reads `known-gaps.tsv`: `<item id><TAB><evidence path>`, `#` lines and empty lines skipped.
fn read_gaps(text: &str) -> Result<BTreeSet<Gap>> {
    let mut gaps = BTreeSet::new();
    for (number, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((item, path)) = line.split_once('\t') else {
            bail!(
                "known-gaps.tsv line {}: expected <item id><TAB><path>",
                number + 1
            );
        };
        if !gaps.insert(Gap {
            item: item.trim().to_owned(),
            path: path.trim().to_owned(),
        }) {
            bail!(
                "known-gaps.tsv line {}: the gap is listed twice",
                number + 1
            );
        }
    }
    Ok(gaps)
}

/// The text between the first pair of backticks after `after`, if any.
fn backticked<'a>(line: &'a str, after: &str) -> Option<&'a str> {
    let rest = &line[line.find(after)? + after.len()..];
    let start = rest.find('`')? + 1;
    let end = start + rest[start..].find('`')?;
    Some(&rest[start..end])
}

/// What `tally check` printed, split into the missing evidence files it names and everything else.
#[derive(Debug, Default, PartialEq, Eq)]
struct Findings {
    gaps: BTreeSet<Gap>,
    other: Vec<String>,
}

fn read_findings(output: &str) -> Findings {
    let mut findings = Findings::default();
    for line in output.lines().filter(|line| line.starts_with("error[")) {
        let gap = line
            .strip_prefix("error[evidence-file]: ")
            .filter(|rest| rest.contains("` evidence `") && rest.ends_with("does not exist"))
            .and_then(|rest| {
                Some(Gap {
                    item: backticked(rest, ": ")?.to_owned(),
                    path: backticked(rest, "` evidence ")?.to_owned(),
                })
            });
        match gap {
            Some(gap) => {
                findings.gaps.insert(gap);
            }
            None => findings.other.push(line.to_owned()),
        }
    }
    findings
}

/// Writes the files a catalogue reads that a command makes.
fn generate(root: &Path, name: &str) -> Result<()> {
    for (_, file, package, arguments) in GENERATED.iter().filter(|(product, ..)| *product == name) {
        let output = Command::new("cargo")
            .current_dir(root)
            .args(["run", "--quiet", "--locked", "--package", package, "--"])
            .args(*arguments)
            .output()
            .context("cannot run cargo")?;
        if !output.status.success() {
            bail!(
                "cannot write {file}: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
        let path = root.join(file);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&path, output.stdout)?;
    }
    Ok(())
}

/// Runs `tally check` for one catalogue, from the repository root as the working folder; returns the problems, empty when it passes.
fn check_one(root: &Path, name: &str, base: Option<&str>) -> Result<Vec<String>> {
    generate(root, name)?;
    let mut arguments = vec!["check".to_owned()];
    arguments.extend(tally_arguments(name, base));
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = tally::cli::run(&arguments, &mut out, &mut err);
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out),
        String::from_utf8_lossy(&err)
    );
    let findings = read_findings(&text);
    let accepted =
        match std::fs::read_to_string(root.join("catalogue").join(name).join("known-gaps.tsv")) {
            Ok(list) => read_gaps(&list)?,
            Err(_) => BTreeSet::new(),
        };
    let mut problems = findings.other;
    problems.extend(
        findings
            .gaps
            .difference(&accepted)
            .map(|gap| format!("`{}` names `{}`, which does not exist", gap.item, gap.path)),
    );
    problems.extend(accepted.difference(&findings.gaps).map(|gap| {
        format!(
            "known-gaps.tsv lists `{}` `{}`, which no longer fails: remove the line",
            gap.item, gap.path
        )
    }));
    if problems.is_empty() && code != 0 && accepted.is_empty() {
        problems.push(format!("tally exited with {code}: {}", text.trim()));
    }
    if problems.is_empty() && !accepted.is_empty() {
        println!(
            "{name}: ok, with {} known gaps (known-gaps.tsv: evidence documents of the old repository that were not brought over)",
            accepted.len()
        );
    } else if problems.is_empty() {
        println!("{name}: ok");
    }
    Ok(problems)
}

fn check(root: &Path, base: Option<&str>) -> Result<()> {
    // The paths of a catalogue are relative to the repository root, and tally reads them from the
    // working folder.
    std::env::set_current_dir(root).context("cannot enter the repository root")?;
    let mut failed = Vec::new();
    for name in catalogues(root)? {
        let problems = check_one(root, &name, base)?;
        if !problems.is_empty() {
            eprintln!("catalogue {name}: {} problems", problems.len());
            for problem in &problems {
                eprintln!("  {problem}");
            }
            failed.push(name);
        }
    }
    if !failed.is_empty() {
        bail!("catalogue check failed for: {}", failed.join(", "));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tally_is_run_from_its_crate_and_the_others_from_the_root() {
        assert_eq!(
            tally_arguments("tally", None),
            [
                "--root",
                "crates/tally",
                "--catalogue",
                "../../catalogue/tally"
            ]
        );
        assert_eq!(
            tally_arguments("loot", Some("main")),
            [
                "--root",
                ".",
                "--catalogue",
                "catalogue/loot",
                "--base",
                "main"
            ]
        );
    }

    #[test]
    fn a_missing_evidence_file_is_a_gap_and_other_errors_are_not() {
        let output = "error[evidence-file]: catalogue/x/a.toml: `a.b.c` evidence `docs/x.md` does not exist\n\
                      error[tag-unknown]: crates/y/tests/t.rs:3: `a.b.d` is not in the catalogue\n\
                      tally check: 2 errors, 0 warnings\n";
        let findings = read_findings(output);
        assert_eq!(
            findings.gaps.into_iter().collect::<Vec<_>>(),
            [Gap {
                item: "a.b.c".into(),
                path: "docs/x.md".into()
            }]
        );
        assert_eq!(findings.other.len(), 1);
    }

    #[test]
    fn the_gap_list_rejects_a_line_without_a_tab_and_a_repeat() {
        assert!(read_gaps("# comment\n\na.b.c\tdocs/x.md\n").is_ok());
        assert!(read_gaps("a.b.c docs/x.md\n").is_err());
        assert!(read_gaps("a.b.c\td\na.b.c\td\n").is_err());
    }
}
