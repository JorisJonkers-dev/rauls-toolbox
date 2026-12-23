// SPDX-License-Identifier: GPL-3.0-only

//! Schema version checks for contracts.
//!
//! A contract carries an integer `schema_version`. Most readers built for version `N` accept `N`
//! and `N - 1` and refuse anything else, so a reader can move one step ahead of its producers
//! and no further. [`check`] is that rule. A [`Contract`] states its own rule as a [`ReadPolicy`]:
//! files of the player are read since 1.0, and two programs that are updated together need the
//! same version.

#![forbid(unsafe_code)]

use std::fmt;

/// What a reader does with a document of a given schema version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compatibility {
    /// The document has the version the reader was built for.
    Current,
    /// The document is one version older; the reader still accepts it.
    Previous,
}

/// A document's schema version is one the reader does not accept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unsupported {
    /// The version the document carries.
    pub found: u32,
    /// The version the reader was built for.
    pub supported: u32,
}

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "schema version {} is not supported; this reader accepts {} and the version before it",
            self.found, self.supported
        )
    }
}

impl std::error::Error for Unsupported {}

/// Decides whether a reader built for `supported` accepts a document of version `found`.
///
/// # Errors
///
/// Returns [`Unsupported`] when `found` is newer than `supported` or more than one version
/// older.
pub fn check(found: u32, supported: u32) -> Result<Compatibility, Unsupported> {
    if found == supported {
        Ok(Compatibility::Current)
    } else if found.checked_add(1) == Some(supported) {
        Ok(Compatibility::Previous)
    } else {
        Err(Unsupported { found, supported })
    }
}

/// How old a version a reader accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadPolicy {
    /// The current version and the one before it. This is the rule for a contract without a reason
    /// for another one.
    CurrentAndPrevious,
    /// Every version from this one on, for files that the player made and must be able to open.
    AllSince(u32),
    /// The current version only, for programs that are updated together.
    ExactlyCurrent,
}

/// A version that a [`ReadPolicy`] refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Refused {
    /// The version the document carries.
    pub found: u32,
    /// The version the reader was built for.
    pub current: u32,
    /// The oldest version the reader accepts.
    pub oldest: u32,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            found,
            current,
            oldest,
        } = self;
        write!(f, "version {found} is not supported; this program reads ")?;
        if oldest == current {
            write!(f, "version {current} only")?;
        } else {
            write!(f, "versions {oldest} to {current}")?;
        }
        if found > current {
            write!(f, ", so it has to be updated")
        } else {
            write!(f, ", so the other side has to be updated")
        }
    }
}

impl std::error::Error for Refused {}

impl ReadPolicy {
    /// The oldest version that a reader built for `current` accepts.
    #[must_use]
    pub const fn oldest(self, current: u32) -> u32 {
        match self {
            Self::CurrentAndPrevious => current.saturating_sub(1),
            // A rule that starts in the future still lets a reader read its own version.
            Self::AllSince(first) if first < current => first,
            Self::AllSince(_) | Self::ExactlyCurrent => current,
        }
    }

    /// Decides whether a reader built for `current` accepts a document of version `found`. Returns
    /// how many versions the document is behind, which is how many upgrades it needs.
    ///
    /// # Errors
    ///
    /// Returns [`Refused`] when `found` is newer than `current` or older than the policy allows.
    pub const fn steps_behind(self, found: u32, current: u32) -> Result<u32, Refused> {
        let oldest = self.oldest(current);
        if found < oldest || found > current {
            Err(Refused {
                found,
                current,
                oldest,
            })
        } else {
            Ok(current - found)
        }
    }
}

/// A document or protocol with a version, and the rule for reading it.
pub trait Contract {
    /// What it is called in messages and in documentation.
    const NAME: &'static str;
    /// The version that is written today.
    const CURRENT: u32;
    /// How old a version is still read.
    const POLICY: ReadPolicy;

    /// Decides whether a document of version `found` can be read. Returns how many versions it is
    /// behind.
    ///
    /// # Errors
    ///
    /// Returns [`Refused`] when the version is too new or too old.
    fn accept(found: u32) -> Result<u32, Refused> {
        Self::POLICY.steps_behind(found, Self::CURRENT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_policy_accepts_its_versions_and_no_other() {
        for (policy, current, accepted) in [
            (ReadPolicy::CurrentAndPrevious, 5, 4..=5),
            (ReadPolicy::CurrentAndPrevious, 0, 0..=0),
            (ReadPolicy::AllSince(2), 5, 2..=5),
            (ReadPolicy::AllSince(0), 5, 0..=5),
            (ReadPolicy::AllSince(9), 5, 5..=5),
            (ReadPolicy::ExactlyCurrent, 5, 5..=5),
        ] {
            for found in (0..=8).chain([u32::MAX]) {
                let steps = policy.steps_behind(found, current);
                if accepted.contains(&found) {
                    assert_eq!(steps, Ok(current - found), "{policy:?} {found}");
                } else {
                    let oldest = *accepted.start();
                    assert_eq!(
                        steps,
                        Err(Refused {
                            found,
                            current,
                            oldest
                        }),
                        "{policy:?} {found}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_usual_policy_is_the_rule_of_check() {
        for current in 0..5 {
            for found in 0..7 {
                let steps = ReadPolicy::CurrentAndPrevious.steps_behind(found, current);
                assert_eq!(
                    steps.ok(),
                    check(found, current).ok().map(|c| match c {
                        Compatibility::Current => 0,
                        Compatibility::Previous => 1,
                    })
                );
            }
        }
    }

    #[test]
    fn a_refusal_says_which_side_to_update() {
        struct Save;
        impl Contract for Save {
            const NAME: &'static str = "save";
            const CURRENT: u32 = 4;
            const POLICY: ReadPolicy = ReadPolicy::AllSince(2);
        }
        assert_eq!(Save::accept(2), Ok(2));
        assert_eq!(
            Save::accept(5).unwrap_err().to_string(),
            "version 5 is not supported; this program reads versions 2 to 4, so it has to be updated"
        );
        assert_eq!(
            ReadPolicy::ExactlyCurrent
                .steps_behind(3, 4)
                .unwrap_err()
                .to_string(),
            "version 3 is not supported; this program reads version 4 only, so the other side has to be updated"
        );
    }

    #[test]
    fn accepts_current_and_previous_and_refuses_the_rest() {
        assert_eq!(check(3, 3), Ok(Compatibility::Current));
        assert_eq!(check(2, 3), Ok(Compatibility::Previous));
        assert_eq!(
            check(4, 3),
            Err(Unsupported {
                found: 4,
                supported: 3
            })
        );
        assert_eq!(
            check(1, 3),
            Err(Unsupported {
                found: 1,
                supported: 3
            })
        );
        assert_eq!(
            check(u32::MAX, 0),
            Err(Unsupported {
                found: u32::MAX,
                supported: 0
            })
        );
    }
}
