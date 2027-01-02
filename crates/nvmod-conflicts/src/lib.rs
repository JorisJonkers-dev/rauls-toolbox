// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-conflicts
//! File-level conflicts and the virtual Data tree of a profile, as MO2 shows them (read only; nothing is written).
//!
//! The layers are, from the highest priority: Overwrite, the enabled Mods in `modlist.txt` order (the first line
//! wins), and the base copy's `Data` folder. Winners and their order come from `nvdata-vfs`, the one source of file precedence, which also compares paths without case. A Mod's
//! `.mohidden` files and its `meta.ini` are not providers. The base copy takes part in the tree but not in the
//! conflicts (MO2 does not count a Mod that replaces a game file as a conflict).
#![forbid(unsafe_code)]

mod analysis;
pub mod archives;
mod base;
pub mod groups;
mod without;

pub use analysis::{analyze, analyze_with, tree_of, tree_of_with};
use base::collect_base;
pub use nvdata_vfs::{Provider as FileProvider, Vfs};
use nvmod_assets::{PickOrder, Picks, RuleSet};
use nvmod_instance::{NvmodInstance, find_ci};
use serde::Serialize;
use std::collections::HashSet;
pub use without::{Change, Without, tree_without};

/// The provider name of the base copy in the tree.
pub const BASE_SOURCE: &str = "the base copy";
/// The provider name of the Overwrite folder.
pub const OVERWRITE_SOURCE: &str = "Overwrite";

/// Why a report was not made (exit code 2 for the command line).
#[derive(Debug, PartialEq, Eq)]
pub enum ConflictError {
    /// A profile, folder or list that cannot be read, or a Mod that is not in the profile.
    Refused(String),
}

/// What kind of layer provides files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// An enabled Mod.
    Mod,
    /// The Overwrite folder, above every Mod.
    Overwrite,
    /// The base copy's `Data` folder, below every Mod.
    Base,
}

/// The files one layer provides: unique without case, as the layer spells them.
#[derive(Debug, Clone)]
pub struct Layer {
    /// The Mod folder name, [`OVERWRITE_SOURCE`] or [`BASE_SOURCE`].
    pub name: String,
    /// What it is.
    pub kind: Kind,
    /// Relative paths with `/`.
    pub files: Vec<String>,
}

/// One spelling of a path and who provides it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Source {
    /// The layer.
    #[serde(rename = "mod")]
    pub name: String,
    /// The path as that layer spells it.
    pub path: String,
}

/// A path that more than one Mod provides.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Contested {
    /// The lowercased path, as in the Staging tree.
    pub path: String,
    /// Who wins it.
    pub winner: Source,
    /// Who loses it, the highest priority first.
    pub losers: Vec<Source>,
}

/// The conflict flags of one layer, as MO2 computes them.
// The four flags are MO2's own and are printed as four booleans.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ModConflict {
    /// The Mod folder name, or `Overwrite`.
    pub name: String,
    /// `mod` or `overwrite`.
    pub kind: Kind,
    /// 1 is the highest priority Mod; absent for Overwrite.
    pub position: Option<usize>,
    /// Files it provides.
    pub files: usize,
    /// Contested paths it wins.
    pub wins: usize,
    /// Paths it provides and loses.
    pub losses: usize,
    /// Wins at least one contested path.
    pub overwrites: bool,
    /// Loses at least one path.
    pub overwritten: bool,
    /// Both of the above.
    pub mixed: bool,
    /// Provides files and loses every one of them.
    pub redundant: bool,
    /// The layers whose files it replaces, highest priority first.
    pub overwrites_mods: Vec<String>,
    /// The layers that replace its files, highest priority first.
    pub overwritten_by_mods: Vec<String>,
}

/// An enabled Mod the conflict report leaves out, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Excluded {
    /// The Mod folder name.
    #[serde(rename = "mod")]
    pub name: String,
    /// The reason, one line.
    pub reason: String,
}

/// The conflicts of a profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    /// The profile.
    pub profile: String,
    /// Overwrite (when present) and every enabled Mod, highest priority first.
    pub mods: Vec<ModConflict>,
    /// Every contested path once, in path order.
    pub conflicts: Vec<Contested>,
    /// What was not used to make the report, one sentence each: the asset rules of the Instance when their file
    /// cannot be read. Absent when there is nothing to say.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<String>,
    /// Enabled Mods left out of the report (a generated Mod), one reason each; absent when none was.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub excluded: Vec<Excluded>,
    /// The archive axes (`conflicts --archives`); absent otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archives: Option<archives::ArchiveReport>,
}

/// One path of the virtual Data folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TreeEntry {
    /// The lowercased path, as in the Staging tree.
    pub path: String,
    /// The layer that provides it.
    pub provider: String,
    /// The path as that layer spells it.
    pub source_path: String,
}

/// The virtual Data folder of a profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Tree {
    /// The profile.
    pub profile: String,
    /// Every path once, in path order.
    pub entries: Vec<TreeEntry>,
}

fn unique(files: Vec<(String, std::path::PathBuf)>) -> Vec<String> {
    let mut seen = HashSet::new();
    files
        .into_iter()
        .filter(|(relative, _)| seen.insert(relative.to_lowercase()))
        .map(|(relative, _)| relative)
        .collect()
}

/// Read the layers of `profile` from disk, highest priority first. The base copy is the last layer when
/// `with_base` is set.
///
/// # Errors
/// `Refused` when the profile or its `modlist.txt` is missing or unreadable, or the base copy has no `Data` folder.
pub fn scan(
    instance: &NvmodInstance,
    profile: &str,
    with_base: bool,
) -> Result<Vec<Layer>, ConflictError> {
    let refuse = ConflictError::Refused;
    if !instance.profile_dir(profile).is_dir() {
        return Err(refuse(format!("the Instance has no profile `{profile}`")));
    }
    let list = instance.profile_dir(profile).join("modlist.txt");
    let bytes = nvdata_vfs::limited::read_limited(&list)
        .map_err(|e| refuse(format!("{}: {e}", list.display())))?;
    let modlist = nvmod_mo2::Modlist::parse(&nvdata_text::decode(&bytes));
    let mut layers = Vec::new();
    let overwrite = instance.root.join(nvmod_deploy::OVERWRITE_DIR);
    if overwrite.is_dir() {
        layers.push(Layer {
            name: OVERWRITE_SOURCE.to_owned(),
            kind: Kind::Overwrite,
            files: unique(nvmod_deploy::mod_files(&overwrite)),
        });
    }
    for entry in modlist.enabled_mods() {
        let dir = instance.mod_dir(&entry.name);
        if dir.is_dir() {
            layers.push(Layer {
                name: entry.name.clone(),
                kind: Kind::Mod,
                files: unique(nvmod_deploy::mod_files(&dir)),
            });
        }
    }
    if with_base {
        let data = find_ci(&instance.config.base, "Data")
            .filter(|p| p.is_dir())
            .ok_or_else(|| {
                refuse(format!(
                    "the base copy {} has no Data folder",
                    instance.config.base.display()
                ))
            })?;
        let mut files = Vec::new();
        collect_base(&data, "", &mut files);
        layers.push(Layer {
            name: BASE_SOURCE.to_owned(),
            kind: Kind::Base,
            files: unique(files),
        });
    }
    Ok(layers)
}

/// The resolved view of `layers` (highest priority first, as [`scan`] returns them) in `nvdata-vfs`, the one source of
/// file precedence: the layers are its loose folders, a layer of kind Overwrite is its overwrite folder (above every
/// Mod, whatever its place in the list) and the picks of `order` are its override ranks. Native code plugins are
/// mounted like any other file: this lists files, it never loads them.
#[must_use]
pub fn vfs_of(layers: Vec<Layer>, order: &PickOrder) -> Vfs {
    builder_of(layers, order).build()
}

/// [`vfs_of`] with no picks: the winners of the priority order alone.
#[must_use]
pub fn plain_vfs_of(layers: Vec<Layer>) -> Vfs {
    vfs_of(layers, &PickOrder::none())
}

/// [`vfs_of`] before it is built, for a caller that adds archives. The lists of files go into it, not copies of them: a
/// long Mod list has more than a million files.
pub(crate) fn builder_of(layers: Vec<Layer>, order: &PickOrder) -> nvdata_vfs::VfsBuilder {
    let mut builder = nvdata_vfs::VfsBuilder::new().keep_native_plugins();
    // No picks, no ranks: the VFS then keeps the usual order without looking at any copy.
    if !order.is_none() {
        builder = builder.override_ranks(order.override_ranks());
    }
    let (overwrite, others): (Vec<Layer>, Vec<Layer>) =
        layers.into_iter().partition(|l| l.kind == Kind::Overwrite);
    if let Some(name) = overwrite.first().map(|l| l.name.clone()) {
        builder = builder.overwrite_listing(&name, overwrite.into_iter().flat_map(|l| l.files));
    }
    // The VFS takes the lowest priority first.
    for layer in others.into_iter().rev() {
        builder = builder.loose_listing(&layer.name, layer.files);
    }
    builder
}

/// The order the `picks` of a Profile give to the copies of the files of `layers`: files are classified by
/// `rule_set`, and a layer named Overwrite stays on top. No picks gives an order that changes nothing.
#[must_use]
pub fn pick_order(picks: &Picks, rule_set: &RuleSet, layers: &[Layer]) -> PickOrder {
    PickOrder::for_paths(
        picks,
        rule_set,
        layers
            .iter()
            .flat_map(|layer| layer.files.iter().map(String::as_str)),
    )
}

/// The order that the picks stored in `profile` give to `layers` under the asset rules of the Instance, and why the
/// rules of the player are not in it.
fn stored_order(
    instance: &NvmodInstance,
    profile: &str,
    layers: &[Layer],
) -> Result<(PickOrder, Option<String>), ConflictError> {
    let dir = instance.profile_dir(profile);
    let picks = nvmod_instance::picks::load_picks(&nvbase_files::OsFs, &dir)
        .map_err(|e| ConflictError::Refused(format!("{}: {e}", dir.display())))?;
    let rules = nvmod_instance::picks::load_rules(&nvbase_files::OsFs, &instance.root);
    if picks.is_empty() {
        return Ok((PickOrder::none(), rules.problem));
    }
    Ok((pick_order(&picks, &rules.rule_set, layers), rules.problem))
}

/// Take the generated Mods out of `layers` (highest priority first) and say why. A generated Mod (the Toolbox's
/// LOD Mod) has thousands of files at the top priority and would drown the conflict view.
fn without_generated(instance: &NvmodInstance, layers: Vec<Layer>) -> (Vec<Layer>, Vec<Excluded>) {
    let mut excluded = Vec::new();
    let kept = layers
        .into_iter()
        .filter(|layer| {
            let generated = layer.kind == Kind::Mod
                && nvmod_mo2::metaini::is_generated_mod_dir(&instance.mod_dir(&layer.name));
            if generated {
                excluded.push(Excluded {
                    name: layer.name.clone(),
                    reason: format!(
                        "`{}` is a generated mod ({}); its paths are not listed as conflicts",
                        layer.name,
                        nvmod_core::plural(layer.files.len(), "file")
                    ),
                });
            }
            !generated
        })
        .collect();
    (kept, excluded)
}

/// The file a provider of the tree stands for: in Overwrite, in the Mod's folder or in the base copy's `Data`.
#[must_use]
pub fn provider_file(
    instance: &NvmodInstance,
    provider: &FileProvider,
) -> Option<std::path::PathBuf> {
    let root = match provider.source.as_str() {
        BASE_SOURCE => find_ci(&instance.config.base, "Data")?,
        OVERWRITE_SOURCE => instance.root.join(nvmod_deploy::OVERWRITE_DIR),
        name => instance.mod_dir(name),
    };
    Some(root.join(&provider.spelling))
}

/// The conflicts of `profile`, read from disk.
///
/// # Errors
/// See [`scan`].
pub fn conflicts(instance: &NvmodInstance, profile: &str) -> Result<Report, ConflictError> {
    let (layers, excluded) = without_generated(instance, scan(instance, profile, false)?);
    let (order, problem) = stored_order(instance, profile, &layers)?;
    let mut report = analyze_with(profile, layers, &order);
    report.problems.extend(problem);
    report.excluded = excluded;
    Ok(report)
}

/// The conflicts of `profile` with the archive axes: which archives load, and where an archive and a loose file or
/// another archive collide.
///
/// # Errors
/// See [`scan`].
pub fn conflicts_with_archives(
    instance: &NvmodInstance,
    profile: &str,
) -> Result<Report, ConflictError> {
    let (layers, excluded) = without_generated(instance, scan(instance, profile, false)?);
    let (order, problem) = stored_order(instance, profile, &layers)?;
    let archives = archives::archive_report(instance, profile, &layers);
    let mut report = analyze_with(profile, layers, &order);
    report.problems.extend(problem);
    report.excluded = excluded;
    report.archives = Some(archives);
    Ok(report)
}

/// The archive audit of `profile` (see [`archives::audit`]).
///
/// # Errors
/// See [`scan`].
pub fn audit_archives(
    instance: &NvmodInstance,
    profile: &str,
) -> Result<Vec<nvmod_core::Finding>, ConflictError> {
    Ok(archives::audit(
        instance,
        profile,
        &scan(instance, profile, true)?,
    ))
}

/// The virtual Data folder of `profile`, read from disk.
///
/// # Errors
/// See [`scan`].
pub fn tree(instance: &NvmodInstance, profile: &str) -> Result<Tree, ConflictError> {
    let layers = scan(instance, profile, true)?;
    let (order, _) = stored_order(instance, profile, &layers)?;
    Ok(tree_of_with(profile, layers, &order))
}

impl Report {
    /// Keep only what involves the layer `name`: its own row and the contested paths it is in.
    ///
    /// # Errors
    /// `Refused` when `name` is not a layer of the report.
    pub fn only(mut self, name: &str) -> Result<Report, ConflictError> {
        if let Some(left_out) = self.excluded.iter().find(|e| e.name == name) {
            return Err(ConflictError::Refused(left_out.reason.clone()));
        }
        if !self.mods.iter().any(|m| m.name == name) {
            return Err(ConflictError::Refused(format!(
                "the profile `{}` has no enabled mod `{name}`",
                self.profile
            )));
        }
        self.mods.retain(|m| m.name == name);
        self.conflicts
            .retain(|c| c.winner.name == name || c.losers.iter().any(|l| l.name == name));
        Ok(self)
    }
}

impl Tree {
    /// Keep the entries at or under `prefix` (compared without case, `\` or `/`, whole folder names).
    #[must_use]
    pub fn under(mut self, prefix: &str) -> Tree {
        let inside = inside(prefix);
        self.entries.retain(|entry| inside(&entry.path));
        self
    }
}

/// Whether a path of a tree is at or under `prefix` (compared without case, `\` or `/`, whole folder names). Every path is
/// under an empty prefix.
fn inside(prefix: &str) -> impl Fn(&str) -> bool {
    let prefix = nvmod_core::normalize_path(prefix);
    let prefix = prefix.trim_end_matches('/').to_owned();
    let folder = format!("{prefix}/");
    move |path| prefix.is_empty() || path == prefix || path.starts_with(&folder)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::assert_is_empty)]
    use super::*;
    use nvmod_testkit::{covers, ids};
    use std::time::Instant;

    fn layer(name: &str, files: &[&str]) -> Layer {
        Layer {
            name: name.to_owned(),
            kind: Kind::Mod,
            files: files.iter().map(|f| (*f).to_owned()).collect(),
        }
    }

    #[test]
    fn winners_losers_and_flags() {
        let layers = vec![
            layer("top", &["a.nif", "Meshes/b.nif"]),
            layer("mid", &["meshes/B.nif", "c.nif", "d.nif"]),
            layer("low", &["C.nif", "d.nif", "e.nif"]),
            layer("alone", &["x.nif"]),
        ];
        let r = analyze("P", layers.clone());
        let paths: Vec<_> = r.conflicts.iter().map(|c| c.path.as_str()).collect();
        assert_eq!(paths, ["c.nif", "d.nif", "meshes/b.nif"]);
        let b = &r.conflicts[2];
        assert_eq!(
            (b.winner.name.as_str(), b.winner.path.as_str()),
            ("top", "Meshes/b.nif")
        );
        assert_eq!(b.losers[0].path, "meshes/B.nif");
        let flag = |n: &str| r.mods.iter().find(|m| m.name == n).unwrap();
        assert!(flag("top").overwrites && !flag("top").overwritten && !flag("top").mixed);
        assert!(flag("mid").mixed);
        assert!(!flag("low").redundant);
        assert!(!flag("alone").overwrites && !flag("alone").overwritten);
        assert_eq!(flag("mid").overwrites_mods, ["low"]);
        assert_eq!(flag("mid").overwritten_by_mods, ["top"]);
        assert_eq!(flag("alone").position, Some(4));
    }

    #[test]
    fn a_mod_that_loses_everything_is_redundant() {
        let r = analyze("P", vec![layer("a", &["x", "y"]), layer("b", &["X", "Y"])]);
        assert!(r.mods[1].redundant && !r.mods[0].redundant);
        let empty = analyze("P", vec![layer("e", &[])]);
        assert!(!empty.mods[0].redundant);
    }

    #[test]
    fn the_base_copy_is_in_the_tree_not_in_the_conflicts() {
        let base = Layer {
            name: BASE_SOURCE.to_owned(),
            kind: Kind::Base,
            files: vec!["Meshes/b.nif".to_owned()],
        };
        let layers = vec![layer("a", &["meshes/b.nif"]), base];
        assert!(analyze("P", layers.clone()).conflicts.is_empty());
        let t = tree_of("P", layers.clone());
        assert_eq!(t.entries[0].provider, "a");
    }

    #[test]
    fn tree_prefix_keeps_whole_folders() {
        let t = tree_of(
            "P",
            vec![layer(
                "a",
                &["meshes/x.nif", "meshes2/y.nif", "Meshes/sub/z.nif"],
            )],
        );
        let kept: Vec<_> = t
            .under("Meshes\\")
            .entries
            .into_iter()
            .map(|e| e.path)
            .collect();
        assert_eq!(kept, ["meshes/sub/z.nif", "meshes/x.nif"]);
    }

    const ROAD: &str = "Textures/Landscape/Roads/a.dds";
    const WALL: &str = "textures/architecture/w.dds";

    fn pick(group: &str, name: &str) -> nvmod_assets::Pick {
        nvmod_assets::Pick {
            group: nvmod_assets::GroupId::new(group).unwrap(),
            mod_id: nvmod_assets::ModId::new(name).unwrap(),
        }
    }

    fn picks(list: &[(&str, &str)]) -> Picks {
        Picks::new(list.iter().map(|(g, m)| pick(g, m)).collect()).unwrap()
    }

    fn winner(report: &Report, path: &str) -> String {
        report
            .conflicts
            .iter()
            .find(|c| c.path == path)
            .map_or_else(String::new, |c| c.winner.name.clone())
    }

    #[test]
    fn a_picked_mod_wins_its_group_whatever_its_priority_and_the_other_groups_are_untouched() {
        covers(&[ids::staging::asset_groups::CONFLICTS_FOLLOW_PICKS]);
        let layers = vec![
            layer("top", &[ROAD, WALL]),
            layer("mid", &[ROAD, WALL]),
            layer("low", &[ROAD, WALL]),
        ];
        let plain = analyze("P", layers.clone());
        assert_eq!(winner(&plain, "textures/landscape/roads/a.dds"), "top");
        let chosen = picks(&[("roads", "low")]);
        let order = pick_order(&chosen, &RuleSet::shipped(), &layers);
        let picked = analyze_with("P", layers.clone(), &order);
        assert_eq!(winner(&picked, "textures/landscape/roads/a.dds"), "low");
        assert_eq!(
            picked
                .conflicts
                .iter()
                .find(|c| c.path == "textures/landscape/roads/a.dds")
                .unwrap()
                .losers
                .iter()
                .map(|l| l.name.as_str())
                .collect::<Vec<_>>(),
            ["top", "mid"],
            "the losers keep their usual order"
        );
        assert_eq!(winner(&picked, WALL), "top", "another group is untouched");
        // the flags follow the winners
        let flag = |n: &str| picked.mods.iter().find(|m| m.name == n).unwrap().clone();
        assert!(flag("low").overwrites && flag("top").overwritten);
    }

    #[test]
    fn a_pick_for_a_mod_that_lacks_the_file_falls_through_to_the_next_pick_and_then_to_priority() {
        let layers = vec![
            layer("top", &[ROAD]),
            layer("mid", &[ROAD]),
            layer("low", &["textures/landscape/roads/other.dds"]),
        ];
        let order = pick_order(
            &picks(&[("roads", "low"), ("roads", "mid")]),
            &RuleSet::shipped(),
            &layers,
        );
        assert_eq!(
            winner(
                &analyze_with("P", layers.clone(), &order),
                "textures/landscape/roads/a.dds"
            ),
            "mid"
        );
        let order = pick_order(&picks(&[("roads", "low")]), &RuleSet::shipped(), &layers);
        assert_eq!(
            winner(
                &analyze_with("P", layers.clone(), &order),
                "textures/landscape/roads/a.dds"
            ),
            "top"
        );
    }

    #[test]
    fn overwrite_stays_above_a_picked_mod_and_the_tree_follows_the_same_order() {
        let overwrite = Layer {
            name: OVERWRITE_SOURCE.to_owned(),
            kind: Kind::Overwrite,
            files: vec![ROAD.to_owned()],
        };
        let layers = vec![
            overwrite,
            layer("top", &[ROAD]),
            layer("low", &[ROAD, WALL]),
        ];
        let order = pick_order(
            &picks(&[("roads", "low"), ("architecture", "low")]),
            &RuleSet::shipped(),
            &layers,
        );
        let tree = tree_of_with("P", layers.clone(), &order);
        let provider = |path: &str| {
            tree.entries
                .iter()
                .find(|e| e.path == path)
                .map(|e| e.provider.clone())
                .unwrap()
        };
        assert_eq!(provider("textures/landscape/roads/a.dds"), OVERWRITE_SOURCE);
        assert_eq!(provider(WALL), "low");
    }

    #[test]
    fn the_base_copy_stays_below_every_mod_in_the_tree() {
        let base = Layer {
            name: BASE_SOURCE.to_owned(),
            kind: Kind::Base,
            files: vec![ROAD.to_owned()],
        };
        let layers = vec![layer("top", &[ROAD]), base];
        let order = pick_order(
            &picks(&[("roads", "elsewhere")]),
            &RuleSet::shipped(),
            &layers,
        );
        let tree = tree_of_with("P", layers.clone(), &order);
        assert_eq!(tree.entries[0].provider, "top");
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;

        const PATHS: [&str; 6] = [
            "textures/landscape/roads/a.dds",
            "Textures/Landscape/Rocks/b.dds",
            "textures/architecture/d.dds",
            "meshes/landscape/roads/m.nif",
            "textures/odd/e.dds",
            "sound/x.wav",
        ];

        fn layers() -> impl Strategy<Value = Vec<Layer>> {
            prop::collection::vec(
                prop::collection::vec(prop::sample::select(PATHS.to_vec()), 0..6),
                0..5,
            )
            .prop_map(|list| {
                list.into_iter()
                    .enumerate()
                    .map(|(index, files)| Layer {
                        name: format!("m{index}"),
                        kind: Kind::Mod,
                        files: files.into_iter().map(str::to_owned).collect(),
                    })
                    .collect()
            })
        }

        proptest! {
            #[test]
            fn with_no_picks_the_report_and_the_tree_are_what_they_were(layers in layers()) {
                covers(&[ids::staging::asset_groups::NO_PICKS_CHANGES_NOTHING]);
                let order = pick_order(&Picks::default(), &RuleSet::shipped(), &layers);
                prop_assert!(order.is_none());
                prop_assert_eq!(analyze("P", layers.clone()), analyze_with("P", layers.clone(), &order));
                prop_assert_eq!(tree_of("P", layers.clone()), tree_of_with("P", layers.clone(), &order));
            }
        }
    }

    #[test]
    #[ignore = "a wall-clock bound on a shared runner; `cargo xtask bench` measures this"]
    fn three_hundred_mods_over_fifty_thousand_paths_are_fast() {
        let layers: Vec<Layer> = (0..300)
            .map(|m| {
                let files: Vec<String> = (0..50_000)
                    .filter(|p| (p * 7 + m) % 10 == 0)
                    .map(|p| format!("Meshes/Folder{}/File{p}.nif", p % 97))
                    .collect();
                Layer {
                    name: format!("mod{m}"),
                    kind: Kind::Mod,
                    files,
                }
            })
            .collect();
        // Only the analysis is timed: building the 1.5 million fixture paths in a debug build took most of the 10 s on
        // the macOS runner and is not what the bound is about.
        let start = Instant::now();
        let r = analyze("P", layers.clone());
        let took = start.elapsed();
        assert!(!r.conflicts.is_empty());
        assert!(took.as_secs() < 10, "took {took:?}");
    }
}
