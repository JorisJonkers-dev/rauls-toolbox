// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! What kind of build this is, decided once, when it is built (ADR-0026, decision 6).
//!
//! A **release build** is one the release workflow made: it sets `RAUL_RELEASE_BUILD` while it compiles. Every other
//! build, such as one made from a local checkout with `cargo build`, is a **development build**. A development build
//! shows as one wherever its version shows, with the commit it was built from, and it offers neither a Toolbox update
//! nor an engine update. The decision is a constant of the program, not a setting and not something looked up at run
//! time, so it cannot drift from the binary it describes.

use schemars::JsonSchema;
use serde::Serialize;

/// The variable only the release workflow sets while it builds.
pub const RELEASE_VARIABLE: &str = "RAUL_RELEASE_BUILD";

/// The commit this build was made from, shortened; `unknown` when the source was not a git checkout.
const COMMIT: &str = env!("RAUL_COMMIT");

/// Whether `value`, the build-time variable, marks a release build: set, and not empty, `0` or `false`.
#[must_use]
pub fn marks_release(value: Option<&str>) -> bool {
    value.is_some_and(|v| !matches!(v.trim(), "" | "0" | "false"))
}

/// Whether this program is a development build.
#[must_use]
pub fn development() -> bool {
    !marks_release(option_env!("RAUL_RELEASE_BUILD"))
}

/// The commit this build was made from, shortened.
#[must_use]
pub fn commit() -> &'static str {
    COMMIT
}

/// How a version shows: itself for a release, and for a development build "local development build" with its commit.
#[must_use]
pub fn label_for(version: &str, development: bool, commit: &str) -> String {
    match (development, commit) {
        (false, _) => version.to_owned(),
        (true, "unknown" | "") => format!("{version} (local development build)"),
        (true, c) => format!("{version} (local development build, commit {c})"),
    }
}

/// How the version of this program shows, from the version in `Cargo.toml`.
#[must_use]
pub fn label() -> String {
    label_for(env!("CARGO_PKG_VERSION"), development(), commit())
}

/// What this build is, for a program that reads it: the document of `raul version --json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Build {
    /// The plain version of Raul.
    pub raul: String,
    /// Whether it is a local development build, which has no updates.
    pub development: bool,
    /// The commit that it was built from, shortened, or `unknown`.
    pub commit: String,
}

impl Build {
    /// What this program is.
    #[must_use]
    pub fn this() -> Self {
        Self {
            raul: env!("CARGO_PKG_VERSION").to_owned(),
            development: development(),
            commit: commit().to_owned(),
        }
    }
}

/// How the version of the engine shows: itself for a release, and for a development build "built from source".
#[must_use]
pub fn engine_label_for(version: &str, development: bool) -> String {
    if development {
        format!("{version} (built from source)")
    } else {
        version.to_owned()
    }
}

/// Why a development build offers no update, in the words the System page and `raul update` say.
pub const NO_UPDATES: &str = "This is a local development build, made from a checkout, so it is not updated. Updates are for release builds: install a release to get them.";

/// Why a development build offers no engine update.
pub const NO_ENGINE_UPDATES: &str = "This is a local development build: the engine is built from source with it, so engine updates are not offered.";

#[cfg(test)]
mod tests {
    use super::*;
    use raul_testkit::{covers, ids};

    #[test]
    fn only_a_set_and_meant_variable_marks_a_release() {
        assert!(!marks_release(None));
        for off in ["", " ", "0", "false"] {
            assert!(!marks_release(Some(off)), "{off:?}");
        }
        for on in ["1", "true", "yes"] {
            assert!(marks_release(Some(on)), "{on:?}");
        }
    }

    #[test]
    fn a_release_shows_its_version_and_a_development_build_says_what_it_is() {
        assert_eq!(label_for("0.2.0", false, "abc1234"), "0.2.0");
        assert_eq!(
            label_for("0.0.0", true, "abc1234"),
            "0.0.0 (local development build, commit abc1234)"
        );
        assert_eq!(
            label_for("0.0.0", true, "unknown"),
            "0.0.0 (local development build)"
        );
    }

    #[test]
    fn the_engine_of_a_development_build_is_built_from_source() {
        assert_eq!(engine_label_for("0.25.0", false), "0.25.0");
        assert_eq!(
            engine_label_for("0.25.0", true),
            "0.25.0 (built from source)"
        );
    }

    #[test]
    fn the_document_names_the_version_the_kind_of_build_and_its_commit() {
        covers(&[ids::cli::commands::VERSION_JSON]);
        let document = serde_json::to_value(Build::this()).unwrap();
        assert_eq!(
            document,
            serde_json::json!({
                "raul": env!("CARGO_PKG_VERSION"),
                "development": development(),
                "commit": commit(),
            })
        );
    }

    #[test]
    fn this_test_program_is_a_development_build_with_a_commit() {
        // Tests run without the release workflow's variable.
        assert!(development());
        assert_ne!(commit(), "");
        assert!(label().contains("local development build"), "{}", label());
    }
}
