// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask affected`: which crates a change can affect, across both workspaces
//! (docs/PLAN.md, section 11).
//!
//! A changed file marks the crate that holds it; every crate that depends on a marked crate is
//! marked too, across the workspace boundary. Some paths mark everything, and some mark
//! nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::Path;

use anyhow::{Context, Result, bail};
use clap::Args;

use crate::{fuzz, git, meta, roles};

/// Path prefixes whose change can affect every crate.
const EVERYTHING: &[&str] = &[
    ".github/",
    ".cargo/",
    ".config/",
    "rust-toolchain.toml",
    "mise.toml",
    "Cargo.toml",
    "xtask/",
];

/// What a change affects.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Affected {
    /// Every crate of both workspaces is affected.
    pub everything: bool,
    /// The affected crates, by name.
    pub crates: BTreeSet<String>,
    /// A manifest, a lock file or `deny.toml` changed.
    pub deny: bool,
}

/// Works out what a set of changed paths affects.
pub fn affected(workspaces: &[meta::Workspace], changed: &[String]) -> Affected {
    let mut result = Affected::default();
    let members: Vec<&meta::Member> = workspaces
        .iter()
        .flat_map(|workspace| &workspace.members)
        .collect();
    for path in changed {
        let name = path.rsplit('/').next().unwrap_or(path);
        if matches!(name, "Cargo.toml" | "Cargo.lock" | "deny.toml") {
            result.deny = true;
        }
        if EVERYTHING
            .iter()
            .any(|prefix| path == prefix || (prefix.ends_with('/') && path.starts_with(prefix)))
        {
            result.everything = true;
            continue;
        }
        if let Some(workspace) = workspaces.iter().find(|workspace| {
            *path == join(workspace.dir, "Cargo.lock") || *path == join(workspace.dir, "Cargo.toml")
        }) {
            result
                .crates
                .extend(workspace.members.iter().map(|member| member.name.clone()));
            continue;
        }
        // The crate with the longest folder that holds the path owns it.
        let owner = members
            .iter()
            .filter(|member| {
                path.strip_prefix(member.dir.as_str())
                    .is_some_and(|rest| rest.starts_with('/'))
            })
            .max_by_key(|member| member.dir.len());
        if let Some(member) = owner {
            result.crates.insert(member.name.clone());
        }
    }
    let dependents = meta::dependents(workspaces);
    let mut queue: Vec<String> = result.crates.iter().cloned().collect();
    while let Some(name) = queue.pop() {
        for dependent in dependents.get(name.as_str()).into_iter().flatten() {
            if result.crates.insert((*dependent).to_owned()) {
                queue.push((*dependent).to_owned());
            }
        }
    }
    if result.everything {
        result.crates = members.iter().map(|member| member.name.clone()).collect();
    }
    result
}

fn join(dir: &str, file: &str) -> String {
    if dir.is_empty() {
        file.to_owned()
    } else {
        format!("{dir}/{file}")
    }
}

/// The nextest filterset that selects the affected crates of one workspace, or `None` when
/// none of its crates is affected.
pub fn filterset(workspace: &meta::Workspace, affected: &Affected) -> Option<String> {
    if affected.everything {
        return Some("all()".to_owned());
    }
    let parts: Vec<String> = workspace
        .members
        .iter()
        .filter(|member| affected.crates.contains(&member.name))
        .map(|member| format!("package({})", member.name))
        .collect();
    (!parts.is_empty()).then(|| parts.join(" | "))
}

/// Whether the fuzz job has work: a fuzz folder changed, or a crate a fuzz workspace fuzzes is
/// affected (or everything is).
pub fn fuzz_affected(fuzzed: &BTreeSet<String>, changed: &[String], affected: &Affected) -> bool {
    affected.everything
        || changed.iter().any(|path| fuzz::is_fuzz_path(path))
        || affected.crates.iter().any(|name| fuzzed.contains(name))
}

/// Folders whose change never takes the fast path even though no crate owns them: the catalogues
/// are checked by `tally` in CI, and `workspace-hack/` changes what every build resolves.
const NEVER_FAST: &[&str] = &["catalogue/", "workspace-hack/"];

/// Whether a pull request takes the fast path: no crate, no manifest, no lock file, no workflow
/// or tooling file and no fuzz folder is affected, so only the guard and the documentation checks
/// need to run. The `Pipeline Complete` check counts the jobs the plan skips as passed.
pub fn fast_path(changed: &[String], result: &Affected) -> bool {
    !result.everything
        && !result.deny
        && result.crates.is_empty()
        && !changed.iter().any(|path| {
            fuzz::is_fuzz_path(path) || NEVER_FAST.iter().any(|prefix| path.starts_with(prefix))
        })
}

/// One crate as the platform rule reads it: its manifest, and the text of its Rust files under
/// `src/`, `tests/` and `benches/` (paths relative to the crate folder).
pub struct Subject {
    /// The crate's settings. A workspace member whose manifest cannot be read is a plain
    /// `seeded` crate, which the rule treats as sensitive.
    pub krate: roles::Crate,
    /// The source, test and benchmark files, with their text.
    pub files: Vec<(String, String)>,
}

/// The crates of this repository that depend on `krate` among the names in `names`, in any
/// dependency table (dev-dependencies and build dependencies included).
fn internal_dependencies<'a>(
    krate: &'a roles::Crate,
    names: &'a BTreeSet<&str>,
) -> impl Iterator<Item = &'a str> {
    krate
        .dependencies
        .iter()
        .chain(&krate.build_dependencies)
        .chain(&krate.dev_dependencies)
        .map(String::as_str)
        .filter(|name| names.contains(name) && *name != krate.name)
}

/// The reasons one crate is platform-sensitive on its own, before the crates it depends on are
/// counted. Empty when the crate is platform-agnostic so far.
fn own_reasons(subject: &Subject, names: &BTreeSet<&str>) -> Vec<String> {
    let krate = &subject.krate;
    let mut reasons = Vec::new();
    if !matches!(krate.role, roles::Role::Domain | roles::Role::Contract) {
        reasons.push(format!(
            "its role is {:?}, not domain or contract",
            krate.role
        ));
    }
    for edge in &krate.edge {
        reasons.push(format!("it names the edge file `{edge}`"));
    }
    if krate.build_script {
        reasons.push("it has a build script or names a native library".to_owned());
    }
    let systems: BTreeSet<&str> = krate
        .dependencies
        .iter()
        .chain(&krate.build_dependencies)
        .chain(&krate.dev_dependencies)
        .map(String::as_str)
        .filter(|name| !names.contains(name) && roles::is_system_package(name))
        .collect();
    for system in systems {
        reasons.push(format!(
            "it depends on `{system}`, which binds a system or builds native code"
        ));
    }
    for (path, text) in &subject.files {
        for (line, mark) in roles::platform_marks(text) {
            reasons.push(format!("{path}:{line} uses `{mark}`"));
        }
    }
    reasons
}

/// Why each platform-sensitive crate is sensitive, by name. A crate that is not in the map is
/// platform-agnostic: its role is domain or contract, it names no edge file, it has no build
/// script, it depends on no system package, its own files show no path, system type or
/// platform gate, and every crate of the repository it depends on is agnostic too.
#[must_use]
pub fn sensitive(subjects: &[Subject]) -> BTreeMap<String, Vec<String>> {
    let names: BTreeSet<&str> = subjects
        .iter()
        .map(|subject| subject.krate.name.as_str())
        .collect();
    let mut reasons: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for subject in subjects {
        let own = own_reasons(subject, &names);
        if !own.is_empty() {
            reasons.insert(subject.krate.name.clone(), own);
        }
    }
    // A crate that depends on a sensitive crate is sensitive too; repeat until nothing changes.
    loop {
        let mut added = Vec::new();
        for subject in subjects {
            if reasons.contains_key(&subject.krate.name) {
                continue;
            }
            let via: Vec<String> = internal_dependencies(&subject.krate, &names)
                .filter(|name| reasons.contains_key(*name))
                .map(|name| format!("it depends on platform-sensitive `{name}`"))
                .collect();
            if !via.is_empty() {
                added.push((subject.krate.name.clone(), via));
            }
        }
        if added.is_empty() {
            break;
        }
        reasons.extend(added);
    }
    reasons
}

/// Reads the platform settings of every crate of both workspaces. The workspace-hack crate
/// holds no code and is left out. A member whose manifest cannot be read is sensitive.
pub fn subjects(root: &Path, workspaces: &[meta::Workspace]) -> Result<Vec<Subject>> {
    let (found, _problems) = roles::load(root, workspaces);
    let tracked = git::tracked_paths(root)?;
    let mut subjects = Vec::new();
    for member in workspaces.iter().flat_map(|workspace| &workspace.members) {
        if member.name == "workspace-hack" {
            continue;
        }
        let krate = found
            .iter()
            .find(|(krate, _)| krate.name == member.name)
            .map_or_else(
                || roles::Crate::plain(&member.name, roles::Role::Seeded),
                |(krate, _)| krate.clone(),
            );
        let prefix = if member.dir.is_empty() {
            String::new()
        } else {
            format!("{}/", member.dir)
        };
        let mut files = Vec::new();
        for path in &tracked {
            let Some(rest) = path.strip_prefix(prefix.as_str()) else {
                continue;
            };
            let in_source = ["src/", "tests/", "benches/"]
                .iter()
                .any(|folder| rest.starts_with(folder));
            if in_source
                && Path::new(rest)
                    .extension()
                    .is_some_and(|extension| extension == "rs")
                && let Ok(text) = std::fs::read_to_string(root.join(path))
            {
                files.push((rest.to_owned(), text));
            }
        }
        subjects.push(Subject { krate, files });
    }
    Ok(subjects)
}

/// The platform split of one workspace: its sensitive crates with their reasons, and the rest.
#[derive(Debug, PartialEq, Eq)]
pub struct Split {
    /// `root` for the root workspace, else its folder (`engine`).
    pub label: String,
    /// The platform-sensitive crates and why each one is.
    pub sensitive: Vec<(String, Vec<String>)>,
    /// The platform-agnostic crates.
    pub agnostic: Vec<String>,
}

impl Split {
    /// The nextest filterset that selects the sensitive crates, or `None` when there are none.
    #[must_use]
    pub fn filter(&self) -> Option<String> {
        name_filter(self.sensitive.iter().map(|(name, _)| name.as_str()))
    }
}

/// The nextest filterset `package(a) | package(b)` of the given names, or `None` when empty.
fn name_filter<'a>(names: impl Iterator<Item = &'a str>) -> Option<String> {
    let parts: Vec<String> = names.map(|name| format!("package({name})")).collect();
    (!parts.is_empty()).then(|| parts.join(" | "))
}

/// Splits every member of every workspace (workspace-hack excepted) by the sensitivity map.
#[must_use]
pub fn split(
    workspaces: &[meta::Workspace],
    reasons: &BTreeMap<String, Vec<String>>,
) -> Vec<Split> {
    workspaces
        .iter()
        .map(|workspace| {
            let mut names: Vec<&str> = workspace
                .members
                .iter()
                .map(|member| member.name.as_str())
                .filter(|name| *name != "workspace-hack")
                .collect();
            names.sort_unstable();
            let mut result = Split {
                label: if workspace.dir.is_empty() {
                    "root".to_owned()
                } else {
                    workspace.dir.to_owned()
                },
                sensitive: Vec::new(),
                agnostic: Vec::new(),
            };
            for name in names {
                match reasons.get(name) {
                    Some(why) => result.sensitive.push((name.to_owned(), why.clone())),
                    None => result.agnostic.push(name.to_owned()),
                }
            }
            result
        })
        .collect()
}

/// The filterset of the platform-sensitive crates among the affected ones of one workspace.
fn affected_platform_filter(
    workspace: &meta::Workspace,
    affected: &Affected,
    reasons: &BTreeMap<String, Vec<String>>,
) -> Option<String> {
    name_filter(
        workspace
            .members
            .iter()
            .map(|member| member.name.as_str())
            .filter(|name| reasons.contains_key(*name) && affected.crates.contains(*name))
            .collect::<BTreeSet<_>>()
            .into_iter(),
    )
}

/// Arguments of `cargo xtask affected`.
#[derive(Debug, Args)]
pub struct AffectedArgs {
    /// Compare with the merge base of this revision. Not needed with `--platforms`.
    #[arg(long, value_name = "REV", required_unless_present = "platforms")]
    base: Option<String>,
    /// Append the result to the file named by `GITHUB_OUTPUT`, as `key=value` lines. With
    /// `--platforms`, writes the filter and the package list of `--workspace`.
    #[arg(long)]
    github_output: bool,
    /// Print the platform-sensitive and platform-agnostic crates of each workspace, with the
    /// reason for each sensitive one. Reads the whole repository; no base is compared.
    #[arg(long)]
    platforms: bool,
    /// With `--platforms`: print only this workspace, `root` or `engine`.
    #[arg(long, value_name = "WORKSPACE", requires = "platforms")]
    workspace: Option<String>,
    /// With `--platforms`: print JSON instead of text.
    #[arg(long, requires = "platforms")]
    json: bool,
}

/// Prints the platform split, as text, JSON, or `GITHUB_OUTPUT` keys for one workspace.
fn run_platforms(
    args: &AffectedArgs,
    workspaces: &[meta::Workspace],
    reasons: &BTreeMap<String, Vec<String>>,
) -> Result<()> {
    let mut splits = split(workspaces, reasons);
    if let Some(only) = &args.workspace {
        splits.retain(|split| split.label == *only);
        if splits.is_empty() {
            bail!("no workspace `{only}`: name `root` or `engine`");
        }
    }
    if args.github_output {
        let [split] = splits.as_slice() else {
            bail!("--github-output with --platforms needs --workspace");
        };
        let path = std::env::var_os("GITHUB_OUTPUT").context("GITHUB_OUTPUT is not set")?;
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)?;
        let packages: Vec<&str> = split
            .sensitive
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        writeln!(
            file,
            "platform_filter={}",
            split.filter().unwrap_or_default()
        )?;
        writeln!(file, "platform_packages={}", packages.join(" "))?;
        writeln!(file, "platform_count={}", packages.len())?;
    }
    if args.json {
        let value = serde_json::json!(splits.iter().map(|split| serde_json::json!({
            "workspace": split.label,
            "filter": split.filter(),
            "sensitive": split.sensitive.iter().map(|(name, why)| serde_json::json!({"name": name, "reasons": why})).collect::<Vec<_>>(),
            "agnostic": split.agnostic,
        })).collect::<Vec<_>>());
        println!("{}", serde_json::to_string_pretty(&value)?);
        return Ok(());
    }
    for split in &splits {
        println!(
            "{}: {} platform-sensitive, {} platform-agnostic",
            split.label,
            split.sensitive.len(),
            split.agnostic.len()
        );
        for (name, why) in &split.sensitive {
            println!("  sensitive {name}: {}", why.join("; "));
        }
        for name in &split.agnostic {
            println!("  agnostic  {name}");
        }
        println!("  filter: {}", split.filter().unwrap_or_default());
    }
    Ok(())
}

/// Prints what a change affects.
pub fn run(args: &AffectedArgs) -> Result<()> {
    let root = git::root()?;
    let workspaces = meta::load_all(&root)?;
    let reasons = sensitive(&subjects(&root, &workspaces)?);
    if args.platforms {
        return run_platforms(args, &workspaces, &reasons);
    }
    let base = args.base.as_deref().context("--base is required")?;
    let changed = git::all_changed_paths(&root, base)?;
    let result = affected(&workspaces, &changed);
    let filter = |dir: &str| {
        workspaces
            .iter()
            .find(|workspace| workspace.dir == dir)
            .and_then(|workspace| filterset(workspace, &result))
    };
    let os_filter = |dir: &str| {
        workspaces
            .iter()
            .find(|workspace| workspace.dir == dir)
            .and_then(|workspace| affected_platform_filter(workspace, &result, &reasons))
    };
    let (root_filter, engine_filter) = (filter(""), filter("engine"));
    let (root_os, engine_os) = (os_filter(""), os_filter("engine"));
    let fuzz = fuzz_affected(&fuzz::all_fuzzed_crates(&root)?, &changed, &result);
    // The macOS and Windows jobs run only when an affected crate is platform-sensitive.
    let all_os = root_os.is_some() || engine_os.is_some();
    let fast = fast_path(&changed, &result);
    let lines = [
        format!("fast_path={fast}"),
        format!("rust={}", root_filter.is_some() || engine_filter.is_some()),
        format!("root={}", root_filter.is_some()),
        format!("engine={}", engine_filter.is_some()),
        format!("root_filter={}", root_filter.unwrap_or_default()),
        format!("engine_filter={}", engine_filter.unwrap_or_default()),
        format!("root_os_filter={}", root_os.unwrap_or_default()),
        format!("engine_os_filter={}", engine_os.unwrap_or_default()),
        format!("all_os={all_os}"),
        format!("deny={}", result.deny),
        format!("fuzz={fuzz}"),
    ];
    if args.github_output {
        let path = std::env::var_os("GITHUB_OUTPUT").context("GITHUB_OUTPUT is not set")?;
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)?;
        for line in &lines {
            writeln!(file, "{line}")?;
        }
    }
    for line in &lines {
        println!("{line}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(name: &str, dir: &str, deps: &[&str]) -> meta::Member {
        meta::Member {
            name: name.to_owned(),
            dir: dir.to_owned(),
            internal_deps: deps.iter().map(|dep| (*dep).to_owned()).collect(),
        }
    }

    fn workspaces() -> Vec<meta::Workspace> {
        vec![
            meta::Workspace {
                dir: "",
                members: vec![
                    member("nvbase-schema", "crates/base/nvbase-schema", &[]),
                    member(
                        "nvplay-contract",
                        "crates/play/nvplay-contract",
                        &["nvbase-schema"],
                    ),
                    member("raul-cli", "crates/raul/raul-cli", &[]),
                    member("raul", "crates/raul/raul", &["raul-cli"]),
                ],
                resolved: BTreeSet::new(),
            },
            meta::Workspace {
                dir: "engine",
                members: vec![member(
                    "nvengine",
                    "engine/crates/nvengine",
                    &["nvplay-contract"],
                )],
                resolved: BTreeSet::new(),
            },
        ]
    }

    fn names(result: &Affected) -> Vec<&str> {
        result.crates.iter().map(String::as_str).collect()
    }

    #[test]
    fn a_change_marks_its_crate_and_its_dependents_only() {
        let result = affected(
            &workspaces(),
            &["crates/raul/raul-cli/src/lib.rs".to_owned()],
        );
        assert_eq!(names(&result), ["raul", "raul-cli"]);
        let all = workspaces();
        assert_eq!(
            filterset(&all[0], &result).as_deref(),
            Some("package(raul-cli) | package(raul)")
        );
        assert_eq!(filterset(&all[1], &result), None);
    }

    #[test]
    fn a_root_change_reaches_the_engine_workspace() {
        let result = affected(
            &workspaces(),
            &["crates/base/nvbase-schema/src/lib.rs".to_owned()],
        );
        assert_eq!(
            names(&result),
            ["nvbase-schema", "nvengine", "nvplay-contract"]
        );
    }

    #[test]
    fn a_docs_only_change_marks_nothing() {
        let result = affected(
            &workspaces(),
            &["docs/PLAN.md".to_owned(), "README.md".to_owned()],
        );
        assert_eq!(result, Affected::default());
    }

    #[test]
    fn fuzz_runs_for_a_fuzzed_crate_a_fuzz_folder_or_everything() {
        let fuzzed: BTreeSet<String> = ["nvbase-schema".to_owned()].into();
        let run = |changed: &[&str]| {
            let changed: Vec<String> = changed.iter().map(|path| (*path).to_owned()).collect();
            fuzz_affected(&fuzzed, &changed, &affected(&workspaces(), &changed))
        };
        // A fuzzed crate, and a crate that depends on one, are affected through the crate itself.
        assert!(run(&["crates/base/nvbase-schema/src/lib.rs"]));
        // A crate nobody fuzzes does not start the job; neither does a document.
        assert!(!run(&["crates/raul/raul-cli/src/lib.rs", "docs/PLAN.md"]));
        // A fuzz folder does, with no crate changed.
        assert!(run(&["fuzz/loot/seeds/condition/00"]));
        assert!(run(&["crates/raul-cli/fuzz/fuzz_targets/a.rs"]));
        // A workflow change affects everything, fuzzing included.
        assert!(run(&[".github/workflows/pr.yml"]));
    }

    fn takes_fast_path(changed: &[&str]) -> bool {
        let changed: Vec<String> = changed.iter().map(|path| (*path).to_owned()).collect();
        let result = affected(&workspaces(), &changed);
        fast_path(&changed, &result)
    }

    #[test]
    fn a_docs_or_specs_change_takes_the_fast_path() {
        assert!(takes_fast_path(&["docs/PLAN.md", "README.md"]));
        assert!(takes_fast_path(&[
            "specs/loot/spec.md",
            "docs/features/INDEX.md"
        ]));
        assert!(takes_fast_path(&["GLOSSARY.md"]));
        assert!(takes_fast_path(&[]));
    }

    #[test]
    fn a_crate_change_never_takes_the_fast_path() {
        assert!(!takes_fast_path(&["crates/raul/raul-cli/src/lib.rs"]));
        assert!(!takes_fast_path(&[
            "docs/PLAN.md",
            "crates/base/nvbase-schema/src/lib.rs"
        ]));
        // A crate's own manifest changes its crate.
        assert!(!takes_fast_path(&["crates/raul/raul-cli/Cargo.toml"]));
    }

    #[test]
    fn a_workflow_or_xtask_change_never_takes_the_fast_path() {
        assert!(!takes_fast_path(&[".github/workflows/pr.yml"]));
        assert!(!takes_fast_path(&[".github/ISSUE_TEMPLATE/task.yml"]));
        assert!(!takes_fast_path(&["xtask/src/affected.rs"]));
    }

    #[test]
    fn a_manifest_or_tooling_change_never_takes_the_fast_path() {
        assert!(!takes_fast_path(&["Cargo.toml"]));
        assert!(!takes_fast_path(&["engine/Cargo.toml"]));
        assert!(!takes_fast_path(&["mise.toml"]));
        assert!(!takes_fast_path(&["rust-toolchain.toml"]));
        assert!(!takes_fast_path(&[".config/nextest.toml"]));
        assert!(!takes_fast_path(&[".cargo/config.toml"]));
    }

    #[test]
    fn a_lock_or_deny_change_never_takes_the_fast_path() {
        assert!(!takes_fast_path(&["Cargo.lock"]));
        assert!(!takes_fast_path(&["engine/Cargo.lock"]));
        assert!(!takes_fast_path(&["deny.toml"]));
    }

    #[test]
    fn a_fuzz_change_never_takes_the_fast_path() {
        assert!(!takes_fast_path(&["fuzz/loot/seeds/condition/00"]));
        assert!(!takes_fast_path(&[
            "crates/raul-cli/fuzz/fuzz_targets/a.rs"
        ]));
    }

    #[test]
    fn a_catalogue_or_workspace_hack_change_never_takes_the_fast_path() {
        assert!(!takes_fast_path(&["catalogue/loot/ref/condition.tsv"]));
        assert!(!takes_fast_path(&[
            "docs/PLAN.md",
            "catalogue/nvdata/rows.toml"
        ]));
        assert!(!takes_fast_path(&["workspace-hack/Cargo.toml"]));
    }

    #[test]
    fn a_workflow_change_marks_everything_and_a_lock_change_its_workspace() {
        let result = affected(&workspaces(), &[".github/workflows/pr.yml".to_owned()]);
        assert!(result.everything);
        assert_eq!(result.crates.len(), 5);
        let result = affected(&workspaces(), &["engine/Cargo.lock".to_owned()]);
        assert!(!result.everything && result.deny);
        assert_eq!(names(&result), ["nvengine"]);
    }

    /// A plain, agnostic domain crate with one source file that is a parser.
    fn agnostic(name: &str, deps: &[&str]) -> Subject {
        Subject {
            krate: roles::Crate {
                dependencies: deps.iter().map(|dep| (*dep).to_owned()).collect(),
                ..roles::Crate::plain(name, roles::Role::Domain)
            },
            files: vec![(
                "src/lib.rs".to_owned(),
                "/// Parses a pathology report.\npub fn parse(text: &str) -> usize {\n    text.len()\n}\n"
                    .to_owned(),
            )],
        }
    }

    fn only_sensitive(subject: Subject) -> bool {
        sensitive(&[subject]).contains_key("c")
    }

    fn named(name: &str, change: impl FnOnce(&mut Subject)) -> Subject {
        let mut subject = agnostic(name, &[]);
        change(&mut subject);
        subject
    }

    #[test]
    fn a_plain_parser_crate_is_platform_agnostic() {
        assert!(sensitive(&[agnostic("c", &[])]).is_empty());
    }

    #[test]
    fn each_condition_alone_makes_a_crate_sensitive() {
        let cases: Vec<Subject> = vec![
            named("c", |s| s.krate.role = roles::Role::Service),
            named("c", |s| s.krate.role = roles::Role::Adapter),
            named("c", |s| s.krate.role = roles::Role::Seeded),
            named("c", |s| s.krate.edge = vec!["src/io.rs".to_owned()]),
            named("c", |s| s.krate.build_script = true),
            named("c", |s| {
                s.krate.dependencies.push("tokio".to_owned());
            }),
            named("c", |s| {
                s.krate.build_dependencies.push("cc".to_owned());
            }),
            named("c", |s| {
                s.krate.dev_dependencies.push("libsqlite3-sys".to_owned());
            }),
            named("c", |s| {
                s.files
                    .push(("src/a.rs".to_owned(), "use std::path::Path;\n".to_owned()));
            }),
            named("c", |s| {
                s.files.push((
                    "tests/t.rs".to_owned(),
                    "#[cfg(windows)]\nfn t() {}\n".to_owned(),
                ));
            }),
            named("c", |s| {
                s.files.push((
                    "benches/b.rs".to_owned(),
                    "let x = std::env::var(\"A\");\n".to_owned(),
                ));
            }),
        ];
        for case in cases {
            assert!(only_sensitive(case));
        }
    }

    #[test]
    fn a_sensitive_crate_spreads_to_the_crates_that_depend_on_it() {
        let subjects = [
            named("c", |s| {
                s.files.push((
                    "src/a.rs".to_owned(),
                    "use std::path::PathBuf;\n".to_owned(),
                ));
            }),
            Subject {
                krate: roles::Crate {
                    dependencies: vec!["c".to_owned()],
                    ..roles::Crate::plain("b", roles::Role::Domain)
                },
                files: Vec::new(),
            },
            Subject {
                krate: roles::Crate {
                    dev_dependencies: vec!["b".to_owned()],
                    ..roles::Crate::plain("a", roles::Role::Contract)
                },
                files: Vec::new(),
            },
            agnostic("d", &[]),
        ];
        let map = sensitive(&subjects);
        assert_eq!(
            map.keys().map(String::as_str).collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
        assert!(map["b"][0].contains('c'));
    }

    #[test]
    fn a_crate_that_depends_only_on_agnostic_crates_stays_agnostic() {
        let subjects = [agnostic("base", &[]), agnostic("c", &["base"])];
        assert!(sensitive(&subjects).is_empty());
    }

    #[test]
    fn a_missing_manifest_is_sensitive_and_its_dependents_too() {
        let subjects = [
            Subject {
                krate: roles::Crate::plain("broken", roles::Role::Seeded),
                files: Vec::new(),
            },
            agnostic("c", &["broken"]),
        ];
        let map = sensitive(&subjects);
        assert_eq!(
            map.keys().map(String::as_str).collect::<Vec<_>>(),
            ["broken", "c"]
        );
    }

    #[test]
    fn the_split_and_the_filters_follow_the_map() {
        let all = workspaces();
        let map = BTreeMap::from([("raul-cli".to_owned(), vec!["why".to_owned()])]);
        let splits = split(&all, &map);
        assert_eq!(splits[0].label, "root");
        assert_eq!(splits[0].filter().as_deref(), Some("package(raul-cli)"));
        assert_eq!(
            splits[0].agnostic,
            ["nvbase-schema", "nvplay-contract", "raul"]
        );
        assert_eq!(splits[1].label, "engine");
        assert_eq!(splits[1].filter(), None);
        assert_eq!(splits[1].agnostic, ["nvengine"]);
    }

    #[test]
    fn the_platform_filter_keeps_only_the_affected_sensitive_crates() {
        let all = workspaces();
        let map = BTreeMap::from([
            ("raul-cli".to_owned(), vec!["why".to_owned()]),
            ("nvbase-schema".to_owned(), vec!["why".to_owned()]),
        ]);
        // A change to raul-cli affects raul-cli and its dependent raul; only raul-cli is sensitive.
        let touches_cli = affected(&all, &["crates/raul/raul-cli/src/lib.rs".to_owned()]);
        assert_eq!(
            affected_platform_filter(&all[0], &touches_cli, &map).as_deref(),
            Some("package(raul-cli)")
        );
        // A change to raul alone affects no sensitive crate.
        let touches_raul = affected(&all, &["crates/raul/raul/src/lib.rs".to_owned()]);
        assert_eq!(affected_platform_filter(&all[0], &touches_raul, &map), None);
        let docs_only = affected(&all, &["docs/PLAN.md".to_owned()]);
        assert_eq!(affected_platform_filter(&all[0], &docs_only, &map), None);
        // A root change reaches the engine, but the engine has no sensitive crate.
        let root_change = affected(&all, &["crates/base/nvbase-schema/src/lib.rs".to_owned()]);
        assert_eq!(affected_platform_filter(&all[1], &root_change, &map), None);
    }
}
