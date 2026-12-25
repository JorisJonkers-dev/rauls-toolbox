// SPDX-License-Identifier: GPL-3.0-only

//! How the files of a figure find each other's bones: by name.

use std::collections::{BTreeSet, HashMap};
use std::fmt;

/// How many names of a kind a message has.
const TOLD: usize = 5;

/// The bones of a skeleton by their names.
#[derive(Debug, Clone, Default)]
pub(super) struct Names {
    exact: HashMap<String, u16>,
    /// The same in lower case, with whether more than one bone has the name.
    folded: HashMap<String, (u16, bool)>,
}

/// A bone that was found by its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    /// The number of the bone.
    pub bone: u16,
    /// Only the case of its letters differs.
    pub other_case: bool,
    /// The skeleton has another bone with that name.
    pub twice: bool,
}

impl Names {
    /// The names of the bones, in their order. A bone without a name is not found.
    pub fn new<'a>(names: impl Iterator<Item = (u16, &'a str)>) -> Self {
        let mut out = Self::default();
        for (bone, name) in names.filter(|(_, name)| !name.is_empty()) {
            out.exact.entry(name.to_owned()).or_insert(bone);
            out.folded
                .entry(name.to_ascii_lowercase())
                .and_modify(|(_, twice)| *twice = true)
                .or_insert((bone, false));
        }
        out
    }

    /// See [`Skeleton::find`](super::Skeleton::find).
    pub fn find(&self, name: &str) -> Option<Found> {
        let (first, twice) = *self.folded.get(&name.to_ascii_lowercase())?;
        let exact = self.exact.get(name);
        Some(Found {
            bone: exact.copied().unwrap_or(first),
            other_case: exact.is_none(),
            twice,
        })
    }
}

/// The names of a model or of an animation that do not fit the skeleton, each once. The file is used all
/// the same.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Doubts {
    /// The skeleton has no such bone.
    pub missing: BTreeSet<String>,
    /// The skeleton has such a bone more than once, or an animation moves it more than once. The first
    /// one counts.
    pub twice: BTreeSet<String>,
    /// The skeleton has the bone in another case.
    pub other_case: BTreeSet<String>,
}

impl Doubts {
    /// Whether every name fits.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.missing.is_empty() && self.twice.is_empty() && self.other_case.is_empty()
    }

    /// Notes what was found for a name.
    pub(super) fn note(&mut self, name: &str, found: Option<Found>) {
        let Some(found) = found else {
            self.missing.insert(name.to_owned());
            return;
        };
        if found.twice {
            self.twice.insert(name.to_owned());
        }
        if found.other_case {
            self.other_case.insert(name.to_owned());
        }
    }
}

impl fmt::Display for Doubts {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kinds = [
            ("not there", &self.missing),
            ("there twice", &self.twice),
            ("in another case", &self.other_case),
        ];
        let kinds = kinds.into_iter().filter(|(_, names)| !names.is_empty());
        for (at, (kind, names)) in kinds.enumerate() {
            f.write_str(if at == 0 { "" } else { "; " })?;
            write!(f, "{kind}: ")?;
            for (at, name) in names.iter().take(TOLD).enumerate() {
                // A file can have anything in a name, so it comes in quotes and with its signs escaped.
                write!(f, "{}{name:?}", if at == 0 { "" } else { ", " })?;
            }
            if let Some(more) = names.len().checked_sub(TOLD).filter(|more| *more > 0) {
                write!(f, " and {more} more")?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Names {
        Names::new((0..).zip(list.iter().copied()))
    }

    #[test]
    fn a_name_as_it_is_written_comes_before_one_in_another_case_and_the_first_before_the_second() {
        let names = names(&["", "Neck", "ARM", "arm", "Hand", "Hand"]);
        let found = |bone, other_case, twice| {
            Some(Found {
                bone,
                other_case,
                twice,
            })
        };
        assert_eq!(names.find("Neck"), found(1, false, false));
        assert_eq!(names.find("neck"), found(1, true, false));
        assert_eq!(names.find("arm"), found(3, false, true));
        assert_eq!(names.find("Arm"), found(2, true, true));
        assert_eq!(names.find("Hand"), found(4, false, true));
        assert_eq!(names.find("Tail"), None);
        assert_eq!(names.find(""), None);
    }

    #[test]
    fn a_message_has_some_names_of_each_kind_and_the_number_of_the_others() {
        let names = names(&["Hand", "Hand", "Neck"]);
        let mut doubts = Doubts::default();
        doubts.note("Neck", names.find("Neck"));
        assert!(doubts.is_empty());
        for name in ["g", "f", "e", "d", "c", "b", "a\n", "a\n", "hand"] {
            doubts.note(name, names.find(name));
        }
        assert!(!doubts.is_empty());
        let expected = r#"not there: "a\n", "b", "c", "d", "e" and 2 more; there twice: "hand"; in another case: "hand""#;
        assert_eq!(doubts.to_string(), expected);
    }
}
