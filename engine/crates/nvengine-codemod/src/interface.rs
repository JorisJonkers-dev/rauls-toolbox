// SPDX-License-Identifier: GPL-3.0-only

//! The versions of the interface whose mods this host runs.

use std::collections::BTreeMap;

use nvengine_modsdk::{INTERFACE_VERSION, PACKAGE, PREVIOUS_VERSION};
use semver::{Version, VersionReq};

use crate::manifest::Manifest;

/// A version of the interface `nvengine:code-mod`. A program is built for one of them, and its manifest
/// says for which.
///
/// It exists so that an engine with a new version still runs the mods of the one before. A runtime
/// needs it for the types of a program, and the host for what a program of that time expects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Interface {
    /// Version 0.4. A mod has no value for a form: it gets nothing in the place of one, and names one
    /// by its number to the rows for its own data.
    V0_4,
    /// Version 0.5. A form is a value.
    V0_5,
}

impl Interface {
    /// All of them, the oldest first.
    pub const ALL: [Self; 2] = [Self::V0_4, Self::V0_5];

    /// The one that the program of this manifest was built for.
    #[must_use]
    pub fn of(manifest: &Manifest) -> Option<Self> {
        Self::among(&manifest.requires)
    }

    /// The same for the packages that a manifest requires.
    pub(crate) fn among(requires: &BTreeMap<String, VersionReq>) -> Option<Self> {
        let wanted = requires.get(PACKAGE)?;
        let mut newest_first = Self::ALL.into_iter().rev();
        newest_first.find(|interface| wanted.matches(&interface.version()))
    }

    /// Its number.
    #[must_use]
    pub fn version(self) -> Version {
        let (major, minor, patch) = match self {
            Self::V0_4 => PREVIOUS_VERSION,
            Self::V0_5 => INTERFACE_VERSION,
        };
        Version::new(major.into(), minor.into(), patch.into())
    }

    /// Whether a mod has a value for a form.
    #[must_use]
    pub const fn has_forms(self) -> bool {
        matches!(self, Self::V0_5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::parse_manifest;
    use crate::manifest::tests::with;

    #[test]
    fn a_manifest_says_for_which_version_the_program_was_built() {
        let of = |wanted: &str| {
            let requires = format!("requires = {{ \"{PACKAGE}\" = \"{wanted}\" }}\n");
            Interface::of(&parse_manifest(&with(&requires)).unwrap())
        };
        assert_eq!(of("0.4"), Some(Interface::V0_4));
        assert_eq!(of("0.4.0"), Some(Interface::V0_4));
        assert_eq!(of("0.5"), Some(Interface::V0_5));
        assert_eq!((of("0.3"), of("0.6"), of("1.0")), (None, None, None));
        assert!(Interface::ALL.is_sorted());
    }
}
