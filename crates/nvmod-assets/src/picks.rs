// SPDX-License-Identifier: GPL-3.0-only

//! Picks: in this Profile, for this group, this mod wins.
//!
//! The picks of a Profile are an ordered list. For one group the earlier pick is the stronger: a
//! file the first picked mod lacks falls through to the second, then to the normal priority
//! order. The document form has a `schema_version`, so a Profile and a mod list can embed it and
//! an older reader can refuse a newer one by the contract rule.

use std::collections::BTreeMap;
use std::fmt;

use nvbase_schema::{Unsupported, check};
use nvdata_precedence::{OverrideRank, SourceKind, VPath};
use serde::{Deserialize, Serialize};

use crate::classify::Classification;
use crate::id::{FileKind, GroupId, ModId, ModIdentity};
use crate::ruleset::RuleSet;

/// The format version of the picks document this crate writes and reads (it also reads the one
/// before it, when there is one).
pub const PICKS_SCHEMA_VERSION: u32 = 1;

/// One pick: for `group`, `mod_id` wins.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pick {
    /// The group.
    pub group: GroupId,
    /// The mod that wins it.
    #[serde(rename = "mod")]
    pub mod_id: ModId,
}

/// A pick as a mod list carries it: the group and the mod's identity, never a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PickRule {
    /// The group.
    pub group: GroupId,
    /// The mod, as the list records it.
    #[serde(rename = "mod")]
    pub mod_identity: ModIdentity,
}

/// Why picks were refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PicksError {
    /// The `schema_version` is 0.
    SchemaZero,
    /// The `schema_version` is not one this reader accepts.
    Schema(Unsupported),
    /// The same mod is picked twice for one group.
    Duplicate {
        /// The group.
        group: GroupId,
        /// The mod.
        mod_id: ModId,
    },
    /// A pick names a mod that has no identity in the table given.
    NoIdentity(ModId),
}

impl fmt::Display for PicksError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SchemaZero => f.write_str("schema_version is 0; the first version is 1"),
            Self::Schema(error) => write!(f, "{error}"),
            Self::Duplicate { group, mod_id } => {
                write!(
                    f,
                    "the mod `{mod_id}` is picked twice for the group `{group}`"
                )
            }
            Self::NoIdentity(mod_id) => {
                write!(f, "the mod `{mod_id}` has no identity in the mod list")
            }
        }
    }
}

impl std::error::Error for PicksError {}

/// A pick that does not fit the rule set or the mods of the Profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PickProblem {
    /// The rule set has no such group.
    UnknownGroup(GroupId),
    /// The Profile has no such mod.
    UnknownMod(ModId),
}

impl fmt::Display for PickProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownGroup(group) => write!(f, "the rule set has no group `{group}`"),
            Self::UnknownMod(mod_id) => write!(f, "the profile has no mod `{mod_id}`"),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPicks {
    schema_version: u32,
    #[serde(default)]
    picks: Vec<Pick>,
}

/// The ordered picks of a Profile. Within one group the earlier pick is the stronger.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawPicks")]
pub struct Picks {
    schema_version: u32,
    picks: Vec<Pick>,
}

impl TryFrom<RawPicks> for Picks {
    type Error = PicksError;
    fn try_from(raw: RawPicks) -> Result<Self, Self::Error> {
        if raw.schema_version == 0 {
            return Err(PicksError::SchemaZero);
        }
        check(raw.schema_version, PICKS_SCHEMA_VERSION).map_err(PicksError::Schema)?;
        let mut picks = Self::new(raw.picks)?;
        // An older document is read as it is and written as the current version.
        picks.schema_version = PICKS_SCHEMA_VERSION;
        Ok(picks)
    }
}

impl Default for Picks {
    fn default() -> Self {
        Self {
            schema_version: PICKS_SCHEMA_VERSION,
            picks: Vec::new(),
        }
    }
}

impl Picks {
    /// Picks from a list, strongest first within each group.
    ///
    /// # Errors
    ///
    /// [`PicksError::Duplicate`] when a mod is picked twice for one group.
    pub fn new(picks: Vec<Pick>) -> Result<Self, PicksError> {
        for (index, pick) in picks.iter().enumerate() {
            if picks[..index].contains(pick) {
                return Err(PicksError::Duplicate {
                    group: pick.group.clone(),
                    mod_id: pick.mod_id.clone(),
                });
            }
        }
        Ok(Self {
            schema_version: PICKS_SCHEMA_VERSION,
            picks,
        })
    }

    /// The picks in order.
    #[must_use]
    pub fn picks(&self) -> &[Pick] {
        &self.picks
    }

    /// Whether there are no picks.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.picks.is_empty()
    }

    /// The mods picked for a group, strongest first.
    pub fn for_group<'a>(&'a self, group: &'a GroupId) -> impl Iterator<Item = &'a ModId> {
        self.picks
            .iter()
            .filter(move |pick| &pick.group == group)
            .map(|pick| &pick.mod_id)
    }

    /// Adds a pick after the existing ones: the weakest of its group.
    ///
    /// # Errors
    ///
    /// [`PicksError::Duplicate`] when the mod is already picked for the group.
    pub fn add(&mut self, pick: Pick) -> Result<(), PicksError> {
        if self.picks.contains(&pick) {
            return Err(PicksError::Duplicate {
                group: pick.group,
                mod_id: pick.mod_id,
            });
        }
        self.picks.push(pick);
        Ok(())
    }

    /// Removes a pick. Whether there was one.
    pub fn remove(&mut self, group: &GroupId, mod_id: &ModId) -> bool {
        let before = self.picks.len();
        self.picks
            .retain(|pick| !(&pick.group == group && &pick.mod_id == mod_id));
        self.picks.len() != before
    }

    /// Removes every pick of a group. How many there were.
    pub fn clear_group(&mut self, group: &GroupId) -> usize {
        let before = self.picks.len();
        self.picks.retain(|pick| &pick.group != group);
        before - self.picks.len()
    }

    /// Checks the picks against the groups of a rule set and the mods of a Profile. Every
    /// problem is listed, in the order of the picks.
    ///
    /// # Errors
    ///
    /// The problems, when there are any.
    pub fn validate(&self, rule_set: &RuleSet, mods: &[ModId]) -> Result<(), Vec<PickProblem>> {
        let mut problems = Vec::new();
        for pick in &self.picks {
            if rule_set.group(&pick.group).is_none() {
                problems.push(PickProblem::UnknownGroup(pick.group.clone()));
            }
            if !mods.contains(&pick.mod_id) {
                problems.push(PickProblem::UnknownMod(pick.mod_id.clone()));
            }
        }
        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems)
        }
    }

    /// The picks as rules of a mod list: each names the group and the mod's identity.
    ///
    /// # Errors
    ///
    /// [`PicksError::NoIdentity`] for a mod the table does not know.
    pub fn to_rules(
        &self,
        identities: &BTreeMap<ModId, ModIdentity>,
    ) -> Result<Vec<PickRule>, PicksError> {
        self.picks
            .iter()
            .map(|pick| {
                identities
                    .get(&pick.mod_id)
                    .map(|identity| PickRule {
                        group: pick.group.clone(),
                        mod_identity: identity.clone(),
                    })
                    .ok_or_else(|| PicksError::NoIdentity(pick.mod_id.clone()))
            })
            .collect()
    }

    /// Picks from the rules of a mod list.
    ///
    /// # Errors
    ///
    /// [`PicksError::Duplicate`] when a rule repeats another.
    pub fn from_rules(rules: &[PickRule]) -> Result<Self, PicksError> {
        Self::new(
            rules
                .iter()
                .map(|rule| Pick {
                    group: rule.group.clone(),
                    mod_id: rule.mod_identity.id.clone(),
                })
                .collect(),
        )
    }
}

/// The picks turned into the override ranks `nvdata-vfs` takes as its third ordering input.
///
/// A file's rank is the place of its mod among the picks of the file's group (0 for the first
/// pick); a file whose group has no pick, a mod that is not picked for the group and a file
/// that is not a texture or a mesh have none. Source names given to the VFS must be mod ids.
#[derive(Debug, Clone, Default)]
pub struct PickRanks {
    /// Folded path to group, only for texture and mesh files of groups that have a pick.
    group_of: BTreeMap<String, GroupId>,
    /// Group to mod id to place.
    places: BTreeMap<GroupId, BTreeMap<String, u64>>,
}

impl PickRanks {
    /// Ranks for the picks over a classification.
    #[must_use]
    pub fn new(picks: &Picks, classification: &Classification) -> Self {
        let mut places: BTreeMap<GroupId, BTreeMap<String, u64>> = BTreeMap::new();
        for group in picks.picks().iter().map(|pick| &pick.group) {
            if places.contains_key(group) {
                continue;
            }
            let order = picks
                .for_group(group)
                .enumerate()
                .map(|(place, mod_id)| (mod_id.as_str().to_owned(), place as u64))
                .collect();
            places.insert(group.clone(), order);
        }
        let group_of = classification
            .files()
            .iter()
            .filter(|(_, placed)| placed.kind != FileKind::Other)
            .filter(|(_, placed)| places.contains_key(&placed.group))
            .map(|(path, placed)| (path.clone(), placed.group.clone()))
            .collect();
        Self { group_of, places }
    }

    /// The rank of a mod's copy of a folded path.
    #[must_use]
    pub fn rank(&self, mod_name: &str, folded: &str) -> Option<OverrideRank> {
        let group = self.group_of.get(folded)?;
        self.places
            .get(group)?
            .get(mod_name)
            .copied()
            .map(OverrideRank)
    }

    /// The function `VfsBuilder::override_ranks` takes.
    pub fn into_fn(self) -> impl Fn(&str, &SourceKind, &VPath) -> Option<OverrideRank> + 'static {
        move |name, _kind, path| self.rank(name, path.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{UseTable, classify};
    use nvmod_testkit::{covers, ids};

    fn g(text: &str) -> GroupId {
        GroupId::new(text).unwrap()
    }

    fn m(text: &str) -> ModId {
        ModId::new(text).unwrap()
    }

    fn pick(group: &str, mod_id: &str) -> Pick {
        Pick {
            group: g(group),
            mod_id: m(mod_id),
        }
    }

    fn picks(list: &[(&str, &str)]) -> Picks {
        Picks::new(
            list.iter()
                .map(|(group, mod_id)| pick(group, mod_id))
                .collect(),
        )
        .unwrap()
    }

    #[test]
    fn picks_keep_their_order_and_refuse_a_repeat() {
        let list = picks(&[("roads", "b"), ("rocks", "a"), ("roads", "a")]);
        assert_eq!(list.picks().len(), 3);
        assert!(!list.is_empty());
        assert!(Picks::default().is_empty());
        assert_eq!(
            Picks::new(vec![pick("roads", "a"), pick("roads", "a")]).unwrap_err(),
            PicksError::Duplicate {
                group: g("roads"),
                mod_id: m("a")
            }
        );
        // The same mod for another group is no repeat.
        assert!(Picks::new(vec![pick("roads", "a"), pick("rocks", "a")]).is_ok());
    }

    #[test]
    fn the_mods_of_a_group_come_strongest_first() {
        let list = picks(&[("roads", "b"), ("rocks", "a"), ("roads", "a")]);
        let roads = g("roads");
        let order: Vec<&str> = list.for_group(&roads).map(ModId::as_str).collect();
        assert_eq!(order, ["b", "a"]);
        assert_eq!(list.for_group(&g("sky")).count(), 0);
    }

    #[test]
    fn a_pick_is_added_last_removed_and_cleared() {
        let mut list = Picks::default();
        list.add(pick("roads", "a")).unwrap();
        list.add(pick("roads", "b")).unwrap();
        assert_eq!(
            list.add(pick("roads", "a")),
            Err(PicksError::Duplicate {
                group: g("roads"),
                mod_id: m("a")
            })
        );
        assert!(list.remove(&g("roads"), &m("a")));
        assert!(!list.remove(&g("roads"), &m("a")));
        list.add(pick("rocks", "b")).unwrap();
        assert_eq!(list.clear_group(&g("roads")), 1);
        assert_eq!(list.clear_group(&g("roads")), 0);
        assert_eq!(list.picks(), [pick("rocks", "b")]);
    }

    #[test]
    fn picks_are_checked_against_the_rule_set_and_the_mods() {
        let rule_set = RuleSet::shipped();
        let mods = [m("a"), m("b")];
        assert!(
            picks(&[("roads", "a"), ("rocks", "b")])
                .validate(&rule_set, &mods)
                .is_ok()
        );
        assert!(Picks::default().validate(&rule_set, &[]).is_ok());
        let problems = picks(&[("nope", "a"), ("roads", "zzz"), ("nope", "zzz")])
            .validate(&rule_set, &mods)
            .unwrap_err();
        assert_eq!(
            problems,
            [
                PickProblem::UnknownGroup(g("nope")),
                PickProblem::UnknownMod(m("zzz")),
                PickProblem::UnknownGroup(g("nope")),
                PickProblem::UnknownMod(m("zzz")),
            ]
        );
        assert!(problems[0].to_string().contains("nope"));
        assert!(problems[1].to_string().contains("zzz"));
    }

    #[test]
    fn picks_round_trip_through_json_with_their_version() {
        let list = picks(&[("roads", "b"), ("rocks", "a")]);
        let text = serde_json::to_string(&list).unwrap();
        assert_eq!(
            text,
            r#"{"schema_version":1,"picks":[{"group":"roads","mod":"b"},{"group":"rocks","mod":"a"}]}"#
        );
        assert_eq!(serde_json::from_str::<Picks>(&text).unwrap(), list);
        let empty: Picks = serde_json::from_str(r#"{"schema_version":1}"#).unwrap();
        assert!(empty.is_empty());
    }

    #[test]
    fn a_document_with_a_bad_version_a_repeat_or_a_stray_key_is_refused() {
        let err = |text: &str| serde_json::from_str::<Picks>(text).unwrap_err().to_string();
        assert!(err(r#"{"schema_version":0}"#).contains("schema_version is 0"));
        assert!(err(r#"{"schema_version":2}"#).contains("not supported"));
        assert!(err(r#"{"schema_version":7,"picks":[]}"#).contains("not supported"));
        assert!(err(r#"{"picks":[]}"#).contains("schema_version"));
        assert!(err(r#"{"schema_version":1,"extra":1}"#).contains("extra"));
        assert!(
            err(r#"{"schema_version":1,"picks":[{"group":"roads","mod":"a","file":"x"}]}"#)
                .contains("file")
        );
        assert!(
            err(r#"{"schema_version":1,"picks":[{"group":"Roads","mod":"a"}]}"#)
                .contains("only a-z")
        );
        assert!(
            err(r#"{"schema_version":1,"picks":[{"group":"roads","mod":""}]}"#).contains("empty")
        );
        assert!(
            err(r#"{"schema_version":1,"picks":[{"group":"roads","mod":"a"},{"group":"roads","mod":"a"}]}"#)
                .contains("picked twice")
        );
    }

    #[test]
    fn a_mod_list_carries_group_and_mod_identity_and_never_a_file() {
        covers(&[ids::staging::asset_groups::PICKS_AS_RULES]);
        let list = picks(&[("roads", "b"), ("rocks", "a")]);
        let mut identities = BTreeMap::new();
        identities.insert(
            m("a"),
            ModIdentity {
                id: m("a"),
                version: Some("1.0".into()),
            },
        );
        identities.insert(
            m("b"),
            ModIdentity {
                id: m("b"),
                version: None,
            },
        );
        let rules = list.to_rules(&identities).unwrap();
        let text = serde_json::to_string(&rules).unwrap();
        assert_eq!(
            text,
            r#"[{"group":"roads","mod":{"id":"b"}},{"group":"rocks","mod":{"id":"a","version":"1.0"}}]"#
        );
        assert_eq!(Picks::from_rules(&rules).unwrap(), list);
        identities.remove(&m("a"));
        assert_eq!(
            list.to_rules(&identities),
            Err(PicksError::NoIdentity(m("a")))
        );
        assert!(
            serde_json::from_str::<PickRule>(r#"{"group":"roads","mod":{"id":"a"},"file":"x"}"#)
                .is_err()
        );
        let twice = vec![rules[0].clone(), rules[0].clone()];
        assert!(matches!(
            Picks::from_rules(&twice),
            Err(PicksError::Duplicate { .. })
        ));
    }

    #[test]
    fn errors_read_as_sentences() {
        for error in [
            PicksError::SchemaZero,
            PicksError::Schema(Unsupported {
                found: 5,
                supported: 1,
            }),
            PicksError::Duplicate {
                group: g("roads"),
                mod_id: m("a"),
            },
            PicksError::NoIdentity(m("a")),
        ] {
            assert!(error.to_string().len() > 10, "{error:?}");
        }
    }

    fn classified() -> Classification {
        let rule_set = RuleSet::shipped();
        classify(
            [
                "textures/landscape/roads/a.dds",
                "textures/landscape/rocks/b.dds",
                "textures/landscape/roads/s.wav",
            ],
            &rule_set,
            &UseTable::new(),
        )
    }

    #[test]
    fn a_rank_is_the_place_among_the_picks_of_the_group() {
        let classification = classified();
        let ranks = PickRanks::new(
            &picks(&[("roads", "second"), ("roads", "first")]),
            &classification,
        );
        let path = "textures/landscape/roads/a.dds";
        assert_eq!(ranks.rank("second", path), Some(OverrideRank(0)));
        assert_eq!(ranks.rank("first", path), Some(OverrideRank(1)));
        assert_eq!(ranks.rank("third", path), None);
    }

    #[test]
    fn a_file_outside_the_picked_group_or_of_another_kind_or_unknown_has_no_rank() {
        let classification = classified();
        let ranks = PickRanks::new(&picks(&[("roads", "a")]), &classification);
        assert_eq!(ranks.rank("a", "textures/landscape/rocks/b.dds"), None);
        assert_eq!(ranks.rank("a", "textures/landscape/roads/s.wav"), None);
        assert_eq!(ranks.rank("a", "not/classified.dds"), None);
        assert_eq!(
            PickRanks::default().rank("a", "textures/landscape/roads/a.dds"),
            None
        );
    }

    #[test]
    fn the_rank_function_reads_the_source_name_and_the_folded_path() {
        let classification = classified();
        let function = PickRanks::new(&picks(&[("roads", "a")]), &classification).into_fn();
        let path = VPath::new("Textures\\Landscape\\Roads\\A.dds").unwrap();
        assert_eq!(
            function("a", &SourceKind::Loose, &path),
            Some(OverrideRank(0))
        );
        assert_eq!(function("z", &SourceKind::Loose, &path), None);
    }
}
