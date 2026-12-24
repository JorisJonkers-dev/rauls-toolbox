// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask deps`: the dependency rules between crate families, and the rule that Bevy
//! stays inside the engine (docs/PLAN.md, section 8.2).

use anyhow::{Result, bail};

use crate::{git, meta};

/// A group of crates that share a name prefix and one set of dependency rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// `nvbase-`: foundation with no game knowledge.
    Base,
    /// `nvdata-`: file formats and their resolution.
    Data,
    /// `nvplay-`: what a launcher and an engine both link.
    Play,
    /// `nvsim-`: game simulation.
    Sim,
    /// `nvdiag-`: diagnostics, one component (docs/adr/0046-one-component-for-diagnostics.md).
    Diag,
    /// Tools with their own names.
    Tools,
    /// `nvmod-`: mod management.
    Mod,
    /// `raul` and `raul-`: the app.
    Raul,
    /// `nvengine` and `nvengine-`: the engine.
    Engine,
    /// `nvdev-`: development tooling.
    Dev,
    /// `xtask` and generated crates: outside the rules, and nothing may depend on them.
    Repository,
}

impl Family {
    /// The family a crate name belongs to, or `None` when the name fits no family.
    #[must_use]
    pub fn of(name: &str) -> Option<Self> {
        const PREFIXES: &[(&str, Family)] = &[
            ("nvbase-", Family::Base),
            ("nvdata-", Family::Data),
            ("nvplay-", Family::Play),
            ("nvsim-", Family::Sim),
            ("nvdiag-", Family::Diag),
            ("nvmod-", Family::Mod),
            ("raul-", Family::Raul),
            ("nvengine-", Family::Engine),
            ("nvdev-", Family::Dev),
            ("lodwright-", Family::Tools),
            ("loot-", Family::Tools),
            ("ttwright-", Family::Tools),
            ("tally-", Family::Tools),
        ];
        const EXACT: &[(&str, Family)] = &[
            ("raul", Family::Raul),
            ("nvengine", Family::Engine),
            ("lodwright", Family::Tools),
            ("ttwright", Family::Tools),
            ("tally", Family::Tools),
            ("xtask", Family::Repository),
            ("workspace-hack", Family::Repository),
        ];
        EXACT
            .iter()
            .find(|(exact, _)| *exact == name)
            .or_else(|| PREFIXES.iter().find(|(prefix, _)| name.starts_with(prefix)))
            .map(|(_, family)| *family)
    }

    /// The families this family may depend on, besides itself.
    const fn may_use(self) -> &'static [Self] {
        match self {
            Self::Base | Self::Repository => &[],
            Self::Data => &[Self::Base],
            Self::Play | Self::Sim => &[Self::Base, Self::Data],
            Self::Diag => &[Self::Base, Self::Data, Self::Play],
            Self::Tools => &[Self::Base, Self::Data, Self::Diag],
            Self::Mod => &[Self::Base, Self::Data, Self::Play, Self::Tools, Self::Diag],
            Self::Raul => &[
                Self::Base,
                Self::Data,
                Self::Play,
                Self::Sim,
                Self::Tools,
                Self::Mod,
                Self::Diag,
            ],
            Self::Engine => &[Self::Base, Self::Data, Self::Play, Self::Sim, Self::Diag],
            Self::Dev => &[
                Self::Base,
                Self::Data,
                Self::Play,
                Self::Sim,
                Self::Tools,
                Self::Mod,
                Self::Raul,
                Self::Diag,
            ],
        }
    }
}

/// The allowed edges that the family rules refuse.
///
/// `nvengine-testctl` to `nvdev-testctl-proto`: out of the engine into development tooling, wire types only.
/// `raul` to `nvdev-lab`: the one dependency of the app on development tooling, for the tool set `lab`
/// (docs/adr/0056-one-interface-raul.md, point 4). `cargo xtask deps` also requires it to be an optional
/// dependency behind the feature `lab`, which is off by default (`roles::check_lab`).
/// `xtask` to `tally`: the entry point runs the catalogue tool in its own process (`cargo xtask tally`, step T of
/// docs/research/one-interface-2026-12-14.md, decision 6).
/// `xtask` to `nvdev-synth`: a dev-dependency, for the test that runs the guard over a synthetic world.
const EXCEPTIONS: &[(&str, &str)] = &[
    ("nvengine-testctl", "nvdev-testctl-proto"),
    ("raul", "nvdev-lab"),
    ("xtask", "tally"),
    ("xtask", "nvdev-synth"),
];

/// Checks one dependency edge between two crates of this repository.
///
/// Returns the reason when the edge breaks a rule.
pub fn check_edge(from: &str, to: &str) -> Result<(), String> {
    let family = |name: &str| {
        Family::of(name)
            .ok_or_else(|| format!("`{name}` fits no crate family; see docs/PLAN.md, section 8.1"))
    };
    let (from_family, to_family) = (family(from)?, family(to)?);
    if to == "workspace-hack" || EXCEPTIONS.contains(&(from, to)) {
        return Ok(());
    }
    if from_family == to_family && from_family != Family::Repository {
        return Ok(());
    }
    if from_family.may_use().contains(&to_family) {
        return Ok(());
    }
    Err(format!(
        "`{from}` ({from_family:?}) must not depend on `{to}` ({to_family:?})"
    ))
}

/// Packages that only the engine workspace may resolve, and the root crate that may still
/// resolve one of them.
const ENGINE_ONLY: &[(&str, Option<&str>)] = &[("bevy", None), ("wgpu", Some("raul-gui"))];

/// Finds engine-only packages among the packages the root workspace resolves.
///
/// `members` are the root workspace's own crates; an exemption counts only while its crate
/// exists.
pub fn engine_only_in_root<'a>(
    resolved: impl IntoIterator<Item = &'a str>,
    members: &[&str],
) -> Vec<String> {
    let mut found = Vec::new();
    for package in resolved {
        for (banned, exempt) in ENGINE_ONLY {
            let hit = package == *banned
                || package
                    .strip_prefix(banned)
                    .is_some_and(|rest| rest.starts_with(['_', '-']));
            let exempted = exempt.is_some_and(|name| members.contains(&name));
            if hit && !exempted {
                found.push(format!(
                    "the root workspace resolves `{package}`; only the engine workspace may link {banned}"
                ));
            }
        }
    }
    found
}

/// Runs every dependency rule over both workspaces.
pub fn run() -> Result<()> {
    let root = git::root()?;
    let workspaces = meta::load_all(&root)?;
    let mut problems = Vec::new();
    for workspace in &workspaces {
        for member in &workspace.members {
            if Family::of(&member.name).is_none() {
                problems.push(format!(
                    "`{}` fits no crate family; see docs/PLAN.md, section 8.1",
                    member.name
                ));
            }
            let engine_crate = Family::of(&member.name) == Some(Family::Engine);
            if engine_crate != (workspace.dir == "engine") {
                problems.push(format!("`{}` is in the wrong workspace: engine crates live in engine/ and nothing else does", member.name));
            }
            for dependency in &member.internal_deps {
                if let Err(reason) = check_edge(&member.name, dependency) {
                    problems.push(reason);
                }
            }
        }
    }
    if let Some(root_workspace) = workspaces.iter().find(|workspace| workspace.dir.is_empty()) {
        let members: Vec<&str> = root_workspace
            .members
            .iter()
            .map(|member| member.name.as_str())
            .collect();
        problems.extend(engine_only_in_root(
            root_workspace.resolved.iter().map(String::as_str),
            &members,
        ));
    }
    problems.extend(crate::roles::check_direction(&root, &workspaces));
    if problems.is_empty() {
        return Ok(());
    }
    for problem in &problems {
        eprintln!("refused: {problem}");
    }
    bail!("{} dependency problem(s)", problems.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowed_edges_pass() {
        for (from, to) in [
            ("nvdata-esm", "nvbase-paths"),
            ("nvdata-esm", "nvdata-testkit"),
            ("nvplay-contract", "nvbase-schema"),
            ("nvmod-sort", "loot-api"),
            ("raul-cli", "nvmod-api"),
            ("raul", "raul-cli"),
            ("nvengine", "nvplay-contract"),
            ("nvengine-render", "nvsim-world"),
            ("nvdev-lab", "raul-jobs"),
            ("nvengine-testctl", "nvdev-testctl-proto"),
            ("raul", "nvdev-lab"),
            ("xtask", "nvdev-synth"),
            ("nvbase-paths", "workspace-hack"),
        ] {
            assert_eq!(check_edge(from, to), Ok(()), "{from} -> {to}");
        }
    }

    #[test]
    fn wrong_edges_are_refused() {
        for (from, to) in [
            ("nvbase-paths", "nvdata-esm"),
            ("nvdata-esm", "nvplay-contract"),
            ("nvsim-world", "nvplay-contract"),
            ("raul-cli", "nvengine-app"),
            ("nvengine-app", "nvmod-api"),
            ("nvengine-app", "raul-cli"),
            ("nvengine-app", "loot-api"),
            ("nvengine-app", "nvdev-lab"),
            ("nvmod-api", "raul-cli"),
            ("nvdata-esm", "nvdev-lab"),
            ("nvdata-esm", "xtask"),
            ("loot-api", "nvmod-api"),
            // The lab exception is for the program only, not for any other crate of the app.
            ("raul-cli", "nvdev-lab"),
            ("raul-jobs", "nvdev-lab"),
            ("raul-mcp", "nvdev-lab"),
            ("raul", "nvdev-mcp"),
            ("xtask", "nvdev-systest"),
        ] {
            assert!(check_edge(from, to).is_err(), "{from} -> {to}");
        }
    }

    #[test]
    fn xtask_uses_the_synthetic_worlds_in_its_tests_only() {
        // An edge does not say which section of the manifest it comes from. As a normal dependency
        // the worlds, and the format crates below them, would be compiled before every `cargo xtask`.
        let manifest: toml::Table = include_str!("../Cargo.toml").parse().unwrap();
        let names = |section: &str| {
            manifest[section]
                .as_table()
                .unwrap()
                .contains_key("nvdev-synth")
        };
        assert!(names("dev-dependencies"));
        assert!(!names("dependencies"));
    }

    #[test]
    fn diagnostics_sit_above_base_data_and_play_and_below_the_rest() {
        for (from, to) in [
            ("nvdiag-core", "nvbase-paths"),
            ("nvdiag-core", "nvdata-esm"),
            ("nvdiag-api", "nvplay-contract"),
            ("nvdiag-api", "nvdiag-core"),
            ("nvmod-api", "nvdiag-api"),
            ("lodwright-cli", "nvdiag-api"),
            ("raul-cli", "nvdiag-api"),
            ("nvdev-lab", "nvdiag-api"),
            ("nvengine-app", "nvdiag-api"),
        ] {
            assert_eq!(check_edge(from, to), Ok(()), "{from} -> {to}");
        }
        for (from, to) in [
            ("nvdiag-core", "nvsim-script"),
            ("nvdiag-core", "nvmod-api"),
            ("nvdiag-core", "raul-cli"),
            ("nvdiag-core", "loot-api"),
            ("nvdiag-core", "nvengine-app"),
            ("nvdiag-core", "nvdev-lab"),
            ("nvbase-paths", "nvdiag-core"),
            ("nvdata-esm", "nvdiag-core"),
            ("nvplay-contract", "nvdiag-core"),
            ("nvsim-script", "nvdiag-core"),
        ] {
            assert!(check_edge(from, to).is_err(), "{from} -> {to}");
        }
        assert_eq!(Family::of("nvdiag-api"), Some(Family::Diag));
    }

    #[test]
    fn a_name_outside_every_family_is_refused() {
        assert!(check_edge("fork-helpers", "nvbase-paths").is_err());
        assert_eq!(Family::of("nvengine"), Some(Family::Engine));
        assert_eq!(Family::of("raulish"), None);
    }

    #[test]
    fn a_root_crate_that_resolves_bevy_is_refused() {
        let found = engine_only_in_root(["serde", "bevy", "bevy_app", "bevyhow"], &["raul-cli"]);
        assert_eq!(found.len(), 2);
        assert_eq!(
            engine_only_in_root(["serde", "clap"], &["raul-cli"]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn wgpu_is_exempt_only_while_the_gui_crate_exists() {
        assert_eq!(
            engine_only_in_root(["wgpu", "wgpu-core"], &["raul-cli"]).len(),
            2
        );
        assert_eq!(
            engine_only_in_root(["wgpu", "wgpu-core"], &["raul-gui"]),
            Vec::<String>::new()
        );
        assert_eq!(engine_only_in_root(["bevy"], &["raul-gui"]).len(), 1);
    }
}
