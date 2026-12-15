// SPDX-License-Identifier: GPL-3.0-only

//! The cheap, objective test rules of `docs/testing.md`, checked by `cargo xtask lint`.
//!
//! 1. Every crate has at least one test, unless its manifest gives a reason.
//! 2. Every crate that parses untrusted input has a fuzz target that names it, and every fuzz
//!    target names only crates that exist.
//! 3. A test that needs the player's game files sits in `tests/game_data*.rs` and has
//!    `game_data` in its name; such a file holds no other test.
//!
//! Coverage and mutation results are reported by the nightly run. They are not rules here.

use std::collections::BTreeSet;

use serde::Deserialize;

/// The generated crate that holds no code of its own.
const NO_TESTS_EXPECTED: &[&str] = &["workspace-hack"];

/// `[package.metadata.raul]` in a crate's manifest.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// The crate parses untrusted input and so needs a fuzz target.
    #[serde(default)]
    pub parser: bool,
    /// Why the crate has no test. Leave out when it has tests.
    #[serde(default)]
    pub no_tests: Option<String>,
    /// The crate's role in the architecture (`docs/architecture.md`).
    #[serde(default)]
    pub role: Option<crate::roles::Role>,
    /// The files of a service that may do input and output, relative to the crate folder.
    #[serde(default)]
    pub edge: Vec<String>,
}

#[derive(Deserialize)]
struct Manifest {
    package: Option<Package>,
}

#[derive(Deserialize)]
struct Package {
    metadata: Option<Metadata>,
}

#[derive(Deserialize)]
struct Metadata {
    raul: Option<Settings>,
}

/// Reads `[package.metadata.raul]` from the text of a manifest.
pub fn settings(manifest: &str) -> Result<Settings, String> {
    let manifest: Manifest = toml::from_str(manifest).map_err(|error| error.to_string())?;
    Ok(manifest
        .package
        .and_then(|package| package.metadata)
        .and_then(|metadata| metadata.raul)
        .unwrap_or_default())
}

/// The names of the test functions in a Rust file: the function after each `#[test]`.
#[must_use]
pub fn test_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut pending = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with("#[test]") || line.starts_with("#[tokio::test") {
            pending = true;
        }
        if pending && let Some(at) = line.find("fn ") {
            let name: String = line[at + 3..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            names.push(name);
            pending = false;
        }
    }
    names
}

fn has_tests(text: &str) -> bool {
    !test_names(text).is_empty() || text.contains("proptest!")
}

fn is_game_data_file(path: &str) -> bool {
    path.rsplit_once("/tests/")
        .is_some_and(|(_, file)| file.starts_with("game_data") && !file.contains('/'))
}

/// Whether a path is a fuzz target: a Rust file in `fuzz/<component>/fuzz_targets/` or in a
/// crate's own `crates/<package>/fuzz/fuzz_targets/` (docs/adr/0047-flat-crates-folder.md).
#[must_use]
pub fn is_fuzz_target(path: &str) -> bool {
    let below = path
        .strip_prefix("fuzz/")
        .and_then(|rest| rest.split_once('/'))
        .or_else(|| {
            path.strip_prefix("crates/")
                .and_then(|rest| rest.split_once('/'))
                .and_then(|(_, rest)| rest.strip_prefix("fuzz/").map(|rest| ("", rest)))
        })
        .map(|(_, rest)| rest);
    below.is_some_and(|rest| {
        rest.strip_prefix("fuzz_targets/").is_some_and(|name| {
            !name.contains('/')
                && std::path::Path::new(name)
                    .extension()
                    .is_some_and(|extension| extension == "rs")
        })
    })
}

/// Whether Rust text names the crate with this identifier (`loot_core` for `loot-core`): a path
/// `loot_core::...` that does not continue a longer name or path.
#[must_use]
pub fn names_crate(text: &str, ident: &str) -> bool {
    let wanted = format!("{ident}::");
    text.match_indices(&wanted).any(|(at, _)| {
        text[..at]
            .chars()
            .next_back()
            .is_none_or(|before| !(before.is_alphanumeric() || before == '_' || before == ':'))
    })
}

fn has_fuzz_target(name: &str, fuzz_targets: &[(String, String)]) -> bool {
    let ident = name.replace('-', "_");
    fuzz_targets
        .iter()
        .any(|(_, text)| names_crate(text, &ident))
}

/// Checks one crate. `files` holds the crate's tracked files, as paths relative to the
/// repository root, with their text; `fuzz_targets` holds every fuzz target of the repository
/// (see [`is_fuzz_target`]) with its text.
#[must_use]
pub fn check_crate(
    name: &str,
    dir: &str,
    manifest: &str,
    files: &[(String, String)],
    fuzz_targets: &[(String, String)],
) -> Vec<String> {
    let settings = match settings(manifest) {
        Ok(settings) => settings,
        Err(error) => return vec![format!("{dir}/Cargo.toml: {error}")],
    };
    let mut problems = Vec::new();
    let rust: Vec<&(String, String)> = files
        .iter()
        .filter(|(path, _)| {
            std::path::Path::new(path)
                .extension()
                .is_some_and(|found| found == "rs")
                && !path.contains("/fuzz/")
                && !path.starts_with("fuzz/")
        })
        .collect();
    let tested = rust.iter().any(|(_, text)| has_tests(text));
    match (&settings.no_tests, tested) {
        (None, false) if !NO_TESTS_EXPECTED.contains(&name) => problems.push(format!(
            "{dir}: `{name}` has no test. Add one, or give the reason as \
             `[package.metadata.raul] no_tests = \"...\"`"
        )),
        (Some(_), true) => problems.push(format!(
            "{dir}/Cargo.toml: `no_tests` is set, but `{name}` has tests; remove the setting"
        )),
        _ => {}
    }
    if settings.parser && !has_fuzz_target(name, fuzz_targets) {
        problems.push(format!(
            "{dir}: `{name}` is marked as a parser and no fuzz target names it; a target in \
             `fuzz/<component>/fuzz_targets/` or `crates/<package>/fuzz/fuzz_targets/` must call it, \
             or remove `parser = true`"
        ));
    }
    for (path, text) in rust {
        let in_game_data_file = is_game_data_file(path);
        for test in test_names(text) {
            let named = test.contains("game_data");
            if named && !in_game_data_file {
                problems.push(format!(
                    "{path}: test `{test}` needs game data by its name; move it to tests/game_data*.rs"
                ));
            }
            if !named && in_game_data_file {
                problems.push(format!(
                    "{path}: test `{test}` sits in a game-data file; put `game_data` in its name \
                     or move it"
                ));
            }
        }
    }
    problems
}

/// Roots of paths that a Rust file brings in by `use`, in order of appearance.
fn use_roots(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim_start();
            let rest = line.strip_prefix("pub ").unwrap_or(line);
            let rest = rest.strip_prefix("use ")?.trim_start_matches("::");
            let root: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            (!root.is_empty()).then_some(root)
        })
        .collect()
}

/// Checks one fuzz workspace: every path dependency of its manifest is a crate of this
/// repository, and every crate that one of its targets brings in by `use` is a dependency of the
/// manifest (or the standard library). `crates` holds the package names of both workspaces;
/// `targets` holds the workspace's fuzz target files with their text.
#[must_use]
pub fn check_fuzz_workspace(
    dir: &str,
    manifest: &str,
    crates: &BTreeSet<String>,
    targets: &[(String, String)],
) -> Vec<String> {
    let table: toml::Table = match toml::from_str(manifest) {
        Ok(table) => table,
        Err(error) => return vec![format!("{dir}/Cargo.toml: {error}")],
    };
    let mut problems = Vec::new();
    let mut declared: BTreeSet<String> = BTreeSet::new();
    for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
        let Some(deps) = table.get(section).and_then(toml::Value::as_table) else {
            continue;
        };
        for (key, value) in deps {
            declared.insert(key.replace('-', "_"));
            let Some(dependency) = value.as_table() else {
                continue;
            };
            if dependency.contains_key("path") {
                let package = dependency
                    .get("package")
                    .and_then(toml::Value::as_str)
                    .unwrap_or(key);
                if !crates.contains(package) {
                    problems.push(format!(
                        "{dir}/Cargo.toml: `{key}` points at a crate `{package}` that does not exist \
                         in this repository"
                    ));
                }
            }
        }
    }
    for (path, text) in targets {
        for root in use_roots(text) {
            if !matches!(
                root.as_str(),
                "std" | "core" | "alloc" | "crate" | "self" | "super"
            ) && !declared.contains(&root)
            {
                problems.push(format!(
                    "{path}: names `{root}`, which is neither a crate of this repository nor a \
                     dependency of {dir}/Cargo.toml"
                ));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: &str = "[package]\nname = \"x\"\n";
    const TEST: &str = "#[test]\nfn it_works() {}\n";

    fn files(entries: &[(&str, &str)]) -> Vec<(String, String)> {
        entries
            .iter()
            .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
            .collect()
    }

    #[test]
    fn a_crate_without_a_test_is_refused_unless_it_says_why() {
        let no_tests = files(&[("c/x/src/lib.rs", "pub fn f() {}\n")]);
        assert_eq!(check_crate("x", "c/x", PLAIN, &no_tests, &[]).len(), 1);
        let reason =
            "[package.metadata.raul]\nno_tests = \"binary shim; tested through raul-cli\"\n";
        assert_eq!(check_crate("x", "c/x", reason, &no_tests, &[]).len(), 0);
        assert_eq!(
            check_crate("workspace-hack", "c/x", PLAIN, &no_tests, &[]).len(),
            0
        );
    }

    #[test]
    fn a_stale_no_tests_reason_is_refused() {
        let tested = files(&[("c/x/src/lib.rs", TEST)]);
        let reason = "[package.metadata.raul]\nno_tests = \"none yet\"\n";
        assert_eq!(check_crate("x", "c/x", reason, &tested, &[]).len(), 1);
    }

    #[test]
    fn unit_tests_property_tests_and_integration_tests_count() {
        for (path, text) in [
            ("c/x/src/lib.rs", TEST),
            (
                "c/x/src/lib.rs",
                "proptest! { fn round_trip(x in 0..9) {} }",
            ),
            ("c/x/tests/api.rs", TEST),
        ] {
            assert_eq!(
                check_crate("x", "c/x", PLAIN, &files(&[(path, text)]), &[]).len(),
                0
            );
        }
    }

    fn target(path: &str, text: &str) -> Vec<(String, String)> {
        files(&[(path, text)])
    }

    const PARSER: &str = "[package.metadata.raul]\nparser = true\n";

    #[test]
    fn a_parser_needs_a_fuzz_target_that_names_it() {
        let own = files(&[("crates/c-x/src/lib.rs", TEST)]);
        let named = target(
            "fuzz/c/fuzz_targets/read.rs",
            "use c_x::read;\nfuzz_target!(|data: &[u8]| { let _ = read(data); });",
        );
        assert_eq!(check_crate("c-x", "crates/c-x", PARSER, &own, &[]).len(), 1);
        assert_eq!(
            check_crate("c-x", "crates/c-x", PARSER, &own, &named).len(),
            0
        );
        // Any fuzz workspace counts, not only the one named like the component.
        let elsewhere = target("fuzz/d/fuzz_targets/read.rs", "fn f() { c_x::read(&[]); }");
        assert_eq!(
            check_crate("c-x", "crates/c-x", PARSER, &own, &elsewhere).len(),
            0
        );
        // A target of another crate, or a crate whose name only starts like it, is not a name.
        let other = target(
            "fuzz/c/fuzz_targets/read.rs",
            "use c_xy::read;\nuse other::c_x::read;\nfn f() { not_c_x::read(); }",
        );
        assert_eq!(
            check_crate("c-x", "crates/c-x", PARSER, &own, &other).len(),
            1
        );
        // A crate that is not marked needs no target.
        assert_eq!(check_crate("c-x", "crates/c-x", PLAIN, &own, &[]).len(), 0);
    }

    #[test]
    fn fuzz_targets_are_found_in_the_two_accepted_places() {
        assert!(is_fuzz_target("fuzz/loot/fuzz_targets/condition.rs"));
        assert!(is_fuzz_target(
            "crates/loot-core/fuzz/fuzz_targets/condition.rs"
        ));
        assert!(!is_fuzz_target("fuzz/loot/seeds/condition/00"));
        assert!(!is_fuzz_target("fuzz/loot/fuzz_targets/data.txt"));
        assert!(!is_fuzz_target("crates/loot-core/src/fuzz_targets/a.rs"));
        assert!(!is_fuzz_target("fuzz/fuzz_targets/a.rs"));
        assert!(!is_fuzz_target("crates/loot-core/fuzz/Cargo.toml"));
    }

    #[test]
    fn a_fuzz_workspace_names_only_crates_that_exist() {
        let crates: BTreeSet<String> = ["c-x".to_owned()].into();
        let manifest =
            "[dependencies]\nlibfuzzer-sys = \"0.4\"\nc-x = { path = \"../../crates/c-x\" }\n";
        let good = target(
            "fuzz/c/fuzz_targets/a.rs",
            "use libfuzzer_sys::fuzz_target;\nuse c_x::read;\nuse std::io::Cursor;\n",
        );
        assert_eq!(
            check_fuzz_workspace("fuzz/c", manifest, &crates, &good),
            Vec::<String>::new()
        );
        // A target that names a crate the manifest does not declare (a renamed or removed one).
        let renamed = target("fuzz/c/fuzz_targets/a.rs", "use c_old::read;\n");
        let problems = check_fuzz_workspace("fuzz/c", manifest, &crates, &renamed);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("fuzz/c/fuzz_targets/a.rs") && problems[0].contains("c_old"));
        // A manifest whose path dependency names a crate that is gone.
        let gone: BTreeSet<String> = BTreeSet::new();
        let problems = check_fuzz_workspace("fuzz/c", manifest, &gone, &good);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("`c-x`"));
    }

    #[test]
    fn tests_that_need_the_game_and_their_files_go_together() {
        let stray = files(&[("c/x/tests/api.rs", "#[test]\nfn game_data_loads() {}\n")]);
        assert_eq!(check_crate("x", "c/x", PLAIN, &stray, &[]).len(), 1);
        let mixed = files(&[("c/x/tests/game_data_smoke.rs", TEST)]);
        assert_eq!(check_crate("x", "c/x", PLAIN, &mixed, &[]).len(), 1);
        let right = files(&[(
            "c/x/tests/game_data_smoke.rs",
            "#[test]\nfn game_data_loads() {}\n",
        )]);
        assert_eq!(check_crate("x", "c/x", PLAIN, &right, &[]).len(), 0);
    }

    #[test]
    fn unknown_settings_are_refused() {
        let unknown = "[package.metadata.raul]\nparsers = true\n";
        assert_eq!(check_crate("x", "c/x", unknown, &[], &[]).len(), 1);
    }
}
