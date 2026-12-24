// SPDX-License-Identifier: GPL-3.0-only

//! Classification: every file in exactly one group, with the rule that decided.
//!
//! A pure function of the file list, the rule set and the use table. Each file is decided on its
//! own, from its folded path alone, so the result does not depend on the order of the files or on
//! which other files there are.

use std::collections::{BTreeMap, BTreeSet};

use nvdata_precedence::{PathRefused, VPath};

use crate::id::{FileKind, GroupId, UseKind};
use crate::ruleset::{Prefer, RuleSet};

/// The table "path to the kinds of record or mesh that refer to it", the input of the use rules.
///
/// Paths are folded when added. For a texture that refers to a mesh that is in turn referred to
/// by a record, the caller adds the kind of that record: this crate only reads the table.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UseTable {
    kinds: BTreeMap<String, BTreeSet<UseKind>>,
}

impl UseTable {
    /// An empty table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Says that something of `kind` refers to `path`.
    ///
    /// # Errors
    ///
    /// [`PathRefused`] when the path is not a relative path inside its folder.
    pub fn add(&mut self, path: &str, kind: UseKind) -> Result<(), PathRefused> {
        let folded = VPath::new(path)?;
        self.kinds
            .entry(folded.as_str().to_owned())
            .or_default()
            .insert(kind);
        Ok(())
    }

    /// The kinds that refer to a folded path.
    #[must_use]
    pub fn kinds(&self, folded: &str) -> Option<&BTreeSet<UseKind>> {
        self.kinds.get(folded)
    }

    /// How many paths have a kind.
    #[must_use]
    pub fn len(&self) -> usize {
        self.kinds.len()
    }

    /// Whether no path has a kind.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.kinds.is_empty()
    }
}

/// What decided a file's group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// A path rule (the index into [`RuleSet::rules`]).
    Path {
        /// The rule's index.
        rule: usize,
    },
    /// A variant rule: the file is a texture variant and took the group of its base.
    Variant {
        /// The rule's index.
        rule: usize,
        /// The folded path of the base texture.
        base: String,
        /// The suffix that was cut.
        suffix: String,
    },
    /// A use rule: a record or mesh of this kind refers to the file.
    Use {
        /// The index into [`RuleSet::use_rules`].
        rule: usize,
        /// The kind that decided.
        kind: UseKind,
        /// When the file is a variant that no path rule placed: the base whose uses were read.
        via_base: Option<String>,
    },
    /// No rule matched; the file is in `other`.
    Nothing,
}

/// The group of one file and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    /// The group.
    pub group: GroupId,
    /// What kind of file it is, by extension.
    pub kind: FileKind,
    /// What decided.
    pub decision: Decision,
}

/// A file that a path rule and a use rule place in different groups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Disagreement {
    /// The folded path.
    pub path: String,
    /// The group the path rules gave.
    pub path_group: GroupId,
    /// The group the use rules gave.
    pub use_group: GroupId,
    /// The kind that decided the use group.
    pub kind: UseKind,
    /// Which side won, by the policy of `path_group`.
    pub prefer: Prefer,
}

/// The result of [`classify`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Classification {
    files: BTreeMap<String, Placed>,
    disagreements: Vec<Disagreement>,
    refused: Vec<String>,
}

impl Classification {
    /// Every file by folded path.
    #[must_use]
    pub fn files(&self) -> &BTreeMap<String, Placed> {
        &self.files
    }

    /// One file by folded path.
    #[must_use]
    pub fn get(&self, folded: &str) -> Option<&Placed> {
        self.files.get(folded)
    }

    /// The group of a folded path.
    #[must_use]
    pub fn group_of(&self, folded: &str) -> Option<&GroupId> {
        self.files.get(folded).map(|placed| &placed.group)
    }

    /// The disagreements between path rules and use rules, by path.
    #[must_use]
    pub fn disagreements(&self) -> &[Disagreement] {
        &self.disagreements
    }

    /// The spellings that are not paths, sorted. They are in no group.
    #[must_use]
    pub fn refused(&self) -> &[String] {
        &self.refused
    }

    /// The folded paths in a group, sorted.
    pub fn in_group<'a>(&'a self, group: &'a GroupId) -> impl Iterator<Item = &'a str> {
        self.files
            .iter()
            .filter(move |(_, placed)| &placed.group == group)
            .map(|(path, _)| path.as_str())
    }
}

/// The group the use rules give a path, with the rule and the kind.
fn by_use(
    rule_set: &RuleSet,
    uses: &UseTable,
    folded: &str,
) -> Option<(usize, UseKind, GroupId, Option<String>)> {
    let find = |path: &str| {
        let kinds = uses.kinds(path)?;
        rule_set
            .use_rules()
            .iter()
            .enumerate()
            .find(|(_, rule)| kinds.contains(&rule.kind))
            .map(|(index, rule)| (index, rule.kind.clone(), rule.group.clone()))
    };
    if let Some((index, kind, group)) = find(folded) {
        return Some((index, kind, group, None));
    }
    // A variant map is not referred to by name: its base is.
    let (base, _) = rule_set.any_variant_split(folded)?;
    find(&base).map(|(index, kind, group)| (index, kind, group, Some(base)))
}

fn place_one(
    rule_set: &RuleSet,
    uses: &UseTable,
    folded: &str,
    disagreements: &mut Vec<Disagreement>,
) -> Placed {
    let kind = rule_set.kind_of(folded);
    let from_path = rule_set.place(folded);
    let from_use = by_use(rule_set, uses, folded);
    let use_placed =
        |(rule, used, group, via_base): (usize, UseKind, GroupId, Option<String>)| Placed {
            group,
            kind,
            decision: Decision::Use {
                rule,
                kind: used,
                via_base,
            },
        };
    let path_placed = |placement: crate::ruleset::Placement| Placed {
        group: placement.group,
        kind,
        decision: match placement.variant_of {
            Some((base, suffix)) => Decision::Variant {
                rule: placement.rule,
                base,
                suffix,
            },
            None => Decision::Path {
                rule: placement.rule,
            },
        },
    };
    match (from_path, from_use) {
        (None, None) => Placed {
            group: GroupId::other(),
            kind,
            decision: Decision::Nothing,
        },
        (None, Some(hit)) => use_placed(hit),
        (Some(placement), None) => path_placed(placement),
        (Some(placement), Some(hit)) => {
            if placement.group.is_other() {
                return use_placed(hit);
            }
            if placement.group == hit.2 {
                return path_placed(placement);
            }
            let prefer = rule_set
                .group(&placement.group)
                .map_or(Prefer::Path, |group| group.on_disagreement);
            disagreements.push(Disagreement {
                path: folded.to_owned(),
                path_group: placement.group.clone(),
                use_group: hit.2.clone(),
                kind: hit.1.clone(),
                prefer,
            });
            match prefer {
                Prefer::Path => path_placed(placement),
                Prefer::Use => use_placed(hit),
            }
        }
    }
}

/// Puts every file in exactly one group.
///
/// `files` are paths relative to a data folder, in any spelling; they are folded with
/// [`VPath`] and a path given twice (or in two spellings) counts once. A spelling that is not a
/// path is listed in [`Classification::refused`] and is in no group. The result is a pure
/// function of the set of files, the rule set and the use table.
#[must_use]
pub fn classify<S: AsRef<str>>(
    files: impl IntoIterator<Item = S>,
    rule_set: &RuleSet,
    uses: &UseTable,
) -> Classification {
    let mut folded_paths: BTreeSet<String> = BTreeSet::new();
    let mut refused: BTreeSet<String> = BTreeSet::new();
    for file in files {
        match VPath::new(file.as_ref()) {
            Ok(path) => {
                folded_paths.insert(path.as_str().to_owned());
            }
            Err(_) => {
                refused.insert(file.as_ref().to_owned());
            }
        }
    }
    let mut disagreements = Vec::new();
    let files = folded_paths
        .into_iter()
        .map(|path| {
            let placed = place_one(rule_set, uses, &path, &mut disagreements);
            (path, placed)
        })
        .collect();
    Classification {
        files,
        disagreements,
        refused: refused.into_iter().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvmod_testkit::{covers, ids};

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
[[group]]
id = "rocks"
title = "Rocks"
on_disagreement = "use"
[[group]]
id = "weapons"
title = "Weapons"
[[group]]
id = "clutter"
title = "Clutter"
[[rule]]
type = "variant"
suffixes = ["_n"]
[[rule]]
group = "roads"
folder = "tex/roads"
[[rule]]
group = "rocks"
folder = "tex/rocks"
[[rule]]
group = "other"
folder = "tex/misc"
[[use_rule]]
kind = "weapon"
group = "weapons"
[[use_rule]]
kind = "junk"
group = "clutter"
"#;

    fn rules() -> RuleSet {
        RuleSet::parse(RULES).unwrap()
    }

    fn kind(name: &str) -> UseKind {
        UseKind::new(name).unwrap()
    }

    fn group(result: &Classification, path: &str) -> String {
        result.group_of(path).expect("classified").to_string()
    }

    #[test]
    fn every_file_is_in_exactly_one_group_and_unmatched_ones_are_in_other() {
        covers(&[ids::staging::asset_groups::PATH_RULES]);
        let result = classify(
            [
                "tex/roads/a.dds",
                "tex/rocks/b.dds",
                "free/c.dds",
                "free/d.wav",
            ],
            &rules(),
            &UseTable::new(),
        );
        assert_eq!(result.files().len(), 4);
        assert_eq!(group(&result, "tex/roads/a.dds"), "roads");
        assert_eq!(group(&result, "tex/rocks/b.dds"), "rocks");
        assert_eq!(group(&result, "free/c.dds"), "other");
        assert_eq!(
            result.get("free/c.dds").unwrap().decision,
            Decision::Nothing
        );
        assert_eq!(result.get("free/d.wav").unwrap().kind, FileKind::Other);
        assert_eq!(result.get("free/c.dds").unwrap().kind, FileKind::Texture);
        assert!(result.group_of("nowhere").is_none());
    }

    #[test]
    fn the_deciding_rule_is_recorded() {
        let result = classify(
            ["tex/roads/a.dds", "tex/misc/m.dds"],
            &rules(),
            &UseTable::new(),
        );
        assert_eq!(
            result.get("tex/roads/a.dds").unwrap().decision,
            Decision::Path { rule: 1 }
        );
        assert_eq!(
            result.get("tex/misc/m.dds").unwrap().decision,
            Decision::Path { rule: 3 }
        );
    }

    #[test]
    fn spellings_fold_duplicates_count_once_and_non_paths_are_listed() {
        let result = classify(
            [
                "Tex\\Roads\\A.DDS",
                "tex/roads/a.dds",
                "../escape",
                "",
                "../escape",
            ],
            &rules(),
            &UseTable::new(),
        );
        assert_eq!(result.files().len(), 1);
        assert_eq!(group(&result, "tex/roads/a.dds"), "roads");
        assert_eq!(result.refused(), ["", "../escape"]);
    }

    #[test]
    fn a_variant_goes_with_its_base() {
        let result = classify(["tex/roads/a_n.dds"], &rules(), &UseTable::new());
        let placed = result.get("tex/roads/a_n.dds").unwrap();
        assert_eq!(placed.group.as_str(), "roads");
        assert_eq!(
            placed.decision,
            Decision::Variant {
                rule: 0,
                base: "tex/roads/a.dds".into(),
                suffix: "_n".into()
            }
        );
    }

    #[test]
    fn a_use_rule_places_a_file_no_path_rule_placed() {
        covers(&[ids::staging::asset_groups::USE_RULES]);
        let mut uses = UseTable::new();
        uses.add("Free/Sword.nif", kind("weapon")).unwrap();
        let result = classify(["free/sword.nif"], &rules(), &uses);
        let placed = result.get("free/sword.nif").unwrap();
        assert_eq!(placed.group.as_str(), "weapons");
        assert_eq!(
            placed.decision,
            Decision::Use {
                rule: 0,
                kind: kind("weapon"),
                via_base: None
            }
        );
        assert_eq!(result.disagreements(), []);
    }

    #[test]
    fn a_kind_no_use_rule_knows_places_nothing() {
        let mut uses = UseTable::new();
        uses.add("free/x.nif", kind("unheard")).unwrap();
        let result = classify(["free/x.nif"], &rules(), &uses);
        assert_eq!(group(&result, "free/x.nif"), "other");
    }

    #[test]
    fn a_file_placed_in_other_by_a_path_rule_still_takes_the_use_group() {
        let mut uses = UseTable::new();
        uses.add("tex/misc/m.dds", kind("junk")).unwrap();
        let result = classify(["tex/misc/m.dds"], &rules(), &uses);
        assert_eq!(group(&result, "tex/misc/m.dds"), "clutter");
        assert_eq!(result.disagreements(), []);
    }

    #[test]
    fn the_first_listed_use_rule_decides_not_the_order_of_the_table() {
        let mut uses = UseTable::new();
        uses.add("free/x.nif", kind("junk")).unwrap();
        uses.add("free/x.nif", kind("weapon")).unwrap();
        let result = classify(["free/x.nif"], &rules(), &uses);
        let placed = result.get("free/x.nif").unwrap();
        assert_eq!(placed.group.as_str(), "weapons");
        assert!(matches!(placed.decision, Decision::Use { rule: 0, .. }));
    }

    #[test]
    fn a_disagreement_is_reported_and_the_path_wins_by_default() {
        covers(&[ids::staging::asset_groups::USE_RULES]);
        let mut uses = UseTable::new();
        uses.add("tex/roads/a.dds", kind("weapon")).unwrap();
        let result = classify(["tex/roads/a.dds"], &rules(), &uses);
        assert_eq!(group(&result, "tex/roads/a.dds"), "roads");
        assert!(matches!(
            result.get("tex/roads/a.dds").unwrap().decision,
            Decision::Path { .. }
        ));
        assert_eq!(
            result.disagreements(),
            [Disagreement {
                path: "tex/roads/a.dds".into(),
                path_group: GroupId::new("roads").unwrap(),
                use_group: GroupId::new("weapons").unwrap(),
                kind: kind("weapon"),
                prefer: Prefer::Path,
            }]
        );
    }

    #[test]
    fn a_group_that_prefers_use_gives_way_to_the_use_rule_and_still_reports() {
        let mut uses = UseTable::new();
        uses.add("tex/rocks/b.dds", kind("weapon")).unwrap();
        let result = classify(["tex/rocks/b.dds"], &rules(), &uses);
        assert_eq!(group(&result, "tex/rocks/b.dds"), "weapons");
        assert_eq!(result.disagreements().len(), 1);
        assert_eq!(result.disagreements()[0].prefer, Prefer::Use);
    }

    #[test]
    fn agreement_is_not_a_disagreement() {
        let mut uses = UseTable::new();
        uses.add("tex/roads/a.dds", kind("weapon")).unwrap();
        let rules = RuleSet::parse(
            &RULES
                .replace("folder = \"tex/roads\"", "folder = \"tex/other\"")
                .replace("group = \"roads\"\nfolder", "group = \"weapons\"\nfolder"),
        )
        .unwrap();
        let result = classify(["tex/roads/a.dds", "tex/other/z.dds"], &rules, &uses);
        assert_eq!(result.disagreements(), []);
    }

    #[test]
    fn an_unplaced_variant_reads_the_uses_of_its_base() {
        let mut uses = UseTable::new();
        uses.add("free/skin.dds", kind("weapon")).unwrap();
        let result = classify(
            ["free/skin_n.dds", "free/skin.dds", "free/lone_n.dds"],
            &rules(),
            &uses,
        );
        let placed = result.get("free/skin_n.dds").unwrap();
        assert_eq!(placed.group.as_str(), "weapons");
        assert_eq!(
            placed.decision,
            Decision::Use {
                rule: 0,
                kind: kind("weapon"),
                via_base: Some("free/skin.dds".into())
            }
        );
        assert_eq!(group(&result, "free/lone_n.dds"), "other");
        // Its own uses win over its base's.
        let mut own = uses.clone();
        own.add("free/skin_n.dds", kind("junk")).unwrap();
        let result = classify(["free/skin_n.dds"], &rules(), &own);
        assert_eq!(group(&result, "free/skin_n.dds"), "clutter");
    }

    #[test]
    fn the_use_table_folds_refuses_and_counts() {
        let mut uses = UseTable::new();
        assert!(uses.is_empty());
        assert!(uses.add("../x", kind("a")).is_err());
        uses.add("A\\B.nif", kind("a")).unwrap();
        uses.add("a/b.nif", kind("b")).unwrap();
        assert_eq!(uses.len(), 1);
        assert_eq!(uses.kinds("a/b.nif").unwrap().len(), 2);
        assert!(uses.kinds("a/c.nif").is_none());
    }

    #[test]
    fn files_of_a_group_are_listed_sorted() {
        let result = classify(
            ["tex/roads/b.dds", "tex/roads/a.dds", "tex/rocks/c.dds"],
            &rules(),
            &UseTable::new(),
        );
        let roads = GroupId::new("roads").unwrap();
        assert_eq!(
            result.in_group(&roads).collect::<Vec<_>>(),
            ["tex/roads/a.dds", "tex/roads/b.dds"]
        );
    }

    #[test]
    fn the_result_does_not_depend_on_the_order_or_on_other_files() {
        let mut uses = UseTable::new();
        uses.add("tex/rocks/b.dds", kind("weapon")).unwrap();
        let files = [
            "tex/roads/a.dds",
            "tex/rocks/b.dds",
            "free/c.nif",
            "tex/roads/a_n.dds",
        ];
        let forward = classify(files, &rules(), &uses);
        let mut reversed = files;
        reversed.reverse();
        assert_eq!(forward, classify(reversed, &rules(), &uses));
        let alone = classify(["tex/rocks/b.dds"], &rules(), &uses);
        assert_eq!(forward.get("tex/rocks/b.dds"), alone.get("tex/rocks/b.dds"));
    }
}
