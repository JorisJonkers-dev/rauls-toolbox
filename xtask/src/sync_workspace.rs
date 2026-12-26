// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask sync-workspace --check`: the workspaces cannot share their settings, so
//! this compares them (docs/PLAN.md, section 8.4), and checks that every crate of the first two
//! inherits them: `version`, `edition` and `rust-version` always, `license` unless the crate
//! states a combined expression that still contains the workspace licence (several kernel
//! crates carry one on purpose, ADR 0048), and `publish` unless it is `false`. nvmod-rs checked
//! the version of every crate in its `scripts/repo_guards.py`.

use anyhow::{Context, Result, bail};
use toml::Table;

use crate::git;

/// Tables that must be equal in both workspace manifests.
const SAME: &[&[&str]] = &[
    &["workspace", "package"],
    &["workspace", "lints"],
    &["profile"],
];

/// The keys a crate must inherit from `[workspace.package]`, whatever else it says.
const ALWAYS_INHERITED: [&str; 3] = ["version", "edition", "rust-version"];

fn inherits(package: &Table, key: &str) -> bool {
    package
        .get(key)
        .and_then(toml::Value::as_table)
        .is_some_and(|table| table.get("workspace") == Some(&toml::Value::Boolean(true)))
}

/// Checks one crate manifest against the workspace licence. `path` names the manifest in
/// the problems. A manifest that does not parse, or has no `[package]`, is reported.
pub fn check_member(path: &str, manifest: &str, workspace_license: &str) -> Vec<String> {
    let Ok(table) = manifest.parse::<Table>() else {
        return vec![format!("{path}: is not valid TOML")];
    };
    let Some(package) = table.get("package").and_then(toml::Value::as_table) else {
        return vec![format!("{path}: has no [package]")];
    };
    let mut found = Vec::new();
    for key in ALWAYS_INHERITED {
        if !inherits(package, key) {
            found.push(format!(
                "{path}: must use `{key}.workspace = true` (the value lives in [workspace.package])"
            ));
        }
    }
    if !inherits(package, "license") {
        let own = package.get("license").and_then(toml::Value::as_str);
        let combined = own.is_some_and(|expression| {
            !expression.contains(" OR ")
                && expression
                    .split(" AND ")
                    .any(|term| term.trim() == workspace_license)
        });
        if !combined {
            found.push(format!(
                "{path}: must use `license.workspace = true`, or a combined expression that includes \
                 `{workspace_license}` joined by AND (docs/adr/0048-third-party-code.md)"
            ));
        }
    }
    let publish = package.get("publish");
    if !inherits(package, "publish") && publish != Some(&toml::Value::Boolean(false)) {
        found.push(format!(
            "{path}: must use `publish.workspace = true` or `publish = false`"
        ));
    }
    found
}

/// Compares two workspace manifests and returns what differs.
pub fn differences(root: &Table, engine: &Table) -> Vec<String> {
    let mut found = Vec::new();
    for path in SAME {
        if lookup(root, path) != lookup(engine, path) {
            found.push(format!(
                "[{}] differs between Cargo.toml and engine/Cargo.toml",
                path.join(".")
            ));
        }
    }
    let dependencies = |table: &Table| {
        lookup(table, &["workspace", "dependencies"])
            .and_then(toml::Value::as_table)
            .cloned()
            .unwrap_or_default()
    };
    let (root_deps, engine_deps) = (dependencies(root), dependencies(engine));
    for (name, spec) in &root_deps {
        if engine_deps.get(name).is_some_and(|other| other != spec) {
            found.push(format!(
                "dependency `{name}` is specified differently in the two workspaces"
            ));
        }
    }
    found
}

/// The settings of a crate that is a workspace alone, such as the window, and so has no workspace table to inherit from: its
/// key in the manifest, and the key in the root manifest that it must equal.
const APART_SAME: &[(&[&str], &[&str])] = &[
    (
        &["package", "edition"],
        &["workspace", "package", "edition"],
    ),
    (
        &["package", "license"],
        &["workspace", "package", "license"],
    ),
    (
        &["package", "publish"],
        &["workspace", "package", "publish"],
    ),
    (
        &["package", "rust-version"],
        &["workspace", "package", "rust-version"],
    ),
    (
        &["package", "version"],
        &["workspace", "package", "version"],
    ),
    // Without the table of Cargo's own lints: it is about `workspace-hack`, which these crates do not use.
    (&["lints", "rust"], &["workspace", "lints", "rust"]),
    (&["lints", "clippy"], &["workspace", "lints", "clippy"]),
    (&["profile", "dev"], &["profile", "dev"]),
    (&["profile", "ci"], &["profile", "ci"]),
];

/// The version that a dependency asks for, or `None` for a crate of this repository.
fn version_of(spec: &toml::Value) -> Option<&str> {
    spec.as_str()
        .or_else(|| spec.as_table()?.get("version")?.as_str())
}

/// Compares the manifest of a crate that is a workspace alone with the root manifest and returns what differs. The crate may
/// ask for other features of a dependency, but not for another version: what it shares with `raul` is compiled in both.
pub fn apart_differences(root: &Table, manifest: &str, own: &Table) -> Vec<String> {
    let mut found = Vec::new();
    for (key, shared) in APART_SAME {
        if lookup(own, key) != lookup(root, shared) {
            found.push(format!(
                "[{}] in {manifest} differs from [{}] in Cargo.toml",
                key.join("."),
                shared.join(".")
            ));
        }
    }
    let shared = lookup(root, &["workspace", "dependencies"]).and_then(toml::Value::as_table);
    for table in ["dependencies", "dev-dependencies", "build-dependencies"] {
        for (name, spec) in own
            .get(table)
            .and_then(toml::Value::as_table)
            .into_iter()
            .flatten()
        {
            let (here, root) = (
                version_of(spec),
                shared.and_then(|all| version_of(all.get(name)?)),
            );
            if here.is_some() && root.is_some() && here != root {
                found.push(format!(
                    "dependency `{name}` has another version in {manifest} than in Cargo.toml"
                ));
            }
        }
    }
    found
}

fn lookup<'a>(table: &'a Table, path: &[&str]) -> Option<&'a toml::Value> {
    let (first, rest) = path.split_first()?;
    let value = table.get(*first)?;
    if rest.is_empty() {
        Some(value)
    } else {
        lookup(value.as_table()?, rest)
    }
}

/// The names in `[workspace.dependencies]`, in the order the file lists them.
fn dependency_names(manifest: &str) -> Vec<&str> {
    manifest
        .lines()
        .skip_while(|line| line.trim() != "[workspace.dependencies]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('=').map(|(name, _)| name.trim()))
        .filter(|name| !name.is_empty() && !name.starts_with('#'))
        .collect()
}

/// Runs the comparison on the manifests of the repository.
pub fn run() -> Result<()> {
    let root = git::root()?;
    let read = |path: &str| -> Result<Table> {
        let text = std::fs::read_to_string(root.join(path))
            .with_context(|| format!("cannot read {path}"))?;
        text.parse::<Table>()
            .with_context(|| format!("{path} is not valid TOML"))
    };
    let mut found = differences(&read("Cargo.toml")?, &read("engine/Cargo.toml")?);
    for dir in crate::meta::APART {
        let path = format!("{dir}/Cargo.toml");
        found.extend(apart_differences(
            &read("Cargo.toml")?,
            &path,
            &read(&path)?,
        ));
    }
    for path in ["Cargo.toml", "engine/Cargo.toml"] {
        let text = std::fs::read_to_string(root.join(path))?;
        if !dependency_names(&text).is_sorted() {
            found.push(format!("[workspace.dependencies] in {path} is not sorted"));
        }
    }
    let license = read("Cargo.toml")?
        .get("workspace")
        .and_then(|workspace| workspace.get("package"))
        .and_then(|package| package.get("license"))
        .and_then(toml::Value::as_str)
        .unwrap_or_default()
        .to_owned();
    for workspace in crate::meta::load_all(&root)? {
        for member in &workspace.members {
            let path = format!("{}/Cargo.toml", member.dir);
            let text = std::fs::read_to_string(root.join(&path))
                .with_context(|| format!("cannot read {path}"))?;
            found.extend(check_member(&path, &text, &license));
        }
    }
    if found.is_empty() {
        return Ok(());
    }
    for difference in &found {
        eprintln!("refused: {difference}");
    }
    bail!("the workspaces are out of step");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(text: &str) -> Table {
        text.parse().unwrap()
    }

    const ROOT: &str = "[workspace.package]\nedition = \"2024\"\n[workspace.dependencies]\na = \"1\"\nb = \"2\"\n[profile.dev]\nopt-level = 1\n";

    fn member(extra: &str) -> String {
        format!(
            "[package]\nname = \"x\"\nversion.workspace = true\nedition.workspace = true\n\
             rust-version.workspace = true\npublish.workspace = true\n{extra}"
        )
    }

    #[test]
    fn a_crate_that_is_a_workspace_alone_repeats_the_settings_of_the_root_and_its_versions() {
        let root = table(
            "[workspace.package]\nedition = \"2024\"\nlicense = \"X\"\nversion = \"0\"\n[workspace.lints.rust]\nunsafe_code = \"forbid\"\n\
             [workspace.dependencies]\na = { version = \"1\", features = [\"x\"] }\nb = { path = \"crates/b\" }\n\
             [profile.dev]\nopt-level = 1\n[profile.debugging]\ndebug = true\n",
        );
        let window = |edition: &str, lint: &str, a: &str, level: u8| {
            table(&format!(
                "[package]\nname = \"w\"\nedition = \"{edition}\"\nlicense = \"X\"\nversion = \"0\"\n[lints.rust]\nunsafe_code = \"{lint}\"\n\
                 [dependencies]\na = \"{a}\"\nb = {{ path = \"../../crates/b\" }}\nown = \"9\"\n\
                 [profile.dev]\nopt-level = {level}\n"
            ))
        };
        let found = |edition, lint, a, level| {
            apart_differences(&root, "w/Cargo.toml", &window(edition, lint, a, level)).join("\n")
        };
        assert_eq!(found("2024", "forbid", "1", 1), "");
        assert!(found("2021", "forbid", "1", 1).contains("[package.edition]"));
        assert!(found("2024", "deny", "1", 1).contains("[lints.rust]"));
        assert!(found("2024", "forbid", "2", 1).contains("dependency `a`"));
        assert!(found("2024", "forbid", "1", 0).contains("[profile.dev]"));
        let mut old = window("2024", "forbid", "1", 1);
        old["package"]["version"] = "1".into();
        assert_eq!(
            apart_differences(&root, "w/Cargo.toml", &old),
            [
                "[package.version] in w/Cargo.toml differs from [workspace.package.version] in Cargo.toml"
            ]
        );
    }

    const MIT_COMBINED: &str = "license = \"GPL-3.0-only AND MIT\"\n";

    #[test]
    fn a_crate_that_inherits_everything_passes() {
        let text = member("license.workspace = true\n");
        assert_eq!(
            check_member("a/Cargo.toml", &text, "GPL-3.0-only"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_combined_licence_that_includes_the_workspace_licence_passes() {
        assert_eq!(
            check_member("a/Cargo.toml", &member(MIT_COMBINED), "GPL-3.0-only"),
            Vec::<String>::new()
        );
        let three = member("license = \"GPL-3.0-only AND GPL-3.0-or-later AND MIT\"\n");
        assert_eq!(
            check_member("a/Cargo.toml", &three, "GPL-3.0-only"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_licence_that_drops_the_workspace_licence_or_offers_a_choice_is_refused() {
        for license in ["MIT", "GPL-3.0-only OR MIT", "GPL-3.0-or-later AND MIT"] {
            let text = member(&format!("license = \"{license}\"\n"));
            let found = check_member("a/Cargo.toml", &text, "GPL-3.0-only");
            assert_eq!(found.len(), 1, "{license}");
            assert!(found[0].starts_with("a/Cargo.toml:"));
        }
        assert_eq!(
            check_member("a/Cargo.toml", &member(""), "GPL-3.0-only").len(),
            1
        );
    }

    #[test]
    fn version_edition_and_rust_version_must_be_inherited() {
        let text = "[package]\nname = \"x\"\nversion = \"1.0.0\"\nedition = \"2021\"\n\
                    license.workspace = true\npublish.workspace = true\n";
        let found = check_member("a/Cargo.toml", text, "GPL-3.0-only");
        assert_eq!(found.len(), 3);
        assert!(
            found
                .iter()
                .any(|line| line.contains("`version.workspace = true`"))
        );
        assert!(
            found
                .iter()
                .any(|line| line.contains("`edition.workspace = true`"))
        );
        assert!(
            found
                .iter()
                .any(|line| line.contains("`rust-version.workspace = true`"))
        );
    }

    #[test]
    fn publish_may_be_false_and_nothing_else() {
        let base = "[package]\nname = \"x\"\nversion.workspace = true\nedition.workspace = true\n\
                    rust-version.workspace = true\nlicense.workspace = true\n";
        let none = check_member("a/Cargo.toml", base, "GPL-3.0-only");
        assert_eq!(none.len(), 1);
        let false_ = format!("{base}publish = false\n");
        assert_eq!(
            check_member("a/Cargo.toml", &false_, "GPL-3.0-only"),
            Vec::<String>::new()
        );
        let true_ = format!("{base}publish = true\n");
        assert_eq!(
            check_member("a/Cargo.toml", &true_, "GPL-3.0-only").len(),
            1
        );
    }

    #[test]
    fn a_broken_manifest_is_reported() {
        assert_eq!(check_member("a/Cargo.toml", "[[", "GPL-3.0-only").len(), 1);
        assert_eq!(
            check_member("a/Cargo.toml", "x = 1\n", "GPL-3.0-only").len(),
            1
        );
    }

    #[test]
    fn dependency_names_keep_file_order() {
        assert_eq!(dependency_names(ROOT), ["a", "b"]);
        assert!(
            !dependency_names("[workspace.dependencies]\nb = \"1\"\na = \"1\"\n[profile.dev]\n")
                .is_sorted()
        );
    }

    #[test]
    fn equal_settings_with_different_dependency_sets_pass() {
        let engine = ROOT.replace("b = \"2\"", "c = \"3\"");
        assert_eq!(
            differences(&table(ROOT), &table(&engine)),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_different_profile_edition_or_shared_dependency_is_reported() {
        for (from, to) in [
            ("opt-level = 1", "opt-level = 2"),
            ("2024", "2021"),
            ("a = \"1\"", "a = \"1.5\""),
        ] {
            let engine = ROOT.replace(from, to);
            assert_eq!(
                differences(&table(ROOT), &table(&engine)).len(),
                1,
                "{from}"
            );
        }
    }
}
