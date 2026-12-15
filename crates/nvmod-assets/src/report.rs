// SPDX-License-Identifier: GPL-3.0-only

//! The groups view as data: per group, which mods offer how many files of how many bytes with
//! which texture dimensions and formats, the picks, who wins what, the warnings and the
//! disagreements between path rules and use rules. Pure: it composes [`classify`](crate::classify),
//! [`preview`](crate::preview) and [`resolve`](crate::resolve) and words their results, so that a
//! command only prints it.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::classify::Classification;
use crate::id::{GroupId, ModId};
use crate::picks::{PickProblem, Picks};
use crate::preview::{ModFacts, Preview};
use crate::resolve::{Resolution, Warning};
use crate::ruleset::RuleSet;

/// A count of textures of one size.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DimensionRow {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// How many textures.
    pub count: u64,
}

/// A count of textures of one format.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FormatRow {
    /// The format's name.
    pub format: String,
    /// How many textures.
    pub count: u64,
}

/// What one mod offers in one group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModRow {
    /// The mod.
    #[serde(rename = "mod")]
    pub mod_id: String,
    /// Textures and meshes it offers in the group.
    pub files: u64,
    /// Their total size in bytes.
    pub bytes: u64,
    /// Textures by size, smallest first.
    pub dimensions: Vec<DimensionRow>,
    /// Textures by format, by name.
    pub formats: Vec<FormatRow>,
    /// Where the mod stands among the picks of the group, 1 for the strongest; absent when it is
    /// not picked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pick: Option<usize>,
    /// How many files of the group this mod wins under the picks.
    pub wins: u64,
}

/// One group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GroupRow {
    /// The group's id.
    pub id: String,
    /// The group's title.
    pub title: String,
    /// The mods picked for it, strongest first.
    pub picked: Vec<String>,
    /// The mods that offer files in it, by name.
    pub mods: Vec<ModRow>,
}

/// A pick as stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PickRow {
    /// The group.
    pub group: String,
    /// The mod.
    #[serde(rename = "mod")]
    pub mod_id: String,
}

/// A warning, worded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WarningRow {
    /// `pick-selects-nothing`, `pick-wins-nothing` or `mesh-texture-from-other-mod`.
    pub kind: &'static str,
    /// One sentence.
    pub message: String,
}

/// A file that a path rule and a use rule place in different groups.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DisagreementRow {
    /// The folded path.
    pub path: String,
    /// The group the path rule gave.
    pub path_group: String,
    /// The group the use rule gave.
    pub use_group: String,
}

/// The whole view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GroupsReport {
    /// The rule set used.
    pub rule_set: String,
    /// Its version.
    pub rule_set_version: u32,
    /// The picks, as stored, in order.
    pub picks: Vec<PickRow>,
    /// Picks that do not fit the rule set or the mods, one sentence each.
    pub problems: Vec<String>,
    /// The groups that have offers or picks, in the order of the rule set.
    pub groups: Vec<GroupRow>,
    /// The warnings of the resolution.
    pub warnings: Vec<WarningRow>,
    /// Disagreements between path rules and use rules.
    pub disagreements: Vec<DisagreementRow>,
}

fn mod_row(
    mod_id: &ModId,
    facts: &ModFacts,
    picked: &[&ModId],
    wins: &BTreeMap<(&GroupId, &ModId), u64>,
    group: &GroupId,
) -> ModRow {
    ModRow {
        mod_id: mod_id.as_str().to_owned(),
        files: facts.files,
        bytes: facts.bytes,
        dimensions: facts
            .dimensions
            .iter()
            .map(|(&(width, height), &count)| DimensionRow {
                width,
                height,
                count,
            })
            .collect(),
        formats: facts
            .formats
            .iter()
            .map(|(format, &count)| FormatRow {
                format: format.clone(),
                count,
            })
            .collect(),
        pick: picked
            .iter()
            .position(|name| *name == mod_id)
            .map(|place| place + 1),
        wins: wins.get(&(group, mod_id)).copied().unwrap_or(0),
    }
}

fn warning_row(warning: &Warning) -> WarningRow {
    match warning {
        Warning::PickSelectsNothing { group, mod_id } => WarningRow {
            kind: "pick-selects-nothing",
            message: format!(
                "the pick of `{mod_id}` for `{group}` selects nothing: the mod has no texture or mesh in the group"
            ),
        },
        Warning::PickWinsNothing { group, mod_id } => WarningRow {
            kind: "pick-wins-nothing",
            message: format!(
                "the pick of `{mod_id}` for `{group}` wins nothing: earlier picks cover every file it has"
            ),
        },
        Warning::MeshTextureFromOtherMod {
            mesh,
            mesh_mod,
            texture,
            texture_mod,
            mesh_mod_has_texture,
        } => WarningRow {
            kind: "mesh-texture-from-other-mod",
            message: format!(
                "the mesh `{mesh}` of `{mesh_mod}` refers to `{texture}`, which `{texture_mod}` wins; `{mesh_mod}` {} of it",
                if *mesh_mod_has_texture {
                    "has a copy"
                } else {
                    "has no copy"
                }
            ),
        },
    }
}

/// Builds the view. `problems` are the picks' problems from [`Picks::validate`]; `preview` and
/// `resolution` are those of the same files and picks, and `classification` the one both used.
#[must_use]
pub fn groups_report(
    rule_set: &RuleSet,
    picks: &Picks,
    problems: &[PickProblem],
    classification: &Classification,
    preview: &Preview,
    resolution: &Resolution,
) -> GroupsReport {
    let mut wins: BTreeMap<(&GroupId, &ModId), u64> = BTreeMap::new();
    for (path, resolved) in &resolution.files {
        if let Some(placed) = classification.get(path) {
            *wins
                .entry((&placed.group, &resolved.winner.mod_id))
                .or_default() += 1;
        }
    }
    let mut groups = Vec::new();
    for def in rule_set.groups() {
        let picked: Vec<&ModId> = picks.for_group(&def.id).collect();
        let offered = preview.groups.get(&def.id);
        if offered.is_none() && picked.is_empty() {
            continue;
        }
        let mods = offered
            .into_iter()
            .flatten()
            .map(|(mod_id, facts)| mod_row(mod_id, facts, &picked, &wins, &def.id))
            .collect();
        groups.push(GroupRow {
            id: def.id.as_str().to_owned(),
            title: def.title.clone(),
            picked: picked.iter().map(|name| name.as_str().to_owned()).collect(),
            mods,
        });
    }
    GroupsReport {
        rule_set: rule_set.id().to_owned(),
        rule_set_version: rule_set.version(),
        picks: picks
            .picks()
            .iter()
            .map(|pick| PickRow {
                group: pick.group.as_str().to_owned(),
                mod_id: pick.mod_id.as_str().to_owned(),
            })
            .collect(),
        problems: problems.iter().map(ToString::to_string).collect(),
        groups,
        warnings: resolution.warnings.iter().map(warning_row).collect(),
        disagreements: classification
            .disagreements()
            .iter()
            .map(|d| DisagreementRow {
                path: d.path.clone(),
                path_group: d.path_group.as_str().to_owned(),
                use_group: d.use_group.as_str().to_owned(),
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::assert_is_empty, clippy::similar_names)]
    use super::*;
    use crate::classify::{UseTable, classify};
    use crate::picks::Pick;
    use crate::preview::{FileFacts, Offering, TextureFacts, preview};
    use crate::resolve::{Layer, MeshTextures, Source, resolve};

    fn id(text: &str) -> ModId {
        ModId::new(text).unwrap()
    }

    fn offering(owner: &str, path: &str, size: u64, side: u32) -> Offering {
        Offering {
            mod_id: id(owner),
            path: path.to_owned(),
            facts: FileFacts {
                size,
                texture: Some(TextureFacts {
                    width: side,
                    height: side,
                    format: "BC1".to_owned(),
                }),
            },
        }
    }

    fn source(owner: &str, files: &[&str]) -> Source {
        Source {
            mod_id: id(owner),
            layer: Layer::Loose,
            files: files.iter().map(|f| (*f).to_owned()).collect(),
        }
    }

    fn build(picked: &[(&str, &str)]) -> GroupsReport {
        let rule_set = RuleSet::shipped();
        let offerings = [
            offering("low", "textures/landscape/roads/a.dds", 10, 128),
            offering("low", "textures/landscape/roads/b.dds", 20, 256),
            offering("high", "textures/landscape/roads/a.dds", 40, 512),
            offering("high", "textures/architecture/w.dds", 5, 64),
        ];
        let sources = [
            source(
                "low",
                &[
                    "textures/landscape/roads/a.dds",
                    "textures/landscape/roads/b.dds",
                ],
            ),
            source(
                "high",
                &[
                    "textures/landscape/roads/a.dds",
                    "textures/architecture/w.dds",
                ],
            ),
        ];
        let picks = Picks::new(
            picked
                .iter()
                .map(|(group, name)| Pick {
                    group: GroupId::new(group).unwrap(),
                    mod_id: id(name),
                })
                .collect(),
        )
        .unwrap();
        let classification = classify(
            offerings.iter().map(|o| o.path.as_str()),
            &rule_set,
            &UseTable::new(),
        );
        let preview = preview(&offerings, &classification);
        let resolution = resolve(&sources, &picks, &classification, &MeshTextures::new());
        groups_report(
            &rule_set,
            &picks,
            &[],
            &classification,
            &preview,
            &resolution,
        )
    }

    #[test]
    fn each_group_lists_its_mods_with_files_bytes_and_histograms() {
        let report = build(&[]);
        let ids: Vec<&str> = report.groups.iter().map(|g| g.id.as_str()).collect();
        assert_eq!(ids, ["roads", "architecture"]);
        let roads = &report.groups[0];
        assert_eq!(roads.title, "Roads");
        let low = &roads.mods[1];
        assert_eq!((low.mod_id.as_str(), low.files, low.bytes), ("low", 2, 30));
        assert_eq!(
            low.dimensions,
            [
                DimensionRow {
                    width: 128,
                    height: 128,
                    count: 1
                },
                DimensionRow {
                    width: 256,
                    height: 256,
                    count: 1
                },
            ]
        );
        assert_eq!(
            low.formats,
            [FormatRow {
                format: "BC1".to_owned(),
                count: 2
            }]
        );
        assert_eq!(low.pick, None);
    }

    #[test]
    fn without_picks_the_higher_priority_mod_wins_and_with_a_pick_the_picked_one_does() {
        let plain = build(&[]);
        let wins = |report: &GroupsReport, name: &str| {
            report.groups[0]
                .mods
                .iter()
                .find(|m| m.mod_id == name)
                .map(|m| m.wins)
        };
        assert_eq!(
            (wins(&plain, "low"), wins(&plain, "high")),
            (Some(1), Some(1))
        );
        let picked = build(&[("roads", "low")]);
        assert_eq!(
            (wins(&picked, "low"), wins(&picked, "high")),
            (Some(2), Some(0))
        );
        assert_eq!(picked.groups[0].picked, ["low"]);
        // the mods of a group are listed by name: `high` first
        assert_eq!(picked.groups[0].mods[1].pick, Some(1));
        assert_eq!(picked.groups[0].mods[0].pick, None);
        assert_eq!(
            picked.picks,
            [PickRow {
                group: "roads".into(),
                mod_id: "low".into()
            }]
        );
    }

    #[test]
    fn a_group_with_a_pick_but_no_offer_is_still_listed() {
        let report = build(&[("rocks", "high")]);
        let rocks = report.groups.iter().find(|g| g.id == "rocks").unwrap();
        assert!(rocks.mods.is_empty());
        assert_eq!(rocks.picked, ["high"]);
        assert_eq!(report.warnings[0].kind, "pick-selects-nothing");
        assert!(report.warnings[0].message.contains("selects nothing"));
    }

    #[test]
    fn a_warning_is_one_sentence_naming_the_mods() {
        let words = warning_row(&Warning::MeshTextureFromOtherMod {
            mesh: "meshes/a.nif".into(),
            mesh_mod: id("odd"),
            texture: "textures/a.dds".into(),
            texture_mod: id("crisp"),
            mesh_mod_has_texture: false,
        });
        assert_eq!(words.kind, "mesh-texture-from-other-mod");
        assert!(words.message.contains("`odd` has no copy of it"));
        let words = warning_row(&Warning::PickWinsNothing {
            group: GroupId::new("roads").unwrap(),
            mod_id: id("x"),
        });
        assert!(words.message.contains("wins nothing"));
    }

    #[test]
    fn problems_and_disagreements_are_carried_as_sentences() {
        let rule_set = RuleSet::shipped();
        let classification = classify(["a.dds"], &rule_set, &UseTable::new());
        let report = groups_report(
            &rule_set,
            &Picks::default(),
            &[PickProblem::UnknownMod(id("gone"))],
            &classification,
            &Preview::default(),
            &Resolution::default(),
        );
        assert_eq!(report.problems, ["the profile has no mod `gone`"]);
        assert!(report.groups.is_empty());
        assert_eq!(report.rule_set, rule_set.id());
    }
}
