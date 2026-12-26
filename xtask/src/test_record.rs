// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask deps`, the part about the ownership record for tests: no release build can take it (docs/PLAN.md, section 7,
//! point 6).
//!
//! That record counts for every game, so a program that takes it does not ask whether the player owns one. Two things keep
//! it out of a release, and each is enough. It is behind a feature that only `dev-dependencies` ask for, and what those ask
//! for is in no program that `cargo build` makes. And the code behind the feature is only there with debug assertions, for
//! the case that a release is built together with the tests.
//!
//! The rules here look at both, in every file that git knows: in each `Cargo.toml`, `.cargo/config.toml` and `mise.toml`
//! for the feature outside `dev-dependencies` and for debug assertions in a profile that is not of `dev` or `test`; in
//! `.github/` for a command line or a variable that asks for either; and in the source of the crate for code that is behind
//! the feature alone. They read text and build nothing, so a command that somebody types is out of their reach.

use std::path::Path;

use anyhow::{Context, Result};

use crate::git;

/// The crate that has the record for tests.
const CRATE: &str = "nvplay-ownership";
/// The feature behind which it is.
const FEATURE: &str = "test-record";
/// What a release build does not have.
const ASSERTIONS: &str = "debug-assertions";
/// A feature that asks for no other one.
const NOTHING: toml::Value = toml::Value::Array(Vec::new());
/// The condition that all code of the record has.
const BOTH: &str = "all(feature = \"test-record\", debug_assertions)";

/// Everything wrong with the files of the repository.
pub fn check(root: &Path) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    for path in git::tracked_paths(root)? {
        let settings = ["Cargo.toml", ".cargo/config.toml", "mise.toml"];
        let is_settings = settings.iter().any(|name| path.ends_with(name));
        let is_run_by_ci = path.starts_with(".github/");
        let is_rust = Path::new(&path)
            .extension()
            .is_some_and(|kind| kind == "rs");
        let is_source = is_rust && path.starts_with(&format!("crates/{CRATE}/"));
        if !(is_settings || is_run_by_ci || is_source) {
            continue;
        }
        // A file that is gone from the working tree is in no build.
        let Ok(text) = std::fs::read_to_string(root.join(&path)) else {
            continue;
        };
        let found = if is_settings {
            let table: toml::Table = text
                .parse()
                .with_context(|| format!("{path} cannot be read"))?;
            in_settings(&table)
        } else if is_run_by_ci {
            in_ci(&text)
        } else {
            in_source(&text)
        };
        let found = found.into_iter();
        problems.extend(found.map(|problem| format!("{path}: {problem}")));
    }
    Ok(problems)
}

/// Everything wrong with a manifest, or with the settings of Cargo or mise.
fn in_settings(settings: &toml::Table) -> Vec<String> {
    let mut problems = Vec::new();
    let package = settings
        .get("package")
        .and_then(|package| package.get("name"));
    let is_its_own = package.and_then(toml::Value::as_str) == Some(CRATE);
    let mut settings = settings.clone();
    if is_its_own {
        // The one place that says that there is such a feature. With another name nothing here would find it.
        let features = settings
            .get_mut("features")
            .and_then(toml::Value::as_table_mut);
        if features.and_then(|features| features.remove(FEATURE)) != Some(NOTHING) {
            problems.push(format!(
                "`{CRATE}` has no feature `{FEATURE}` that asks for nothing else; the rules about the ownership record for \
                 tests need it"
            ));
        }
    }
    // What only tests have: for every system, and for one. Anything else of that name is a crate.
    settings.remove("dev-dependencies");
    let targets = settings
        .get_mut("target")
        .and_then(toml::Value::as_table_mut);
    for (_, target) in targets.into_iter().flatten() {
        if let Some(target) = target.as_table_mut() {
            target.remove("dev-dependencies");
        }
    }
    let profiles = settings.get("profile").and_then(toml::Value::as_table);
    for (name, profile) in profiles.into_iter().flatten() {
        if is_for_release(name, profiles) && has_assertions(profile) {
            problems.push(format!(
                "the profile `{name}` has `{ASSERTIONS}`, and with them a release takes the ownership record for tests"
            ));
        }
    }
    asks(&toml::Value::Table(settings), "", &mut problems);
    problems
}

/// Whether a text names the feature: alone, as that of a crate, or in a command line.
fn names_it(text: &str) -> bool {
    text.split(|letter: char| !letter.is_ascii_alphanumeric() && !"-_".contains(letter))
        .any(|word| word == FEATURE)
}

/// Whether a text hands the debug assertions to the compiler in one of its two ways, or sets the variable of a profile.
fn switches_assertions(text: &str) -> bool {
    let text = text.to_ascii_lowercase().replace('_', "-");
    text.contains(ASSERTIONS)
}

/// Finds the feature, and what switches the debug assertions on for more than one profile.
fn asks(value: &toml::Value, at: &str, problems: &mut Vec<String>) {
    match value {
        toml::Value::Table(table) => {
            for (key, value) in table {
                let inside = if at.is_empty() {
                    key.clone()
                } else {
                    format!("{at}.{key}")
                };
                if names_it(key) {
                    problems.push(refused(&inside));
                }
                if switches_assertions(key) && key != ASSERTIONS {
                    problems.push(switched(&inside));
                }
                asks(value, &inside, problems);
            }
        }
        toml::Value::Array(all) => all.iter().for_each(|value| asks(value, at, problems)),
        toml::Value::String(text) if names_it(text) => problems.push(refused(at)),
        toml::Value::String(text) if switches_assertions(text) => problems.push(switched(at)),
        _ => {}
    }
}

fn refused(at: &str) -> String {
    format!(
        "`{at}` asks for the feature `{FEATURE}` of `{CRATE}`; only `dev-dependencies` may, because a program with it does \
         not ask whether the player owns the game"
    )
}

fn switched(at: &str) -> String {
    format!(
        "`{at}` switches `{ASSERTIONS}` on for every build, and with them a release takes the ownership record for tests"
    )
}

/// Whether what is built with this profile can be a release. A profile that comes from no other one counts as one.
fn is_for_release<'a>(mut name: &'a str, profiles: Option<&'a toml::Table>) -> bool {
    let parent = |name: &str| profiles?.get(name)?.get("inherits")?.as_str();
    // A chain that is longer than the list of the profiles goes round.
    for _ in 0..=profiles.map_or(0, toml::Table::len) {
        if ["dev", "test"].contains(&name) {
            return false;
        }
        match parent(name) {
            Some(next) => name = next,
            None => return true,
        }
    }
    true
}

/// Whether a profile, or what it says about one package, switches the debug assertions on.
fn has_assertions(profile: &toml::Value) -> bool {
    let table = profile.as_table().into_iter().flatten();
    let mut lines = table.map(|(key, value)| {
        (key == ASSERTIONS && value.as_bool() != Some(false)) || has_assertions(value)
    });
    lines.any(|switches| switches)
}

/// Everything wrong with a file of the CI, where a build can ask for a feature on its command line.
fn in_ci(text: &str) -> Vec<String> {
    let lines = text.lines().map(str::trim);
    let lines = lines.filter(|line| !line.starts_with('#'));
    let problem = |line: &str| {
        if names_it(line) {
            Some(refused(line))
        } else {
            switches_assertions(line).then(|| switched(line))
        }
    };
    lines.filter_map(problem).collect()
}

/// Everything wrong with a source file of the crate: whatever is behind the feature needs the debug assertions too.
fn in_source(text: &str) -> Vec<String> {
    let feature = format!("feature = \"{FEATURE}\"");
    let code = |line: &'_ str| {
        line.split("//")
            .next()
            .unwrap_or_default()
            .trim()
            .to_owned()
    };
    let lines = text.lines().map(code);
    let lines = lines.filter(|line| line.contains(&feature));
    let open = lines.filter(|line| !line.contains(BOTH));
    open.map(|line| {
        format!(
            "`{line}` can be in a release that is built together with the tests; write `{BOTH}`"
        )
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(settings: &str) -> Vec<String> {
        in_settings(&settings.parse().unwrap())
    }

    #[test]
    fn the_repository_keeps_the_record_for_tests_out_of_a_release() {
        let root = git::root().unwrap();
        assert_eq!(check(&root).unwrap(), [""; 0]);
    }

    #[test]
    fn a_test_may_ask_for_the_record_and_its_crate_may_have_it() {
        for settings in [
            "[features]\ntest-record = []\n[package]\nname = \"nvplay-ownership\"",
            "[dev-dependencies]\nnvplay-ownership = { path = \"x\", features = [\"test-record\"] }",
            "[target.'cfg(unix)'.dev-dependencies]\nnvplay-ownership = { features = [\"test-record\"] }",
        ] {
            assert_eq!(problems(settings), [""; 0], "{settings}");
        }
    }

    #[test]
    fn a_made_up_release_that_asks_for_the_record_is_refused_in_every_way_to_ask() {
        for settings in [
            "[dependencies]\nnvplay-ownership = { path = \"x\", features = [\"test-record\"] }",
            "[dependencies.owned]\npackage = \"nvplay-ownership\"\nfeatures = [\"test-record\"]",
            "[build-dependencies]\nnvplay-ownership = { features = [\"test-record\"] }",
            "[dependencies.dev-dependencies]\npackage = \"nvplay-ownership\"\nfeatures = [\"test-record\"]",
            "[target.'cfg(unix)'.dependencies]\nnvplay-ownership = { features = [\"test-record\"] }",
            "[workspace.dependencies]\nnvplay-ownership = { features = [\"test-record\"] }",
            "[features]\nquick = [\"nvplay-ownership/test-record\"]",
            "[features]\nquick = [\"nvplay-ownership?/test-record\"]",
            "[features]\ndefault = [\"test-record\"]\ntest-record = []\n[package]\nname = \"nvplay-ownership\"",
            "[alias]\nquick = \"build --release --features nvplay-ownership/test-record\"",
            "[tasks.quick]\nrun = \"cargo build --release --features=test-record\"",
            // Another crate that has a feature of this name hands it on.
            "[features]\ntest-record = []\n[package]\nname = \"nvengine\"",
        ] {
            let found = problems(settings);
            assert_eq!(found.len(), 1, "{settings}: {found:?}");
            assert!(
                found[0].contains("only `dev-dependencies` may"),
                "{found:?}"
            );
        }
    }

    #[test]
    fn a_feature_with_another_name_does_not_get_past_the_rules() {
        for features in [
            "",
            "[features]\nother = []",
            "[features]\ntest-record = [\"serde\"]",
        ] {
            let manifest = format!("{features}\n[package]\nname = \"nvplay-ownership\"");
            let found = problems(&manifest);
            assert_eq!(found.len(), 1, "{manifest}: {found:?}");
            assert!(
                found[0].contains("has no feature `test-record`"),
                "{found:?}"
            );
        }
    }

    #[test]
    fn a_made_up_release_with_debug_assertions_is_refused() {
        for settings in [
            "[profile.release]\ndebug-assertions = true",
            "[profile.release.package.nvplay-ownership]\ndebug-assertions = true",
            "[profile.dist]\ninherits = \"release\"\ndebug-assertions = true",
            "[profile.dist]\ninherits = \"thin\"\ndebug-assertions = true\n[profile.thin]\ninherits = \"release\"",
            "[profile.round]\ninherits = \"round\"\ndebug-assertions = true",
            "[build]\nrustflags = [\"-Cdebug-assertions=on\"]",
            "[build]\nrustflags = [\"--cfg\", \"debug_assertions\"]",
            "[env]\nCARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS = \"true\"",
        ] {
            assert_eq!(problems(settings).len(), 1, "{settings}");
        }
        for settings in [
            "[profile.release]\ndebug-assertions = false",
            "[profile.ci]\ninherits = \"dev\"\ndebug-assertions = true",
            "[profile.dev]\ndebug-assertions = true",
        ] {
            assert_eq!(problems(settings), [""; 0], "{settings}");
        }
    }

    #[test]
    fn the_command_lines_of_the_ci_and_the_source_are_looked_at() {
        let line = "run: cargo build --release --features nvplay-ownership/test-record";
        assert_eq!(in_ci(line).len(), 1);
        let line = "CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS: true";
        assert_eq!(in_ci(line).len(), 1);
        assert_eq!(in_ci("# test-record is for tests"), [""; 0]);
        let good = "#[cfg(all(feature = \"test-record\", debug_assertions))]";
        assert_eq!(in_source(good), [""; 0]);
        for bad in [
            "#[cfg(feature = \"test-record\")]",
            "#[cfg(any(feature = \"test-record\", debug_assertions))]",
            "#[cfg(feature = \"test-record\")] // not all(feature = \"test-record\", debug_assertions)",
        ] {
            assert_eq!(in_source(bad).len(), 1, "{bad}");
        }
    }
}
