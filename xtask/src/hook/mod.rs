// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask hook`: the logic behind the agent hook shims in `.agents/hooks/`.
//!
//! A shim pipes one JSON event into one of these commands. Exit status 0 allows the action;
//! status 2 refuses it, with the reason on standard error. These hooks run on the client and
//! can be absent, so the git hooks and CI stay the real boundary.

mod decide;

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::Command as Process;

use anyhow::{Context, Result};
use clap::{Args, Subcommand};
use globset::{Glob, GlobSetBuilder};

use crate::agent::real_path;
use crate::agents::Profile;
use crate::git;
use crate::guard::Limits;
pub use decide::Claim;
use decide::Session;

/// The exit status that tells an agent tool to block the action.
const REFUSED: i32 = 2;

/// Where the upstream cache lives when `ports/sources.toml` does not say.
const DEFAULT_CACHE: &str = "~/.cache/raul/upstream";

/// The file in a worktree that holds its claim.
pub const CLAIM_FILE: &str = ".claim.json";

/// The file in a worktree's git folder that marks it for a small fix with no Task.
pub const NO_TASK_MARKER: &str = "no-task";

/// Arguments of `cargo xtask hook`.
#[derive(Debug, Args)]
pub struct HookArgs {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Clone, Copy, Subcommand)]
enum Command {
    /// Decide whether a file may be read.
    GuardRead,
    /// Decide whether a file may be written.
    GuardWrite,
    /// Decide whether a shell command may run; looks only at git and `gh`.
    GuardGit,
    /// Decide whether the session may end.
    StopHandoff,
    /// The git `pre-commit` check: the branch is the claim's. Reads no event.
    GitPreCommit,
    /// The git `pre-push` check: the branch is the claim's and the claim is live on GitHub.
    /// Reads no event.
    GitPrePush,
}

/// One agent tool event, in the shape `.agents/hooks/README.md` defines.
#[derive(Debug, Default, PartialEq, Eq)]
struct Event {
    path: Option<String>,
    command: Option<String>,
}

/// Reads an event. Besides the contract's own shape, the shape Claude Code sends
/// (`tool_input.file_path`, `tool_input.command`) is accepted, so its projection needs no
/// translating program.
fn parse_event(text: &str) -> Result<Event> {
    if text.trim().is_empty() {
        return Ok(Event::default());
    }
    let value: serde_json::Value =
        serde_json::from_str(text).context("the hook event is not JSON")?;
    let input = &value["tool_input"];
    let text_of = |candidates: &[&serde_json::Value]| {
        candidates
            .iter()
            .find_map(|candidate| candidate.as_str())
            .map(str::to_owned)
    };
    Ok(Event {
        path: text_of(&[
            &value["path"],
            &input["file_path"],
            &input["path"],
            &input["notebook_path"],
        ]),
        command: text_of(&[&value["command"], &input["command"]]),
    })
}

/// Loads the claim of the worktree at `root`, if it has one.
pub fn load_claim(root: &Path) -> Result<Option<Claim>> {
    let path = root.join(CLAIM_FILE);
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            Ok(Some(serde_json::from_str(&text).with_context(|| {
                format!("{} is not a valid claim", path.display())
            })?))
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("cannot read {}", path.display())),
    }
}

/// The image allow-list of `guard.toml`. The size limit does not apply: a hook sees no content.
fn load_limits(root: &Path) -> Result<Limits> {
    let text =
        std::fs::read_to_string(root.join("guard.toml")).context("cannot read guard.toml")?;
    let table: toml::Table = text.parse().context("guard.toml is not valid")?;
    let mut allow = GlobSetBuilder::new();
    let globs = table
        .get("images")
        .and_then(|images| images.get("allow"))
        .and_then(toml::Value::as_array);
    for glob in globs.into_iter().flatten().filter_map(toml::Value::as_str) {
        allow.add(Glob::new(glob).with_context(|| format!("bad image glob `{glob}`"))?);
    }
    Ok(Limits {
        max_file_bytes: u64::MAX,
        image_allow: allow.build()?,
    })
}

/// The upstream cache folder: `[defaults] cache` of `ports/sources.toml`, or the default.
fn cache_dir(root: &Path, home: Option<&Path>) -> PathBuf {
    let configured = std::fs::read_to_string(root.join("ports/sources.toml"))
        .ok()
        .and_then(|text| text.parse::<toml::Table>().ok())
        .and_then(|table| {
            table
                .get("defaults")?
                .get("cache")?
                .as_str()
                .map(str::to_owned)
        });
    decide::resolve(root, home, configured.as_deref().unwrap_or(DEFAULT_CACHE))
}

/// The name of the active profile: `RAUL_PROFILE`, or `build`.
pub fn profile_name() -> String {
    std::env::var("RAUL_PROFILE")
        .ok()
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "build".to_owned())
}

fn git_text(root: &Path, args: &[&str]) -> Option<String> {
    let output = Process::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// The worktree of this clone that holds a file, and the path of the file inside it.
///
/// One session may write in several worktrees, so the folder it runs in does not say whose claim
/// counts. `None` when the file is in no worktree of the clone that `root` belongs to. An error when git cannot say
/// which clone that is, because then nobody knows whether the file is in one.
fn worktree_of(root: &Path, raw: &str) -> Result<Option<(PathBuf, String)>> {
    let shared_folder = |dir: &Path| {
        let args = ["rev-parse", "--path-format=absolute", "--git-common-dir"];
        git_text(dir, &args).map(|folder| real_path(Path::new(&folder)))
    };
    let clone = shared_folder(root).context("git cannot say which clone this is")?;
    let file = real_path(&decide::resolve(root, std::env::home_dir().as_deref(), raw));
    Ok((|| {
        let folder = file.ancestors().skip(1).find(|folder| folder.is_dir())?;
        let worktree = PathBuf::from(git_text(folder, &["rev-parse", "--show-toplevel"])?);
        if shared_folder(&worktree)? != clone {
            return None;
        }
        let inside = decide::relative(&real_path(&worktree), &file)?;
        Some((worktree, inside))
    })())
}

/// The paths that the next commit changes, with both places of a moved file.
///
/// For a merge these are the paths that differ from both sides: the rest is the work of others.
fn staged(root: &Path) -> Result<Vec<String>> {
    let differ_from = |side: &str| -> Result<Vec<String>> {
        let args = [
            "diff",
            "--cached",
            "--name-only",
            "--no-renames",
            "-z",
            side,
        ];
        let text = git_text(root, &args).context("git cannot list the staged files")?;
        let paths = text.split('\0').filter(|path| !path.is_empty());
        Ok(paths.map(str::to_owned).collect())
    };
    let verify = |name: &str| git_text(root, &["rev-parse", "--verify", "--quiet", name]);
    // Without a side, git compares with `HEAD`, and with nothing before the first commit.
    let mut paths = differ_from("--")?;
    if let Some(merged) = verify("MERGE_HEAD") {
        let theirs = differ_from(&merged)?;
        paths.retain(|path| theirs.contains(path));
    }
    Ok(paths)
}

/// The number of commits on `HEAD` that no remote has.
fn unpushed_commits(root: &Path) -> usize {
    git_text(root, &["rev-list", "--count", "HEAD", "--not", "--remotes"])
        .and_then(|count| count.parse().ok())
        .unwrap_or(0)
}

/// Whether the worktree at `root` is marked for a small fix that needs no Task.
fn no_task_marked(root: &Path) -> bool {
    git_text(root, &["rev-parse", "--absolute-git-dir"])
        .is_some_and(|dir| Path::new(&dir).join(NO_TASK_MARKER).is_file())
}

/// Decides one event. An error lets an agent's tool go on, so an edit that cannot be judged,
/// because the claim or the profile cannot be read, is refused.
fn decide(command: Command, root: &Path, event: &Event) -> Result<Result<(), String>> {
    let verdict = judge(command, root, event);
    if matches!(command, Command::GuardWrite) {
        return Ok(verdict.unwrap_or_else(|error| Err(format!("{error:#}"))));
    }
    verdict
}

fn judge(command: Command, root: &Path, event: &Event) -> Result<Result<(), String>> {
    let claim = load_claim(root)?;
    Ok(match command {
        Command::GitPreCommit => {
            let branch = git_text(root, &["rev-parse", "--abbrev-ref", "HEAD"]);
            decide::pre_commit(claim.as_ref(), branch.as_deref(), &staged(root)?)
        }
        Command::GitPrePush => {
            let branch = git_text(root, &["rev-parse", "--abbrev-ref", "HEAD"]);
            let lookup = match claim.as_ref() {
                Some(claim) => crate::claim::lookup(
                    &crate::claim::Gh,
                    claim.issue,
                    &claim.branch,
                    &crate::claim::now_iso(),
                ),
                None => crate::claim::Lookup::Live,
            };
            let offline_ok =
                std::env::var(decide::OFFLINE_OVERRIDE).is_ok_and(|value| value == "1");
            decide::pre_push(claim.as_ref(), branch.as_deref(), &lookup, offline_ok)
        }
        Command::GuardGit => {
            let branch = git_text(root, &["rev-parse", "--abbrev-ref", "HEAD"]);
            decide::guard_git(
                event.command.as_deref().unwrap_or_default(),
                claim.as_ref(),
                branch.as_deref(),
            )
        }
        Command::StopHandoff => decide::stop_handoff(claim.as_ref(), unpushed_commits(root)),
        Command::GuardRead | Command::GuardWrite => {
            let Some(path) = event.path.as_deref() else {
                return Ok(Ok(()));
            };
            let name = profile_name();
            let profile = Profile::load(root, &name)?;
            let home = std::env::home_dir();
            let cache = cache_dir(root, home.as_deref());
            let limits = load_limits(root)?;
            let session = Session {
                root,
                home: home.as_deref(),
                cache: &cache,
                profile_name: &name,
                profile: &profile,
                claim: claim.as_ref(),
                limits: &limits,
                no_task: no_task_marked(root),
            };
            if matches!(command, Command::GuardRead) {
                decide::guard_read(&session, path)
            } else {
                decide::guard_write(&session, path)
            }
        }
    })
}

/// Reads one event from standard input and decides it.
pub fn run(args: &HookArgs) -> Result<()> {
    let mut text = String::new();
    // The git hooks get ref lines, not an event, and need none.
    if !matches!(args.command, Command::GitPreCommit | Command::GitPrePush) {
        std::io::stdin()
            .read_to_string(&mut text)
            .context("cannot read the hook event")?;
    }
    let mut event = parse_event(&text)?;
    let mut root = git::root()?;
    let held = match event.path.as_deref() {
        Some(path) if matches!(args.command, Command::GuardWrite) => worktree_of(&root, path),
        _ => Ok(None),
    };
    let verdict = match held {
        Ok(found) => {
            if let Some((worktree, inside)) = found {
                root = worktree;
                event.path = Some(inside);
            }
            decide(args.command, &root, &event)?
        }
        Err(error) => Err(format!("{error:#}")),
    };
    match verdict {
        Ok(()) => Ok(()),
        Err(reason) => {
            eprintln!("refused: {reason}");
            std::process::exit(REFUSED);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_contract_shape_and_the_claude_code_shape_are_both_read() {
        let ours = parse_event(r#"{"tool":"write","path":"a/b.rs"}"#).unwrap();
        assert_eq!(ours.path.as_deref(), Some("a/b.rs"));
        let theirs =
            parse_event(r#"{"tool_name":"Bash","tool_input":{"command":"git status"}}"#).unwrap();
        assert_eq!(theirs.command.as_deref(), Some("git status"));
        let edit =
            parse_event(r#"{"tool_name":"Edit","tool_input":{"file_path":"/x/y.rs"}}"#).unwrap();
        assert_eq!(edit.path.as_deref(), Some("/x/y.rs"));
    }

    #[test]
    fn an_empty_event_and_unknown_fields_are_tolerated_and_bad_json_is_not() {
        assert_eq!(parse_event("").unwrap(), Event::default());
        assert_eq!(
            parse_event(r#"{"tool":"stop","extra":[1,2]}"#).unwrap(),
            Event::default()
        );
        assert!(parse_event("{not json").is_err());
    }

    #[test]
    fn a_claim_file_round_trips_and_a_missing_one_is_no_claim() {
        let dir = crate::agents::testdir::TestDir::new("claim");
        assert_eq!(load_claim(dir.path()).unwrap(), None);
        let claim = Claim {
            issue: 3,
            branch: "fix/3-x".to_owned(),
            paths: vec!["xtask/**".to_owned()],
            handoff_note: None,
        };
        std::fs::write(
            dir.path().join(CLAIM_FILE),
            serde_json::to_string(&claim).unwrap(),
        )
        .unwrap();
        assert_eq!(load_claim(dir.path()).unwrap(), Some(claim));
    }

    #[test]
    fn a_claim_or_a_profile_nobody_can_read_refuses_the_edit() {
        let dir = crate::agents::testdir::TestDir::new("claim-broken");
        dir.write(CLAIM_FILE, "{\"issue\": 3,");
        let event = Event {
            path: Some("xtask/src/main.rs".to_owned()),
            command: None,
        };
        let refusal = decide(Command::GuardWrite, dir.path(), &event)
            .unwrap()
            .unwrap_err();
        assert!(refusal.contains("is not a valid claim"), "{refusal}");
        assert!(decide(Command::GuardRead, dir.path(), &event).is_err());
        let bare = crate::agents::testdir::TestDir::new("no-profile");
        let refusal = decide(Command::GuardWrite, bare.path(), &event).unwrap();
        assert!(refusal.is_err());
    }
}
