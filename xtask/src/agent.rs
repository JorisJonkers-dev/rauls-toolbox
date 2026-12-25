// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask agent`: worktrees for agents (docs/PLAN.md, section 12.4).
//!
//! Each agent works in its own worktree, with its own build output and its own claim, so parallel
//! sessions cannot disturb one another. A worktree lives outside the repository, next to the
//! clone: `<parent>/worktrees/<clone>/<name>` for a clone at `<parent>/<clone>`. `list` and `rm`
//! go by what git knows, so they also find a worktree that is somewhere else.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command as Process;

use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand};

use crate::agents;
use crate::hook::{CLAIM_FILE, Claim, NO_TASK_MARKER};

/// The folder next to a clone that holds the worktrees of every clone beside it.
const WORKTREES: &str = "worktrees";
/// The list of untracked files that every worktree gets a copy of.
const INCLUDE_FILE: &str = ".worktreeinclude";

/// Arguments of `cargo xtask agent`.
#[derive(Debug, Args)]
pub struct AgentArgs {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Create a worktree with its branch, projections and, for a claimed Task, its claim file.
    New(NewArgs),
    /// List the worktrees of this clone, wherever they are: name, branch and folder.
    List,
    /// Remove a worktree. Its branch stays.
    Rm {
        /// The worktree's name, or its folder when two worktrees have the same name.
        name: String,
        /// Remove it even when it holds changes that are not committed.
        #[arg(long)]
        force: bool,
    },
    /// Report which tools are present. Never fails.
    Doctor,
    /// Leave a state note in this worktree's claim, for whoever continues the work.
    Handoff {
        /// What is done, what is left and what to watch out for.
        note: String,
    },
}

#[derive(Debug, Args)]
struct NewArgs {
    /// The worktree's name: lower-case letters, digits and hyphens.
    name: String,
    /// The revision the branch starts from.
    #[arg(long, default_value = "HEAD")]
    base: String,
    /// The branch to create. Default: `task/<issue>-<name>` with a claim, else `agent/<name>`.
    #[arg(long)]
    branch: Option<String>,
    /// The number of the claimed Task issue. Needs `--paths`.
    #[arg(long, requires = "paths", conflicts_with = "no_task")]
    issue: Option<u64>,
    /// Mark the worktree for a fix of at most 25 lines in one area with no new file, which
    /// needs no Task. Without `--issue` or this flag, the hooks refuse every edit.
    #[arg(long)]
    no_task: bool,
    /// A glob the Task allows changes in. Repeat for more.
    #[arg(long, value_name = "GLOB", requires = "issue")]
    paths: Vec<String>,
    /// The profile to project into the worktree.
    #[arg(long, default_value = "build")]
    profile: String,
    /// How many agents are expected to build at once; used only without a shared build cache.
    #[arg(long, default_value_t = 4)]
    agents: usize,
    /// Build once after creating the worktree, to fill it from the shared cache.
    #[arg(long)]
    seed: bool,
    #[command(flatten)]
    place: PlaceArgs,
}

/// Where a new worktree goes.
#[derive(Debug, Clone, Default, Args)]
pub struct PlaceArgs {
    /// The folder to make the worktree in, outside the repository: it becomes `<FOLDER>/<name>`.
    /// Default: `worktrees/<clone>` next to the clone.
    #[arg(long, value_name = "FOLDER")]
    worktrees: Option<PathBuf>,
}

/// Whether a worktree name is safe as a folder name and a branch part.
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && !name.ends_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// The branch a new worktree gets when none is named.
fn default_branch(name: &str, issue: Option<u64>) -> String {
    match issue {
        Some(issue) => format!("task/{issue}-{name}"),
        None => format!("agent/{name}"),
    }
}

/// The text of `.env.agent`.
///
/// Without a shared cache that also schedules builds, each agent gets a share of the cores.
fn env_agent(scheduled: bool, cores: usize, agents: usize) -> String {
    let mut text = String::from("CARGO_TERM_PROGRESS_WHEN=never\n");
    if !scheduled {
        let share = (cores / agents.max(1)).max(1);
        let _ = write!(
            text,
            "CARGO_BUILD_JOBS={share}\nNEXTEST_TEST_THREADS={share}\n"
        );
    }
    text
}

/// The entries of a `.worktreeinclude` file: one relative path per line, `#` starts a comment.
///
/// An entry that could leave the repository is an error: a rooted path (`/etc/hosts`, which is not
/// absolute on Windows), a path with a drive or a server prefix (`C:x`, `\\server\share`), or one that
/// climbs with `..`.
fn include_entries(text: &str) -> Result<Vec<&str>> {
    let mut entries = Vec::new();
    for line in text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let path = Path::new(line);
        if path.has_root()
            || path.components().any(|part| {
                matches!(
                    part,
                    std::path::Component::Prefix(_) | std::path::Component::ParentDir
                )
            })
        {
            bail!("{INCLUDE_FILE}: `{line}` must be a path inside the repository");
        }
        entries.push(line);
    }
    Ok(entries)
}

/// Copies the `.worktreeinclude` entries that exist from `root` into `worktree`.
fn copy_included(root: &Path, worktree: &Path) -> Result<Vec<String>> {
    let Ok(text) = std::fs::read_to_string(root.join(INCLUDE_FILE)) else {
        return Ok(Vec::new());
    };
    let mut copied = Vec::new();
    for entry in include_entries(&text)? {
        let (from, to) = (root.join(entry), worktree.join(entry));
        if from.is_dir() {
            agents::copy_dir(&from, &to)?;
        } else if from.is_file() {
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(&from, &to)?;
        } else {
            continue;
        }
        copied.push(entry.to_owned());
    }
    Ok(copied)
}

/// One worktree of this clone, as git lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Worktree {
    /// The name of its folder.
    name: String,
    branch: String,
    path: PathBuf,
}

/// The worktrees in `git worktree list --porcelain` output. The first entry is the main checkout
/// and is left out.
fn parse_worktrees(porcelain: &str) -> Vec<Worktree> {
    porcelain
        .replace("\r\n", "\n")
        .split("\n\n")
        .skip(1)
        .filter_map(|block| {
            let path = PathBuf::from(
                block
                    .lines()
                    .find_map(|line| line.strip_prefix("worktree "))?,
            );
            let branch = block
                .lines()
                .find_map(|line| line.strip_prefix("branch refs/heads/"))
                .unwrap_or("(detached)")
                .to_owned();
            let name = path.file_name()?.to_string_lossy().into_owned();
            Some(Worktree { name, branch, path })
        })
        .collect()
}

/// The one worktree that `wanted` names, by its folder name or by its path.
fn find_worktree<'a>(worktrees: &'a [Worktree], wanted: &str) -> Result<&'a Worktree> {
    let found: Vec<&Worktree> = worktrees
        .iter()
        .filter(|tree| tree.name == wanted || tree.path == Path::new(wanted))
        .collect();
    match found[..] {
        [one] => Ok(one),
        [] => bail!("no worktree is called `{wanted}`; `cargo xtask agent list` shows them"),
        _ => {
            let places: Vec<String> = found
                .iter()
                .map(|tree| tree.path.display().to_string())
                .collect();
            bail!(
                "{} worktrees are called `{wanted}`; give the folder of one of them: {}",
                found.len(),
                places.join(", ")
            )
        }
    }
}

/// The folder for the worktrees of the clone at `main`, next to that clone.
fn default_home(main: &Path) -> Result<PathBuf> {
    match (main.parent(), main.file_name()) {
        (Some(parent), Some(clone)) => Ok(parent.join(WORKTREES).join(clone)),
        _ => bail!("{} has no folder next to it for worktrees", main.display()),
    }
}

/// A path with its links resolved, also when its last parts do not exist yet.
#[must_use]
pub fn real_path(path: &Path) -> PathBuf {
    let mut missing = Vec::new();
    let mut existing = path;
    loop {
        if let Ok(real) = existing.canonicalize() {
            return missing
                .iter()
                .rev()
                .fold(real, |whole, part| whole.join(part));
        }
        let (Some(parent), Some(name)) = (existing.parent(), existing.file_name()) else {
            return path.to_path_buf();
        };
        missing.push(name);
        existing = parent;
    }
}

fn run_in(dir: &Path, program: &str, args: &[&str]) -> Result<String> {
    let output = Process::new(program)
        .current_dir(dir)
        .args(args)
        .output()
        .with_context(|| format!("cannot run {program}"))?;
    if !output.status.success() {
        bail!(
            "{program} {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// Whether a program answers `--version`.
pub fn has_tool(program: &str, args: &[&str]) -> bool {
    Process::new(program)
        .args(args)
        .output()
        .is_ok_and(|output| output.status.success())
}

/// The main checkout: the folder that holds the shared `.git`, whichever worktree we are in.
pub fn main_root() -> Result<PathBuf> {
    let here = std::env::current_dir().context("no current directory")?;
    let common = run_in(
        &here,
        "git",
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    Path::new(&common)
        .parent()
        .map(Path::to_path_buf)
        .context("the git folder has no parent")
}

/// Creates the files of a new worktree, after git has created the worktree itself.
fn furnish(
    root: &Path,
    worktree: &Path,
    args: &NewArgs,
    branch: &str,
    scheduled: bool,
) -> Result<()> {
    for entry in copy_included(root, worktree)? {
        println!("copied {entry}");
    }
    agents::sync_into(worktree, worktree, &args.profile)?;
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    std::fs::write(
        worktree.join(".env.agent"),
        env_agent(scheduled, cores, args.agents),
    )?;
    if args.no_task {
        let git_dir = PathBuf::from(run_in(
            worktree,
            "git",
            &["rev-parse", "--absolute-git-dir"],
        )?);
        std::fs::write(
            git_dir.join(NO_TASK_MARKER),
            "a fix of at most 25 lines in one area, no new file\n",
        )?;
    }
    if let Some(issue) = args.issue {
        let claim = Claim {
            issue,
            branch: branch.to_owned(),
            paths: args.paths.clone(),
            handoff_note: None,
        };
        std::fs::write(
            worktree.join(CLAIM_FILE),
            format!("{}\n", serde_json::to_string_pretty(&claim)?),
        )?;
    }
    Ok(())
}

/// The worktrees that git knows, without the main checkout.
fn worktrees(root: &Path) -> Result<Vec<Worktree>> {
    Ok(parse_worktrees(&run_in(
        root,
        "git",
        &["worktree", "list", "--porcelain"],
    )?))
}

/// The folder a new worktree called `name` gets. Fails when the name is not usable or taken, or
/// when the place is inside the repository or inside another worktree.
pub fn free_worktree(name: &str, place: &PlaceArgs) -> Result<PathBuf> {
    if !valid_name(name) {
        bail!("`{name}` is not a worktree name: use lower-case letters, digits and hyphens");
    }
    let root = main_root()?;
    let others = worktrees(&root)?;
    if let Some(taken) = others
        .iter()
        .find(|tree| tree.name == name && tree.path.exists())
    {
        bail!(
            "a worktree called `{name}` already exists: {}",
            taken.path.display()
        );
    }
    let home = match &place.worktrees {
        Some(folder) => std::path::absolute(folder).context("cannot read --worktrees")?,
        None => default_home(&root)?,
    };
    let worktree = home.join(name);
    let place = real_path(&worktree);
    if place.starts_with(real_path(&root)) {
        bail!(
            "{} is inside the repository; a worktree lives outside it",
            worktree.display()
        );
    }
    if let Some(around) = others
        .iter()
        .find(|tree| place.starts_with(real_path(&tree.path)))
    {
        bail!(
            "{} is inside the worktree `{}`, and would go when that one is removed",
            worktree.display(),
            around.name
        );
    }
    if worktree.exists() {
        bail!("{} already exists", worktree.display());
    }
    Ok(worktree)
}

/// Creates the worktree of a claimed Task on the branch the claim names.
pub fn create_claimed(
    name: &str,
    base: &str,
    branch: &str,
    issue: u64,
    paths: Vec<String>,
    place: &PlaceArgs,
) -> Result<()> {
    new(&NewArgs {
        name: name.to_owned(),
        base: base.to_owned(),
        branch: Some(branch.to_owned()),
        issue: Some(issue),
        no_task: false,
        paths,
        profile: "build".to_owned(),
        agents: 4,
        seed: false,
        place: place.clone(),
    })
}

fn new(args: &NewArgs) -> Result<()> {
    if args.issue.is_none() && !args.no_task {
        bail!(
            "a worktree needs a claim: use `cargo xtask claim <issue>`, or `--issue` with `--paths` \
             for a Task you claimed, or `--no-task` for a fix of at most 25 lines in one area"
        );
    }
    let worktree = free_worktree(&args.name, &args.place)?;
    let root = main_root()?;
    let branch = args
        .branch
        .clone()
        .unwrap_or_else(|| default_branch(&args.name, args.issue));
    let path = worktree.to_string_lossy();
    run_in(
        &root,
        "git",
        &["worktree", "add", &path, "-b", &branch, &args.base],
    )?;
    let scheduled = has_tool("mbx", &["--version"]);
    furnish(&root, &worktree, args, &branch, scheduled)?;
    let mise = has_tool("mise", &["--version"]);
    if mise {
        run_in(&worktree, "mise", &["trust"])?;
    }
    if args.seed {
        let (program, build): (&str, &[&str]) = if mise {
            ("mise", &["exec", "--", "cargo", "check", "--workspace"])
        } else {
            ("cargo", &["check", "--workspace"])
        };
        run_in(&worktree, program, build)?;
    }
    println!("worktree {} on branch {branch}", worktree.display());
    println!("start an agent in it with one of:");
    println!("  cd {path} && claude");
    println!("  cd {path} && codex");
    println!("  cd {path} && opencode");
    Ok(())
}

fn doctor() {
    for (label, program, args) in [
        ("git", "git", &["--version"][..]),
        ("cargo", "cargo", &["--version"]),
        ("mise", "mise", &["--version"]),
        ("cargo-nextest", "cargo", &["nextest", "--version"]),
        ("mbx (shared build cache)", "mbx", &["--version"]),
    ] {
        let state = if has_tool(program, args) {
            "present"
        } else {
            "absent"
        };
        println!("{label}: {state}");
    }
    if has_tool("mbx", &["--version"]) {
        for args in [&["doctor"][..], &["cache", "stats"]] {
            match Process::new("mbx").args(args).status() {
                Ok(status) if status.success() => {}
                _ => println!("mbx {} reported a problem", args.join(" ")),
            }
        }
    } else {
        println!(
            "without mbx, each worktree builds on its own and `.env.agent` limits the jobs per agent"
        );
    }
}

fn handoff(note: &str) -> Result<()> {
    let root = crate::git::root()?;
    let Some(mut claim) = crate::hook::load_claim(&root)? else {
        bail!("this worktree has no {CLAIM_FILE}, so there is no claim to leave a note on");
    };
    if note.trim().is_empty() {
        bail!("the note is empty");
    }
    claim.handoff_note = Some(note.trim().to_owned());
    std::fs::write(
        root.join(CLAIM_FILE),
        format!("{}\n", serde_json::to_string_pretty(&claim)?),
    )?;
    Ok(())
}

/// Runs `cargo xtask agent`.
pub fn run(args: &AgentArgs) -> Result<()> {
    match &args.command {
        Command::New(args) => new(args),
        Command::List => {
            for tree in worktrees(&main_root()?)? {
                println!("{}\t{}\t{}", tree.name, tree.branch, tree.path.display());
            }
            Ok(())
        }
        Command::Rm { name, force } => {
            let root = main_root()?;
            let all = worktrees(&root)?;
            let path = find_worktree(&all, name)?.path.to_string_lossy();
            let mut git_args = vec!["worktree", "remove"];
            if *force {
                git_args.push("--force");
            }
            git_args.push(&path);
            run_in(&root, "git", &git_args)?;
            Ok(())
        }
        Command::Doctor => {
            doctor();
            Ok(())
        }
        Command::Handoff { note } => handoff(note),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::testdir::TestDir;

    #[test]
    fn names_are_plain_and_branches_follow_the_claim() {
        for name in ["esm-reader", "a1"] {
            assert!(valid_name(name), "{name}");
        }
        for name in ["", "-x", "x-", "Upper", "a/b", "a b", "../x"] {
            assert!(!valid_name(name), "{name}");
        }
        assert_eq!(default_branch("esm-reader", Some(12)), "task/12-esm-reader");
        assert_eq!(default_branch("esm-reader", None), "agent/esm-reader");
    }

    #[test]
    fn job_limits_are_written_only_without_a_scheduling_cache() {
        assert_eq!(env_agent(true, 16, 4), "CARGO_TERM_PROGRESS_WHEN=never\n");
        let text = env_agent(false, 16, 4);
        assert!(text.contains("CARGO_BUILD_JOBS=4\n") && text.contains("NEXTEST_TEST_THREADS=4\n"));
        assert!(env_agent(false, 2, 8).contains("CARGO_BUILD_JOBS=1\n"));
        assert!(env_agent(false, 8, 0).contains("CARGO_BUILD_JOBS=8\n"));
    }

    #[test]
    fn include_entries_stay_inside_the_repository() {
        assert_eq!(
            include_entries("# local settings\n\n.env.local\nnotes/\n").unwrap(),
            [".env.local", "notes/"]
        );
        assert!(include_entries("../outside\n").is_err());
        assert!(include_entries("/etc/hosts\n").is_err());
    }

    #[test]
    fn included_files_that_exist_are_copied_and_missing_ones_are_skipped() {
        let (root, worktree) = (TestDir::new("include-root"), TestDir::new("include-tree"));
        root.write(INCLUDE_FILE, ".env.local\nnotes\nabsent.txt\n");
        root.write(".env.local", "A=1\n");
        root.write("notes/a/b.md", "note\n");
        assert_eq!(
            copy_included(root.path(), worktree.path()).unwrap(),
            [".env.local", "notes"]
        );
        assert_eq!(
            std::fs::read_to_string(worktree.path().join("notes/a/b.md")).unwrap(),
            "note\n"
        );
        assert!(!worktree.path().join("absent.txt").exists());
    }

    const PORCELAIN: &str = "worktree /p/repo\nHEAD abc\nbranch refs/heads/main\n\n\
                             worktree /p/worktrees/repo/esm\nHEAD def\nbranch refs/heads/task/3-esm\n\n\
                             worktree /p/repo/.claude/worktrees/esm\nHEAD def\nbranch refs/heads/old\n\n\
                             worktree /tmp/loose\nHEAD 123\ndetached\n";

    #[test]
    fn every_worktree_but_the_main_checkout_is_listed_wherever_it_is() {
        let tree = |name: &str, branch: &str, path: &str| Worktree {
            name: name.to_owned(),
            branch: branch.to_owned(),
            path: PathBuf::from(path),
        };
        assert_eq!(
            parse_worktrees(PORCELAIN),
            [
                tree("esm", "task/3-esm", "/p/worktrees/repo/esm"),
                tree("esm", "old", "/p/repo/.claude/worktrees/esm"),
                tree("loose", "(detached)", "/tmp/loose"),
            ]
        );
    }

    #[test]
    fn a_worktree_is_found_by_name_and_two_of_one_name_need_the_folder() {
        let all = parse_worktrees(PORCELAIN);
        assert_eq!(
            find_worktree(&all, "loose").unwrap().path,
            Path::new("/tmp/loose")
        );
        let error = find_worktree(&all, "esm").unwrap_err().to_string();
        assert!(
            error.contains("/p/worktrees/repo/esm")
                && error.contains("/p/repo/.claude/worktrees/esm"),
            "{error}"
        );
        let old = "/p/repo/.claude/worktrees/esm";
        assert_eq!(find_worktree(&all, old).unwrap().branch, "old");
        // The main checkout has no entry, so its name removes nothing.
        assert!(find_worktree(&all, "repo").is_err());
    }

    #[test]
    fn worktrees_go_next_to_the_clone() {
        assert_eq!(
            default_home(Path::new("/home/dev/Projects/owner/repo")).unwrap(),
            Path::new("/home/dev/Projects/owner/worktrees/repo")
        );
        assert!(default_home(Path::new("/")).is_err());
    }
}
