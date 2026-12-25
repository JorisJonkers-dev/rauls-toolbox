// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-stage
//! The plan of a Staging tree: which source file ends up at which lowercased path.
//!
//! Who wins a path is not decided here: the plan asks `nvdata-vfs`, the one source of file precedence, and only
//! turns its view into the files to link.

use nvdata_vfs::{ArchiveListing, ArchiveTier, Problem, SourceKind, Vfs, VfsBuilder};
use nvmod_assets::PickOrder;
use nvmod_core::{Finding, Severity};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Files of one Mod that differ only in case.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Collision {
    /// The Mod (folder name) the files are in.
    pub mod_name: String,
    /// The paths as the Mod spells them, sorted.
    pub paths: Vec<String>,
    /// The one the tree keeps (the first in byte order).
    pub kept: String,
}

/// Every file under `dir` as (original relative path with `/`, full path), sorted; symbolic links are skipped.
pub(crate) fn walk(dir: &Path, prefix: &str, out: &mut Vec<(String, PathBuf)>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            walk(&entry.path(), &format!("{name}/"), out);
        } else if kind.is_file() {
            out.push((name, entry.path()));
        }
    }
}

/// Whether a file at `relative` in a Mod folder is not a game file: the `meta.ini` at the top is MO2's metadata,
/// a file ending in `.mohidden` is one MO2 hid (it is not a provider, so the next Mod's file shows), and the
/// `.nvmod` folder at the top holds nvmod's own records of the Mod (the saved FOMOD answers).
#[must_use]
pub fn is_mod_metadata(relative: &str) -> bool {
    let lower = relative.to_lowercase();
    lower == "meta.ini" || lower.ends_with(".mohidden") || lower.starts_with(".nvmod/")
}

/// The game files of a Mod (or Overwrite) folder as (path with `/` as the Mod spells it, full path), sorted,
/// without what [`is_mod_metadata`] names. Symbolic links are skipped.
#[must_use]
pub fn mod_files(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut files = Vec::new();
    walk(dir, "", &mut files);
    files.retain(|(relative, _)| !is_mod_metadata(relative));
    files
}

/// The name the base copy goes by in the plan and in the merged view.
pub const BASE: &str = "the base copy";
/// The name the Overwrite folder goes by in the plan and in the merged view.
pub const OVERWRITE: &str = "Overwrite";

/// The files an owner gives: the path as the owner spells it with `/`, and the full path.
pub(crate) type Files = Vec<(String, PathBuf)>;

/// The files of an archive, as the VFS lists them.
pub(crate) struct Archive {
    pub(crate) name: String,
    pub(crate) files: Vec<String>,
}

impl ArchiveListing for Archive {
    fn name(&self) -> &str {
        &self.name
    }
    /// Once each: a path an archive holds twice (or in two spellings) is one file to the plan, and is not a case
    /// collision of the Mod, which is about loose files.
    fn files(&self) -> Vec<String> {
        let mut seen = std::collections::BTreeSet::new();
        self.files
            .iter()
            .filter(|f| seen.insert(f.to_lowercase()))
            .cloned()
            .collect()
    }
}

/// One Mod of the plan.
pub(crate) struct ModInput {
    pub(crate) name: String,
    /// Its game files, in the order its folder walks.
    pub(crate) files: Files,
    /// A generated Mod stays above every other Mod and every pick; its archives hold their paths against the loose
    /// files of the others.
    pub(crate) generated: bool,
    /// The archives of a generated Mod, already read.
    pub(crate) archives: Vec<Archive>,
}

/// What the plan is made of: the base copy's files, the Mods from the lowest priority to the highest (a generated
/// Mod after the ordinary ones), and the Overwrite folder's files.
#[derive(Default)]
pub(crate) struct Inputs {
    pub(crate) base: Files,
    pub(crate) mods: Vec<ModInput>,
    pub(crate) overwrite: Option<Files>,
}

#[derive(Debug, Default)]
pub(crate) struct Plan {
    /// Lowercased `/` path to the winning source file.
    pub(crate) files: BTreeMap<String, PathBuf>,
    /// Lowercased `/` path to the owner and the path the owner spells (relative to its folder, `/` separated).
    pub(crate) owners: BTreeMap<String, (String, String)>,
    pub(crate) overridden: usize,
    pub(crate) collisions: Vec<Collision>,
    pub(crate) findings: Vec<Finding>,
}

impl Plan {
    /// The VFS of `inputs`, which it takes: the base copy is the lowest loose folder, then the Mods in the order given, then the
    /// Overwrite folder, which the VFS reads above everything. The picks are its override ranks; a generated Mod is
    /// pinned on top of them; the archives of a generated Mod are its archives.
    pub(crate) fn vfs_of(inputs: Inputs, order: &PickOrder) -> Vfs {
        let mut builder = VfsBuilder::new().keep_native_plugins().pin_on_top(
            inputs
                .mods
                .iter()
                .filter(|m| m.generated)
                .map(|m| m.name.clone()),
        );
        if !order.is_none() {
            builder = builder.override_ranks(order.override_ranks());
        }
        builder = builder.loose_files(BASE, inputs.base);
        for m in inputs.mods {
            for archive in &m.archives {
                builder = builder.archive(ArchiveTier::Plugin, archive);
            }
            let files = m
                .files
                .into_iter()
                .filter(|(relative, _)| !is_mod_metadata(relative));
            builder = builder.loose_files(&m.name, files);
        }
        if let Some(files) = inputs.overwrite {
            let files = files
                .into_iter()
                .filter(|(relative, _)| !is_mod_metadata(relative));
            builder = builder.overwrite_files(OVERWRITE, files);
        }
        builder.build()
    }

    /// The plan of `inputs` as the VFS resolves it: each path goes to its winner when the winner is a loose file; a
    /// path an archive of a generated Mod wins is left out of the tree, so that the game reads the archive.
    pub(crate) fn build(inputs: Inputs, order: &PickOrder) -> Self {
        let vfs = Self::vfs_of(inputs, order);
        let mut plan = Self::default();
        for (path, providers) in vfs.paths() {
            plan.overridden += overridden(providers);
            let Some(winner) = providers.last() else {
                continue;
            };
            if let (SourceKind::Archive(_), _) | (_, None) = (&winner.kind, &winner.disk_path) {
                continue;
            }
            let key = path.to_string();
            if let Some(from) = &winner.disk_path {
                plan.files.insert(key.clone(), from.clone());
                plan.owners
                    .insert(key, (winner.source.clone(), winner.spelling.clone()));
            }
        }
        plan.collisions = collisions(vfs.problems());
        plan.findings.extend(refused(vfs.problems()));
        plan
    }
}

/// How many times a later copy replaced an earlier one while the tree was put together: the loose copies of the
/// base copy and the Mods replace each other in turn, and the Overwrite folder replaces what is still there (not
/// what an archive of a generated Mod took out of the tree).
fn overridden(providers: &[nvdata_vfs::Provider]) -> usize {
    let loose = providers
        .iter()
        .filter(|p| p.kind == SourceKind::Loose)
        .count();
    let overwrites = providers.iter().any(|p| p.kind == SourceKind::Overwrite);
    let taken_out = providers
        .iter()
        .rev()
        .find(|p| p.kind != SourceKind::Overwrite)
        .is_some_and(|p| matches!(p.kind, SourceKind::Archive(_)));
    loose.saturating_sub(1) + usize::from(overwrites && loose > 0 && !taken_out)
}

/// The files of one Mod that differ only in case, as the VFS reported them: the base copy's are not reported, the
/// paths of a collision are sorted with the kept one first, and the collisions of one Mod come in path order.
fn collisions(problems: &[Problem]) -> Vec<Collision> {
    let mut found: Vec<Collision> = Vec::new();
    for problem in problems {
        let Problem::CaseCollision {
            source,
            kept,
            ignored,
        } = problem
        else {
            continue;
        };
        if source == BASE {
            continue;
        }
        match found
            .iter_mut()
            .find(|c| c.mod_name == *source && c.kept == *kept)
        {
            Some(collision) => collision.paths.push(ignored.clone()),
            None => found.push(Collision {
                mod_name: source.clone(),
                paths: vec![kept.clone(), ignored.clone()],
                kept: kept.clone(),
            }),
        }
    }
    // Stable: the Mods keep the order they were added in, each one's collisions by folded path.
    let mut order: Vec<String> = Vec::new();
    for collision in &found {
        if !order.contains(&collision.mod_name) {
            order.push(collision.mod_name.clone());
        }
    }
    found.sort_by_cached_key(|c| {
        (
            order.iter().position(|n| *n == c.mod_name),
            c.kept.to_lowercase(),
        )
    });
    found
}

/// A finding for every file the VFS refused to mount (an absolute path, a `..` part, a control character).
fn refused(problems: &[Problem]) -> Vec<Finding> {
    problems
        .iter()
        .filter_map(|problem| match problem {
            Problem::Refused {
                source,
                path,
                reason,
            } => Some(Finding::new(
                "stage.path-refused",
                Severity::Warning,
                source.clone(),
                format!("{path}: {reason}; it is left out of the Staging tree"),
            )),
            _ => None,
        })
        .collect()
}

/// The paths of the archives (`*.bsa`) at the top of the Mod folder `dir`, with their directories read. An archive
/// that cannot be read is reported and left out.
pub(crate) fn read_archives(owner: &str, dir: &Path, findings: &mut Vec<Finding>) -> Vec<Archive> {
    let mut archives: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("bsa")))
        .collect();
    archives.sort();
    let mut read = Vec::new();
    for archive in archives {
        match nvdata_bsa::read_file(&archive) {
            Ok(directory) => read.push(Archive {
                name: owner.to_owned(),
                files: directory.files.into_iter().map(|e| e.path).collect(),
            }),
            Err(e) => findings.push(Finding::new(
                "stage.generated-archive-unreadable",
                Severity::Warning,
                owner.to_owned(),
                format!(
                    "{}: {e}; loose files of other Mods at its paths stay in the Staging tree",
                    archive.display()
                ),
            )),
        }
    }
    read
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::{BsaBuilder, TempDir, write_file};

    #[test]
    fn the_meta_ini_at_the_top_of_a_mod_is_metadata_and_one_deeper_is_not() {
        assert!(is_mod_metadata("meta.ini"));
        assert!(is_mod_metadata("META.INI"));
        assert!(!is_mod_metadata("docs/meta.ini"));
    }

    #[test]
    fn a_file_ending_in_mohidden_is_metadata_in_any_case_and_folder() {
        assert!(is_mod_metadata("meshes/a.nif.mohidden"));
        assert!(is_mod_metadata("A.MOHIDDEN"));
        assert!(!is_mod_metadata("a.mohidden.nif"));
    }

    #[test]
    fn the_nvmod_folder_at_the_top_is_metadata_and_one_deeper_is_not() {
        assert!(is_mod_metadata(".nvmod/fomod.json"));
        assert!(is_mod_metadata(".NVMOD/answers"));
        assert!(!is_mod_metadata("textures/.nvmod/x"));
        assert!(!is_mod_metadata(".nvmodel"));
    }

    #[test]
    fn an_ordinary_path_is_not_metadata() {
        assert!(!is_mod_metadata("meshes/rock.nif"));
        assert!(!is_mod_metadata(""));
    }

    #[test]
    fn a_mods_game_files_are_listed_sorted_without_its_metadata() {
        let dir = TempDir::new("plan-mod-files");
        for p in [
            "b/two.txt",
            "a.txt",
            "meta.ini",
            "b/x.mohidden",
            ".nvmod/k.json",
        ] {
            write_file(dir.path(), p, b"x");
        }
        let names: Vec<String> = mod_files(dir.path()).into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["a.txt", "b/two.txt"]);
    }

    #[test]
    fn a_missing_folder_has_no_files() {
        let dir = TempDir::new("plan-missing");
        assert_eq!(mod_files(&dir.path().join("nope")), []);
    }

    #[cfg(unix)]
    #[test]
    fn a_symbolic_link_is_not_a_file_of_the_mod() {
        let dir = TempDir::new("plan-symlink");
        write_file(dir.path(), "real.txt", b"x");
        std::os::unix::fs::symlink(dir.path().join("real.txt"), dir.path().join("link.txt"))
            .expect("link");
        let names: Vec<String> = mod_files(dir.path()).into_iter().map(|(n, _)| n).collect();
        assert_eq!(names, ["real.txt"]);
    }

    fn file(owner: &str, relative: &str) -> (String, PathBuf) {
        (
            relative.to_owned(),
            PathBuf::from(format!("/{owner}/{relative}")),
        )
    }

    fn owner(name: &str, files: &[&str]) -> ModInput {
        ModInput {
            name: name.to_owned(),
            files: files.iter().map(|f| file(name, f)).collect(),
            generated: false,
            archives: Vec::new(),
        }
    }

    fn generated(name: &str, files: &[&str], packed: &[&str]) -> ModInput {
        ModInput {
            generated: true,
            archives: vec![Archive {
                name: name.to_owned(),
                files: packed.iter().map(|p| (*p).to_owned()).collect(),
            }],
            ..owner(name, files)
        }
    }

    fn base(files: &[&str]) -> Files {
        files.iter().map(|f| file(BASE, f)).collect()
    }

    fn plan(base: Files, mods: Vec<ModInput>, overwrite: Option<&[&str]>) -> Plan {
        let inputs = Inputs {
            base,
            mods,
            overwrite: overwrite.map(|files| files.iter().map(|f| file(OVERWRITE, f)).collect()),
        };
        Plan::build(inputs, &PickOrder::none())
    }

    fn owner_of(plan: &Plan, key: &str) -> String {
        plan.owners[key].0.clone()
    }

    #[test]
    fn a_base_file_is_keyed_lowercase_and_owned_with_its_own_spelling() {
        let plan = plan(base(&["Meshes/Rock.NIF"]), Vec::new(), None);
        assert_eq!(
            plan.files.get("meshes/rock.nif"),
            Some(&PathBuf::from("/the base copy/Meshes/Rock.NIF"))
        );
        assert_eq!(
            plan.owners.get("meshes/rock.nif"),
            Some(&(BASE.to_owned(), "Meshes/Rock.NIF".to_owned()))
        );
        assert_eq!(plan.overridden, 0);
    }

    #[test]
    fn the_base_copy_keeps_a_meta_ini_a_mod_would_lose() {
        let plan = plan(
            base(&["meta.ini"]),
            vec![owner(
                "Mod",
                &["meta.ini", "a.txt", "x.nif.mohidden", ".nvmod/k"],
            )],
            None,
        );
        assert_eq!(
            owner_of(&plan, "meta.ini"),
            BASE,
            "the mod's metadata is not a provider"
        );
        assert_eq!(owner_of(&plan, "a.txt"), "Mod");
        assert_eq!(plan.files.len(), 2);
        assert_eq!(plan.overridden, 0);
    }

    #[test]
    fn a_later_owner_replaces_the_file_of_an_earlier_one_and_counts_as_an_override() {
        let plan = plan(
            Vec::new(),
            vec![owner("A", &["x/a.nif"]), owner("B", &["X/A.nif"])],
            None,
        );
        assert_eq!(plan.files.len(), 1);
        assert_eq!(
            plan.owners["x/a.nif"],
            ("B".to_owned(), "X/A.nif".to_owned())
        );
        assert_eq!(plan.overridden, 1);
    }

    #[test]
    fn two_owners_with_different_files_override_nothing() {
        let plan = plan(
            Vec::new(),
            vec![owner("A", &["a.nif"]), owner("B", &["b.nif"])],
            None,
        );
        assert_eq!(plan.files.len(), 2);
        assert_eq!(plan.overridden, 0);
    }

    #[test]
    fn the_overwrite_folder_wins_over_every_mod_and_counts_as_an_override() {
        let plan = plan(
            base(&["a.nif"]),
            vec![owner("A", &["a.nif"])],
            Some(&["A.NIF"]),
        );
        assert_eq!(owner_of(&plan, "a.nif"), OVERWRITE);
        assert_eq!(plan.overridden, 2);
    }

    #[test]
    fn files_of_one_mod_that_differ_only_in_case_collide_and_the_first_is_kept() {
        let plan = plan(
            Vec::new(),
            vec![owner("Mod", &["Meshes/A.nif", "meshes/a.nif", "z.nif"])],
            None,
        );
        assert_eq!(
            plan.collisions,
            [Collision {
                mod_name: "Mod".to_owned(),
                paths: vec!["Meshes/A.nif".to_owned(), "meshes/a.nif".to_owned()],
                kept: "Meshes/A.nif".to_owned(),
            }]
        );
        assert_eq!(
            plan.files["meshes/a.nif"],
            PathBuf::from("/Mod/Meshes/A.nif")
        );
        assert_eq!(plan.files.len(), 2);
    }

    #[test]
    fn three_spellings_are_one_collision_and_collisions_come_in_path_order() {
        let plan = plan(
            Vec::new(),
            vec![owner("Mod", &["B.nif", "a.NIF", "a.nif", "a.nIf", "b.nif"])],
            None,
        );
        let seen: Vec<(&str, Vec<&str>)> = plan
            .collisions
            .iter()
            .map(|c| {
                (
                    c.kept.as_str(),
                    c.paths.iter().map(String::as_str).collect(),
                )
            })
            .collect();
        assert_eq!(
            seen,
            [
                ("a.NIF", vec!["a.NIF", "a.nIf", "a.nif"]),
                ("B.nif", vec!["B.nif", "b.nif"])
            ]
        );
    }

    #[test]
    fn a_collision_in_the_base_copy_is_not_reported() {
        let plan = plan(base(&["A.nif", "a.nif"]), Vec::new(), None);
        assert_eq!(plan.collisions, []);
        assert_eq!(plan.files.len(), 1);
    }

    #[test]
    fn a_mod_with_no_files_changes_nothing() {
        let plan = plan(Vec::new(), vec![owner("Empty", &[])], None);
        assert!(plan.files.is_empty() && plan.owners.is_empty());
        assert_eq!(plan.collisions, []);
    }

    #[test]
    fn a_native_plugin_is_a_file_like_any_other() {
        let plan = plan(Vec::new(), vec![owner("A", &["nvse/plugins/p.dll"])], None);
        assert_eq!(owner_of(&plan, "nvse/plugins/p.dll"), "A");
    }

    #[test]
    fn a_path_the_vfs_refuses_is_left_out_and_reported() {
        let plan = plan(
            Vec::new(),
            vec![owner("A", &["c:/up.txt", "ok.txt", "a/../b.txt"])],
            None,
        );
        assert_eq!(plan.files.keys().collect::<Vec<_>>(), ["ok.txt"]);
        assert_eq!(plan.findings.len(), 2);
        assert_eq!(plan.findings[0].code, "stage.path-refused");
        assert_eq!(plan.findings[0].subject, "A");
    }

    #[test]
    fn the_archive_of_a_generated_mod_takes_the_path_from_the_loose_files_of_others() {
        let plan = plan(
            base(&["meshes/rock.nif", "keep.nif"]),
            vec![
                owner("A", &["Meshes/Rock.nif"]),
                generated(
                    "Gen",
                    &["c.nif"],
                    &["meshes/rock.nif", "c.nif", "only/in/pack.nif"],
                ),
            ],
            None,
        );
        assert_eq!(plan.files.keys().collect::<Vec<_>>(), ["c.nif", "keep.nif"]);
        assert_eq!(owner_of(&plan, "c.nif"), "Gen", "its own loose file stays");
        assert!(!plan.owners.contains_key("only/in/pack.nif"));
    }

    #[test]
    fn the_overwrite_folder_is_above_the_archive_of_a_generated_mod_and_nothing_was_replaced_there()
    {
        let plan = plan(
            base(&["a.nif"]),
            vec![generated("Gen", &[], &["a.nif"])],
            Some(&["a.nif"]),
        );
        assert_eq!(owner_of(&plan, "a.nif"), OVERWRITE);
        assert_eq!(
            plan.overridden, 0,
            "the archive had already taken the base file out"
        );
    }

    #[test]
    fn a_generated_mod_keeps_its_loose_file_against_the_archive_of_another_generated_mod() {
        // The first plan let the archive of a later generated mod take the path from the loose file of an earlier
        // one. The VFS gives it by its one rule: a loose file beats an archive between equals.
        let plan = plan(
            Vec::new(),
            vec![
                generated("G1", &["x.nif"], &[]),
                generated("G2", &[], &["x.nif"]),
            ],
            None,
        );
        assert_eq!(owner_of(&plan, "x.nif"), "G1");
    }

    fn order_of(list: &[(&str, &str)], paths: &[&str]) -> PickOrder {
        use nvmod_assets::{GroupId, ModId, Pick, Picks, RuleSet};
        let picks = Picks::new(
            list.iter()
                .map(|(group, name)| Pick {
                    group: GroupId::new(group).unwrap(),
                    mod_id: ModId::new(name).unwrap(),
                })
                .collect(),
        )
        .unwrap();
        PickOrder::for_paths(&picks, &RuleSet::shipped(), paths.iter().copied())
    }

    const ROAD: &str = "textures/landscape/roads/a.dds";
    const WALL: &str = "textures/architecture/d.dds";

    fn with_picks(mods: Vec<ModInput>, order: &PickOrder) -> Plan {
        Plan::build(
            Inputs {
                mods,
                ..Inputs::default()
            },
            order,
        )
    }

    #[test]
    fn a_picked_owner_beats_a_later_one_and_an_unpicked_group_keeps_the_later_owner() {
        let order = order_of(&[("roads", "low")], &[ROAD, WALL]);
        let plan = with_picks(
            vec![owner("low", &[ROAD, WALL]), owner("high", &[ROAD, WALL])],
            &order,
        );
        assert_eq!(owner_of(&plan, ROAD), "low");
        assert_eq!(owner_of(&plan, WALL), "high");
        assert_eq!(plan.files[ROAD], PathBuf::from(format!("/low/{ROAD}")));
        assert_eq!(
            plan.overridden, 2,
            "who wins does not change what was replaced"
        );
    }

    #[test]
    fn a_generated_mod_stays_above_a_picked_one() {
        let order = order_of(&[("roads", "picked")], &[ROAD]);
        let mods = || {
            vec![
                owner("picked", &[ROAD]),
                generated("generated", &[ROAD], &[]),
            ]
        };
        assert_eq!(owner_of(&with_picks(mods(), &order), ROAD), "generated");
        let plain = vec![owner("picked", &[ROAD]), owner("other", &[ROAD])];
        assert_eq!(owner_of(&with_picks(plain, &order), ROAD), "picked");
    }

    #[test]
    fn reading_the_archives_of_a_mod_folder_lists_their_paths_and_reports_the_one_it_cannot_read() {
        let dir = TempDir::new("plan-archive");
        let bsa = BsaBuilder::new().file("meshes/rock.nif", 4).bytes();
        write_file(dir.path(), "Gen/Pack.BSA", &bsa);
        write_file(dir.path(), "Gen/Bad.bsa", b"this is not an archive");
        write_file(dir.path(), "Gen/readme.txt", b"not an archive");
        let mut findings = Vec::new();
        let read = read_archives("Gen", &dir.path().join("Gen"), &mut findings);
        assert_eq!(read.len(), 1);
        assert_eq!(read[0].name, "Gen");
        assert_eq!(read[0].files, ["meshes/rock.nif"]);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].code, "stage.generated-archive-unreadable");
        assert_eq!(findings[0].subject, "Gen");
    }

    #[test]
    fn a_mod_folder_that_cannot_be_read_has_no_archives() {
        let dir = TempDir::new("plan-no-archive");
        let mut findings = Vec::new();
        assert!(read_archives("Gen", &dir.path().join("missing"), &mut findings).is_empty());
        assert_eq!(findings, []);
    }

    #[test]
    fn an_archive_holding_a_path_twice_is_not_a_collision_of_its_mod() {
        let archive = Archive {
            name: "Gen".to_owned(),
            files: vec!["a.nif".to_owned(), "A.NIF".to_owned(), "b.nif".to_owned()],
        };
        assert_eq!(archive.files(), ["a.nif", "b.nif"]);
    }

    #[test]
    fn with_no_picks_the_plan_is_the_plain_plan() {
        use nvmod_testkit::{covers, ids};
        covers(&[ids::staging::asset_groups::NO_PICKS_CHANGES_NOTHING]);
        let mods = || vec![owner("low", &[ROAD, WALL]), owner("high", &[ROAD, WALL])];
        let plain = with_picks(mods(), &PickOrder::none());
        let none = with_picks(mods(), &order_of(&[], &[ROAD, WALL]));
        assert_eq!(plain.files, none.files);
        assert_eq!(plain.owners, none.owners);
        assert_eq!(owner_of(&plain, ROAD), "high");
    }
}
