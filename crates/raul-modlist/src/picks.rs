// SPDX-License-Identifier: GPL-3.0-only
//! The picks of asset groups in a Mod list (ADR 0054): a list carries each pick as a group and the `id` of a Mod of the
//! list, never a file. Pure: [`export_picks`] and [`import_picks`] convert between the picks of a Profile (which name a
//! Mod by its folder) and the rules of a list (which name it by its list id and version) through
//! [`Picks::to_rules`] and [`Picks::from_rules`].

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use nvmod_assets::{GroupId, ModId, ModIdentity, Pick, PickRule, Picks, PicksError, RuleSet};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::model::{ListPick, ModList};

/// Why picks could not be put in a list or taken out of one. Nothing was changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PicksListError {
    /// A rule of the list names a Mod the list does not have.
    UnknownMod {
        /// The group of the rule.
        group: String,
        /// The Mod id the rule names.
        mod_id: String,
    },
    /// A rule names a group that is not an id.
    BadGroup(String),
    /// The picks are not usable: a Mod twice in one group, or a pick of a Mod the list does not have.
    Picks(PicksError),
}

impl fmt::Display for PicksListError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownMod { group, mod_id } => write!(
                f,
                "the pick for group `{group}` names the Mod `{mod_id}`, which the list does not have"
            ),
            Self::BadGroup(group) => write!(f, "the pick names `{group}`, which is not a group id"),
            Self::Picks(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for PicksListError {}

/// The picks of a Profile as the picks of `list`, replacing the list's own. A pick names its Mod by the folder, which is
/// the `name` of a Mod of the list; the rule carries that Mod's `id` and `version`.
///
/// # Errors
/// [`PicksListError::Picks`] when a pick names a Mod the list does not have; the list is left as it was.
pub fn export_picks(list: &mut ModList, picks: &Picks) -> Result<(), PicksListError> {
    let mut identities: BTreeMap<ModId, ModIdentity> = BTreeMap::new();
    for entry in &list.mods {
        if let (Ok(folder), Ok(id)) = (ModId::new(&entry.name), ModId::new(&entry.id)) {
            identities.insert(
                folder,
                ModIdentity {
                    id,
                    version: entry.version.clone(),
                },
            );
        }
    }
    let rules = picks.to_rules(&identities).map_err(PicksListError::Picks)?;
    list.picks = rules
        .into_iter()
        .map(|rule: PickRule| ListPick {
            group: rule.group.as_str().to_owned(),
            mod_id: rule.mod_identity.id.as_str().to_owned(),
        })
        .collect();
    Ok(())
}

/// The picks of `list` as the picks of a Profile that has the list's Mods: each names its Mod by the folder.
///
/// # Errors
/// [`PicksListError::UnknownMod`] for a rule that names a Mod the list lacks, [`PicksListError::BadGroup`] for a group
/// that is not an id, [`PicksListError::Picks`] for a Mod picked twice in one group.
pub fn import_picks(list: &ModList) -> Result<Picks, PicksListError> {
    let folders: BTreeMap<&str, &str> = list
        .mods
        .iter()
        .map(|m| (m.id.as_str(), m.name.as_str()))
        .collect();
    let mut rules = Vec::new();
    for pick in &list.picks {
        let group =
            GroupId::new(&pick.group).map_err(|_| PicksListError::BadGroup(pick.group.clone()))?;
        let unknown = || PicksListError::UnknownMod {
            group: pick.group.clone(),
            mod_id: pick.mod_id.clone(),
        };
        let folder = folders.get(pick.mod_id.as_str()).ok_or_else(unknown)?;
        let id = ModId::new(folder).map_err(|_| unknown())?;
        rules.push(PickRule {
            group,
            mod_identity: ModIdentity { id, version: None },
        });
    }
    Picks::from_rules(&rules).map_err(PicksListError::Picks)
}

/// What became of the picks of a list in a Profile.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LaidPicks {
    /// The groups whose picks are now those of the list.
    pub set: Vec<String>,
    /// The groups in which the person picked a Mod that the list does not pick. They stay as they are.
    pub kept: Vec<String>,
    /// The picks that do nothing, as `group: Mod`: the Mod is not switched on in the Profile, or the Instance has no such
    /// group.
    pub out: Vec<String>,
}

/// The picks of a Profile once those of `list` are in it, and what changed. `stored` are the picks that it has, `rules`
/// says what groups there are, and `mods` are the Mods that are switched on.
///
/// A group gets the picks of the list in their order. One in which the person picked another Mod than the list does
/// stays as it is, and so does every group that the list does not name.
///
/// # Errors
/// As for [`import_picks`].
pub fn lay_picks(
    list: &ModList,
    stored: &Picks,
    rules: &RuleSet,
    mods: &[String],
) -> Result<(Picks, LaidPicks), PicksListError> {
    let wanted = import_picks(list)?;
    let same = |a: &ModId, b: &ModId| a.as_str().eq_ignore_ascii_case(b.as_str());
    let (mut picks, mut laid) = (stored.clone(), LaidPicks::default());
    let mut groups: Vec<&GroupId> = Vec::new();
    for pick in wanted.picks() {
        if !groups.contains(&&pick.group) {
            groups.push(&pick.group);
        }
    }
    for group in groups {
        let now: Vec<&ModId> = stored.for_group(group).collect();
        if now
            .iter()
            .any(|m| !wanted.for_group(group).any(|w| same(m, w)))
        {
            laid.kept.push(group.to_string());
            continue;
        }
        let known = rules.group(group).is_some();
        let mut after = Vec::new();
        for folder in wanted.for_group(group) {
            // A Mod that the Profile spells in another way is picked as the Profile spells it.
            let on = (mods.iter().filter_map(|name| ModId::new(name).ok()))
                .find(|name| known && same(name, folder));
            let before = now.iter().find(|m| same(m, folder)).map(|m| (*m).clone());
            if on.is_none() {
                laid.out.push(format!("{group}: {}", folder.as_str()));
            }
            after.extend(on.or(before));
        }
        if now.iter().copied().eq(after.iter()) {
            continue;
        }
        picks.clear_group(group);
        for mod_id in after {
            let pick = Pick {
                group: group.clone(),
                mod_id,
            };
            picks.add(pick).map_err(PicksListError::Picks)?;
        }
        laid.set.push(group.to_string());
    }
    Ok((picks, laid))
}

/// Every rule of the format that the picks of `list` break, one sentence each.
pub(crate) fn problems(list: &ModList, out: &mut Vec<String>) {
    let ids: BTreeSet<&str> = list.mods.iter().map(|m| m.id.as_str()).collect();
    let mut seen = BTreeSet::new();
    for pick in &list.picks {
        if GroupId::new(&pick.group).is_err() {
            out.push(format!(
                "the pick of the Mod `{}` names `{}`, which is not a group id (a-z, 0-9, - and _)",
                pick.mod_id, pick.group
            ));
        }
        if !ids.contains(pick.mod_id.as_str()) {
            out.push(format!(
                "the pick for group `{}` names the Mod `{}`, which the list does not have",
                pick.group, pick.mod_id
            ));
        }
        if !seen.insert((pick.group.as_str(), pick.mod_id.as_str())) {
            out.push(format!(
                "the Mod `{}` is picked twice for group `{}`",
                pick.mod_id, pick.group
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_testkit::{covers, ids};

    const LIST: &str = r#"
schema = "raul-modlist/1"
id = "demo"
name = "Demo"
game = "fnv"
target = "vanilla"
plugins = "loot"

[[mods]]
id = "weathered"
name = "SynthWeathered"
version = "1.0"
[mods.source]
type = "manual"

[[mods]]
id = "crisp"
name = "SynthCrisp"
[mods.source]
type = "manual"
"#;

    fn with_picks(picks: &str) -> String {
        format!("{LIST}\n{picks}")
    }

    fn picks_of(pairs: &[(&str, &str)]) -> Picks {
        Picks::new(
            pairs
                .iter()
                .map(|(g, m)| nvmod_assets::Pick {
                    group: GroupId::new(g).unwrap(),
                    mod_id: ModId::new(m).unwrap(),
                })
                .collect(),
        )
        .unwrap()
    }

    #[test]
    fn picks_leave_a_profile_as_rules_by_list_id_and_come_back_as_folders() {
        covers(&[ids::mods::modlist::PICKS_IN_LIST]);
        let mut list = ModList::parse(LIST).unwrap();
        let picks = picks_of(&[
            ("roads", "SynthCrisp"),
            ("rocks", "SynthWeathered"),
            ("roads", "SynthWeathered"),
        ]);
        export_picks(&mut list, &picks).unwrap();
        assert_eq!(
            list.picks,
            [
                ListPick {
                    group: "roads".into(),
                    mod_id: "crisp".into()
                },
                ListPick {
                    group: "rocks".into(),
                    mod_id: "weathered".into()
                },
                ListPick {
                    group: "roads".into(),
                    mod_id: "weathered".into()
                },
            ]
        );
        let text = list.to_text();
        assert!(
            text.contains("[[picks]]") && text.contains("mod = \"crisp\""),
            "{text}"
        );
        assert!(!text.contains("SynthCrisp\"\n[[picks"), "{text}");
        let read = ModList::parse(&text).unwrap();
        assert_eq!(import_picks(&read).unwrap(), picks);
    }

    #[test]
    fn the_picks_of_a_list_go_into_a_profile_and_what_the_person_picked_stays() {
        covers(&[ids::mods::modlist::PICKS_IN_LIST]);
        let mut list = ModList::parse(LIST).unwrap();
        let of_list = picks_of(&[
            ("roads", "SynthCrisp"),
            ("roads", "SynthWeathered"),
            ("rocks", "SynthWeathered"),
            ("no-such-group", "SynthCrisp"),
        ]);
        export_picks(&mut list, &of_list).unwrap();
        let rules = RuleSet::shipped();
        let lay = |stored: &Picks, mods: &[&str]| {
            let mods: Vec<String> = mods.iter().map(|m| (*m).to_owned()).collect();
            lay_picks(&list, stored, &rules, &mods).unwrap()
        };
        let texts = |texts: &[&str]| texts.iter().map(|t| (*t).to_owned()).collect::<Vec<_>>();

        // One Mod is not in yet. The other is picked as the Profile spells it.
        let mine = picks_of(&[("rocks", "Mine"), ("sky", "Mine")]);
        let (first, laid) = lay(&mine, &["Mine", "synthWEATHERED"]);
        let expected = [
            ("rocks", "Mine"),
            ("sky", "Mine"),
            ("roads", "synthWEATHERED"),
        ];
        assert_eq!(first, picks_of(&expected));
        assert_eq!(laid.set, ["roads"]);
        assert_eq!(laid.kept, ["rocks"]);
        assert_eq!(
            laid.out,
            texts(&["roads: SynthCrisp", "no-such-group: SynthCrisp"])
        );

        // The next run puts it in front, as the list has it, and one after that changes nothing.
        let all = ["Mine", "synthWEATHERED", "SynthCrisp"];
        let (second, laid) = lay(&first, &all);
        let group = GroupId::new("roads").unwrap();
        let roads: Vec<&str> = second.for_group(&group).map(ModId::as_str).collect();
        assert_eq!(roads, ["SynthCrisp", "synthWEATHERED"]);
        assert_eq!(laid.set, ["roads"]);
        let (third, laid) = lay(&second, &all);
        assert_eq!((&third, laid.set.len()), (&second, 0));
        // A Mod that was switched off since keeps its pick.
        let (fourth, laid) = lay(&second, &["SynthCrisp"]);
        assert_eq!((&fourth, laid.set.len()), (&second, 0));
    }

    #[test]
    fn a_list_without_picks_has_none_and_writes_none() {
        let list = ModList::parse(LIST).unwrap();
        assert_eq!(list.picks, []);
        assert_eq!(import_picks(&list).unwrap().picks(), []);
        assert!(!list.to_text().contains("picks"));
    }

    #[test]
    fn an_import_that_names_a_mod_the_list_lacks_is_an_error_value() {
        covers(&[ids::mods::modlist::PICKS_IN_LIST]);
        let mut list = ModList::parse(LIST).unwrap();
        list.picks = vec![ListPick {
            group: "roads".into(),
            mod_id: "ghost".into(),
        }];
        assert_eq!(
            import_picks(&list),
            Err(PicksListError::UnknownMod {
                group: "roads".into(),
                mod_id: "ghost".into()
            })
        );
        assert_eq!(
            import_picks(&list).unwrap_err().to_string(),
            "the pick for group `roads` names the Mod `ghost`, which the list does not have"
        );
        // and a list file that says so is refused whole, with the sentence
        let text = with_picks("[[picks]]\ngroup = \"roads\"\nmod = \"ghost\"\n");
        let error = ModList::parse(&text).unwrap_err().to_string();
        assert!(error.contains("names the Mod `ghost`"), "{error}");
    }

    #[test]
    fn a_pick_of_a_mod_the_list_lacks_cannot_be_exported_and_the_list_is_left_alone() {
        let mut list = ModList::parse(LIST).unwrap();
        let before = list.clone();
        let error = export_picks(&mut list, &picks_of(&[("roads", "Elsewhere")])).unwrap_err();
        assert!(
            matches!(error, PicksListError::Picks(PicksError::NoIdentity(_))),
            "{error:?}"
        );
        assert_eq!(list, before);
    }

    #[test]
    fn a_bad_group_and_a_repeated_pick_are_broken_rules_of_the_list() {
        let text = with_picks(
            "[[picks]]\ngroup = \"Bad Group\"\nmod = \"crisp\"\n\n[[picks]]\ngroup = \"roads\"\nmod = \"crisp\"\n\n[[picks]]\ngroup = \"roads\"\nmod = \"crisp\"\n",
        );
        let error = ModList::parse(&text).unwrap_err().to_string();
        assert!(error.contains("not a group id"), "{error}");
        assert!(error.contains("picked twice"), "{error}");
        let mut list = ModList::parse(LIST).unwrap();
        list.picks = vec![ListPick {
            group: "Bad Group".into(),
            mod_id: "crisp".into(),
        }];
        assert_eq!(
            import_picks(&list),
            Err(PicksListError::BadGroup("Bad Group".into()))
        );
        list.picks = vec![
            ListPick {
                group: "roads".into(),
                mod_id: "crisp".into(),
            },
            ListPick {
                group: "roads".into(),
                mod_id: "crisp".into(),
            },
        ];
        assert!(matches!(
            import_picks(&list),
            Err(PicksListError::Picks(PicksError::Duplicate { .. }))
        ));
    }

    #[test]
    fn a_typo_in_a_pick_is_refused() {
        let text = with_picks("[[picks]]\ngroup = \"roads\"\nmodd = \"crisp\"\n");
        assert!(ModList::parse(&text).is_err());
    }
}
