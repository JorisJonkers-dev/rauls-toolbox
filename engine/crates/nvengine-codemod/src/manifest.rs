// SPDX-License-Identifier: GPL-3.0-only

//! The manifest a code mod ships: `mod.toml` next to its program.

use std::fmt;

use serde::Deserialize;

use crate::budget::Budget;

/// Something the host does for a mod only when the player's policy grants it.
///
/// A permission is added together with the first host function that needs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Permission {
    /// Write lines to the developer log.
    Log,
}

/// The sandbox technology a mod's program needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RuntimeKind {
    /// A WebAssembly component built against the WIT interface.
    Component,
    /// A Luau script.
    Luau,
}

/// A version of the mod interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct InterfaceVersion {
    /// Changes when a function is removed or changed.
    pub major: u32,
    /// Changes when a function is added.
    pub minor: u32,
    /// Changes for a correction that changes no function.
    pub patch: u32,
}

impl InterfaceVersion {
    /// The version this host implements.
    pub const HOST: Self = {
        let (major, minor, patch) = nvengine_modsdk::INTERFACE_VERSION;
        Self {
            major,
            minor,
            patch,
        }
    };

    /// Reads `major.minor.patch`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.').map(|part| {
            (!part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
                .then(|| part.parse::<u32>().ok())
                .flatten()
        });
        let version = Self {
            major: parts.next()??,
            minor: parts.next()??,
            patch: parts.next()??,
        };
        parts.next().is_none().then_some(version)
    }

    /// Whether a host of this version can run a mod built for `wanted`.
    ///
    /// The major version must match. The mod's minor version must not be newer than the
    /// host's. While the major version is 0, the minor version must match exactly.
    #[must_use]
    pub fn runs(self, wanted: Self) -> bool {
        if self.major != wanted.major {
            return false;
        }
        if self.major == 0 {
            self.minor == wanted.minor
        } else {
            wanted.minor <= self.minor
        }
    }
}

impl fmt::Display for InterfaceVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl<'de> Deserialize<'de> for InterfaceVersion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::parse(&text).ok_or_else(|| {
            serde::de::Error::custom(format!("`{text}` is not a version like 0.1.0"))
        })
    }
}

/// The manifest of a code mod.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// The mod's id: lower case letters, digits and `-`.
    pub id: String,
    /// The mod's name, as shown to the player.
    pub name: String,
    /// The mod's own version, as its author writes it.
    pub version: String,
    /// The SPDX expression of the mod's licence. It must be compatible with GPL-3.0.
    pub license: String,
    /// The version of the mod interface the mod was built for.
    pub interface: InterfaceVersion,
    /// The sandbox technology the program needs.
    pub runtime: RuntimeKind,
    /// The file name of the program, next to the manifest.
    pub program: String,
    /// The permissions the mod asks for.
    #[serde(default)]
    pub permissions: Vec<Permission>,
    /// The budget the mod asks for. The host never gives more than its policy allows.
    #[serde(default)]
    pub budget: Option<Budget>,
}

/// A rule a manifest breaks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestProblem {
    /// The text is not a manifest.
    Unreadable(String),
    /// The id is empty or holds a character other than a lower case letter, a digit or `-`.
    BadId(String),
    /// The licence is not on the list of GPL-3.0-compatible licences.
    License(String),
    /// The program is not a plain file name.
    BadProgram(String),
    /// A permission is listed twice.
    DuplicatePermission(Permission),
}

impl fmt::Display for ManifestProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(message) => write!(f, "the manifest cannot be read: {message}"),
            Self::BadId(id) => write!(f, "`{id}` is not a mod id"),
            Self::License(license) => write!(
                f,
                "the licence `{license}` is not known to be compatible with GPL-3.0; code mods \
                 must be"
            ),
            Self::BadProgram(program) => write!(f, "`{program}` is not a plain file name"),
            Self::DuplicatePermission(permission) => {
                write!(f, "the permission {permission:?} is listed twice")
            }
        }
    }
}

/// The licences a code mod may state. Each is compatible with GPL-3.0. A licence is added only
/// after checking that it is; the list matches the allow-list in `deny.toml`.
const COMPATIBLE_LICENSES: &[&str] = &[
    "0BSD",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "BSL-1.0",
    "CC0-1.0",
    "GPL-3.0-only",
    "GPL-3.0-or-later",
    "ISC",
    "MIT",
    "MIT-0",
    "MPL-2.0",
    "Unlicense",
    "Zlib",
];

/// Whether an SPDX expression names only licences compatible with GPL-3.0.
///
/// `A OR B` is accepted when one side is; `A AND B` when both are. Anything else, such as an
/// exception clause or brackets, is refused: a person checks it and extends the list.
#[must_use]
pub fn license_is_compatible(expression: &str) -> bool {
    let known = |id: &str| COMPATIBLE_LICENSES.contains(&id.trim());
    if expression.contains('(') || expression.contains(" WITH ") {
        return false;
    }
    expression
        .split(" OR ")
        .any(|side| !side.trim().is_empty() && side.split(" AND ").all(known))
}

/// Reads a manifest and checks it. Returns every problem found.
///
/// # Errors
///
/// Returns the problems when the text is not a manifest or the manifest breaks a rule.
pub fn parse_manifest(text: &str) -> Result<Manifest, Vec<ManifestProblem>> {
    let manifest: Manifest = toml::from_str(text)
        .map_err(|error| vec![ManifestProblem::Unreadable(error.message().to_owned())])?;
    let mut problems = Vec::new();
    let id_ok = !manifest.id.is_empty()
        && manifest
            .id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if !id_ok {
        problems.push(ManifestProblem::BadId(manifest.id.clone()));
    }
    if !license_is_compatible(&manifest.license) {
        problems.push(ManifestProblem::License(manifest.license.clone()));
    }
    let program = &manifest.program;
    if program.is_empty() || program.starts_with('.') || program.contains(['/', '\\', ':']) {
        problems.push(ManifestProblem::BadProgram(program.clone()));
    }
    let mut seen = Vec::new();
    for permission in &manifest.permissions {
        if seen.contains(permission) {
            problems.push(ManifestProblem::DuplicatePermission(*permission));
        }
        seen.push(*permission);
    }
    if problems.is_empty() {
        Ok(manifest)
    } else {
        Err(problems)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = r#"
id = "made-up-mod"
name = "Made-up mod"
version = "1.0.0"
license = "GPL-3.0-or-later"
interface = "0.1.0"
runtime = "component"
program = "made_up.wasm"
permissions = ["log"]
"#;

    #[test]
    fn a_complete_manifest_reads() {
        let manifest = parse_manifest(MANIFEST).expect("a manifest");
        assert_eq!(manifest.id, "made-up-mod");
        assert_eq!(
            manifest.interface,
            InterfaceVersion {
                major: 0,
                minor: 1,
                patch: 0
            }
        );
        assert_eq!(manifest.runtime, RuntimeKind::Component);
        assert_eq!(manifest.permissions, [Permission::Log]);
        assert_eq!(manifest.budget, None);
    }

    #[test]
    fn unknown_keys_and_unknown_permissions_are_refused() {
        for extra in [
            "colour = \"red\"\n",
            "permissions = [\"log\", \"network\"]\n",
        ] {
            let text = MANIFEST.replace("permissions = [\"log\"]\n", extra);
            assert!(matches!(
                parse_manifest(&text).expect_err("refused")[..],
                [ManifestProblem::Unreadable(_)]
            ));
        }
    }

    #[test]
    fn every_broken_rule_is_reported_together() {
        let text = MANIFEST
            .replace("made-up-mod", "Made Up")
            .replace("GPL-3.0-or-later", "Proprietary")
            .replace("made_up.wasm", "../made_up.wasm")
            .replace("[\"log\"]", "[\"log\", \"log\"]");
        let problems = parse_manifest(&text).expect_err("refused");
        assert_eq!(problems.len(), 4, "{problems:?}");
    }

    #[test]
    fn licence_expressions_are_checked_side_by_side() {
        for ok in [
            "MIT",
            "GPL-3.0-only",
            "MIT OR Apache-2.0",
            "Proprietary OR MIT",
            "MIT AND Zlib",
        ] {
            assert!(license_is_compatible(ok), "{ok}");
        }
        for bad in [
            "",
            "Proprietary",
            "GPL-2.0-only",
            "MIT AND Proprietary",
            "(MIT OR Apache-2.0)",
            "Apache-2.0 WITH LLVM-exception",
        ] {
            assert!(!license_is_compatible(bad), "{bad}");
        }
    }

    #[test]
    fn interface_versions_parse_and_reject_other_text() {
        assert_eq!(
            InterfaceVersion::parse("1.20.3"),
            Some(InterfaceVersion {
                major: 1,
                minor: 20,
                patch: 3
            })
        );
        for bad in ["1.2", "1.2.3.4", "1.x.3", "", "+1.2.3", "1..3"] {
            assert_eq!(InterfaceVersion::parse(bad), None, "{bad}");
        }
        assert_eq!(InterfaceVersion::HOST.to_string(), "0.1.0");
    }

    #[test]
    fn a_host_runs_older_minor_versions_only_from_major_one_on() {
        let v = |major, minor| InterfaceVersion {
            major,
            minor,
            patch: 0,
        };
        assert!(v(1, 4).runs(v(1, 4)));
        assert!(v(1, 4).runs(v(1, 2)));
        assert!(!v(1, 4).runs(v(1, 5)));
        assert!(!v(2, 0).runs(v(1, 0)));
        assert!(v(0, 3).runs(InterfaceVersion {
            major: 0,
            minor: 3,
            patch: 9
        }));
        assert!(!v(0, 3).runs(v(0, 2)));
    }
}
