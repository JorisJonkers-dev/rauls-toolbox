// SPDX-License-Identifier: GPL-3.0-only

//! The decisions behind the agent hooks, as pure functions.

use std::path::{Component, Path, PathBuf};

use globset::Glob;
use serde::{Deserialize, Serialize};

use crate::agents::Profile;
use crate::claim::Lookup;
use crate::guard::{Limits, check_file};
use crate::pull_request::without_explained_locks;

/// Paths that only generators write. Nobody edits them by hand.
const BOT_ONLY: &[&str] = &[".github/CODEOWNERS", "workspace-hack/Cargo.toml"];

/// The claim a worktree works under, as stored in `.claim.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Claim {
    /// The number of the claimed Task issue.
    pub issue: u64,
    /// The branch the claim names.
    pub branch: String,
    /// Globs, relative to the repository root, that the Task allows changes in.
    pub paths: Vec<String>,
    /// The state note left for whoever continues the work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handoff_note: Option<String>,
}

/// What a decision needs to know about the session.
#[derive(Debug)]
pub struct Session<'a> {
    /// The top folder of the repository or worktree.
    pub root: &'a Path,
    /// The user's home folder, when known.
    pub home: Option<&'a Path>,
    /// The upstream cache, outside the repository.
    pub cache: &'a Path,
    /// The name of the active profile.
    pub profile_name: &'a str,
    /// The active profile.
    pub profile: &'a Profile,
    /// The claim of this worktree, if it has one.
    pub claim: Option<&'a Claim>,
    /// The guard's limits, for the image allow-list.
    pub limits: &'a Limits,
    /// Whether the worktree is marked for a small fix that needs no Task.
    pub no_task: bool,
}

/// Makes a path from an event absolute and removes `.` and `..` without touching the disk.
pub fn resolve(root: &Path, home: Option<&Path>, raw: &str) -> PathBuf {
    let expanded = match (raw.strip_prefix("~/"), home) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(raw),
    };
    let joined = if expanded.is_absolute() {
        expanded
    } else {
        root.join(expanded)
    };
    let mut clean = PathBuf::new();
    for part in joined.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                clean.pop();
            }
            other => clean.push(other),
        }
    }
    clean
}

/// The path relative to the repository root, with `/` between parts, when it is inside.
pub fn relative(root: &Path, absolute: &Path) -> Option<String> {
    let inside = absolute.strip_prefix(root).ok()?;
    let parts: Vec<_> = inside
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect();
    (!parts.is_empty()).then(|| parts.join("/"))
}

/// Whether one profile or claim glob matches a path.
///
/// A glob that starts with `~/` or `/` is matched against the absolute path. Any other glob is
/// matched against the path inside the repository; one that starts with `**/` also against
/// the absolute path, so it reaches folders outside the repository.
fn glob_matches(glob: &str, absolute: &Path, inside: Option<&str>, home: Option<&Path>) -> bool {
    let compile = |text: &str| {
        // A folder of a Task's Paths stands for everything in it, as for the claim bot and in CI.
        let all = if text.ends_with('/') { "**" } else { "" };
        let glob = Glob::new(&format!("{text}{all}")).ok()?;
        Some(glob.compile_matcher())
    };
    if let Some(rest) = glob.strip_prefix("~/") {
        let Some(home) = home else { return false };
        let full = format!("{}/{rest}", home.to_string_lossy().trim_end_matches('/'));
        return compile(&full).is_some_and(|matcher| matcher.is_match(absolute));
    }
    let Some(matcher) = compile(glob) else {
        return false;
    };
    if glob.starts_with('/') {
        return matcher.is_match(absolute);
    }
    inside.is_some_and(|path| matcher.is_match(path))
        || (glob.starts_with("**/") && matcher.is_match(absolute))
}

fn any_glob(
    globs: &[String],
    absolute: &Path,
    inside: Option<&str>,
    home: Option<&Path>,
) -> Option<String> {
    globs
        .iter()
        .find(|glob| glob_matches(glob, absolute, inside, home))
        .cloned()
}

/// Decides whether the session may read a path.
///
/// Until the upstream scan stores its results on disk, the cache is open to the porter
/// profile as a whole and closed to every other profile.
pub fn guard_read(session: &Session<'_>, raw: &str) -> Result<(), String> {
    let absolute = resolve(session.root, session.home, raw);
    let inside = relative(session.root, &absolute);
    if absolute.starts_with(session.cache) && session.profile_name != "porter" {
        return Err(format!(
            "the upstream cache is closed to the `{}` profile; only the porter reads it, after the scan",
            session.profile_name
        ));
    }
    if let Some(glob) = any_glob(
        &session.profile.deny_read,
        &absolute,
        inside.as_deref(),
        session.home,
    ) {
        return Err(format!(
            "the `{}` profile may not read `{glob}`",
            session.profile_name
        ));
    }
    Ok(())
}

/// Decides whether the session may write a path.
pub fn guard_write(session: &Session<'_>, raw: &str) -> Result<(), String> {
    let absolute = resolve(session.root, session.home, raw);
    let inside = relative(session.root, &absolute);
    if absolute.starts_with(session.cache) {
        return Err("the upstream cache is never edited; it holds other projects' code".to_owned());
    }
    if let Some(glob) = any_glob(
        &session.profile.deny_write,
        &absolute,
        inside.as_deref(),
        session.home,
    ) {
        return Err(format!(
            "the `{}` profile may not write `{glob}`",
            session.profile_name
        ));
    }
    let Some(path) = inside.as_deref() else {
        return Ok(());
    };
    if let Some(finding) = check_file(path, 0, &[], session.limits).into_iter().next() {
        return Err(finding.to_string());
    }
    if session.claim.is_none() && !session.no_task {
        return Err(format!(
            "the worktree {} holds no claim, so `{path}` may not be edited. Claim a Task with \
             `cargo xtask claim <issue>`, or start a `--no-task` worktree for a fix of at most \
             25 lines in one area",
            session.root.display()
        ));
    }
    if BOT_ONLY.contains(&path) {
        return Err(format!(
            "`{path}` is generated; change its source and regenerate it"
        ));
    }
    if any_glob(
        &session.profile.write,
        &absolute,
        inside.as_deref(),
        session.home,
    )
    .is_none()
    {
        return Err(format!(
            "the `{}` profile may not write `{path}`",
            session.profile_name
        ));
    }
    if let Some(claim) = session.claim
        && any_glob(&claim.paths, &absolute, inside.as_deref(), session.home).is_none()
    {
        return Err(outside_claim(claim, &format!("`{path}` is")));
    }
    Ok(())
}

/// The refusal of paths outside a claim, with the way to widen it.
fn outside_claim(claim: &Claim, what: &str) -> String {
    format!(
        "{what} outside the paths of the claimed Task #{issue} ({}). To widen them, edit the Paths \
         of #{issue} and comment `/release` on it. When the bot has answered, claim it again with \
         `/claim branch={}` and your `agent=<id>` (the bot refuses a second claim while the first is \
         live). Then change `paths` in `.claim.json`",
        claim.paths.join(", "),
        claim.branch,
        issue = claim.issue,
    )
}

/// The words of one simple command inside a command line, without leading `NAME=value` parts.
fn simple_commands(command: &str) -> Vec<Vec<&str>> {
    command
        .split(['\n', ';', '|', '&'])
        .map(|part| {
            part.split_whitespace()
                .skip_while(|word| word.contains('=') && !word.starts_with('-'))
                .collect::<Vec<_>>()
        })
        .filter(|words| !words.is_empty())
        .collect()
}

/// The subcommand of a `git` invocation and the words after it, skipping git's own options.
fn git_subcommand<'a>(words: &[&'a str]) -> Option<(&'a str, Vec<&'a str>)> {
    let mut rest = words.iter().copied().skip(1);
    while let Some(word) = rest.next() {
        if word == "-C" || word == "-c" {
            rest.next();
        } else if !word.starts_with('-') {
            return Some((word, rest.collect()));
        }
    }
    None
}

/// Decides whether the session may run a shell command, looking only at git and `gh`.
///
/// Attribution trailers are never looked at.
pub fn guard_git(command: &str, claim: Option<&Claim>, branch: Option<&str>) -> Result<(), String> {
    for words in simple_commands(command) {
        let publishes = match words[0] {
            "git" => {
                let Some((subcommand, rest)) = git_subcommand(&words) else {
                    continue;
                };
                if subcommand == "merge"
                    && rest
                        .iter()
                        .any(|word| matches!(*word, "main" | "origin/main"))
                {
                    return Err("never merge main into a branch; rebase on it instead".to_owned());
                }
                matches!(subcommand, "commit" | "push")
            }
            "gh" => words.get(1..3) == Some(&["pr", "create"]),
            _ => false,
        };
        if let (true, Some(claim)) = (publishes, claim)
            && branch != Some(claim.branch.as_str())
        {
            return Err(format!(
                "this worktree claims Task #{} on branch `{}`, but the current branch is `{}`",
                claim.issue,
                claim.branch,
                branch.unwrap_or("unknown")
            ));
        }
    }
    Ok(())
}

/// Decides whether a commit may be made: with a claim, the branch must be the claim's.
///
/// `staged` holds the changed paths, with both places of a moved file. They get the check that
/// `claim-scope` makes in CI, so a lock file with a manifest of its workspace is allowed.
pub fn pre_commit(
    claim: Option<&Claim>,
    branch: Option<&str>,
    staged: &[String],
) -> Result<(), String> {
    on_claimed_branch(claim, branch)?;
    let Some(claim) = claim else {
        return Ok(());
    };
    let outside: Vec<String> = without_explained_locks(staged)
        .into_iter()
        .filter(|path| {
            !claim
                .paths
                .iter()
                .any(|glob| glob_matches(glob, Path::new(path), Some(path), None))
        })
        .collect();
    if outside.is_empty() {
        return Ok(());
    }
    let verb = if outside.len() == 1 { "is" } else { "are" };
    let what = format!("`{}` {verb}", outside.join("`, `"));
    Err(outside_claim(claim, &what))
}

fn on_claimed_branch(claim: Option<&Claim>, branch: Option<&str>) -> Result<(), String> {
    match claim {
        Some(claim) if branch != Some(claim.branch.as_str()) => Err(format!(
            "this worktree claims Task #{} on branch `{}`, but the current branch is `{}`",
            claim.issue,
            claim.branch,
            branch.unwrap_or("unknown")
        )),
        _ => Ok(()),
    }
}

/// The environment variable with which the owner lets a push through when GitHub cannot be
/// asked. It never lets through a claim that is known not to be live.
pub const OFFLINE_OVERRIDE: &str = "RAUL_ALLOW_OFFLINE_PUSH";

/// Decides whether a push may go: the branch is the claim's and the claim is still live on
/// GitHub. `offline_ok` is the owner's override for the case that GitHub cannot be reached.
pub fn pre_push(
    claim: Option<&Claim>,
    branch: Option<&str>,
    lookup: &Lookup,
    offline_ok: bool,
) -> Result<(), String> {
    on_claimed_branch(claim, branch)?;
    let Some(claim) = claim else {
        return Ok(());
    };
    match lookup {
        Lookup::Live => Ok(()),
        Lookup::NotLive(reason) => Err(format!(
            "the claim on Task #{} is not live: {reason}. Claim the Task again before you push",
            claim.issue
        )),
        Lookup::Unreachable(_) if offline_ok => Ok(()),
        Lookup::Unreachable(why) => Err(format!(
            "cannot check that the claim on Task #{} is live ({why}). Connect and try again; \
             the owner may set {OFFLINE_OVERRIDE}=1 to push without the check",
            claim.issue
        )),
    }
}

/// Decides whether a session may end.
pub fn stop_handoff(claim: Option<&Claim>, unpushed_commits: usize) -> Result<(), String> {
    match claim {
        Some(claim)
            if unpushed_commits > 0
                && claim
                    .handoff_note
                    .as_deref()
                    .is_none_or(|note| note.trim().is_empty()) =>
        {
            Err(format!(
                "Task #{} has {unpushed_commits} unpushed commit(s) and no hand-off note. Push the work, \
                 or leave a note with `cargo xtask agent handoff \"<state>\"`.",
                claim.issue
            ))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use globset::GlobSetBuilder;

    use super::*;

    fn profile(deny_read: &[&str], deny_write: &[&str], write: &[&str]) -> Profile {
        let list = |items: &[&str]| items.iter().map(|item| (*item).to_owned()).collect();
        Profile {
            description: "test".to_owned(),
            read: vec!["**".to_owned()],
            write: list(write),
            deny_read: list(deny_read),
            deny_write: list(deny_write),
            mcp_servers: Vec::new(),
            lab: "build".to_owned(),
            deny_mcp_servers: Vec::new(),
            read_requires_scan: Vec::new(),
        }
    }

    fn limits() -> Limits {
        let mut allow = GlobSetBuilder::new();
        allow.add(Glob::new("docs/assets/**").unwrap());
        Limits {
            max_file_bytes: u64::MAX,
            image_allow: allow.build().unwrap(),
        }
    }

    fn claim() -> Claim {
        Claim {
            issue: 7,
            branch: "feat/7-thing".to_owned(),
            paths: vec!["crates/data/**".to_owned()],
            handoff_note: None,
        }
    }

    struct Fixture {
        profile: Profile,
        limits: Limits,
        claim: Option<Claim>,
        name: &'static str,
    }

    impl Fixture {
        fn new(name: &'static str, claim: Option<Claim>) -> Self {
            let profile = profile(
                &["~/.cache/raul/upstream/**", "**/raul-analysis/**"],
                &["engine/**"],
                &["**"],
            );
            Self {
                profile,
                limits: limits(),
                claim,
                name,
            }
        }

        fn session(&self) -> Session<'_> {
            Session {
                root: Path::new("/work/repo"),
                home: Some(Path::new("/home/dev")),
                cache: Path::new("/home/dev/.cache/raul/upstream"),
                profile_name: self.name,
                profile: &self.profile,
                claim: self.claim.as_ref(),
                limits: &self.limits,
                no_task: self.claim.is_none() && self.name != "unclaimed",
            }
        }
    }

    #[test]
    fn paths_are_resolved_without_the_disk() {
        let root = Path::new("/work/repo");
        assert_eq!(
            resolve(root, None, "a/../b/./c.rs"),
            Path::new("/work/repo/b/c.rs")
        );
        assert_eq!(
            resolve(root, Some(Path::new("/home/dev")), "~/x"),
            Path::new("/home/dev/x")
        );
        assert_eq!(
            relative(root, Path::new("/work/repo/b/c.rs")).as_deref(),
            Some("b/c.rs")
        );
        assert_eq!(relative(root, Path::new("/elsewhere/c.rs")), None);
    }

    #[test]
    fn the_build_profile_cannot_read_the_cache_or_the_analysis_repository() {
        let fixture = Fixture::new("build", None);
        let session = fixture.session();
        assert!(guard_read(&session, "crates/data-x/src/lib.rs").is_ok());
        assert!(guard_read(&session, "/home/dev/.cache/raul/upstream/nv-rs/a.rs").is_err());
        assert!(guard_read(&session, "~/.cache/raul/upstream/nv-rs/a.rs").is_err());
        assert!(
            guard_read(
                &session,
                "crates/../../../home/dev/.cache/raul/upstream/a.rs"
            )
            .is_err()
        );
        assert!(guard_read(&session, "/work/raul-analysis/notes.md").is_err());
    }

    #[test]
    fn the_porter_profile_reads_the_cache_but_never_writes_it() {
        let mut fixture = Fixture::new("porter", None);
        fixture.profile.deny_read = vec!["**/raul-analysis/**".to_owned()];
        let session = fixture.session();
        assert!(guard_read(&session, "~/.cache/raul/upstream/nv-rs/a.rs").is_ok());
        assert!(guard_read(&session, "/work/raul-analysis/notes.md").is_err());
        assert!(guard_write(&session, "~/.cache/raul/upstream/nv-rs/a.rs").is_err());
    }

    #[test]
    fn game_files_images_and_generated_files_are_not_written() {
        let fixture = Fixture::new("build", None);
        let session = fixture.session();
        assert!(guard_write(&session, "testdata/x.nif").is_err());
        assert!(guard_write(&session, "docs/shot.png").is_err());
        assert!(guard_write(&session, "docs/assets/logo.png").is_ok());
        assert!(guard_write(&session, ".github/CODEOWNERS").is_err());
        assert!(guard_write(&session, "engine/crates/x/src/lib.rs").is_err());
        assert!(guard_write(&session, "crates/data-x/src/lib.rs").is_ok());
        assert!(guard_write(&session, "/tmp/scratch/notes.txt").is_ok());
    }

    #[test]
    fn a_claim_limits_writes_to_its_paths_and_no_claim_limits_nothing() {
        let fixture = Fixture::new("build", Some(claim()));
        let session = fixture.session();
        assert!(guard_write(&session, "crates/data/nvdata-esm/src/lib.rs").is_ok());
        assert!(guard_write(&session, "crates/raul/raul-cli/src/lib.rs").is_err());
        // A folder is written with a slash at its end.
        let mut folder = Fixture::new("build", Some(claim()));
        folder.claim.as_mut().unwrap().paths = vec!["crates/data/".to_owned()];
        let session = folder.session();
        assert!(guard_write(&session, "crates/data/nvdata-esm/src/lib.rs").is_ok());
        assert!(guard_write(&session, "crates/database/src/lib.rs").is_err());
        let free = Fixture::new("build", None);
        assert!(guard_write(&free.session(), "crates/raul/raul-cli/src/lib.rs").is_ok());
    }

    #[test]
    fn a_worktree_with_neither_claim_nor_no_task_mark_refuses_every_edit() {
        let bare = Fixture::new("unclaimed", None);
        let session = bare.session();
        assert!(!session.no_task);
        let error = guard_write(&session, "crates/data/nvdata-esm/src/lib.rs").unwrap_err();
        assert!(error.contains("holds no claim"), "{error}");
        // A path outside the repository is not work on it.
        assert!(guard_write(&session, "/tmp/scratch/notes.txt").is_ok());
        let marked = Fixture::new("build", None);
        assert!(marked.session().no_task);
        assert!(guard_write(&marked.session(), "crates/raul/raul-cli/src/lib.rs").is_ok());
    }

    #[test]
    fn a_commit_needs_the_claims_branch() {
        let claim = claim();
        assert!(pre_commit(Some(&claim), Some("feat/7-thing"), &[]).is_ok());
        assert!(pre_commit(Some(&claim), Some("main"), &[]).is_err());
        assert!(pre_commit(Some(&claim), None, &[]).is_err());
        assert!(pre_commit(None, Some("main"), &["a.md".to_owned()]).is_ok());
    }

    #[test]
    fn a_commit_holds_only_files_of_the_claim_and_lock_files_that_a_manifest_explains() {
        let mut claim = claim();
        claim.paths = vec!["crates/raul/".to_owned(), "docs/*.md".to_owned()];
        let commit = |staged: &[&str]| {
            let staged: Vec<String> = staged.iter().map(|&path| path.to_owned()).collect();
            pre_commit(Some(&claim), Some("feat/7-thing"), &staged)
        };
        assert_eq!(commit(&["crates/raul/src/lib.rs", "docs/a.md"]), Ok(()));
        assert_eq!(commit(&["crates/raul/Cargo.toml", "Cargo.lock"]), Ok(()));
        let refused = commit(&["docs/a.md", "xtask/a.rs", "README.md"]).unwrap_err();
        assert!(
            refused.starts_with("`xtask/a.rs`, `README.md` are outside"),
            "{refused}"
        );
        assert!(refused.contains("`/release`"), "{refused}");
        // No manifest of its workspace changed.
        assert!(commit(&["docs/a.md", "Cargo.lock"]).is_err());
        assert!(commit(&["crates/raul/src/lib.rs", "engine/Cargo.lock"]).is_err());
        assert_eq!(
            commit(&["crates/raul/Cargo.toml", "engine/Cargo.lock"]),
            Ok(())
        );
    }

    #[test]
    fn a_push_needs_a_live_claim_and_only_the_owner_overrides_a_missing_network() {
        let claim = claim();
        let on = Some("feat/7-thing");
        assert!(pre_push(Some(&claim), on, &Lookup::Live, false).is_ok());
        assert!(pre_push(None, Some("main"), &Lookup::Live, false).is_ok());
        assert!(pre_push(Some(&claim), Some("main"), &Lookup::Live, false).is_err());
        let released = Lookup::NotLive("the claim was released".to_owned());
        let error = pre_push(Some(&claim), on, &released, true).unwrap_err();
        assert!(
            error.contains("not live") && error.contains("released"),
            "{error}"
        );
        let offline = Lookup::Unreachable("no route".to_owned());
        let error = pre_push(Some(&claim), on, &offline, false).unwrap_err();
        assert!(
            error.contains("cannot check") && error.contains(OFFLINE_OVERRIDE),
            "{error}"
        );
        assert!(pre_push(Some(&claim), on, &offline, true).is_ok());
    }

    #[test]
    fn a_profile_with_a_write_list_writes_only_there() {
        let mut fixture = Fixture::new("raul", None);
        fixture.profile.write = vec!["crates/raul/**".to_owned()];
        let session = fixture.session();
        assert!(guard_write(&session, "crates/raul/raul-cli/src/lib.rs").is_ok());
        assert!(guard_write(&session, "xtask/src/main.rs").is_err());
    }

    #[test]
    fn merging_main_is_refused_for_everyone() {
        for command in [
            "git merge main",
            "git fetch && git merge origin/main",
            "FOO=1 git -C sub merge --no-ff main",
        ] {
            assert!(guard_git(command, None, Some("x")).is_err(), "{command}");
        }
        for command in [
            "git merge feature",
            "git rebase main",
            "echo git merge main",
            "git log main",
        ] {
            assert!(guard_git(command, None, Some("x")).is_ok(), "{command}");
        }
    }

    #[test]
    fn a_claim_ties_commits_pushes_and_pull_requests_to_its_branch() {
        let claim = claim();
        for command in [
            "git commit -s -m x",
            "git push origin HEAD",
            "gh pr create --draft",
        ] {
            assert!(
                guard_git(command, Some(&claim), Some("main")).is_err(),
                "{command}"
            );
            assert!(
                guard_git(command, Some(&claim), Some("feat/7-thing")).is_ok(),
                "{command}"
            );
            assert!(guard_git(command, None, Some("main")).is_ok(), "{command}");
        }
        assert!(guard_git("git status", Some(&claim), Some("main")).is_ok());
    }

    #[test]
    fn a_trailer_in_a_commit_command_changes_nothing() {
        let command = "git commit -s -m 'fix: x' -m 'Co-authored-by: Some Agent <a@example.org>'";
        assert!(guard_git(command, None, Some("x")).is_ok());
    }

    #[test]
    fn a_session_with_a_claim_and_unpushed_work_needs_a_note_to_stop() {
        let mut claim = claim();
        assert!(stop_handoff(Some(&claim), 2).is_err());
        assert!(stop_handoff(Some(&claim), 0).is_ok());
        assert!(stop_handoff(None, 2).is_ok());
        claim.handoff_note = Some("tests pass; docs left".to_owned());
        assert!(stop_handoff(Some(&claim), 2).is_ok());
    }
}
