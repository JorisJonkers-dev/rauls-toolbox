// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask claim-scope`: every pull request links a Task that its author has claimed.
//!
//! The rule is the same for people and for agents (docs/adr/0024). Two kinds of pull request
//! are exempt: those of the dependency bot, and small fixes that carry the label `no-task` and
//! stay under a fixed size. The release pull request never gets here: `release-pull-request`
//! says which one it is, and the workflow leaves this check out for it.
//!
//! The workflow reads the claim from the Task issue and passes it in. This command holds the
//! decision, so that the rule is tested here and not in workflow script.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use clap::Args;
use globset::{Glob, GlobSetBuilder};

use crate::areas::Areas;
use crate::git;
use crate::pull_request::without_explained_locks;

/// The label that marks a small fix with no Task.
pub const NO_TASK_LABEL: &str = "no-task";
/// The most lines, added plus removed, that a `no-task` pull request may change.
pub const NO_TASK_MAX_LINES: u64 = 25;
/// Authors whose pull requests need no Task.
const BOTS: &[&str] = &["renovate[bot]"];

/// What is known about a pull request.
#[derive(Debug, Default, Clone)]
pub struct PullRequest {
    /// The login of the author.
    pub author: String,
    /// The labels on the pull request.
    pub labels: Vec<String>,
    /// The Task the body links, if any.
    pub task: Option<u64>,
    /// The login that holds a live claim on that Task, if any.
    pub claim_holder: Option<String>,
    /// The path globs of that Task.
    pub task_paths: Vec<String>,
    /// The paths the change touches, deleted paths included.
    pub changed: Vec<String>,
    /// The paths the change adds.
    pub added: Vec<String>,
    /// Lines added plus lines removed.
    pub changed_lines: u64,
    /// The number of areas the change touches.
    pub areas: usize,
}

/// Finds the Task a pull request body links: `Fixes #12`, `Closes #12`, `Resolves #12` or
/// `Task: #12`. The first link wins.
#[must_use]
pub fn linked_task(body: &str) -> Option<u64> {
    const WORDS: &[&str] = &[
        "fixes", "fix", "closes", "close", "resolves", "resolve", "task:",
    ];
    let lower = body.to_lowercase();
    let mut best: Option<(usize, u64)> = None;
    for word in WORDS {
        let mut from = 0;
        while let Some(at) = lower[from..].find(word) {
            let start = from + at;
            let after = lower[start + word.len()..].trim_start();
            if let Some(rest) = after.strip_prefix('#') {
                let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
                if let Ok(number) = digits.parse()
                    && best.is_none_or(|(seen, _)| start < seen)
                {
                    best = Some((start, number));
                }
            }
            from = start + word.len();
        }
    }
    best.map(|(_, number)| number)
}

/// Decides whether a pull request meets the claim rule. Returns every problem found.
#[must_use]
pub fn check(pull: &PullRequest) -> Vec<String> {
    if BOTS.contains(&pull.author.as_str()) {
        return Vec::new();
    }
    if pull.labels.iter().any(|label| label == NO_TASK_LABEL) {
        return check_small_fix(pull);
    }
    let mut problems = Vec::new();
    let Some(task) = pull.task else {
        problems.push(format!(
            "the pull request links no Task. Claim a Task and write `Fixes #<number>` in the \
             body, or use the label `{NO_TASK_LABEL}` for a fix of at most {NO_TASK_MAX_LINES} \
             lines"
        ));
        return problems;
    };
    match &pull.claim_holder {
        None => problems.push(format!(
            "Task #{task} has no live claim. Comment `/claim` on it first"
        )),
        Some(holder) if !holder.eq_ignore_ascii_case(&pull.author) => problems.push(format!(
            "Task #{task} is claimed by {holder}, not by {}",
            pull.author
        )),
        Some(_) => {}
    }
    match outside(&pull.task_paths, &without_explained_locks(&pull.changed)) {
        Ok(paths) => problems.extend(paths.into_iter().map(|path| {
            format!(
                "{path} is outside the Paths of Task #{task} ({})",
                pull.task_paths.join(", ")
            )
        })),
        Err(problem) => problems.push(problem),
    }
    problems
}

fn check_small_fix(pull: &PullRequest) -> Vec<String> {
    let mut problems = Vec::new();
    if pull.changed_lines > NO_TASK_MAX_LINES {
        problems.push(format!(
            "`{NO_TASK_LABEL}` allows at most {NO_TASK_MAX_LINES} changed lines; this change has {}",
            pull.changed_lines
        ));
    }
    if !pull.added.is_empty() {
        problems.push(format!(
            "`{NO_TASK_LABEL}` allows no new files; this change adds {}",
            pull.added.join(", ")
        ));
    }
    if pull.areas > 1 {
        problems.push(format!(
            "`{NO_TASK_LABEL}` allows one area; this change touches {}",
            pull.areas
        ));
    }
    problems
}

/// The changed paths that no Task path glob matches. A Task with no Paths limits nothing.
fn outside(globs: &[String], changed: &[String]) -> Result<Vec<String>, String> {
    if globs.is_empty() {
        return Ok(Vec::new());
    }
    let mut builder = GlobSetBuilder::new();
    for glob in globs {
        let pattern = if glob.ends_with('/') {
            format!("{glob}**")
        } else {
            glob.clone()
        };
        builder.add(Glob::new(&pattern).map_err(|error| format!("Task path `{glob}`: {error}"))?);
    }
    let set = builder.build().map_err(|error| error.to_string())?;
    Ok(changed
        .iter()
        .filter(|path| !set.is_match(path.as_str()))
        .cloned()
        .collect())
}

/// Adds up the `added` and `removed` columns of `git diff --numstat`. A binary file counts as
/// more than the limit, so that it can never pass as a small fix.
#[must_use]
pub fn count_lines(numstat: &str) -> u64 {
    numstat
        .lines()
        .map(|line| {
            let mut columns = line.split('\t');
            let added = columns.next().unwrap_or_default().parse::<u64>();
            let removed = columns.next().unwrap_or_default().parse::<u64>();
            match (added, removed) {
                (Ok(added), Ok(removed)) => added + removed,
                _ => NO_TASK_MAX_LINES + 1,
            }
        })
        .sum()
}

fn git_text(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .context("git did not start")?;
    if !output.status.success() {
        bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Arguments of `cargo xtask claim-scope`.
#[derive(Debug, Args)]
pub struct ClaimScopeArgs {
    /// The revision the pull request is compared with.
    #[arg(long)]
    base: String,
    /// The login of the pull request's author.
    #[arg(long)]
    author: String,
    /// A label on the pull request; repeat for each.
    #[arg(long = "label")]
    labels: Vec<String>,
    /// A file that holds the pull request body.
    #[arg(long)]
    body_file: Option<std::path::PathBuf>,
    /// The login that holds a live claim on the linked Task.
    #[arg(long)]
    claim_holder: Option<String>,
    /// A path glob of the linked Task; repeat for each.
    #[arg(long = "task-path")]
    task_paths: Vec<String>,
    /// Only print the number of the linked Task, or nothing.
    #[arg(long)]
    print_task: bool,
}

/// Runs `cargo xtask claim-scope`.
pub fn run(args: &ClaimScopeArgs) -> Result<()> {
    let body = match &args.body_file {
        Some(file) => std::fs::read_to_string(file)
            .with_context(|| format!("cannot read {}", file.display()))?,
        None => String::new(),
    };
    let task = linked_task(&body);
    if args.print_task {
        if let Some(task) = task {
            println!("{task}");
        }
        return Ok(());
    }
    let root = git::root()?;
    let range = format!("{}...HEAD", args.base);
    let changed = git::all_changed_paths(&root, &args.base)?;
    let added: Vec<String> = git_text(&root, &["diff", "--name-only", "--diff-filter=A", &range])?
        .lines()
        .map(str::to_owned)
        .collect();
    let areas = Areas::load(&root)?.touched(&changed).len();
    let pull = PullRequest {
        author: args.author.clone(),
        labels: args.labels.clone(),
        task,
        claim_holder: args
            .claim_holder
            .clone()
            .filter(|holder| !holder.is_empty()),
        task_paths: args.task_paths.clone(),
        changed_lines: count_lines(&git_text(&root, &["diff", "--numstat", &range])?),
        areas,
        changed,
        added,
    };
    let problems = check(&pull);
    for problem in &problems {
        eprintln!("refused: {problem}");
    }
    if !problems.is_empty() {
        bail!("{} claim problem(s)", problems.len());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn claimed() -> PullRequest {
        PullRequest {
            author: "sam".to_owned(),
            task: Some(12),
            claim_holder: Some("Sam".to_owned()),
            task_paths: vec!["crates/data/nvdata-esm/".to_owned()],
            changed: vec!["crates/data/nvdata-esm/src/lib.rs".to_owned()],
            changed_lines: 300,
            areas: 1,
            ..PullRequest::default()
        }
    }

    #[test]
    fn a_claimed_task_inside_its_paths_passes() {
        assert_eq!(check(&claimed()), Vec::<String>::new());
    }

    #[test]
    fn no_linked_task_is_refused() {
        let pull = PullRequest {
            task: None,
            ..claimed()
        };
        assert!(check(&pull)[0].contains("links no Task"));
    }

    #[test]
    fn an_unclaimed_task_and_a_claim_of_someone_else_are_refused() {
        let unclaimed = PullRequest {
            claim_holder: None,
            ..claimed()
        };
        assert!(check(&unclaimed)[0].contains("no live claim"));
        let other = PullRequest {
            claim_holder: Some("kim".to_owned()),
            ..claimed()
        };
        assert!(check(&other)[0].contains("claimed by kim"));
    }

    #[test]
    fn a_path_outside_the_task_is_refused() {
        let mut pull = claimed();
        pull.changed.push("xtask/src/main.rs".to_owned());
        let problems = check(&pull);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].starts_with("xtask/src/main.rs is outside"));
    }

    #[test]
    fn a_lock_file_with_its_manifest_is_inside_every_task() {
        let mut pull = PullRequest {
            task_paths: vec!["crates/nvdata-esm/".to_owned()],
            changed: vec![
                "crates/nvdata-esm/Cargo.toml".to_owned(),
                "Cargo.lock".to_owned(),
            ],
            ..claimed()
        };
        assert_eq!(check(&pull), Vec::<String>::new());
        // The manifest itself still has to be inside.
        pull.changed.push("crates/raul/Cargo.toml".to_owned());
        assert_eq!(check(&pull).len(), 1);
    }

    #[test]
    fn a_lock_file_alone_is_outside_the_task() {
        let mut pull = claimed();
        pull.changed.push("Cargo.lock".to_owned());
        let problems = check(&pull);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].starts_with("Cargo.lock is outside"));
        // The engine is built from crates of the root workspace, so their manifests explain its lock file too. A
        // manifest of the engine explains none of the root workspace.
        pull.task_paths = vec!["crates/nvdata-esm/".to_owned()];
        pull.changed = vec![
            "crates/nvdata-esm/Cargo.toml".to_owned(),
            "engine/Cargo.lock".to_owned(),
        ];
        assert_eq!(check(&pull), Vec::<String>::new());
        pull.task_paths = vec!["engine/crates/nvengine/".to_owned()];
        pull.changed = vec![
            "engine/crates/nvengine/Cargo.toml".to_owned(),
            "Cargo.lock".to_owned(),
        ];
        assert!(check(&pull)[0].starts_with("Cargo.lock is outside"));
    }

    #[test]
    fn a_task_without_paths_limits_nothing() {
        let pull = PullRequest {
            task_paths: Vec::new(),
            ..claimed()
        };
        assert_eq!(check(&pull), Vec::<String>::new());
    }

    #[test]
    fn bots_need_no_task() {
        let pull = PullRequest {
            author: "renovate[bot]".to_owned(),
            ..PullRequest::default()
        };
        assert_eq!(check(&pull), Vec::<String>::new());
    }

    #[test]
    fn a_small_fix_passes_without_a_task() {
        let pull = PullRequest {
            author: "sam".to_owned(),
            labels: vec![NO_TASK_LABEL.to_owned()],
            changed_lines: NO_TASK_MAX_LINES,
            areas: 1,
            ..PullRequest::default()
        };
        assert_eq!(check(&pull), Vec::<String>::new());
    }

    #[test]
    fn a_small_fix_over_a_limit_is_refused() {
        let pull = PullRequest {
            author: "sam".to_owned(),
            labels: vec![NO_TASK_LABEL.to_owned()],
            changed_lines: NO_TASK_MAX_LINES + 1,
            added: vec!["docs/new.md".to_owned()],
            areas: 2,
            ..PullRequest::default()
        };
        assert_eq!(check(&pull).len(), 3);
    }

    #[test]
    fn the_first_task_link_in_the_body_wins() {
        assert_eq!(
            linked_task("What changed\n\nFixes #41, see also closes #7"),
            Some(41)
        );
        assert_eq!(linked_task("Task: #9"), Some(9));
        assert_eq!(linked_task("Fixes #\n\nnothing"), None);
        assert_eq!(linked_task("mentions #5 only"), None);
    }

    #[test]
    fn lines_are_counted_and_binary_files_exceed_the_limit() {
        assert_eq!(count_lines("3\t2\ta.rs\n10\t0\tb.md\n"), 15);
        assert!(count_lines("-\t-\timage.bin\n") > NO_TASK_MAX_LINES);
    }
}
