// SPDX-License-Identifier: GPL-3.0-only
//! Which Profile of an Instance a list goes into, and the name of one that is made for it. Pure: the caller says which
//! Profiles there are, and makes the new one.

use crate::model::ModList;

/// The Profile that a list goes into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntoProfile {
    /// One that is there: this one, or the one that the Instance works with when nobody named one.
    There(Option<String>),
    /// One that has to be made, with this name.
    Made(String),
}

impl ModList {
    /// The name for a Profile of its own: the name of the list without what the name of a folder cannot have, or the id
    /// when nothing is left of it.
    #[must_use]
    pub fn profile_name(&self) -> String {
        let fits = |c: &char| !c.is_control() && !r#"<>:"/\|?*"#.contains(*c);
        let name: String = self.name.chars().filter(fits).collect();
        let name = name.trim().trim_end_matches(['.', ' ']);
        if name.is_empty() {
            self.id.clone()
        } else {
            name.to_owned()
        }
    }

    /// The Profile that the list goes into in an Instance that has the Profiles `there`.
    ///
    /// An Instance without a Profile gets one, with the name `wanted` or [`Self::profile_name`]. With `own` the list gets
    /// a Profile of its own next to others. One that has this name already is then used, so that the same command goes on
    /// after a stop.
    #[must_use]
    pub fn into_profile(&self, there: &[String], wanted: Option<&str>, own: bool) -> IntoProfile {
        if !own && !there.is_empty() {
            return IntoProfile::There(wanted.map(str::to_owned));
        }
        let name = wanted.map_or_else(|| self.profile_name(), str::to_owned);
        let same = there.iter().find(|other| other.eq_ignore_ascii_case(&name));
        same.map_or(IntoProfile::Made(name), |same| {
            IntoProfile::There(Some(same.clone()))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_testkit::{covers, ids};

    fn named(name: &str) -> ModList {
        let mut list = ModList::parse(
            "schema = \"raul-modlist/1\"\nid = \"made-up\"\nname = \"Made up\"\ngame = \"fnv\"\ntarget = \"vanilla\"\n\
             plugins = \"loot\"\nrequires = [\"fnv\"]\n",
        )
        .unwrap();
        name.clone_into(&mut list.name);
        list
    }

    #[test]
    fn a_list_gets_a_profile_of_its_own_when_there_is_none_or_when_it_is_asked_for() {
        covers(&[ids::mods::collections::NEW_PROFILE]);
        let list = named("Made up");
        let made = |name: &str| IntoProfile::Made(name.to_owned());
        let there = |name: &str| IntoProfile::There(Some(name.to_owned()));
        assert_eq!(list.into_profile(&[], None, false), made("Made up"));
        assert_eq!(list.into_profile(&[], Some("Mine"), false), made("Mine"));
        let some = ["Default".to_owned()];
        let which = |wanted, own| list.into_profile(&some, wanted, own);
        assert_eq!(which(None, false), IntoProfile::There(None));
        // A name that is not there is a mistake, unless a new Profile was asked for.
        assert_eq!(which(Some("Mine"), false), there("Mine"));
        assert_eq!(which(None, true), made("Made up"));
        assert_eq!(which(Some("Mine"), true), made("Mine"));
        let both = ["Default".to_owned(), "made UP".to_owned()];
        assert_eq!(list.into_profile(&both, None, true), there("made UP"));
    }

    #[test]
    fn the_name_of_a_profile_is_one_that_a_folder_can_have() {
        for (name, profile) in [
            ("Made up", "Made up"),
            ("A/B: \"C\"?", "AB C"),
            (" ../..\u{7} . ", "made-up"),
            ("Roads...", "Roads"),
            ("???", "made-up"),
            ("..", "made-up"),
        ] {
            assert_eq!(named(name).profile_name(), profile, "{name:?}");
        }
    }
}
