// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask synth <preset>`: writes a synthetic world (a fake install of each game, mod archives, an installer
//! package) to try the programs on by hand. The files are made by code in `nvdev-synth`; this task only decides
//! where they may go and runs it.
//!
//! The default folder is `.synth/<preset>-<seed>/` in the repository, which `.gitignore` lists, so a generated
//! file of a game type can never be staged. `--out` names another folder. A folder inside the repository that git
//! does not ignore is refused, and so is a folder that already holds files this task did not make.

use std::path::{Component, Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use clap::Args;

use crate::git;

/// The presets, as `nvdev-synth` knows them.
const PRESETS: [&str; 6] = [
    "tiny",
    "small",
    "lod-demo",
    "ttw-demo",
    "mod-stress",
    "picks-demo",
];
/// The marker `nvdev-synth` writes into a world folder.
const MARKER: &str = ".synth-world";
/// The default folder, relative to the repository.
pub const DEFAULT_FOLDER: &str = ".synth";

/// Arguments of `cargo xtask synth`.
#[derive(Debug, Args)]
pub struct SynthArgs {
    /// One of: tiny, small, lod-demo, ttw-demo, mod-stress, picks-demo.
    preset: String,
    /// The folder to write (default: `.synth/<preset>-<seed>/` in the repository). Made when missing.
    #[arg(long)]
    out: Option<PathBuf>,
    /// The seed; the same seed gives the same world.
    #[arg(long, default_value_t = 1)]
    seed: u64,
}

/// `path` with `.` and `..` resolved by name, so that `.synth/../crates` is judged as `crates`.
fn normalise(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// The folder a run writes to, as an absolute path with no `.` or `..` in it.
pub fn target(root: &Path, preset: &str, seed: u64, out: Option<&Path>) -> PathBuf {
    let path = match out {
        Some(out) if out.is_absolute() => out.to_path_buf(),
        Some(out) => std::env::current_dir()
            .unwrap_or_else(|_| root.to_path_buf())
            .join(out),
        None => root.join(DEFAULT_FOLDER).join(format!("{preset}-{seed}")),
    };
    normalise(&path)
}

/// Whether `path` lies inside `root`, looking through links and a part of the path that does not exist yet.
fn inside(root: &Path, path: &Path) -> bool {
    let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut existing = path.to_path_buf();
    let mut rest = Vec::new();
    while !existing.exists() {
        let Some(name) = existing.file_name().map(ToOwned::to_owned) else {
            break;
        };
        rest.push(name);
        existing.pop();
    }
    let mut full = std::fs::canonicalize(&existing).unwrap_or(existing);
    full.extend(rest.iter().rev());
    full.starts_with(&root)
}

/// Refuses a folder inside the repository that git does not ignore, and a folder that holds files not made here.
pub fn check_target(root: &Path, out: &Path) -> Result<()> {
    let out = &normalise(out);
    if inside(root, out) {
        let probe = out.join("probe");
        let ignored = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["check-ignore", "-q", "--"])
            .arg(&probe)
            .status()
            .context("cannot run git")?;
        match ignored.code() {
            Some(0) => {}
            Some(1) => bail!(
                "{} is inside the repository and git does not ignore it, so a generated game file could be staged. \
                 Use the default folder `{DEFAULT_FOLDER}/` or a folder outside the repository.",
                out.display()
            ),
            _ => bail!("git check-ignore failed for {}", probe.display()),
        }
    }
    if out.exists() {
        let empty = std::fs::read_dir(out)
            .with_context(|| format!("cannot read {}", out.display()))?
            .next()
            .is_none();
        if !empty && !out.join(MARKER).is_file() {
            bail!(
                "{} holds files that this task did not make; use an empty or new folder.",
                out.display()
            );
        }
    }
    Ok(())
}

/// Runs the task.
pub fn run(args: &SynthArgs) -> Result<()> {
    if !PRESETS.contains(&args.preset.as_str()) {
        bail!(
            "unknown preset `{}`; one of: {}",
            args.preset,
            PRESETS.join(", ")
        );
    }
    let root = git::root()?;
    let out = target(&root, &args.preset, args.seed, args.out.as_deref());
    check_target(&root, &out)?;
    if out.join(MARKER).is_file() {
        // The folder was made by an earlier run: start from nothing, so that no stale file stays.
        std::fs::remove_dir_all(&out).with_context(|| format!("cannot clear {}", out.display()))?;
    }
    let status = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(&root)
        .args([
            "run",
            "--quiet",
            "-p",
            "nvdev-synth",
            "--example",
            "synth",
            "--",
        ])
        .arg(&args.preset)
        .arg(args.seed.to_string())
        .arg(&out)
        .status()
        .context("cannot run cargo")?;
    if !status.success() {
        bail!("the generator failed");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::process::Command;

    use super::{DEFAULT_FOLDER, check_target, target};

    fn repo(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("xtask-synth-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(&dir)
                .args(["init", "-q"])
                .status()
                .unwrap()
                .success()
        );
        std::fs::write(
            dir.join(".gitignore"),
            format!("/{DEFAULT_FOLDER}/\n/target/\n"),
        )
        .unwrap();
        dir
    }

    #[test]
    fn the_default_folder_is_named_by_preset_and_seed() {
        // `/r` is not absolute on Windows (it has no drive), so the fixtures come from the temporary folder.
        let base = std::env::temp_dir().join("xtask-synth-default");
        let root = base.join("r");
        assert_eq!(
            target(&root, "tiny", 7, None),
            root.join(DEFAULT_FOLDER).join("tiny-7")
        );
        let elsewhere = base.join("elsewhere");
        assert_eq!(target(&root, "tiny", 7, Some(&elsewhere)), elsewhere);
    }

    #[test]
    fn an_ignored_folder_in_the_repository_is_allowed_and_another_is_refused() {
        let root = repo("policy");
        check_target(&root, &root.join(".synth/tiny-1")).unwrap();
        check_target(&root, &root.join("target/anything")).unwrap();
        let refused = check_target(&root, &root.join("crates/x/out"))
            .unwrap_err()
            .to_string();
        assert!(refused.contains("does not ignore"), "{refused}");
        assert!(check_target(&root, &root.join("out")).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_folder_outside_the_repository_is_allowed_when_empty_or_new_and_refused_when_it_holds_other_files()
     {
        let root = repo("outside");
        let other = std::env::temp_dir().join(format!("xtask-synth-other-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&other);
        check_target(&root, &other.join("new")).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(other.join("mine.txt"), b"x").unwrap();
        assert!(
            check_target(&root, &other)
                .unwrap_err()
                .to_string()
                .contains("did not make")
        );
        std::fs::write(other.join(".synth-world"), b"x").unwrap();
        check_target(&root, &other).unwrap();
        let _ = std::fs::remove_dir_all(&other);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_path_that_climbs_out_with_dots_is_judged_by_where_it_lands() {
        let root = repo("dots");
        let sneaky = root.join(".synth/../crates/x");
        assert!(check_target(&root, &sneaky).is_err());
        assert_eq!(
            target(&root, "tiny", 1, Some(&sneaky)),
            root.join("crates/x")
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
