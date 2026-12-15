// SPDX-License-Identifier: GPL-3.0-only

//! The two edits a player makes to the picks of a Profile: set a pick and clear picks. Pure:
//! they take the stored picks and return the new ones, so a command only has to read, call and
//! write.

use std::fmt;

use crate::id::{GroupId, ModId, NameRefused};
use crate::picks::{Pick, Picks};
use crate::ruleset::RuleSet;

/// Why an edit was refused. Nothing was changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditError {
    /// The group's id is not a slug.
    BadGroup(String, NameRefused),
    /// The rule set has no such group.
    UnknownGroup(String),
    /// The Profile has no enabled mod of this name.
    UnknownMod(String),
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadGroup(text, why) => write!(f, "`{text}` is not a group id: {why}"),
            Self::UnknownGroup(text) => write!(f, "the rule set has no group `{text}`"),
            Self::UnknownMod(text) => write!(f, "the profile has no enabled mod `{text}`"),
        }
    }
}

impl std::error::Error for EditError {}

/// The mod of `mods` that `name` means: the exact spelling, else the only spelling that differs
/// in case.
fn find_mod<'a>(mods: impl IntoIterator<Item = &'a ModId>, name: &str) -> Option<&'a ModId> {
    let mods: Vec<&ModId> = mods.into_iter().collect();
    if let Some(exact) = mods.iter().find(|m| m.as_str() == name) {
        return Some(exact);
    }
    let lower = name.to_lowercase();
    let mut like = mods.iter().filter(|m| m.as_str().to_lowercase() == lower);
    match (like.next(), like.next()) {
        (Some(one), None) => Some(one),
        _ => None,
    }
}

/// The picks after picking `mod_name` for `group`: the strongest of the group, or with
/// `fallback` the weakest. A mod that was picked for the group before moves. The second value is
/// whether the picks differ from `picks`.
///
/// `mods` are the enabled mods of the Profile; `mod_name` is matched to one by its spelling, or
/// by case when only one mod differs in case.
///
/// # Errors
///
/// [`EditError`] when the group is not one of the rule set or the mod is not in `mods`.
///
/// # Panics
///
/// Never in practice: the new list has the mod once per group, so [`Picks::new`] accepts it.
pub fn set_pick(
    picks: &Picks,
    rule_set: &RuleSet,
    mods: &[ModId],
    group: &str,
    mod_name: &str,
    fallback: bool,
) -> Result<(Picks, bool), EditError> {
    let group_id = GroupId::new(group).map_err(|why| EditError::BadGroup(group.to_owned(), why))?;
    if rule_set.group(&group_id).is_none() {
        return Err(EditError::UnknownGroup(group.to_owned()));
    }
    let mod_id = find_mod(mods, mod_name)
        .ok_or_else(|| EditError::UnknownMod(mod_name.to_owned()))?
        .clone();
    let new = Pick {
        group: group_id,
        mod_id,
    };
    let mut list: Vec<Pick> = picks
        .picks()
        .iter()
        .filter(|pick| **pick != new)
        .cloned()
        .collect();
    if fallback {
        list.push(new);
    } else {
        // The strongest of its group is the first pick of the group; the picks of other groups
        // keep their places.
        let at = list
            .iter()
            .position(|pick| pick.group == new.group)
            .unwrap_or(list.len());
        list.insert(at, new);
    }
    let edited =
        Picks::new(list).expect("a mod is picked once per group after removing the old pick");
    let changed = edited != *picks;
    Ok((edited, changed))
}

/// The picks after clearing `group` (every pick of it) or, with `mod_name`, that one pick. The
/// second value is how many picks were removed; it is 0 when there was nothing to clear.
///
/// A group that the rule set no longer has can be cleared, and so can a mod that is no longer in
/// the Profile: `mod_name` is matched to the picks of the group.
///
/// # Errors
///
/// [`EditError::BadGroup`] when `group` is not a slug, [`EditError::UnknownMod`] when the group
/// has no pick of that mod.
pub fn clear_picks(
    picks: &Picks,
    group: &str,
    mod_name: Option<&str>,
) -> Result<(Picks, usize), EditError> {
    let group_id = GroupId::new(group).map_err(|why| EditError::BadGroup(group.to_owned(), why))?;
    let mut edited = picks.clone();
    let removed = match mod_name {
        None => edited.clear_group(&group_id),
        Some(name) => {
            let target = find_mod(picks.for_group(&group_id), name)
                .ok_or_else(|| EditError::UnknownMod(name.to_owned()))?
                .clone();
            usize::from(edited.remove(&group_id, &target))
        }
    };
    Ok((edited, removed))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(text: &str) -> ModId {
        ModId::new(text).unwrap()
    }

    fn picks(list: &[(&str, &str)]) -> Picks {
        Picks::new(
            list.iter()
                .map(|(group, name)| Pick {
                    group: GroupId::new(group).unwrap(),
                    mod_id: id(name),
                })
                .collect(),
        )
        .unwrap()
    }

    fn pairs(picks: &Picks) -> Vec<(String, String)> {
        picks
            .picks()
            .iter()
            .map(|p| (p.group.as_str().to_owned(), p.mod_id.as_str().to_owned()))
            .collect()
    }

    fn mods() -> Vec<ModId> {
        ["Crisp", "Weathered", "Odd"].map(id).to_vec()
    }

    fn set(
        start: &Picks,
        group: &str,
        name: &str,
        fallback: bool,
    ) -> Result<(Picks, bool), EditError> {
        set_pick(start, &RuleSet::shipped(), &mods(), group, name, fallback)
    }

    #[test]
    fn a_new_pick_is_the_strongest_of_its_group_and_leaves_other_groups_alone() {
        let start = picks(&[("rocks", "Odd"), ("roads", "Crisp")]);
        let (edited, changed) = set(&start, "roads", "Weathered", false).unwrap();
        assert!(changed);
        assert_eq!(
            pairs(&edited),
            [
                ("rocks".to_owned(), "Odd".to_owned()),
                ("roads".to_owned(), "Weathered".to_owned()),
                ("roads".to_owned(), "Crisp".to_owned()),
            ]
        );
    }

    #[test]
    fn the_group_other_can_be_picked_like_any_other() {
        let (edited, changed) = set(&Picks::default(), "other", "Odd", false).unwrap();
        assert!(changed);
        assert_eq!(pairs(&edited), [("other".to_owned(), "Odd".to_owned())]);
    }

    #[test]
    fn a_fallback_pick_is_the_weakest_of_its_group() {
        let start = picks(&[("roads", "Crisp")]);
        let (edited, _) = set(&start, "roads", "Weathered", true).unwrap();
        assert_eq!(
            pairs(&edited),
            [
                ("roads".to_owned(), "Crisp".to_owned()),
                ("roads".to_owned(), "Weathered".to_owned()),
            ]
        );
    }

    #[test]
    fn a_mod_picked_before_moves_and_picking_the_strongest_again_changes_nothing() {
        let start = picks(&[("roads", "Crisp"), ("roads", "Weathered")]);
        let (edited, changed) = set(&start, "roads", "Weathered", false).unwrap();
        assert!(changed);
        assert_eq!(edited.picks()[0].mod_id.as_str(), "Weathered");
        assert_eq!(edited.picks().len(), 2);
        let (again, changed) = set(&edited, "roads", "Weathered", false).unwrap();
        assert!(!changed);
        assert_eq!(again, edited);
        let (moved, changed) = set(&edited, "roads", "Weathered", true).unwrap();
        assert!(changed);
        assert_eq!(moved.picks()[1].mod_id.as_str(), "Weathered");
    }

    #[test]
    fn a_mod_name_matches_by_case_when_only_one_mod_does() {
        let (edited, _) = set(&Picks::default(), "roads", "crisp", false).unwrap();
        assert_eq!(edited.picks()[0].mod_id.as_str(), "Crisp");
        let two = [id("Crisp"), id("CRISP")];
        let refused = set_pick(
            &Picks::default(),
            &RuleSet::shipped(),
            &two,
            "roads",
            "crisp",
            false,
        );
        assert_eq!(refused, Err(EditError::UnknownMod("crisp".to_owned())));
        let (exact, _) = set_pick(
            &Picks::default(),
            &RuleSet::shipped(),
            &two,
            "roads",
            "CRISP",
            false,
        )
        .unwrap();
        assert_eq!(exact.picks()[0].mod_id.as_str(), "CRISP");
    }

    #[test]
    fn a_pick_that_cannot_be_made_is_an_error_value_and_changes_nothing() {
        let start = Picks::default();
        assert_eq!(
            set(&start, "nothing", "Crisp", false),
            Err(EditError::UnknownGroup("nothing".to_owned()))
        );
        assert_eq!(
            set(&start, "roads", "Gone", false),
            Err(EditError::UnknownMod("Gone".to_owned()))
        );
        assert!(matches!(
            set(&start, "Bad Group", "Crisp", false),
            Err(EditError::BadGroup(..))
        ));
        assert_eq!(
            set(&start, "nothing", "Crisp", false)
                .unwrap_err()
                .to_string(),
            "the rule set has no group `nothing`"
        );
    }

    #[test]
    fn clearing_a_group_removes_its_picks_and_a_mod_removes_one() {
        let start = picks(&[("roads", "Crisp"), ("rocks", "Odd"), ("roads", "Weathered")]);
        let (edited, removed) = clear_picks(&start, "roads", None).unwrap();
        assert_eq!(removed, 2);
        assert_eq!(pairs(&edited), [("rocks".to_owned(), "Odd".to_owned())]);
        let (edited, removed) = clear_picks(&start, "roads", Some("weathered")).unwrap();
        assert_eq!(removed, 1);
        assert_eq!(
            pairs(&edited),
            [
                ("roads".to_owned(), "Crisp".to_owned()),
                ("rocks".to_owned(), "Odd".to_owned())
            ]
        );
    }

    #[test]
    fn clearing_nothing_is_not_an_error_and_a_stale_group_can_be_cleared() {
        let (same, removed) = clear_picks(&Picks::default(), "roads", None).unwrap();
        assert_eq!(removed, 0);
        assert!(same.is_empty());
        // a group the rule set no longer has, a mod the profile no longer has
        let stale = picks(&[("gone-group", "Gone-Mod")]);
        let (edited, removed) = clear_picks(&stale, "gone-group", Some("Gone-Mod")).unwrap();
        assert_eq!((removed, edited.is_empty()), (1, true));
    }

    #[test]
    fn clearing_a_mod_the_group_does_not_pick_is_an_error() {
        let start = picks(&[("roads", "Crisp")]);
        assert_eq!(
            clear_picks(&start, "roads", Some("Weathered")),
            Err(EditError::UnknownMod("Weathered".to_owned()))
        );
        assert!(matches!(
            clear_picks(&start, "NOT A SLUG", None),
            Err(EditError::BadGroup(..))
        ));
    }
}
