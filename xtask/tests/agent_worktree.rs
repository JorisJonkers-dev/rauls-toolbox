// SPDX-License-Identifier: GPL-3.0-only
//! `cargo xtask agent new`, `list` and `rm`, and the write hook in the worktrees they make, run as a program in a
//! scratch clone that holds this repository's own `.agents/` folder.
//!
//! Joins: git's own worktree list, the place that `agent new` chooses, the files it puts there, and the hook that
//! reads them. What no lower level could show: that a worktree outside the clone has its claim and its projections,
//! that one that git made at the old place inside the clone is still listed and removed, and that the write hook finds
//! the worktree of a file from another folder.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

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

impl Scratch {
    /// Why the write hook refuses an edit of `file` by a session that runs in `session`; `None` when it allows it.
    fn refusal(&self, session: &str, file: &str) -> Option<String> {
        self.refusal_with(session, file, &std::env::var_os("PATH").unwrap())
    }

    /// [`Scratch::refusal`] with the programs of another `PATH`.
    fn refusal_with(&self, session: &str, file: &str, path: &std::ffi::OsStr) -> Option<String> {
        let event = serde_json::json!({ "tool_input": { "file_path": self.folder.join(file) } });
        let mut hook = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(self.folder.join(session))
            .env_remove("RAUL_PROFILE")
            .env("PATH", path)
            .args(["hook", "guard-write"])
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        hook.stdin
            .take()
            .unwrap()
            .write_all(event.to_string().as_bytes())
            .unwrap();
        let out = hook.wait_with_output().unwrap();
        let why = String::from_utf8_lossy(&out.stderr).into_owned();
        match out.status.code() {
            Some(0) => None,
            Some(2) => Some(why),
            other => panic!("the hook ended with {other:?}: {why}"),
        }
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

#[test]
fn the_write_hook_goes_by_the_worktree_that_holds_the_file_and_not_by_the_folder_of_the_session() {
    let scratch = Scratch::new("write-hook");
    scratch.succeeds(&[&["new", "docs"], &CLAIMED[..]].concat());
    scratch.git(&[
        "worktree",
        "add",
        "-q",
        "../worktrees/clone/bare",
        "-b",
        "bare",
    ]);
    let docs = "worktrees/clone/docs";
    for session in ["clone", docs, "worktrees/clone/bare"] {
        assert_eq!(
            scratch.refusal(session, "worktrees/clone/docs/docs/new/a.md"),
            None,
            "{session}"
        );
        let outside = scratch.refusal(session, "worktrees/clone/docs/xtask/a.rs");
        assert!(
            outside.is_some_and(|why| why.contains("outside the paths")),
            "{session}"
        );
        for unclaimed in ["worktrees/clone/bare/docs/a.md", "clone/docs/a.md"] {
            let why = scratch.refusal(session, unclaimed);
            assert!(
                why.is_some_and(|why| why.contains("holds no claim")),
                "{session}: {unclaimed}"
            );
        }
        // A file of no worktree of this clone is not the hook's business.
        assert_eq!(scratch.refusal(session, "notes.txt"), None, "{session}");
    }
}

#[cfg(unix)]
#[test]
fn a_path_through_a_link_counts_for_the_worktree_it_leads_to() {
    let scratch = Scratch::new("write-hook-link");
    std::os::unix::fs::symlink(scratch.clone_dir(), scratch.folder.join("link")).unwrap();
    let why = scratch.refusal("clone", "link/docs/a.md");
    assert!(why.is_some_and(|why| why.contains("holds no claim")));
}

/// A git that is too old for a question of the hook answers it with an error.
#[cfg(unix)]
#[test]
fn an_edit_is_refused_when_git_cannot_say_which_clone_this_is() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new("write-hook-old-git");
    let programs = scratch.folder.join("programs");
    std::fs::create_dir(&programs).unwrap();
    let old = programs.join("git");
    let usual = std::env::var("PATH").unwrap();
    let script = format!(
        "#!/bin/sh\ncase \"$*\" in *--git-common-dir*) exit 129;; esac\nPATH='{usual}' exec git \"$@\"\n"
    );
    std::fs::write(&old, script).unwrap();
    std::fs::set_permissions(&old, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("{}:{usual}", programs.display());
    let why = scratch.refusal_with("clone", "notes.txt", path.as_ref());
    assert!(why.is_some_and(|why| why.contains("git cannot say which clone")));
}

#[test]
fn a_commit_with_a_file_that_a_program_wrote_outside_the_claim_is_refused() {
    let scratch = Scratch::new("commit-hook");
    scratch.succeeds(&[&["new", "docs"], &CLAIMED[..]].concat());
    let worktree = scratch.folder.join("worktrees/clone/docs");
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .current_dir(&worktree)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    let commit = || {
        Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(&worktree)
            .args(["hook", "git-pre-commit"])
            .output()
            .unwrap()
    };
    std::fs::create_dir_all(worktree.join("docs")).unwrap();
    std::fs::write(worktree.join("docs/caf\u{e9} a.md"), "a").unwrap();
    git(&["add", "docs"]);
    let out = commit();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    // A move out of a place that is not claimed takes a file away there.
    git(&["mv", "guard.toml", "docs/guard.toml"]);
    let out = commit();
    assert_eq!(out.status.code(), Some(2));
    let why = String::from_utf8_lossy(&out.stderr);
    assert!(why.contains("`guard.toml` is outside the paths"), "{why}");
}

#[test]
fn a_merge_commit_may_hold_the_work_of_others_and_nothing_else_outside_the_claim() {
    let scratch = Scratch::new("merge-hook");
    let main = |args: &[&str]| scratch.git(args);
    main(&["switch", "-q", "-c", "other"]);
    std::fs::write(scratch.clone_dir().join("other.txt"), "other").unwrap();
    main(&["add", "other.txt"]);
    main(&["commit", "-q", "-m", "other"]);
    main(&["switch", "-q", "-"]);
    main(&["switch", "-q", "-c", "docs/3-x"]);
    let claim = r#"{ "issue": 3, "branch": "docs/3-x", "paths": ["docs/"] }"#;
    std::fs::write(scratch.clone_dir().join(".claim.json"), claim).unwrap();
    main(&["merge", "-q", "--no-commit", "--no-ff", "other"]);
    let hook = || {
        let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .current_dir(scratch.clone_dir())
            .args(["hook", "git-pre-commit"])
            .output()
            .unwrap();
        (
            out.status.code(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    assert_eq!(hook(), (Some(0), String::new()));
    std::fs::write(scratch.clone_dir().join("mine.txt"), "mine").unwrap();
    main(&["add", "mine.txt"]);
    let (code, why) = hook();
    assert_eq!(code, Some(2));
    assert!(why.contains("`mine.txt` is outside"), "{why}");
}
