// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask guard`: refuses game data, images off the allow-list, oversized files and
//! commits without a sign-off (copyright rules 1 and 11 in `LEGAL.md`).

mod rules;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::Args;
use globset::{Glob, GlobSetBuilder};
use serde::Deserialize;

use crate::git;
pub use rules::{Finding, Limits, check_file, has_sign_off};

/// How many leading bytes the content check looks at.
const HEAD_BYTES: usize = 64;

/// Arguments of `cargo xtask guard`.
#[derive(Debug, Args)]
pub struct GuardArgs {
    /// Check the files staged for the next commit, as they are in the index.
    #[arg(long, conflicts_with_all = ["base", "commit_msg"])]
    staged: bool,
    /// Check the files changed since this revision, and the sign-off of each commit since it.
    #[arg(long, value_name = "REV", conflicts_with = "commit_msg")]
    base: Option<String>,
    /// Check that this commit message file carries a sign-off. Used by the `commit-msg` hook.
    #[arg(long, value_name = "FILE")]
    commit_msg: Option<PathBuf>,
}

/// The contents of `guard.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    max_file_bytes: u64,
    images: Images,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Images {
    allow: Vec<String>,
}

impl Config {
    fn load(root: &Path) -> Result<Limits> {
        let path = root.join("guard.toml");
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        let config: Self = toml::from_str(&text).context("guard.toml is not valid")?;
        let mut allow = GlobSetBuilder::new();
        for glob in &config.images.allow {
            allow.add(Glob::new(glob).with_context(|| format!("bad image glob `{glob}`"))?);
        }
        Ok(Limits {
            max_file_bytes: config.max_file_bytes,
            image_allow: allow.build()?,
        })
    }
}

/// Runs the guard. Fails when any file or commit is refused.
pub fn run(args: &GuardArgs) -> Result<()> {
    if let Some(message_file) = &args.commit_msg {
        let message = std::fs::read_to_string(message_file)
            .with_context(|| format!("cannot read {}", message_file.display()))?;
        if !has_sign_off(&message) {
            bail!(
                "the commit has no sign-off. Commit with `git commit -s`. \
                 The sign-off confirms the Developer Certificate of Origin (CONTRIBUTING.md)."
            );
        }
        return Ok(());
    }

    let root = git::root()?;
    let limits = Config::load(&root)?;
    let mut findings = Vec::new();

    if args.staged {
        for path in git::staged_paths(&root)? {
            let blob = git::staged_blob(&root, &path)?;
            findings.extend(check_bytes(&path, &blob, &limits));
        }
    } else {
        let paths = match &args.base {
            Some(base) => git::changed_paths(&root, base)?,
            None => git::tracked_paths(&root)?,
        };
        for path in paths {
            let file = root.join(&path);
            // A path in the list that is gone from disk was deleted; nothing to check.
            if let Ok(bytes) = std::fs::read(&file) {
                findings.extend(check_bytes(&path, &bytes, &limits));
            }
        }
        if let Some(base) = &args.base {
            for (commit, message) in git::commit_messages(&root, base)? {
                if !has_sign_off(&message) {
                    findings.push(Finding {
                        path: format!("commit {commit}"),
                        reason: "no sign-off (`git commit -s`)".to_owned(),
                    });
                }
            }
        }
    }

    if findings.is_empty() {
        return Ok(());
    }
    for finding in &findings {
        eprintln!("refused: {finding}");
    }
    bail!(
        "{} problem(s). See the copyright rules in LEGAL.md.",
        findings.len()
    );
}

fn check_bytes(path: &str, bytes: &[u8], limits: &Limits) -> Vec<Finding> {
    let head = &bytes[..bytes.len().min(HEAD_BYTES)];
    check_file(path, bytes.len() as u64, head, limits)
}
