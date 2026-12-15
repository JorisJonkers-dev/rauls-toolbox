// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask agents`: per-tool projections of `.agents/`.
//!
//! `.agents/` is the single source of agent configuration. Each agent tool looks for its
//! settings in its own place, so `sync` writes those places from the source. The projections
//! are gitignored and never edited by hand.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::git;

/// The key, or the comment, that marks a file as written by `sync`.
pub const GENERATED_BY: &str = "cargo xtask agents sync";

/// The agent hook shims that the projections wire up.
const AGENT_HOOKS: [&str; 4] = ["guard-read", "guard-write", "guard-git", "stop-handoff"];
/// Every script that must exist in `.agents/hooks/` and be executable.
const HOOK_SCRIPTS: [&str; 7] = [
    "_xtask",
    "guard-read",
    "guard-write",
    "guard-git",
    "stop-handoff",
    "pre-commit",
    "commit-msg",
];

/// What one kind of session may read, write and connect to.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    /// One line that says what the profile is for.
    #[allow(dead_code, reason = "for readers of the profile; no decision uses it")]
    pub description: String,
    /// Globs the session may read.
    #[allow(
        dead_code,
        reason = "reads are decided by `deny_read` and the cache rule"
    )]
    pub read: Vec<String>,
    /// Globs the session may write, inside the repository.
    pub write: Vec<String>,
    /// Globs the session may never read.
    pub deny_read: Vec<String>,
    /// Globs the session may never write.
    pub deny_write: Vec<String>,
    /// The MCP servers of `.agents/mcp.toml` the session gets.
    pub mcp_servers: Vec<String>,
    /// The lab server's own profile for this session.
    #[serde(rename = "lab_profile")]
    pub lab: String,
    /// MCP servers the session must never have.
    #[serde(default)]
    pub deny_mcp_servers: Vec<String>,
    /// Scan results that open an upstream file to this profile.
    #[serde(default)]
    #[allow(dead_code, reason = "used once the upstream scan stores its results")]
    pub read_requires_scan: Vec<String>,
}

impl Profile {
    /// Loads `.agents/profiles/<name>.toml`.
    pub fn load(root: &Path, name: &str) -> Result<Self> {
        let path = root.join(".agents/profiles").join(format!("{name}.toml"));
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("no profile `{name}`: cannot read {}", path.display()))?;
        toml::from_str(&text).with_context(|| format!("{} is not a valid profile", path.display()))
    }
}

/// The contents of `.agents/mcp.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct McpSource {
    servers: BTreeMap<String, Server>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Server {
    #[allow(
        dead_code,
        reason = "kept in the source for readers; no projection shows it"
    )]
    description: String,
    transport: String,
    url: Option<String>,
    auth_env: Option<String>,
    command: Option<String>,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default = "yes")]
    available: bool,
}

fn yes() -> bool {
    true
}

/// The servers a profile gets: listed by it, available, and in a known transport.
fn servers_for<'a>(
    source: &'a McpSource,
    profile: &'a Profile,
) -> impl Iterator<Item = (&'a str, &'a Server)> {
    source
        .servers
        .iter()
        .filter(|(name, server)| {
            server.available
                && profile.mcp_servers.contains(name)
                && !profile.deny_mcp_servers.contains(name)
        })
        .map(|(name, server)| (name.as_str(), server))
}

/// One server in the `mcpServers` shape that `.mcp.json` and Gemini's settings share.
fn server_json(server: &Server, profile: &Profile) -> Value {
    if server.transport == "stdio" {
        let args: Vec<String> = server
            .args
            .iter()
            .map(|arg| arg.replace("{lab_profile}", &profile.lab))
            .collect();
        json!({ "command": server.command, "args": args })
    } else {
        let mut entry = json!({ "type": server.transport, "url": server.url });
        if let Some(variable) = &server.auth_env {
            entry["headers"] = json!({ "Authorization": format!("Bearer ${{{variable}}}") });
        }
        entry
    }
}

fn mcp_servers_json(source: &McpSource, profile: &Profile) -> Value {
    Value::Object(
        servers_for(source, profile)
            .map(|(name, server)| (name.to_owned(), server_json(server, profile)))
            .collect(),
    )
}

/// The text of `.claude/settings.json`: hook wiring and deny rules.
fn claude_settings(profile: &Profile) -> Value {
    let hook = |name: &str| json!([{ "type": "command", "command": format!("\"$CLAUDE_PROJECT_DIR\"/.agents/hooks/{name}") }]);
    let mut deny: Vec<String> = profile
        .deny_read
        .iter()
        .map(|glob| format!("Read({glob})"))
        .collect();
    deny.extend(
        profile
            .deny_write
            .iter()
            .map(|glob| format!("Edit({glob})")),
    );
    deny.extend(
        profile
            .deny_mcp_servers
            .iter()
            .map(|server| format!("mcp__{server}")),
    );
    json!({
        "_generated_by": GENERATED_BY,
        "hooks": {
            "PreToolUse": [
                { "matcher": "Read", "hooks": hook("guard-read") },
                { "matcher": "Write|Edit|MultiEdit|NotebookEdit", "hooks": hook("guard-write") },
                { "matcher": "Bash", "hooks": hook("guard-git") },
            ],
            "Stop": [{ "hooks": hook("stop-handoff") }],
        },
        "permissions": { "deny": deny },
    })
}

/// The text of `.codex/config.toml`.
fn codex_config(source: &McpSource, profile: &Profile) -> String {
    let mut text = format!(
        "# Generated by `{GENERATED_BY}`. Do not edit; change .agents/ instead.\n# Instructions: AGENTS.md at the repository root.\n"
    );
    for (name, server) in
        servers_for(source, profile).filter(|(_, server)| server.transport == "stdio")
    {
        let args: Vec<String> = server
            .args
            .iter()
            .map(|arg| format!("{:?}", arg.replace("{lab_profile}", &profile.lab)))
            .collect();
        let _ = write!(
            text,
            "\n[mcp_servers.{name}]\ncommand = {:?}\nargs = [{}]\n",
            server.command.clone().unwrap_or_default(),
            args.join(", ")
        );
    }
    text
}

/// Whether an existing projection file was written by `sync`.
pub fn is_generated(text: &str) -> bool {
    match serde_json::from_str::<Value>(text) {
        Ok(value) => value["_generated_by"] == GENERATED_BY,
        Err(_) => text
            .lines()
            .next()
            .is_some_and(|line| line.contains(GENERATED_BY)),
    }
}

/// Writes a projection file, refusing to replace a file somebody else wrote.
fn write_projection(target: &Path, relative: &str, text: &str) -> Result<()> {
    let path = target.join(relative);
    if let Ok(existing) = std::fs::read_to_string(&path)
        && !is_generated(&existing)
    {
        bail!(
            "{relative} exists and was not written by `{GENERATED_BY}`. Move your settings elsewhere \
             (for Claude Code: .claude/settings.local.json) and run the sync again."
        );
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))
}

/// Copies a folder and everything in it.
pub fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in
        std::fs::read_dir(from).with_context(|| format!("cannot read {}", from.display()))?
    {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

fn load_mcp(source: &Path) -> Result<McpSource> {
    let text = std::fs::read_to_string(source.join(".agents/mcp.toml"))
        .context("cannot read .agents/mcp.toml")?;
    toml::from_str(&text).context(".agents/mcp.toml is not valid")
}

fn pretty(value: &Value) -> Result<String> {
    Ok(format!("{}\n", serde_json::to_string_pretty(value)?))
}

/// Writes every projection of `source/.agents` into `target`. Returns the paths written.
pub fn sync_into(source: &Path, target: &Path, profile_name: &str) -> Result<Vec<&'static str>> {
    let profile = Profile::load(source, profile_name)?;
    let mcp = load_mcp(source)?;
    let servers = mcp_servers_json(&mcp, &profile);
    // Files first: a refusal must come before anything is written.
    write_projection(
        target,
        ".claude/settings.json",
        &pretty(&claude_settings(&profile))?,
    )?;
    write_projection(
        target,
        ".mcp.json",
        &pretty(&json!({ "_generated_by": GENERATED_BY, "mcpServers": servers }))?,
    )?;
    write_projection(target, ".codex/config.toml", &codex_config(&mcp, &profile))?;
    write_projection(
        target,
        ".gemini/settings.json",
        &pretty(
            &json!({ "_generated_by": GENERATED_BY, "contextFileName": "AGENTS.md", "mcpServers": servers }),
        )?,
    )?;
    // The copies are replaced whole, so a skill or subagent removed from the source goes too.
    for copy in [".claude/skills", ".claude/agents"] {
        let _ = std::fs::remove_dir_all(target.join(copy));
    }
    copy_dir(
        &source.join(".agents/skills"),
        &target.join(".claude/skills"),
    )?;
    copy_dir(
        &source.join(".agents/agents"),
        &target.join(".claude/agents"),
    )?;
    Ok(vec![
        ".claude/settings.json",
        ".claude/skills/",
        ".claude/agents/",
        ".mcp.json",
        ".codex/config.toml",
        ".gemini/settings.json",
    ])
}

/// The projections that are committed, so that a fresh clone works in every agent tool.
const PROJECTIONS: [&str; 6] = [
    ".claude/settings.json",
    ".claude/skills",
    ".claude/agents",
    ".mcp.json",
    ".codex/config.toml",
    ".gemini/settings.json",
];

/// The profile whose projections are committed.
pub const COMMITTED_PROFILE: &str = "build";

/// Every file at or below `path`, relative to `root`, with its bytes.
fn files_below(root: &Path, path: &Path, into: &mut BTreeMap<String, Vec<u8>>) -> Result<()> {
    let Ok(meta) = std::fs::metadata(path) else {
        return Ok(());
    };
    if meta.is_dir() {
        for entry in std::fs::read_dir(path)? {
            files_below(root, &entry?.path(), into)?;
        }
    } else {
        let relative = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        into.insert(relative, std::fs::read(path)?);
    }
    Ok(())
}

fn projection_files(root: &Path) -> Result<BTreeMap<String, Vec<u8>>> {
    let mut files = BTreeMap::new();
    for projection in PROJECTIONS {
        files_below(root, &root.join(projection), &mut files)?;
    }
    Ok(files)
}

/// How the projections in `target` differ from what `source/.agents` projects for the committed
/// profile, written into the empty folder `scratch`. Empty when they are up to date.
pub fn stale_projections(source: &Path, target: &Path, scratch: &Path) -> Result<Vec<String>> {
    sync_into(source, scratch, COMMITTED_PROFILE)?;
    let expected = projection_files(scratch)?;
    let found = projection_files(target)?;
    let mut problems = Vec::new();
    for (path, bytes) in &expected {
        match found.get(path) {
            None => problems.push(format!("{path} is missing")),
            Some(other) if other != bytes => problems.push(format!("{path} is out of date")),
            Some(_) => {}
        }
    }
    for path in found.keys() {
        if !expected.contains_key(path) {
            problems.push(format!("{path} has no source under .agents/; remove it"));
        }
    }
    Ok(problems)
}

/// The `name` and `description` of a Markdown file's front matter.
fn front_matter(text: &str) -> Option<(Option<&str>, Option<&str>)> {
    let body = text.strip_prefix("---\n")?;
    let block = &body[..body.find("\n---")?];
    let field = |key: &str| {
        block
            .lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix(':').map(str::trim))
            .filter(|value| !value.is_empty())
    };
    Some((field("name"), field("description")))
}

/// Checks one skill or subagent file against the name its path gives it.
fn check_front_matter(label: &str, expected_name: &str, text: &str) -> Vec<String> {
    let Some((name, description)) = front_matter(text) else {
        return vec![format!("{label}: no front matter")];
    };
    let mut problems = Vec::new();
    if name != Some(expected_name) {
        problems.push(format!(
            "{label}: front matter `name` must be `{expected_name}`"
        ));
    }
    if description.is_none() {
        problems.push(format!("{label}: front matter has no `description`"));
    }
    problems
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::metadata(path)
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

fn names_in(dir: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))? {
        names.push(entry?.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}

/// Checks that the source under `.agents/` can be projected. Returns what is wrong.
pub fn check_source(source: &Path) -> Result<Vec<String>> {
    let agents = source.join(".agents");
    let mut problems = Vec::new();
    for skill in names_in(&agents.join("skills"))? {
        let label = format!(".agents/skills/{skill}/SKILL.md");
        match std::fs::read_to_string(source.join(&label)) {
            Ok(text) => problems.extend(check_front_matter(&label, &skill, &text)),
            Err(_) => problems.push(format!("{label}: missing")),
        }
    }
    for file in names_in(&agents.join("agents"))? {
        let label = format!(".agents/agents/{file}");
        let text = std::fs::read_to_string(source.join(&label))?;
        problems.extend(check_front_matter(
            &label,
            file.trim_end_matches(".md"),
            &text,
        ));
    }
    let mcp = match load_mcp(source) {
        Ok(mcp) => Some(mcp),
        Err(error) => {
            problems.push(format!("{error:#}"));
            None
        }
    };
    for file in names_in(&agents.join("profiles"))? {
        let Some(name) = file.strip_suffix(".toml") else {
            continue;
        };
        match Profile::load(source, name) {
            Ok(profile) => {
                for server in &profile.mcp_servers {
                    if mcp
                        .as_ref()
                        .is_some_and(|mcp| !mcp.servers.contains_key(server))
                    {
                        problems.push(format!(".agents/profiles/{file}: MCP server `{server}` is not in .agents/mcp.toml"));
                    }
                }
            }
            Err(error) => problems.push(format!("{error:#}")),
        }
    }
    for script in HOOK_SCRIPTS {
        if !is_executable(&agents.join("hooks").join(script)) {
            problems.push(format!(".agents/hooks/{script}: missing or not executable"));
        }
    }
    debug_assert!(AGENT_HOOKS.iter().all(|hook| HOOK_SCRIPTS.contains(hook)));
    Ok(problems)
}

/// Arguments of `cargo xtask agents`.
#[derive(Debug, Args)]
pub struct AgentsArgs {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Write the projections of `.agents/` for each agent tool.
    Sync {
        /// Do not write; check the source under `.agents/` and that the committed projections
        /// equal what it projects.
        #[arg(long)]
        check: bool,
        /// The profile to project. Default: `RAUL_PROFILE`, or `build`.
        #[arg(long)]
        profile: Option<String>,
    },
}

/// Runs `cargo xtask agents`.
pub fn run(args: &AgentsArgs) -> Result<()> {
    let Command::Sync { check, profile } = &args.command;
    let root = git::root()?;
    let problems = check_source(&root)?;
    if !problems.is_empty() {
        for problem in &problems {
            eprintln!("refused: {problem}");
        }
        bail!("{} problem(s) in .agents/", problems.len());
    }
    if *check {
        let scratch =
            std::env::temp_dir().join(format!("xtask-agents-check-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&scratch);
        std::fs::create_dir_all(&scratch)?;
        let stale = stale_projections(&root, &root, &scratch);
        let _ = std::fs::remove_dir_all(&scratch);
        let stale = stale?;
        if !stale.is_empty() {
            for problem in &stale {
                eprintln!("stale: {problem}");
            }
            bail!(
                "{} projection file(s) differ from .agents/. Run `cargo xtask agents sync --profile {COMMITTED_PROFILE}` and commit the result.",
                stale.len()
            );
        }
        return Ok(());
    }
    let name = profile.clone().unwrap_or_else(crate::hook::profile_name);
    for path in sync_into(&root, &root, &name)? {
        println!("wrote {path}");
    }
    Ok(())
}

/// Temporary folders for tests, removed when dropped.
#[cfg(test)]
pub mod testdir {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU32, Ordering};

    static NEXT: AtomicU32 = AtomicU32::new(0);

    /// A fresh, empty folder under the system's temporary folder.
    #[derive(Debug)]
    pub struct TestDir(PathBuf);

    impl TestDir {
        /// Creates the folder. `label` only makes its name readable.
        pub fn new(label: &str) -> Self {
            let name = format!(
                "xtask-{label}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            );
            let path = std::env::temp_dir().join(name);
            std::fs::create_dir_all(&path).unwrap();
            Self(path.canonicalize().unwrap())
        }

        /// The folder.
        pub fn path(&self) -> &Path {
            &self.0
        }

        /// Writes a file below the folder, creating its parents.
        pub fn write(&self, relative: &str, text: &str) {
            let path = self.0.join(relative);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
    }

    impl Drop for TestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testdir::TestDir;
    use super::*;

    const PROFILE: &str = r#"
        description = "test"
        read = ["**"]
        write = ["**"]
        deny_read = ["~/cache/**"]
        deny_write = ["engine/**"]
        mcp_servers = ["github", "lab", "later"]
        lab_profile = "build"
        deny_mcp_servers = ["decompiler"]
    "#;

    const MCP: &str = r#"
        [servers.github]
        description = "d"
        transport = "http"
        url = "https://example.org/mcp/"
        auth_env = "SOME_TOKEN"
        [servers.lab]
        description = "d"
        transport = "stdio"
        command = "lab-mcp"
        args = ["--profile", "{lab_profile}"]
        [servers.later]
        description = "d"
        transport = "stdio"
        command = "later"
        available = false
    "#;

    fn source() -> TestDir {
        let dir = TestDir::new("agents");
        dir.write(".agents/profiles/build.toml", PROFILE);
        dir.write(".agents/mcp.toml", MCP);
        dir.write(
            ".agents/skills/claim/SKILL.md",
            "---\nname: claim\ndescription: Claim a Task.\n---\n# Claim\n",
        );
        dir.write(
            ".agents/agents/helper.md",
            "---\nname: helper\ndescription: Helps.\n---\n",
        );
        for script in HOOK_SCRIPTS {
            dir.write(&format!(".agents/hooks/{script}"), "#!/bin/sh\n");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt as _;
                let path = dir.path().join(".agents/hooks").join(script);
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
        }
        dir
    }

    fn read_json(dir: &TestDir, relative: &str) -> Value {
        serde_json::from_str(&std::fs::read_to_string(dir.path().join(relative)).unwrap()).unwrap()
    }

    #[test]
    fn sync_writes_every_projection_from_the_source() {
        let dir = source();
        sync_into(dir.path(), dir.path(), "build").unwrap();
        let settings = read_json(&dir, ".claude/settings.json");
        assert_eq!(settings["_generated_by"], GENERATED_BY);
        let deny = settings["permissions"]["deny"].as_array().unwrap();
        assert!(deny.contains(&json!("Read(~/cache/**)")));
        assert!(deny.contains(&json!("Edit(engine/**)")));
        assert!(deny.contains(&json!("mcp__decompiler")));
        let wired = settings["hooks"].to_string();
        for hook in AGENT_HOOKS {
            assert!(wired.contains(&format!(".agents/hooks/{hook}")), "{hook}");
        }
        assert!(dir.path().join(".claude/skills/claim/SKILL.md").is_file());
        assert!(dir.path().join(".claude/agents/helper.md").is_file());
        assert!(
            std::fs::read_to_string(dir.path().join(".codex/config.toml"))
                .unwrap()
                .contains("[mcp_servers.lab]")
        );
        assert_eq!(
            read_json(&dir, ".gemini/settings.json")["contextFileName"],
            "AGENTS.md"
        );
    }

    #[test]
    fn unavailable_servers_are_skipped_and_no_secret_value_is_written() {
        let dir = source();
        sync_into(dir.path(), dir.path(), "build").unwrap();
        let servers = &read_json(&dir, ".mcp.json")["mcpServers"];
        assert_eq!(servers["lab"]["args"], json!(["--profile", "build"]));
        assert_eq!(
            servers["github"]["headers"]["Authorization"],
            "Bearer ${SOME_TOKEN}"
        );
        assert!(servers.get("later").is_none());
    }

    #[test]
    fn sync_runs_twice_but_never_replaces_a_file_somebody_else_wrote() {
        let dir = source();
        sync_into(dir.path(), dir.path(), "build").unwrap();
        sync_into(dir.path(), dir.path(), "build").unwrap();
        dir.write(".claude/settings.json", "{\"model\": \"mine\"}\n");
        assert!(sync_into(dir.path(), dir.path(), "build").is_err());
        assert_eq!(
            std::fs::read_to_string(dir.path().join(".claude/settings.json")).unwrap(),
            "{\"model\": \"mine\"}\n"
        );
    }

    #[test]
    fn a_good_source_passes_the_check() {
        assert_eq!(check_source(source().path()).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn the_check_finds_bad_front_matter_profiles_and_hooks() {
        let dir = source();
        dir.write(".agents/skills/claim/SKILL.md", "---\nname: other\n---\n");
        dir.write(".agents/skills/bare/SKILL.md", "# no front matter\n");
        dir.write(
            ".agents/profiles/odd.toml",
            &format!("{PROFILE}\nsurprise = true\n"),
        );
        dir.write(
            ".agents/profiles/lost.toml",
            &PROFILE.replace("\"later\"", "\"nowhere\""),
        );
        std::fs::remove_file(dir.path().join(".agents/hooks/guard-git")).unwrap();
        let problems = check_source(dir.path()).unwrap().join("\n");
        for expected in [
            "must be `claim`",
            "no `description`",
            "bare/SKILL.md: no front matter",
            "odd.toml",
            "`nowhere`",
            "guard-git",
        ] {
            assert!(
                problems.contains(expected),
                "{expected} not in:\n{problems}"
            );
        }
    }

    #[test]
    fn fresh_projections_are_not_stale() {
        let dir = source();
        sync_into(dir.path(), dir.path(), COMMITTED_PROFILE).unwrap();
        let scratch = TestDir::new("agents-scratch");
        assert_eq!(
            stale_projections(dir.path(), dir.path(), scratch.path()).unwrap(),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_changed_a_missing_and_a_leftover_projection_are_each_named() {
        let dir = source();
        sync_into(dir.path(), dir.path(), COMMITTED_PROFILE).unwrap();
        dir.write(
            ".codex/config.toml",
            "# Generated by `cargo xtask agents sync`.\nchanged\n",
        );
        std::fs::remove_file(dir.path().join(".mcp.json")).unwrap();
        dir.write(".claude/skills/gone/SKILL.md", "left over\n");
        let scratch = TestDir::new("agents-scratch");
        let problems = stale_projections(dir.path(), dir.path(), scratch.path())
            .unwrap()
            .join("\n");
        assert!(
            problems.contains(".codex/config.toml is out of date"),
            "{problems}"
        );
        assert!(problems.contains(".mcp.json is missing"), "{problems}");
        assert!(
            problems.contains(".claude/skills/gone/SKILL.md has no source"),
            "{problems}"
        );
    }

    #[test]
    fn generated_files_are_told_apart_from_others() {
        assert!(is_generated(&format!(
            "{{\"_generated_by\": \"{GENERATED_BY}\"}}"
        )));
        assert!(is_generated(&format!(
            "# Generated by `{GENERATED_BY}`.\n[x]\n"
        )));
        assert!(!is_generated("{\"hooks\": {}}"));
        assert!(!is_generated("model = \"x\"\n"));
    }
}
