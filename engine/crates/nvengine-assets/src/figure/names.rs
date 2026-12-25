// SPDX-License-Identifier: GPL-3.0-only

//! How the files of a figure find each other's bones: by name.

use std::collections::HashMap;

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
}
