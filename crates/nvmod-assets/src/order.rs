// SPDX-License-Identifier: GPL-3.0-only

//! The picks of a Profile as the override ranks `nvdata-vfs` orders by.
//!
//! This crate decides no winner: [`PickOrder::override_ranks`] gives the function that
//! `nvdata_vfs::VfsBuilder::override_ranks` takes, from the same [`PickRanks`] as every other
//! caller, and the VFS orders the copies (a picked copy beats an unpicked one, of two picked
//! copies the smaller place wins, the rest keep the usual order). With no picks nothing is
//! ranked, so a caller that asks [`PickOrder::is_none`] first changes nothing at all.

use nvdata_precedence::{OverrideRank, SourceKind, VPath};

use crate::classify::{UseTable, classify};
use crate::picks::{PickRanks, Picks};
use crate::ruleset::RuleSet;

/// The picks of a Profile turned into override ranks.
#[derive(Debug, Clone, Default)]
pub struct PickOrder {
    ranks: Option<PickRanks>,
}

impl PickOrder {
    /// No picks: every copy keeps its place.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// The order the `picks` give to the files `paths` (any spelling) under `rule_set`. The
    /// files are classified by path rules alone; the result is [`PickOrder::none`] when there
    /// are no picks, without classifying anything.
    #[must_use]
    pub fn for_paths<'a>(
        picks: &Picks,
        rule_set: &RuleSet,
        paths: impl IntoIterator<Item = &'a str>,
    ) -> Self {
        if picks.is_empty() {
            return Self::none();
        }
        let classification = classify(paths, rule_set, &UseTable::new());
        Self {
            ranks: Some(PickRanks::new(picks, &classification)),
        }
    }

    /// Whether this order changes nothing.
    #[must_use]
    pub fn is_none(&self) -> bool {
        self.ranks.is_none()
    }

    /// The function `nvdata_vfs::VfsBuilder::override_ranks` takes: the ranks of these picks, or a
    /// function that ranks nothing when there are none.
    pub fn override_ranks(
        &self,
    ) -> impl Fn(&str, &SourceKind, &VPath) -> Option<OverrideRank> + 'static + use<> {
        self.ranks.clone().unwrap_or_default().into_fn()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id::{GroupId, ModId};
    use crate::picks::Pick;

    const RULES: &str = r#"
schema_version = 1
id = "t"
rule_set_version = 1
title = "T"
[file_kinds]
texture = ["dds"]
mesh = ["nif"]
[[group]]
id = "other"
title = "Other"
[[group]]
id = "roads"
title = "Roads"
[[rule]]
group = "roads"
folder = "roads"
"#;

    fn picks(list: &[(&str, &str)]) -> Picks {
        Picks::new(
            list.iter()
                .map(|(group, name)| Pick {
                    group: GroupId::new(group).unwrap(),
                    mod_id: ModId::new(name).unwrap(),
                })
                .collect(),
        )
        .unwrap()
    }

    fn order(list: &[(&str, &str)], paths: &[&'static str]) -> PickOrder {
        PickOrder::for_paths(
            &picks(list),
            &RuleSet::parse(RULES).unwrap(),
            paths.iter().copied(),
        )
    }

    fn rank(order: &PickOrder, name: &str, path: &str) -> Option<u64> {
        let ranks = order.override_ranks();
        ranks(name, &SourceKind::Loose, &VPath::new(path).unwrap()).map(|rank| rank.0)
    }

    #[test]
    fn no_picks_is_an_order_that_ranks_nothing() {
        let none = order(&[], &["roads/a.dds"]);
        assert!(none.is_none());
        assert_eq!(rank(&none, "low", "roads/a.dds"), None);
        assert!(PickOrder::none().is_none());
        assert_eq!(rank(&PickOrder::none(), "low", "roads/a.dds"), None);
    }

    #[test]
    fn a_picked_mod_has_a_rank_in_its_group_and_the_others_have_none() {
        let picked = order(&[("roads", "low")], &["roads/a.dds", "free/b.dds"]);
        assert_eq!(rank(&picked, "low", "roads/a.dds"), Some(0));
        assert_eq!(rank(&picked, "top", "roads/a.dds"), None);
        assert_eq!(rank(&picked, "low", "free/b.dds"), None, "another group");
    }

    #[test]
    fn the_rank_is_the_place_among_the_picks_of_the_group() {
        let picked = order(&[("roads", "mid"), ("roads", "low")], &["roads/a.dds"]);
        assert_eq!(rank(&picked, "mid", "roads/a.dds"), Some(0));
        assert_eq!(rank(&picked, "low", "roads/a.dds"), Some(1));
        assert_eq!(rank(&picked, "top", "roads/a.dds"), None);
    }

    #[test]
    fn a_path_is_looked_up_in_its_folded_form() {
        let picked = order(&[("roads", "low")], &["roads/a.dds"]);
        assert_eq!(rank(&picked, "low", "Roads\\A.DDS"), Some(0));
    }

    #[test]
    fn the_vfs_given_these_ranks_names_the_picked_mod_and_keeps_the_rest_in_priority_order() {
        use nvdata_vfs::VfsBuilder;
        use nvmod_testkit::{covers, ids};
        covers(&[ids::staging::asset_groups::ORDER_AGREES_WITH_VFS]);
        let picked = order(&[("roads", "low")], &["roads/a.dds", "free/b.dds"]);
        let mut builder = VfsBuilder::new().override_ranks(picked.override_ranks());
        for name in ["low", "mid", "high"] {
            builder =
                builder.loose_listing(name, ["roads/a.dds".to_owned(), "free/b.dds".to_owned()]);
        }
        let vfs = builder.build();
        let sources = |path: &str| -> Vec<String> {
            vfs.providers(path)
                .iter()
                .map(|p| p.source.clone())
                .collect()
        };
        assert_eq!(sources("roads/a.dds"), ["mid", "high", "low"]);
        assert_eq!(sources("free/b.dds"), ["low", "mid", "high"]);
    }
}
