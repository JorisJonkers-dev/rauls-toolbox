// SPDX-License-Identifier: GPL-3.0-only
//! `cargo xtask agent new`, `list` and `rm`, run as a program in a scratch clone that holds this repository's own
//! `.agents/` folder.
//!
//! Joins: git's own worktree list, the place that `agent new` chooses, and the files it puts there. What no lower
//! level could show: that a worktree outside the clone has its claim and its projections, and that one that git made
//! at the old place inside the clone is still listed and removed.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A folder with a clone called `clone` in it, removed at the end.
struct Scratch {
    folder: PathBuf,
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

fn copy_folder(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_folder(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

impl Scratch {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("xtask-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("clone")).unwrap();
        let scratch = Self { folder };
        let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        copy_folder(
            &repository.join(".agents"),
            &scratch.clone_dir().join(".agents"),
        );
        std::fs::copy(
            repository.join("guard.toml"),
            scratch.clone_dir().join("guard.toml"),
        )
        .unwrap();
        scratch.git(&["init", "-q"]);
        scratch.git(&["config", "user.name", "t"]);
        scratch.git(&["config", "user.email", "t@example.invalid"]);
        scratch.git(&["add", "."]);
        scratch.git(&["commit", "-q", "-m", "base"]);
        scratch
    }

    fn clone_dir(&self) -> PathBuf {
        self.folder.join("clone")
    }

    fn git(&self, args: &[&str]) {
        let out = Command::new("git")
            .current_dir(self.clone_dir())
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    fn agent(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(self.clone_dir())
            // `agent new` tells mise to trust the worktree; keep that out of the user's own state.
            .env("MISE_STATE_DIR", self.folder.join("mise"))
            .arg("agent")
            .args(args)
            .output()
            .unwrap()
    }

    fn succeeds(&self, args: &[&str]) -> String {
        let out = self.agent(args);
        assert!(
            out.status.success(),
            "agent {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn is_refused(&self, args: &[&str]) -> String {
        let out = self.agent(args);
        assert!(!out.status.success(), "agent {args:?} was not refused");
        String::from_utf8_lossy(&out.stderr).into_owned()
    }
}

const CLAIMED: [&str; 6] = ["--issue", "3", "--paths", "docs/", "--branch", "docs/3-x"];

#[test]
fn a_worktree_is_made_next_to_the_clone_with_its_claim_and_its_projections() {
    let scratch = Scratch::new("agent-new");
    scratch.succeeds(&[&["new", "esm"], &CLAIMED[..]].concat());
    let worktree = scratch.folder.join("worktrees/clone/esm");
    let claim = std::fs::read_to_string(worktree.join(".claim.json")).unwrap();
    assert!(claim.contains("\"docs/3-x\""), "{claim}");
    assert!(worktree.join(".claude/skills/claim/SKILL.md").is_file());
    assert!(worktree.join(".env.agent").is_file());
    assert!(!scratch.clone_dir().join(".claude/worktrees").exists());
}

#[test]
fn a_worktree_goes_where_the_option_says_but_not_into_the_repository() {
    let scratch = Scratch::new("agent-place");
    let place = scratch.folder.join("elsewhere");
    let place = place.to_str().unwrap();
    scratch.succeeds(&["new", "esm", "--no-task", "--worktrees", place]);
    assert!(Path::new(place).join("esm/.agents").is_dir());
    // The name is taken, whatever the place.
    assert!(
        scratch
            .is_refused(&["new", "esm", "--no-task"])
            .contains("already exists")
    );
    let inside = scratch.is_refused(&[
        "new",
        "nif",
        "--no-task",
        "--worktrees",
        ".claude/worktrees",
    ]);
    assert!(inside.contains("inside the repository"), "{inside}");
    let nested = Path::new(place).join("esm/target");
    let nested = nested.to_str().unwrap();
    let nested = scratch.is_refused(&["new", "nif", "--no-task", "--worktrees", nested]);
    assert!(nested.contains("inside the worktree `esm`"), "{nested}");
}

#[test]
fn a_worktree_at_the_old_place_is_listed_and_removed() {
    let scratch = Scratch::new("agent-old");
    scratch.git(&[
        "worktree",
        "add",
        "-q",
        ".claude/worktrees/old",
        "-b",
        "old",
    ]);
    scratch.succeeds(&["new", "esm", "--no-task"]);
    let listed = scratch.succeeds(&["list"]);
    let mut names: Vec<&str> = listed
        .lines()
        .filter_map(|line| line.split('\t').next())
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["esm", "old"], "{listed}");
    scratch.succeeds(&["rm", "old"]);
    assert!(!scratch.clone_dir().join(".claude/worktrees/old").exists());
    assert!(scratch.folder.join("worktrees/clone/esm").is_dir());
}
