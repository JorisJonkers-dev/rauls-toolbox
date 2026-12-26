// SPDX-License-Identifier: GPL-3.0-only

//! The Cargo workspaces, as `cargo metadata` describes them: the root, the engine, Raul's window and the library
//! for Python.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

/// The folders, relative to the repository root, that hold a workspace manifest.
pub const WORKSPACES: [&str; 2] = ["", "engine"];

/// The folder of Raul's window, a workspace of one crate with a lock file of its own (docs/adr/0052).
pub const WINDOW: &str = "apps/raul-desktop";

/// The folder of the library for Python, also a workspace of one crate with a lock file of its own.
pub const PYTHON: &str = "python";

/// The workspaces of one crate, which no crate of another workspace depends on.
pub const APART: [&str; 2] = [WINDOW, PYTHON];

#[derive(Debug, Deserialize)]
struct Metadata {
    packages: Vec<RawPackage>,
    workspace_members: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct RawPackage {
    name: String,
    id: String,
    manifest_path: PathBuf,
    dependencies: Vec<RawDependency>,
}

#[derive(Debug, Deserialize)]
struct RawDependency {
    name: String,
    path: Option<PathBuf>,
}

/// A crate that lives in this repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    /// The package name.
    pub name: String,
    /// The crate's folder, relative to the repository root, with `/` between parts.
    pub dir: String,
    /// The names of the crates of this repository it depends on, in any way.
    pub internal_deps: BTreeSet<String>,
}

/// One workspace: its own crates and every package its lock resolves.
#[derive(Debug)]
pub struct Workspace {
    /// The workspace folder relative to the repository root; empty for the root workspace.
    pub dir: &'static str,
    /// The crates that are members of this workspace.
    pub members: Vec<Member>,
    /// The names of all packages the workspace resolves, its own included. Empty for those of [`APART`].
    pub resolved: BTreeSet<String>,
}

/// Loads one workspace. Cargo may download package manifests the lock names, except those of [`APART`]: these locks name
/// the libraries of a web view for every system and those of Python, and nothing here asks for them, so `resolved` stays
/// empty.
pub fn load(root: &Path, dir: &'static str) -> Result<Workspace> {
    let manifest = root.join(dir).join("Cargo.toml");
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--format-version",
            "1",
            "--locked",
            "--manifest-path",
        ])
        .arg(&manifest)
        .args(APART.contains(&dir).then_some("--no-deps"))
        .output()
        .context("cannot run cargo metadata")?;
    if !output.status.success() {
        bail!(
            "cargo metadata failed for {}: {}",
            manifest.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    let metadata: Metadata =
        serde_json::from_slice(&output.stdout).context("cannot read cargo metadata output")?;
    let member_ids: BTreeSet<&str> = metadata
        .workspace_members
        .iter()
        .map(String::as_str)
        .collect();
    let members = metadata
        .packages
        .iter()
        .filter(|package| member_ids.contains(package.id.as_str()))
        .map(|package| {
            Ok(Member {
                name: package.name.clone(),
                dir: relative_dir(root, &package.manifest_path)?,
                internal_deps: package
                    .dependencies
                    .iter()
                    .filter(|dependency| dependency.path.is_some())
                    .map(|dependency| dependency.name.clone())
                    .collect(),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let resolved = if APART.contains(&dir) {
        BTreeSet::new()
    } else {
        metadata
            .packages
            .into_iter()
            .map(|package| package.name)
            .collect()
    };
    Ok(Workspace {
        dir,
        members,
        resolved,
    })
}

/// Loads the root and the engine workspace.
pub fn load_all(root: &Path) -> Result<Vec<Workspace>> {
    WORKSPACES.iter().map(|dir| load(root, dir)).collect()
}

/// Loads every workspace: the root, the engine, the window and the others of [`APART`].
pub fn load_every(root: &Path) -> Result<Vec<Workspace>> {
    let all = WORKSPACES.iter().chain(&APART);
    all.map(|dir| load(root, dir)).collect()
}

fn relative_dir(root: &Path, manifest: &Path) -> Result<String> {
    let dir = manifest.parent().context("a manifest has no folder")?;
    let relative = dir
        .strip_prefix(root)
        .with_context(|| format!("{} is outside the repository", dir.display()))?;
    Ok(relative
        .components()
        .map(|part| part.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/"))
}

/// For each crate name, the crates of this repository that depend on it, across workspaces.
pub fn dependents(workspaces: &[Workspace]) -> BTreeMap<&str, BTreeSet<&str>> {
    let mut map: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for member in workspaces.iter().flat_map(|workspace| &workspace.members) {
        for dependency in &member.internal_deps {
            map.entry(dependency).or_default().insert(&member.name);
        }
    }
    map
}
