// SPDX-License-Identifier: GPL-3.0-only

//! The few git queries the tasks need, run through the `git` program.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

/// Runs `git` in `dir` and returns its standard output.
fn git(dir: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let output = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .context("cannot run git")?;
    if !output.status.success() {
        bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(output.stdout)
}

/// Splits NUL-separated git output into paths.
fn paths(output: &[u8]) -> Vec<String> {
    output
        .split(|byte| *byte == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect()
}

/// The top folder of the repository that holds the current directory.
pub fn root() -> Result<PathBuf> {
    let here = std::env::current_dir().context("no current directory")?;
    let output = git(&here, &["rev-parse", "--show-toplevel"])?;
    Ok(PathBuf::from(String::from_utf8_lossy(&output).trim()))
}

/// Every tracked path.
pub fn tracked_paths(root: &Path) -> Result<Vec<String>> {
    Ok(paths(&git(root, &["ls-files", "-z"])?))
}

/// Paths added, copied, modified or renamed in the index.
pub fn staged_paths(root: &Path) -> Result<Vec<String>> {
    Ok(paths(&git(
        root,
        &[
            "diff",
            "--cached",
            "--name-only",
            "--diff-filter=ACMR",
            "-z",
        ],
    )?))
}

/// The staged content of one path.
pub fn staged_blob(root: &Path, path: &str) -> Result<Vec<u8>> {
    git(root, &["show", &format!(":{path}")])
}

/// Paths added, copied, modified or renamed between the merge base with `base` and `HEAD`.
pub fn changed_paths(root: &Path, base: &str) -> Result<Vec<String>> {
    Ok(paths(&git(
        root,
        &[
            "diff",
            "--name-only",
            "--diff-filter=ACMR",
            "-z",
            &format!("{base}...HEAD"),
        ],
    )?))
}

/// Every path that differs between the merge base with `base` and `HEAD`, deletions included.
pub fn all_changed_paths(root: &Path, base: &str) -> Result<Vec<String>> {
    Ok(paths(&git(
        root,
        &["diff", "--name-only", "-z", &format!("{base}...HEAD")],
    )?))
}

/// Every path that differs between the merge base with `base` and the working tree: committed,
/// staged and unstaged changes, deletions, and untracked files that are not ignored.
pub fn working_tree_changed_paths(root: &Path, base: &str) -> Result<Vec<String>> {
    let merge_base = git(root, &["merge-base", base, "HEAD"])?;
    let merge_base = String::from_utf8_lossy(&merge_base).trim().to_owned();
    let mut found = paths(&git(root, &["diff", "--name-only", "-z", &merge_base])?);
    found.extend(paths(&git(
        root,
        &["ls-files", "--others", "--exclude-standard", "-z"],
    )?));
    found.sort();
    found.dedup();
    Ok(found)
}

/// The short id and full message of each commit after `base`, oldest first. Merge commits are
/// left out: a pull request is checked out as a merge commit that GitHub writes, and it carries
/// no sign-off of its own.
pub fn commit_messages(root: &Path, base: &str) -> Result<Vec<(String, String)>> {
    let output = git(
        root,
        &[
            "log",
            "--reverse",
            "--no-merges",
            "--format=%h%x1f%B%x1e",
            &format!("{base}..HEAD"),
        ],
    )?;
    let text = String::from_utf8_lossy(&output);
    Ok(text
        .split('\u{1e}')
        .filter_map(|entry| {
            let (commit, message) = entry.trim_start().split_once('\u{1f}')?;
            Some((commit.to_owned(), message.to_owned()))
        })
        .collect())
}
