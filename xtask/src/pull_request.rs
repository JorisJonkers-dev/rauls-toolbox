// SPDX-License-Identifier: GPL-3.0-only

//! Checks on a pull request as a whole: its title and its lock files.

use anyhow::{Result, bail};
use clap::Args;

use crate::areas::Areas;
use crate::{git, meta};

/// The change types a title may start with.
const TYPES: &[&str] = &[
    "feat", "fix", "perf", "refactor", "test", "docs", "build", "ci", "chore", "revert",
];
/// The types that describe a code change and so must name what they change.
const SCOPED: &[&str] = &["feat", "fix", "perf", "refactor", "test"];

/// Checks that a title is a conventional commit whose scope is a crate or an area.
pub fn check_title(title: &str, scopes: &[&str]) -> Result<(), String> {
    let (head, description) = title
        .split_once(": ")
        .ok_or("the title has no `type(scope): description` shape")?;
    if description.trim().is_empty() {
        return Err("the title has no description".to_owned());
    }
    let head = head.strip_suffix('!').unwrap_or(head);
    let (kind, scope) = match head.split_once('(') {
        Some((kind, rest)) => (
            kind,
            Some(rest.strip_suffix(')').ok_or("the scope is not closed")?),
        ),
        None => (head, None),
    };
    if !TYPES.contains(&kind) {
        return Err(format!(
            "`{kind}` is not a change type; use one of {}",
            TYPES.join(", ")
        ));
    }
    match scope {
        Some(scope) if scopes.contains(&scope) => Ok(()),
        Some(scope) => Err(format!("`{scope}` is not a crate or an area")),
        None if SCOPED.contains(&kind) => Err(format!(
            "a `{kind}` title names the crate it changes: `{kind}(crate): …`"
        )),
        None => Ok(()),
    }
}

/// Arguments of `cargo xtask title`.
#[derive(Debug, Args)]
pub struct TitleArgs {
    /// The title to check.
    title: String,
}

/// Checks a pull request title against the crates and areas of the repository.
pub fn run_title(args: &TitleArgs) -> Result<()> {
    let root = git::root()?;
    let areas = Areas::load(&root)?;
    let workspaces = meta::load_every(&root)?;
    let mut scopes: Vec<&str> = areas.names().collect();
    scopes.extend(
        workspaces
            .iter()
            .flat_map(|workspace| &workspace.members)
            .map(|member| member.name.as_str()),
    );
    if let Err(reason) = check_title(&args.title, &scopes) {
        bail!("{reason}. Example: `fix(nvdata-esm): accept an empty master list`.");
    }
    Ok(())
}

/// The folder of the workspace that a lock file belongs to: empty for the root workspace. Every other one is built from
/// crates of the root workspace. `None` for any other path. `LOCK_FILE` in `.github/scripts/claims.js` is the same list.
pub fn workspace_of(lock: &str) -> Option<&str> {
    if lock == "Cargo.lock" {
        return Some("");
    }
    let folder = lock.strip_suffix("/Cargo.lock")?;
    matches!(
        folder.split('/').collect::<Vec<_>>().as_slice(),
        ["engine" | "python"] | ["apps", "raul-desktop"] | ["fuzz", _] | ["crates", _, "fuzz"]
    )
    .then_some(folder)
}

/// Whether a path below the folder of a workspace is the manifest of the workspace or of a member.
/// Every other `Cargo.toml` belongs to a workspace with a lock file of its own: the fuzz targets and
/// some scripts. `MANIFESTS` in `.github/scripts/claims.js` is the same list.
fn is_member_manifest(path: &str) -> bool {
    matches!(
        path.split('/').collect::<Vec<_>>().as_slice(),
        ["Cargo.toml"] | ["xtask" | "workspace-hack", "Cargo.toml"] | ["crates", _, "Cargo.toml"]
    )
}

/// Whether a change also touches a manifest of the workspace that a lock file belongs to.
fn has_manifest(lock: &str, changed: &[String]) -> bool {
    let workspace = lock.strip_suffix("Cargo.lock").unwrap_or_default();
    changed
        .iter()
        .filter_map(|path| path.strip_prefix(workspace))
        .any(is_member_manifest)
}

/// The list of the feature pages, which `cargo xtask features` writes from the pages beside it.
const PAGE_INDEX: &str = "docs/features/INDEX.md";

/// Whether a change also touches a page that the list of the feature pages is written from.
fn has_page(changed: &[String]) -> bool {
    changed
        .iter()
        .filter(|path| *path != PAGE_INDEX)
        .any(|path| {
            path.strip_prefix("docs/features/")
                .is_some_and(|page| page.strip_suffix(".md").is_some())
        })
}

/// The changed paths that count for the scope of a change. The lock file of a workspace follows from its
/// manifests and from those of the root workspace, so it does not count when one of them changed too:
/// otherwise every Task that adds a crate would need the lock file in its Paths, and no two of them could
/// be claimed at once. The list of the feature pages follows from the pages in the same way.
/// `.github/scripts/claims.js` follows the same rule.
#[must_use]
pub fn without_explained_locks(changed: &[String]) -> Vec<String> {
    changed
        .iter()
        .filter(|path| match path.as_str() {
            PAGE_INDEX => !has_page(changed),
            lock if workspace_of(lock).is_some() => {
                !has_manifest(lock, changed) && !has_manifest("Cargo.lock", changed)
            }
            _ => true,
        })
        .cloned()
        .collect()
}

/// Decides whether the lock files a change touches are allowed to change.
///
/// A lock file may change only in a dependency change: one labelled `deps`, or one that also
/// changes the manifest of the same workspace.
pub fn check_locks(changed: &[String], deps_label: bool) -> Result<(), String> {
    if deps_label {
        return Ok(());
    }
    for lock in changed.iter().filter(|path| path.ends_with("Cargo.lock")) {
        if !has_manifest(lock, changed) {
            return Err(format!(
                "{lock} changed but no manifest of its workspace did. Lock files change only in a dependency change (label `deps`)."
            ));
        }
    }
    Ok(())
}

/// Arguments of `cargo xtask lock-diff`.
#[derive(Debug, Args)]
pub struct LockDiffArgs {
    /// Compare with the merge base of this revision.
    #[arg(long, value_name = "REV")]
    base: String,
    /// The change is labelled `deps`.
    #[arg(long)]
    deps_label: bool,
}

/// Checks the lock files changed since a revision.
pub fn run_lock_diff(args: &LockDiffArgs) -> Result<()> {
    let root = git::root()?;
    let changed = git::all_changed_paths(&root, &args.base)?;
    if let Err(reason) = check_locks(&changed, args.deps_label) {
        bail!("{reason}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCOPES: &[&str] = &["nvdata-esm", "docs"];

    #[test]
    fn titles_with_a_known_scope_pass() {
        for title in [
            "fix(nvdata-esm): accept an empty master list",
            "feat(nvdata-esm)!: drop a field",
            "docs: explain areas",
            "docs(docs): explain areas",
        ] {
            assert_eq!(check_title(title, SCOPES), Ok(()), "{title}");
        }
    }

    #[test]
    fn bad_titles_are_refused() {
        for title in [
            "Fix stuff",
            "fix: no scope",
            "fix(unknown-crate): thing",
            "update(nvdata-esm): thing",
            "fix(nvdata-esm): ",
            "fix(nvdata-esm: thing",
        ] {
            assert!(check_title(title, SCOPES).is_err(), "{title}");
        }
    }

    #[test]
    fn a_lock_change_needs_the_label_or_a_manifest_change_in_its_workspace() {
        let paths = |list: &[&str]| {
            list.iter()
                .map(|path| (*path).to_owned())
                .collect::<Vec<_>>()
        };
        assert!(check_locks(&paths(&["Cargo.lock", "src/a.rs"]), false).is_err());
        assert!(check_locks(&paths(&["Cargo.lock"]), true).is_ok());
        assert!(check_locks(&paths(&["Cargo.lock", "crates/a/Cargo.toml"]), false).is_ok());
        assert!(check_locks(&paths(&["engine/Cargo.lock", "crates/a/Cargo.toml"]), false).is_err());
        assert!(
            check_locks(
                &paths(&["engine/Cargo.lock", "engine/crates/x/Cargo.toml"]),
                false
            )
            .is_ok()
        );
        assert!(check_locks(&paths(&["src/a.rs"]), false).is_ok());
    }

    #[test]
    fn a_manifest_with_a_lock_file_of_its_own_explains_no_other_lock_file() {
        for manifest in [
            "fuzz/loot/Cargo.toml",
            "crates/nvdiag-core/fuzz/Cargo.toml",
            "scripts/loot/oracle/libloot-driver/Cargo.toml",
        ] {
            let changed = ["Cargo.lock".to_owned(), manifest.to_owned()];
            assert!(check_locks(&changed, false).is_err(), "{manifest}");
            assert_eq!(without_explained_locks(&changed), changed);
            let own = [
                manifest.to_owned(),
                manifest.replace("Cargo.toml", "Cargo.lock"),
            ];
            assert!(check_locks(&own, false).is_ok(), "{manifest}");
        }
    }

    #[test]
    fn a_manifest_of_the_root_workspace_explains_the_lock_file_of_every_workspace_in_the_scope_only()
     {
        let manifest = ["crates/a/Cargo.toml".to_owned()];
        for lock in [
            "engine/Cargo.lock",
            "apps/raul-desktop/Cargo.lock",
            "python/Cargo.lock",
            "fuzz/a/Cargo.lock",
            "crates/b/fuzz/Cargo.lock",
        ] {
            let changed = [lock.to_owned(), manifest[0].clone()];
            assert_eq!(without_explained_locks(&changed), manifest);
            // It still needs the label: nothing of that workspace says why its lock file changed.
            assert!(check_locks(&changed, false).is_err(), "{lock}");
            let own = [lock.to_owned(), lock.replace(".lock", ".toml")];
            assert_eq!(without_explained_locks(&own), own[1..]);
            let alone = [lock.to_owned(), "crates/a/src/lib.rs".to_owned()];
            assert_eq!(without_explained_locks(&alone), alone);
        }
        // Built from no crate of the repository.
        let other = ["scripts/a/Cargo.lock".to_owned(), manifest[0].clone()];
        assert_eq!(without_explained_locks(&other), other);
    }

    #[test]
    fn the_page_index_counts_only_without_a_page() {
        let count = |list: &[&str]| {
            let changed: Vec<String> = list.iter().map(|path| (*path).to_owned()).collect();
            without_explained_locks(&changed)
        };
        assert_eq!(
            count(&[PAGE_INDEX, "docs/features/a.md"]),
            ["docs/features/a.md"]
        );
        for other in [
            "docs/a.md",
            "docs/features/a.png",
            "crates/a/docs/features/a.md",
        ] {
            assert_eq!(count(&[PAGE_INDEX, other]), [PAGE_INDEX, other]);
        }
        assert_eq!(count(&[PAGE_INDEX]), [PAGE_INDEX]);
    }
}
