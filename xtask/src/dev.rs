// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask dev`: one-step setup of a fresh clone: git hooks, tools, projections.

use std::path::{Path, PathBuf};
use std::process::Command as Process;

use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand};

use crate::agent::has_tool;
use crate::{agents, git};

/// The git hooks this repository installs. Each calls the script of the same name in
/// `.agents/hooks/`.
const GIT_HOOKS: [&str; 3] = ["pre-commit", "commit-msg", "pre-push"];
/// The comment that marks a hook file as ours.
const MARKER: &str = "installed by `cargo xtask dev setup`";

/// Arguments of `cargo xtask dev`.
#[derive(Debug, Args)]
pub struct DevArgs {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Install the git hooks, the pinned tools and the agent projections.
    Setup {
        /// Change nothing; report what is and is not set up.
        #[arg(long)]
        check: bool,
    },
}

/// The text of an installed git hook.
///
/// It first runs a hook the developer already had (kept as `<name>.local`), then the
/// repository's own. A checkout without the repository's script passes.
fn hook_script(name: &str) -> String {
    format!(
        "#!/bin/sh\n\
         # rauls-toolbox git hook, {MARKER}. Do not edit.\n\
         set -eu\n\
         here=$(dirname \"$0\")\n\
         if [ -x \"$here/{name}.local\" ]; then\n\
         \x20 \"$here/{name}.local\" \"$@\"\n\
         fi\n\
         root=$(git rev-parse --show-toplevel)\n\
         if [ -x \"$root/.agents/hooks/{name}\" ]; then\n\
         \x20 exec \"$root/.agents/hooks/{name}\" \"$@\"\n\
         fi\n"
    )
}

/// The state of one hook in the hooks folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HookState {
    /// Our hook is installed and current.
    Current,
    /// Our hook is installed but its text is old.
    Outdated,
    /// No hook of this name exists.
    Missing,
    /// Somebody else's hook is there; it will be kept and run first.
    Foreign,
    /// Somebody else's hook is there and so is a kept one; setup cannot choose between them.
    Conflict,
}

fn hook_state(hooks: &Path, name: &str) -> HookState {
    match std::fs::read_to_string(hooks.join(name)) {
        Err(_) => HookState::Missing,
        Ok(text) if text == hook_script(name) => HookState::Current,
        Ok(text) if text.contains(MARKER) => HookState::Outdated,
        Ok(_) if hooks.join(format!("{name}.local")).exists() => HookState::Conflict,
        Ok(_) => HookState::Foreign,
    }
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    Ok(std::fs::set_permissions(
        path,
        std::fs::Permissions::from_mode(0o755),
    )?)
}

/// Installs the git hooks into `hooks`. A hook somebody else wrote is kept as `<name>.local`
/// and runs first. Returns one line per hook saying what happened.
fn install_hooks(hooks: &Path) -> Result<Vec<String>> {
    std::fs::create_dir_all(hooks)?;
    let mut report = Vec::new();
    for name in GIT_HOOKS {
        let path = hooks.join(name);
        let state = hook_state(hooks, name);
        match state {
            HookState::Current => {
                report.push(format!("{name}: already installed"));
                continue;
            }
            HookState::Conflict => bail!(
                "{} and {name}.local both exist and neither is ours. Merge them into {name}.local, \
                 remove {name}, and run the setup again.",
                path.display()
            ),
            HookState::Foreign => {
                std::fs::rename(&path, hooks.join(format!("{name}.local")))?;
                report.push(format!(
                    "{name}: installed; your own hook was kept as {name}.local and runs first"
                ));
            }
            HookState::Missing | HookState::Outdated => report.push(format!("{name}: installed")),
        }
        std::fs::write(&path, hook_script(name))?;
        // Only Unix has an executable bit; git for Windows runs a hook without one.
        #[cfg(unix)]
        make_executable(&path)?;
    }
    Ok(report)
}

/// The hooks folder of this repository, shared by all its worktrees.
///
/// `git rev-parse --git-path hooks` is not used: with a global `core.hooksPath` it names that
/// global folder, which is not ours to write to. A global hooks folder must itself call the
/// repository's hooks; the setup says so when one is configured.
fn hooks_dir(root: &Path) -> Result<PathBuf> {
    let output = Process::new("git")
        .current_dir(root)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .output()
        .context("cannot run git")?;
    if !output.status.success() {
        bail!("cannot find the git folder");
    }
    Ok(PathBuf::from(String::from_utf8_lossy(&output.stdout).trim()).join("hooks"))
}

/// The configured `core.hooksPath`, if any.
fn hooks_path_setting(root: &Path) -> Option<String> {
    let output = Process::new("git")
        .current_dir(root)
        .args(["config", "--get", "core.hooksPath"])
        .output()
        .ok()?;
    let value = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (output.status.success() && !value.is_empty()).then_some(value)
}

fn report(root: &Path) -> Result<()> {
    println!(
        "mise: {}",
        if has_tool("mise", &["--version"]) {
            "present"
        } else {
            "absent"
        }
    );
    let hooks = hooks_dir(root)?;
    for name in GIT_HOOKS {
        println!("git hook {name}: {:?}", hook_state(&hooks, name));
    }
    if let Some(path) = hooks_path_setting(root) {
        println!(
            "core.hooksPath is set to {path}: the hooks there must call {}",
            hooks.display()
        );
    }
    for projection in [
        ".claude/settings.json",
        ".mcp.json",
        ".codex/config.toml",
        ".gemini/settings.json",
    ] {
        let state = match std::fs::read_to_string(root.join(projection)) {
            Ok(text) if agents::is_generated(&text) => "generated",
            Ok(_) => "present, not generated by the sync",
            Err(_) => "missing",
        };
        println!("{projection}: {state}");
    }
    let problems = agents::check_source(root)?;
    println!(
        ".agents source: {}",
        if problems.is_empty() {
            "ok".to_owned()
        } else {
            format!("{} problem(s)", problems.len())
        }
    );
    Ok(())
}

/// One step of the setup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Hooks,
    Tools,
    Projections,
}

impl Step {
    /// What the step sets up, as a failure names it.
    fn name(self) -> &'static str {
        match self {
            Self::Hooks => "git hooks",
            Self::Tools => "pinned tools",
            Self::Projections => "agent projections",
        }
    }
}

/// The steps in their order. The git hooks need no tool of mise and come first, so that a tool
/// that cannot be fetched does not leave a clone without them.
const STEPS: [Step; 3] = [Step::Hooks, Step::Tools, Step::Projections];

/// Runs every step, also after one has failed, and then fails with the names of those that did.
fn run_steps(mut run: impl FnMut(Step) -> Result<()>) -> Result<()> {
    let mut failed = Vec::new();
    for step in STEPS {
        if let Err(error) = run(step) {
            failed.push(format!("{}: {error:#}", step.name()));
        }
    }
    if !failed.is_empty() {
        bail!("the setup is not complete\n{}", failed.join("\n"));
    }
    Ok(())
}

fn setup_hooks(root: &Path) -> Result<()> {
    let hooks = hooks_dir(root)?;
    for line in install_hooks(&hooks)? {
        println!("git hook {line}");
    }
    if let Some(path) = hooks_path_setting(root) {
        println!(
            "note: core.hooksPath is set to {path}. It was left alone; the hooks there must call {}.",
            hooks.display()
        );
    }
    Ok(())
}

fn setup_tools(root: &Path) -> Result<()> {
    if !has_tool("mise", &["--version"]) {
        println!(
            "mise is not installed: skipping the pinned tools. See mise.toml for what is needed."
        );
        return Ok(());
    }
    for args in [&["trust"][..], &["install"]] {
        let status = Process::new("mise")
            .current_dir(root)
            .args(args)
            .status()
            .context("cannot run mise")?;
        if !status.success() {
            bail!("`mise {}` failed", args.join(" "));
        }
    }
    Ok(())
}

fn setup_projections(root: &Path) -> Result<()> {
    let profile = crate::hook::profile_name();
    for path in agents::sync_into(root, root, &profile)? {
        println!("wrote {path}");
    }
    Ok(())
}

fn setup(root: &Path) -> Result<()> {
    run_steps(|step| match step {
        Step::Hooks => setup_hooks(root),
        Step::Tools => setup_tools(root),
        Step::Projections => setup_projections(root),
    })
}

/// Runs `cargo xtask dev`.
pub fn run(args: &DevArgs) -> Result<()> {
    let Command::Setup { check } = args.command;
    let root = git::root()?;
    if check { report(&root) } else { setup(&root) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::testdir::TestDir;

    fn read(dir: &TestDir, name: &str) -> String {
        std::fs::read_to_string(dir.path().join(name)).unwrap()
    }

    #[test]
    fn the_hooks_come_first_and_a_failed_step_stops_none_and_is_named() {
        let mut ran = Vec::new();
        let error = run_steps(|step| {
            ran.push(step);
            match step {
                Step::Tools => bail!("`mise install` failed"),
                Step::Hooks | Step::Projections => Ok(()),
            }
        })
        .unwrap_err();
        assert_eq!(ran, [Step::Hooks, Step::Tools, Step::Projections]);
        assert_eq!(
            error.to_string(),
            "the setup is not complete\npinned tools: `mise install` failed"
        );
        assert!(run_steps(|_| Ok(())).is_ok());
    }

    #[test]
    fn hooks_are_installed_into_an_empty_folder_and_a_second_run_changes_nothing() {
        let dir = TestDir::new("hooks");
        install_hooks(dir.path()).unwrap();
        for name in GIT_HOOKS {
            assert_eq!(hook_state(dir.path(), name), HookState::Current);
            assert!(read(&dir, name).contains(&format!(".agents/hooks/{name}")));
        }
        let second = install_hooks(dir.path()).unwrap();
        assert!(
            second
                .iter()
                .all(|line| line.ends_with("already installed")),
            "{second:?}"
        );
    }

    #[test]
    fn a_hook_somebody_else_wrote_is_kept_and_runs_first() {
        let dir = TestDir::new("hooks-foreign");
        dir.write("pre-commit", "#!/bin/sh\necho mine\n");
        install_hooks(dir.path()).unwrap();
        assert_eq!(read(&dir, "pre-commit.local"), "#!/bin/sh\necho mine\n");
        let ours = read(&dir, "pre-commit");
        assert!(
            ours.find("pre-commit.local").unwrap() < ours.find(".agents/hooks/pre-commit").unwrap()
        );
    }

    #[test]
    fn an_old_hook_of_ours_is_replaced_and_two_foreign_hooks_are_a_conflict() {
        let dir = TestDir::new("hooks-old");
        dir.write("commit-msg", &format!("#!/bin/sh\n# old text, {MARKER}\n"));
        assert_eq!(hook_state(dir.path(), "commit-msg"), HookState::Outdated);
        install_hooks(dir.path()).unwrap();
        assert_eq!(hook_state(dir.path(), "commit-msg"), HookState::Current);
        assert!(!dir.path().join("commit-msg.local").exists());

        let clash = TestDir::new("hooks-clash");
        clash.write("pre-commit", "#!/bin/sh\necho theirs\n");
        clash.write("pre-commit.local", "#!/bin/sh\necho kept\n");
        assert!(install_hooks(clash.path()).is_err());
        assert_eq!(read(&clash, "pre-commit"), "#!/bin/sh\necho theirs\n");
    }

    #[cfg(unix)]
    #[test]
    fn an_installed_hook_is_executable() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = TestDir::new("hooks-mode");
        install_hooks(dir.path()).unwrap();
        let mode = std::fs::metadata(dir.path().join("pre-commit"))
            .unwrap()
            .permissions()
            .mode();
        assert_ne!(mode & 0o111, 0);
    }
}
