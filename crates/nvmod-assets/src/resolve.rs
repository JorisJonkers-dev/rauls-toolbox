// SPDX-License-Identifier: GPL-3.0-only

//! Resolving: the winner of every file under the picks (ADR 0054, points 3 and 8).
//!
//! This is the written-out rule, kept apart from `nvdata-vfs` on purpose: a property test in
//! `tests/agree_with_vfs.rs` builds the same sources both ways and asserts the same winners. Only
//! the order between archives is asked of [`ArchiveStrength`], the one place that decides it.
//!
//! The rule, strongest first, for the copies of one file:
//!
//! 1. A copy of a mod picked for the file's group beats every copy of a mod that is not. Of two
//!    picked mods the one picked earlier wins; a file the earlier mod lacks falls through to the
//!    next pick (point 3).
//! 2. Copies of the same pick rank, or all without one, are ordered as usual: any loose file
//!    beats any archive and a later loose folder beats an earlier one (point 8); of two archives
//!    the one loaded first wins, which is not verified in the game.
//!
//! There is no fixed limit on mods, picks or files.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use nvdata_precedence::{ArchiveStrength, ArchiveTier, PathRefused, VPath};

use crate::classify::Classification;
use crate::id::{FileKind, GroupId, ModId};
use crate::picks::{PickRanks, Picks};

/// Where a mod keeps a copy of a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Layer {
    /// Inside one of the mod's archives, of this tier.
    Archive(ArchiveTier),
    /// A loose file.
    Loose,
}

/// How strong a copy is among copies of one pick rank: any loose file is above every archive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum LayerStrength {
    Archive(ArchiveStrength),
    Loose(usize),
}

impl Layer {
    /// The strength of a copy in this layer whose source is at `position` of the list.
    fn strength(self, position: usize) -> LayerStrength {
        match self {
            Self::Archive(tier) => LayerStrength::Archive(ArchiveStrength::new(tier, position)),
            Self::Loose => LayerStrength::Loose(position),
        }
    }
}

/// One source of files: a mod's loose folder, or one of its archives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// The mod. The game's own data folder is not a source: a texture that only the game has is then
    /// won by nobody here, and a picked mesh that names it gives no [`Warning`].
    pub mod_id: ModId,
    /// Loose or archive.
    pub layer: Layer,
    /// The files, in any spelling.
    pub files: Vec<String>,
}

/// One copy of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// The mod that provides it.
    pub mod_id: ModId,
    /// Loose or archive.
    pub layer: Layer,
    /// The place of the mod among the picks of the file's group, when it is picked.
    pub rank: Option<u64>,
}

/// Why a copy won.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// No pick applies to the file: its group has none, or it is not a texture or a mesh. The
    /// usual order decided.
    NoPick,
    /// A picked mod provides the file and its copy won.
    Picked {
        /// The place of the winning mod among the group's picks, 0 for the first.
        place: usize,
        /// The mods picked before it, which do not provide the file.
        passed: Vec<ModId>,
    },
    /// The group has picks but no picked mod provides the file; the usual order decided.
    NoPickedModProvides {
        /// The mods picked for the group, strongest first.
        picks: Vec<ModId>,
    },
}

/// The outcome for one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// The winning copy.
    pub winner: Candidate,
    /// Every copy, weakest first; the last is the winner.
    pub order: Vec<Candidate>,
    /// Why.
    pub reason: Reason,
}

/// The table "mesh to the textures it refers to", folded paths, for the warning about meshes and
/// textures that come from different mods.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MeshTextures {
    table: BTreeMap<String, BTreeSet<String>>,
}

impl MeshTextures {
    /// An empty table.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Says that a mesh refers to a texture.
    ///
    /// # Errors
    ///
    /// [`PathRefused`] when either is not a relative path inside its folder.
    pub fn add(&mut self, mesh: &str, texture: &str) -> Result<(), PathRefused> {
        let mesh = VPath::new(mesh)?;
        let texture = VPath::new(texture)?;
        self.table
            .entry(mesh.as_str().to_owned())
            .or_default()
            .insert(texture.as_str().to_owned());
        Ok(())
    }

    /// The textures a folded mesh path refers to.
    #[must_use]
    pub fn textures(&self, mesh: &str) -> Option<&BTreeSet<String>> {
        self.table.get(mesh)
    }
}

/// Something the player should look at. Warnings are data: the view words them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Warning {
    /// The picked mod has no texture or mesh in the group, or the group has no file at all.
    PickSelectsNothing {
        /// The group.
        group: GroupId,
        /// The mod.
        mod_id: ModId,
    },
    /// The picked mod has files in the group, but an earlier pick wins all of them.
    PickWinsNothing {
        /// The group.
        group: GroupId,
        /// The mod.
        mod_id: ModId,
    },
    /// A mesh won through a pick refers to a texture whose winner is another mod.
    MeshTextureFromOtherMod {
        /// The folded path of the mesh.
        mesh: String,
        /// The mod whose mesh won.
        mesh_mod: ModId,
        /// The folded path of the texture.
        texture: String,
        /// The mod whose texture won.
        texture_mod: ModId,
        /// Whether the mesh's mod has a copy of the texture that lost.
        mesh_mod_has_texture: bool,
    },
}

/// The result of [`resolve`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolution {
    /// The outcome of every file, by folded path.
    pub files: BTreeMap<String, Resolved>,
    /// Warnings: pick warnings in the order of the picks, then mesh warnings by path.
    pub warnings: Vec<Warning>,
    /// Spellings that are not paths, sorted; they are in no source.
    pub refused: Vec<String>,
}

impl Resolution {
    /// The winning mod of a folded path.
    #[must_use]
    pub fn winner(&self, folded: &str) -> Option<&ModId> {
        self.files
            .get(folded)
            .map(|resolved| &resolved.winner.mod_id)
    }
}

/// The key a copy is ordered by: weakest smallest.
fn strength(candidate: &Candidate, position: usize) -> (u8, Reverse<u64>, LayerStrength) {
    let layer = candidate.layer.strength(position);
    match candidate.rank {
        Some(rank) => (1, Reverse(rank), layer),
        None => (0, Reverse(0), layer),
    }
}

/// Resolves every file of `sources` under `picks`.
///
/// The loose folders of `sources` are lowest priority first, so that a later one beats an earlier
/// one. Its archives are in the order the game loads them, which is not the priority of the mods.
/// `classification` must cover the files (a file it does not know
/// is in no group and no pick applies to it).
#[must_use]
pub fn resolve(
    sources: &[Source],
    picks: &Picks,
    classification: &Classification,
    mesh_textures: &MeshTextures,
) -> Resolution {
    let ranks = PickRanks::new(picks, classification);
    let mut refused: BTreeSet<String> = BTreeSet::new();
    // Folded path to its copies with the position of the source they come from.
    let mut copies: BTreeMap<String, Vec<(Candidate, usize)>> = BTreeMap::new();
    for (position, source) in sources.iter().enumerate() {
        let mut own: BTreeSet<String> = BTreeSet::new();
        for file in &source.files {
            match VPath::new(file) {
                Ok(path) => {
                    own.insert(path.as_str().to_owned());
                }
                Err(_) => {
                    refused.insert(file.clone());
                }
            }
        }
        for path in own {
            let rank = ranks.rank(source.mod_id.as_str(), &path).map(|rank| rank.0);
            copies.entry(path).or_default().push((
                Candidate {
                    mod_id: source.mod_id.clone(),
                    layer: source.layer,
                    rank,
                },
                position,
            ));
        }
    }

    let mut files = BTreeMap::new();
    for (path, mut list) in copies {
        list.sort_by_key(|(candidate, position)| strength(candidate, *position));
        let order: Vec<Candidate> = list.into_iter().map(|(candidate, _)| candidate).collect();
        let Some(winner) = order.last().cloned() else {
            continue;
        };
        let group_picks = group_picks(picks, classification, &path);
        let reason = match (&group_picks, winner.rank) {
            (None, _) => Reason::NoPick,
            (Some(mods), Some(rank)) => Reason::Picked {
                place: usize::try_from(rank).unwrap_or(usize::MAX),
                passed: mods
                    .iter()
                    .take(usize::try_from(rank).unwrap_or(usize::MAX))
                    .cloned()
                    .collect(),
            },
            (Some(mods), None) => Reason::NoPickedModProvides {
                picks: mods.clone(),
            },
        };
        files.insert(
            path,
            Resolved {
                winner,
                order,
                reason,
            },
        );
    }

    let mut warnings = pick_warnings(picks, classification, &files);
    warnings.extend(mesh_warnings(&files, mesh_textures));
    Resolution {
        files,
        warnings,
        refused: refused.into_iter().collect(),
    }
}

/// The mods picked for the group of a path, when the path is a texture or a mesh whose group has
/// picks.
fn group_picks(picks: &Picks, classification: &Classification, path: &str) -> Option<Vec<ModId>> {
    let placed = classification.get(path)?;
    if placed.kind == FileKind::Other {
        return None;
    }
    let mods: Vec<ModId> = picks.for_group(&placed.group).cloned().collect();
    if mods.is_empty() { None } else { Some(mods) }
}

fn pick_warnings(
    picks: &Picks,
    classification: &Classification,
    files: &BTreeMap<String, Resolved>,
) -> Vec<Warning> {
    // Per group and mod: how many pickable files the mod has, and how many it wins by a pick.
    let mut provides: BTreeMap<(&GroupId, &ModId), usize> = BTreeMap::new();
    let mut wins: BTreeMap<(&GroupId, &ModId), usize> = BTreeMap::new();
    for (path, resolved) in files {
        let Some(placed) = classification.get(path) else {
            continue;
        };
        if placed.kind == FileKind::Other {
            continue;
        }
        for candidate in &resolved.order {
            *provides
                .entry((&placed.group, &candidate.mod_id))
                .or_default() += 1;
        }
        if matches!(resolved.reason, Reason::Picked { .. }) {
            *wins
                .entry((&placed.group, &resolved.winner.mod_id))
                .or_default() += 1;
        }
    }
    let mut warnings = Vec::new();
    for pick in picks.picks() {
        let key = (&pick.group, &pick.mod_id);
        if provides.get(&key).copied().unwrap_or(0) == 0 {
            warnings.push(Warning::PickSelectsNothing {
                group: pick.group.clone(),
                mod_id: pick.mod_id.clone(),
            });
        } else if wins.get(&key).copied().unwrap_or(0) == 0 {
            warnings.push(Warning::PickWinsNothing {
                group: pick.group.clone(),
                mod_id: pick.mod_id.clone(),
            });
        }
    }
    warnings
}

fn mesh_warnings(files: &BTreeMap<String, Resolved>, mesh_textures: &MeshTextures) -> Vec<Warning> {
    let mut warnings = Vec::new();
    for (mesh, resolved) in files {
        if !matches!(resolved.reason, Reason::Picked { .. }) {
            continue;
        }
        let Some(textures) = mesh_textures.textures(mesh) else {
            continue;
        };
        for texture in textures {
            let Some(texture_resolved) = files.get(texture) else {
                continue;
            };
            if texture_resolved.winner.mod_id == resolved.winner.mod_id {
                continue;
            }
            warnings.push(Warning::MeshTextureFromOtherMod {
                mesh: mesh.clone(),
                mesh_mod: resolved.winner.mod_id.clone(),
                texture: texture.clone(),
                texture_mod: texture_resolved.winner.mod_id.clone(),
                mesh_mod_has_texture: texture_resolved
                    .order
                    .iter()
                    .any(|copy| copy.mod_id == resolved.winner.mod_id),
            });
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{UseTable, classify};
    use crate::ruleset::RuleSet;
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
[[rule]]
group = "roads"
folder = "roads"
[[rule]]
group = "rocks"
folder = "rocks"
"#;

    fn m(text: &str) -> ModId {
        ModId::new(text).unwrap()
    }

    fn g(text: &str) -> GroupId {
        GroupId::new(text).unwrap()
    }

    fn src(mod_id: &str, layer: Layer, files: &[&str]) -> Source {
        Source {
            mod_id: m(mod_id),
            layer,
            files: files.iter().map(|f| (*f).to_owned()).collect(),
        }
    }

    fn loose(mod_id: &str, files: &[&str]) -> Source {
        src(mod_id, Layer::Loose, files)
    }

    fn picks(list: &[(&str, &str)]) -> Picks {
        Picks::new(
            list.iter()
                .map(|(group, mod_id)| crate::picks::Pick {
                    group: g(group),
                    mod_id: m(mod_id),
                })
                .collect(),
        )
        .unwrap()
    }

    fn run(sources: &[Source], list: &Picks) -> Resolution {
        let all: Vec<&str> = sources
            .iter()
            .flat_map(|s| s.files.iter().map(String::as_str))
            .collect();
        let classification = classify(all, &RuleSet::parse(RULES).unwrap(), &UseTable::new());
        resolve(sources, list, &classification, &MeshTextures::new())
    }

    fn winner(result: &Resolution, path: &str) -> String {
        result.winner(path).expect("resolved").to_string()
    }

    #[test]
    fn without_picks_the_later_folder_wins() {
        let result = run(
            &[
                loose("low", &["roads/a.dds", "rocks/b.dds"]),
                loose("high", &["roads/a.dds"]),
            ],
            &Picks::default(),
        );
        assert_eq!(winner(&result, "roads/a.dds"), "high");
        assert_eq!(winner(&result, "rocks/b.dds"), "low");
        let resolved = &result.files["roads/a.dds"];
        assert_eq!(resolved.reason, Reason::NoPick);
        assert_eq!(resolved.order.len(), 2);
        assert_eq!(resolved.order.last(), Some(&resolved.winner));
        assert!(resolved.order.iter().all(|c| c.rank.is_none()));
        assert_eq!(result.warnings, []);
    }

    #[test]
    fn a_picked_mod_wins_its_group_whatever_its_priority() {
        covers(&[ids::staging::asset_groups::PICK_WINS_GROUP]);
        let sources = [
            loose("picked", &["roads/a.dds"]),
            loose("high", &["roads/a.dds"]),
        ];
        let result = run(&sources, &picks(&[("roads", "picked")]));
        assert_eq!(winner(&result, "roads/a.dds"), "picked");
        assert_eq!(
            result.files["roads/a.dds"].reason,
            Reason::Picked {
                place: 0,
                passed: vec![]
            }
        );
        assert_eq!(result.files["roads/a.dds"].winner.rank, Some(0));
    }

    #[test]
    fn a_pick_leaves_other_groups_alone() {
        let sources = [
            loose("picked", &["roads/a.dds", "rocks/b.dds"]),
            loose("high", &["roads/a.dds", "rocks/b.dds"]),
        ];
        let result = run(&sources, &picks(&[("roads", "picked")]));
        assert_eq!(winner(&result, "roads/a.dds"), "picked");
        assert_eq!(winner(&result, "rocks/b.dds"), "high");
        assert_eq!(result.files["rocks/b.dds"].reason, Reason::NoPick);
    }

    #[test]
    fn a_file_the_picked_mod_lacks_falls_through_to_the_next_pick_then_to_priority() {
        covers(&[ids::staging::asset_groups::PICK_WINS_GROUP]);
        let sources = [
            loose("third", &["roads/a.dds", "roads/b.dds", "roads/c.dds"]),
            loose("second", &["roads/a.dds", "roads/b.dds"]),
            loose("first", &["roads/a.dds"]),
            loose("unpicked", &["roads/a.dds", "roads/b.dds", "roads/c.dds"]),
        ];
        let result = run(&sources, &picks(&[("roads", "first"), ("roads", "second")]));
        assert_eq!(winner(&result, "roads/a.dds"), "first");
        assert_eq!(winner(&result, "roads/b.dds"), "second");
        assert_eq!(
            result.files["roads/b.dds"].reason,
            Reason::Picked {
                place: 1,
                passed: vec![m("first")]
            }
        );
        // Neither pick has it: normal priority, here the last folder.
        assert_eq!(winner(&result, "roads/c.dds"), "unpicked");
        assert_eq!(
            result.files["roads/c.dds"].reason,
            Reason::NoPickedModProvides {
                picks: vec![m("first"), m("second")]
            }
        );
    }

    #[test]
    fn the_earlier_pick_is_the_stronger_whatever_the_priority_of_the_mods() {
        let sources = [
            loose("early", &["roads/a.dds"]),
            loose("late", &["roads/a.dds"]),
        ];
        let result = run(&sources, &picks(&[("roads", "late"), ("roads", "early")]));
        assert_eq!(winner(&result, "roads/a.dds"), "late");
        let result = run(&sources, &picks(&[("roads", "early"), ("roads", "late")]));
        assert_eq!(winner(&result, "roads/a.dds"), "early");
    }

    #[test]
    fn a_loose_file_beats_an_archive_of_the_same_pick_rank() {
        covers(&[ids::staging::asset_groups::LOOSE_BEATS_ARCHIVE]);
        let sources = [
            loose("other", &["roads/a.dds"]),
            src("picked", Layer::Loose, &["roads/a.dds"]),
            src(
                "picked",
                Layer::Archive(ArchiveTier::Plugin),
                &["roads/a.dds"],
            ),
        ];
        let result = run(&sources, &picks(&[("roads", "picked")]));
        assert_eq!(result.winner("roads/a.dds"), Some(&m("picked")));
        assert_eq!(result.files["roads/a.dds"].winner.layer, Layer::Loose);
        // Whatever the order the sources were added in.
        let reversed = [sources[2].clone(), sources[1].clone(), sources[0].clone()];
        let result = run(&reversed, &picks(&[("roads", "picked")]));
        assert_eq!(result.files["roads/a.dds"].winner.layer, Layer::Loose);
    }

    #[test]
    fn a_picked_archive_beats_an_unpicked_loose_file() {
        let sources = [
            src(
                "picked",
                Layer::Archive(ArchiveTier::IniList),
                &["roads/a.dds"],
            ),
            loose("other", &["roads/a.dds"]),
        ];
        let result = run(&sources, &picks(&[("roads", "picked")]));
        assert_eq!(winner(&result, "roads/a.dds"), "picked");
        assert_eq!(
            result.files["roads/a.dds"].winner.layer,
            Layer::Archive(ArchiveTier::IniList)
        );
    }

    #[test]
    fn without_a_pick_any_loose_file_beats_any_archive_and_the_tier_loaded_first_wins() {
        let sources = [
            loose("loose", &["a/x.dds"]),
            src(
                "plugin",
                Layer::Archive(ArchiveTier::Plugin),
                &["a/x.dds", "a/y.dds", "a/z.dds"],
            ),
            src(
                "patch",
                Layer::Archive(ArchiveTier::Patch),
                &["a/y.dds", "a/z.dds"],
            ),
            src(
                "ini",
                Layer::Archive(ArchiveTier::IniList),
                &["a/x.dds", "a/y.dds"],
            ),
        ];
        let result = run(&sources, &Picks::default());
        assert_eq!(winner(&result, "a/x.dds"), "loose");
        assert_eq!(winner(&result, "a/y.dds"), "ini");
        assert_eq!(winner(&result, "a/z.dds"), "patch");
    }

    #[test]
    fn of_two_archives_of_one_tier_the_one_loaded_first_wins() {
        let tier = Layer::Archive(ArchiveTier::Plugin);
        let result = run(
            &[
                src("one", tier, &["a/x.dds"]),
                src("two", tier, &["a/x.dds"]),
            ],
            &Picks::default(),
        );
        assert_eq!(winner(&result, "a/x.dds"), "one");
    }

    #[test]
    fn a_picked_archive_wins_whether_it_is_loaded_first_or_last() {
        let tier = Layer::Archive(ArchiveTier::Plugin);
        let sources = [
            src("early", tier, &["roads/a.dds"]),
            src("late", tier, &["roads/a.dds"]),
        ];
        for picked in ["early", "late"] {
            let result = run(&sources, &picks(&[("roads", picked)]));
            assert_eq!(winner(&result, "roads/a.dds"), picked);
        }
    }

    #[test]
    fn a_file_that_is_not_a_texture_or_a_mesh_is_never_picked() {
        let sources = [
            loose("picked", &["roads/a.wav"]),
            loose("high", &["roads/a.wav"]),
        ];
        let result = run(&sources, &picks(&[("roads", "picked")]));
        assert_eq!(winner(&result, "roads/a.wav"), "high");
        assert_eq!(result.files["roads/a.wav"].reason, Reason::NoPick);
    }

    #[test]
    fn a_file_the_classification_does_not_know_is_never_picked() {
        let sources = [
            loose("picked", &["roads/a.dds"]),
            loose("high", &["roads/a.dds"]),
        ];
        let empty = Classification::default();
        let result = resolve(
            &sources,
            &picks(&[("roads", "picked")]),
            &empty,
            &MeshTextures::new(),
        );
        assert_eq!(winner(&result, "roads/a.dds"), "high");
    }

    #[test]
    fn spellings_fold_a_source_counts_a_path_once_and_non_paths_are_listed() {
        let sources = [loose(
            "one",
            &["Roads\\A.DDS", "roads/a.dds", "../out", "/abs"],
        )];
        let result = run(&sources, &Picks::default());
        assert_eq!(result.files.len(), 1);
        assert_eq!(result.files["roads/a.dds"].order.len(), 1);
        assert_eq!(result.refused, ["../out", "/abs"]);
    }

    #[test]
    fn a_pick_for_a_mod_without_files_in_the_group_selects_nothing() {
        covers(&[ids::staging::asset_groups::PICK_WARNINGS]);
        let sources = [
            loose("has", &["roads/a.dds"]),
            loose("lacks", &["rocks/b.dds"]),
        ];
        let result = run(
            &sources,
            &picks(&[("roads", "lacks"), ("roads", "ghost"), ("sky", "has")]),
        );
        assert_eq!(
            result.warnings,
            [
                Warning::PickSelectsNothing {
                    group: g("roads"),
                    mod_id: m("lacks")
                },
                Warning::PickSelectsNothing {
                    group: g("roads"),
                    mod_id: m("ghost")
                },
                Warning::PickSelectsNothing {
                    group: g("sky"),
                    mod_id: m("has")
                },
            ]
        );
        assert_eq!(winner(&result, "roads/a.dds"), "has");
    }

    #[test]
    fn a_pick_that_an_earlier_pick_covers_completely_wins_nothing() {
        let sources = [
            loose("first", &["roads/a.dds"]),
            loose("second", &["roads/a.dds"]),
        ];
        let result = run(&sources, &picks(&[("roads", "first"), ("roads", "second")]));
        assert_eq!(
            result.warnings,
            [Warning::PickWinsNothing {
                group: g("roads"),
                mod_id: m("second")
            }]
        );
        let sources = [
            loose("first", &["roads/a.dds"]),
            loose("second", &["roads/a.dds", "roads/b.dds"]),
        ];
        assert_eq!(
            run(&sources, &picks(&[("roads", "first"), ("roads", "second")])).warnings,
            []
        );
    }

    #[test]
    fn a_picked_mesh_whose_texture_comes_from_another_mod_is_warned_about() {
        covers(&[ids::staging::asset_groups::PICK_WARNINGS]);
        let sources = [
            loose("meshes-mod", &["roads/m.nif", "rocks/t.dds"]),
            loose("tex-mod", &["rocks/t.dds"]),
        ];
        let list = picks(&[("roads", "meshes-mod")]);
        let classification = classify(
            sources.iter().flat_map(|s| s.files.iter()),
            &RuleSet::parse(RULES).unwrap(),
            &UseTable::new(),
        );
        let mut table = MeshTextures::new();
        table.add("Roads\\M.nif", "rocks/T.dds").unwrap();
        table.add("roads/m.nif", "rocks/gone.dds").unwrap();
        assert!(table.add("../x", "a").is_err());
        assert!(table.add("a", "/x").is_err());
        assert_eq!(table.textures("roads/m.nif").unwrap().len(), 2);
        let result = resolve(&sources, &list, &classification, &table);
        assert_eq!(
            result.warnings,
            [Warning::MeshTextureFromOtherMod {
                mesh: "roads/m.nif".into(),
                mesh_mod: m("meshes-mod"),
                texture: "rocks/t.dds".into(),
                texture_mod: m("tex-mod"),
                mesh_mod_has_texture: true,
            }]
        );
        // Picking the textures too removes the warning.
        let both = picks(&[("roads", "meshes-mod"), ("rocks", "meshes-mod")]);
        assert_eq!(
            resolve(&sources, &both, &classification, &table).warnings,
            []
        );
        // A mesh that won by priority only is not warned about.
        let none = resolve(&sources, &Picks::default(), &classification, &table);
        assert_eq!(none.warnings, []);
    }

    #[test]
    fn the_mesh_warning_says_when_the_mesh_mod_has_no_copy_of_the_texture() {
        let sources = [
            loose("meshes-mod", &["roads/m.nif"]),
            loose("game", &["rocks/t.dds"]),
        ];
        let classification = classify(
            sources.iter().flat_map(|s| s.files.iter()),
            &RuleSet::parse(RULES).unwrap(),
            &UseTable::new(),
        );
        let mut table = MeshTextures::new();
        table.add("roads/m.nif", "rocks/t.dds").unwrap();
        let result = resolve(
            &sources,
            &picks(&[("roads", "meshes-mod")]),
            &classification,
            &table,
        );
        assert!(matches!(
            result.warnings[..],
            [Warning::MeshTextureFromOtherMod {
                mesh_mod_has_texture: false,
                ..
            }]
        ));
    }

    #[test]
    fn the_layers_order_by_strength() {
        let archive = |tier, position| Layer::Archive(tier).strength(position);
        assert!(Layer::Loose.strength(1) > Layer::Loose.strength(0));
        assert!(Layer::Loose.strength(0) > archive(ArchiveTier::IniList, 0));
        assert!(archive(ArchiveTier::IniList, 9) > archive(ArchiveTier::Patch, 0));
        assert!(archive(ArchiveTier::Patch, 9) > archive(ArchiveTier::Plugin, 0));
        assert!(archive(ArchiveTier::Plugin, 0) > archive(ArchiveTier::Plugin, 1));
    }
}
