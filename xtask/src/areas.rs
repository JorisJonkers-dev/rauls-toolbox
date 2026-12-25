// SPDX-License-Identifier: GPL-3.0-only

//! Areas: the mapping from paths to areas in `areas.toml`, and what is generated from it.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use anyhow::{Context, Result, bail};
use clap::Args;
use serde::Deserialize;

use crate::git;
use crate::pull_request::without_explained_locks;

/// The contents of `areas.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Areas {
    owner: String,
    #[serde(default)]
    owner_review_patterns: Vec<String>,
    area: Vec<Area>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Area {
    name: String,
    #[serde(default)]
    owner_review: bool,
    paths: Vec<String>,
}

impl Areas {
    /// Loads `areas.toml` from the repository root and checks that no prefix overlaps another.
    pub fn load(root: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(root.join("areas.toml")).context("cannot read areas.toml")?;
        let areas: Self = toml::from_str(&text).context("areas.toml is not valid")?;
        areas.check_overlaps()?;
        Ok(areas)
    }

    fn prefixes(&self) -> impl Iterator<Item = (&str, &str)> {
        self.area.iter().flat_map(|area| {
            area.paths
                .iter()
                .map(move |path| (area.name.as_str(), path.as_str()))
        })
    }

    fn check_overlaps(&self) -> Result<()> {
        let all: Vec<_> = self.prefixes().collect();
        for (index, (area, prefix)) in all.iter().enumerate() {
            for (other_area, other) in &all[index + 1..] {
                if matches(prefix, other) || matches(other, prefix) {
                    bail!("areas.toml: `{prefix}` ({area}) overlaps `{other}` ({other_area})");
                }
            }
        }
        Ok(())
    }

    /// The area a path belongs to, if any.
    #[must_use]
    pub fn area_of(&self, path: &str) -> Option<&str> {
        self.prefixes()
            .find(|(_, prefix)| matches(prefix, path))
            .map(|(area, _)| area)
    }

    /// The areas a change touches. A lock file that follows from a changed manifest counts for
    /// none, nor does the page index when a page changed.
    #[must_use]
    pub fn touched(&self, changed: &[String]) -> BTreeSet<&str> {
        without_explained_locks(changed)
            .iter()
            .filter_map(|path| self.area_of(path))
            .collect()
    }

    /// The names of all areas, in file order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.area.iter().map(|area| area.name.as_str())
    }

    /// The text of `.github/CODEOWNERS`.
    #[must_use]
    pub fn codeowners(&self) -> String {
        let mut out = String::from(
            "# Generated from areas.toml by `cargo xtask codeowners`. Do not edit.\n\
             # Only paths that need the owner's review are listed.\n",
        );
        for area in self.area.iter().filter(|area| area.owner_review) {
            for path in &area.paths {
                let _ = writeln!(out, "/{path} {}", self.owner);
            }
        }
        for pattern in &self.owner_review_patterns {
            let _ = writeln!(out, "{pattern} {}", self.owner);
        }
        out
    }
}

/// Whether `path` is the file `prefix` or lies inside the folder `prefix`. A `*` in a prefix
/// stands for any run of characters inside one path segment, so `crates/loot-*/` is every crate
/// folder of the `loot` component.
fn matches(prefix: &str, path: &str) -> bool {
    if prefix.ends_with('/') {
        starts_with_glob(path, prefix)
    } else {
        path == prefix
    }
}

/// Whether `path` starts with `pattern`, where a `*` in the pattern matches zero or more
/// characters other than `/`.
fn starts_with_glob(path: &str, pattern: &str) -> bool {
    match pattern.split_once('*') {
        None => path.starts_with(pattern),
        Some((head, rest)) => {
            let Some(after) = path.strip_prefix(head) else {
                return false;
            };
            let segment_end = after.find('/').unwrap_or(after.len());
            (0..=segment_end)
                .any(|skip| after.is_char_boundary(skip) && starts_with_glob(&after[skip..], rest))
        }
    }
}

/// Paths that belong to no area.
pub fn unmapped<'a>(areas: &Areas, paths: &'a [String]) -> Vec<&'a str> {
    paths
        .iter()
        .map(String::as_str)
        .filter(|path| areas.area_of(path).is_none())
        .collect()
}

/// Arguments of `cargo xtask areas`.
#[derive(Debug, Args)]
pub struct AreasArgs {
    /// Look at the paths changed since this revision.
    #[arg(long, value_name = "REV")]
    base: String,
    /// Fail when the change touches more than one area.
    #[arg(long)]
    one: bool,
    /// The change is labelled `cross-cutting`, so more than one area is allowed.
    #[arg(long)]
    cross_cutting: bool,
}

/// Prints the areas a change touches and enforces the one-area rule.
pub fn run(args: &AreasArgs) -> Result<()> {
    let root = git::root()?;
    let areas = Areas::load(&root)?;
    let changed = git::all_changed_paths(&root, &args.base)?;
    let touched = areas.touched(&changed);
    for area in &touched {
        println!("{area}");
    }
    if args.one && !args.cross_cutting && touched.len() > 1 {
        bail!(
            "the change touches {} areas ({}). A change stays inside one area; \
             more needs the label `cross-cutting` and the owner's review.",
            touched.len(),
            touched.iter().copied().collect::<Vec<_>>().join(", ")
        );
    }
    Ok(())
}

/// Arguments of `cargo xtask codeowners`.
#[derive(Debug, Args)]
pub struct CodeownersArgs {
    /// Do not write; fail when the file is out of date.
    #[arg(long)]
    check: bool,
}

/// Writes or checks `.github/CODEOWNERS`.
pub fn run_codeowners(args: &CodeownersArgs) -> Result<()> {
    let root = git::root()?;
    let wanted = Areas::load(&root)?.codeowners();
    let path = root.join(".github/CODEOWNERS");
    if args.check {
        let found = std::fs::read_to_string(&path).unwrap_or_default();
        if found != wanted {
            bail!(".github/CODEOWNERS is out of date. Run `cargo xtask codeowners`.");
        }
        return Ok(());
    }
    std::fs::create_dir_all(root.join(".github"))?;
    std::fs::write(&path, wanted).context("cannot write .github/CODEOWNERS")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn areas(text: &str) -> Result<Areas> {
        let areas: Areas = toml::from_str(text)?;
        areas.check_overlaps()?;
        Ok(areas)
    }

    const SAMPLE: &str = r#"
        owner = "@someone"
        owner_review_patterns = ["**/*-contract/"]
        [[area]]
        name = "rules"
        owner_review = true
        paths = ["LEGAL.md"]
        [[area]]
        name = "a"
        paths = ["crates/a/"]
    "#;

    #[test]
    fn a_path_maps_to_its_area_and_a_stray_path_to_none() {
        let areas = areas(SAMPLE).unwrap();
        assert_eq!(areas.area_of("crates/a/x/src/lib.rs"), Some("a"));
        assert_eq!(areas.area_of("LEGAL.md"), Some("rules"));
        assert_eq!(areas.area_of("LEGAL.md.bak"), None);
        assert_eq!(areas.area_of("crates/ab/lib.rs"), None);
        let paths = ["stray.txt".to_owned(), "LEGAL.md".to_owned()];
        assert_eq!(unmapped(&areas, &paths), ["stray.txt"]);
    }

    #[test]
    fn a_lock_file_counts_as_an_area_only_without_a_manifest_of_its_workspace() {
        let text = format!(
            "{SAMPLE}\n[[area]]\nname = \"build\"\npaths = [\"Cargo.lock\", \"engine/Cargo.lock\"]\n"
        );
        let areas = areas(&text).unwrap();
        let touched = |changed: &[&str]| -> Vec<String> {
            let changed: Vec<String> = changed.iter().map(|path| (*path).to_owned()).collect();
            let found = areas.touched(&changed);
            found.into_iter().map(str::to_owned).collect()
        };
        assert_eq!(touched(&["crates/a/Cargo.toml", "Cargo.lock"]), ["a"]);
        assert_eq!(
            touched(&["crates/a/src/lib.rs", "Cargo.lock"]),
            ["a", "build"]
        );
        // The engine is built from crates of the root workspace, and not the other way round.
        assert_eq!(
            touched(&["crates/a/Cargo.toml", "engine/Cargo.lock"]),
            ["a"]
        );
        assert_eq!(
            touched(&["engine/Cargo.lock", "crates/a/src/lib.rs"]),
            ["a", "build"]
        );
    }

    #[test]
    fn a_star_stands_for_part_of_one_path_segment() {
        let text =
            format!("{SAMPLE}\n[[area]]\nname = \"c\"\npaths = [\"crates/c-*/\", \"crates/c/\"]\n");
        let areas = areas(&text).unwrap();
        assert_eq!(areas.area_of("crates/c-core/src/lib.rs"), Some("c"));
        assert_eq!(areas.area_of("crates/c-/Cargo.toml"), Some("c"));
        assert_eq!(areas.area_of("crates/c/Cargo.toml"), Some("c"));
        assert_eq!(areas.area_of("crates/cx/Cargo.toml"), None);
        assert_eq!(areas.area_of("crates/c-core"), None);
        assert_eq!(areas.area_of("crates/a/x.rs"), Some("a"));
    }

    #[test]
    fn a_pattern_inside_another_is_refused() {
        let text =
            format!("{SAMPLE}\n[[area]]\nname = \"b\"\npaths = [\"crates/*/\", \"crates/a/\"]\n");
        assert!(areas(&text).is_err());
    }

    #[test]
    fn overlapping_prefixes_are_refused() {
        let text = format!("{SAMPLE}\n[[area]]\nname = \"b\"\npaths = [\"crates/a/inner/\"]\n");
        assert!(areas(&text).is_err());
    }

    #[test]
    fn codeowners_lists_only_owner_review_paths() {
        let text = areas(SAMPLE).unwrap().codeowners();
        assert!(text.contains("/LEGAL.md @someone\n"));
        assert!(text.contains("**/*-contract/ @someone\n"));
        assert!(!text.contains("crates/a/"));
    }
}
