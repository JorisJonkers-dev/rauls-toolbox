// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-doctor
//! Per-category readiness on the nv-rs target: of the things the profile's load order uses, how many nv-rs
//! provides. Four categories come from the plugin DLLs of the Staging tree, grouped by the catalogue's `category`
//! (script-extender plugins, render injectors, patch DLLs, LOD); a fifth counts the enabled mods that bring no DLL
//! at all (data only: plugins, meshes, textures, sounds), which need nothing from nv-rs beyond the engine. The
//! command figure sums `implemented` and `total` over every extender in `capabilities.json`, so it rises when
//! nv-rs lists a new command. Numbers only: nothing here names a mod.

use nvbase_files::{FileSystem, Kind as FileKind, Links, OnError, OsFs, Walk};
use nvdata_text::decode;
use nvmod_catalog::{Catalog, Category, Kind};
use nvmod_instance::NvmodInstance;
use nvmod_mo2::Modlist;
use nvmod_tools::Capabilities;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// The label of DLLs the catalogue does not know or does not classify.
pub const UNCLASSIFIED: &str = "unclassified";

/// One category of plugin DLLs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CategoryReadiness {
    /// `script-extender`, `render`, `patch`, `lod` or `unclassified`.
    pub category: String,
    /// DLLs of this category in the Staging tree.
    pub present: usize,
    /// Built into nv-rs with no command missing (or built in fully when no coverage was read).
    pub built_in: usize,
    /// Built into nv-rs with commands still missing, or built in partly with no coverage to say how far.
    pub partial: usize,
    /// External DLLs: nothing records that nv-rs loads them.
    pub external: usize,
    /// DLLs the catalogue marks as unable to load on nv-rs.
    pub absent: usize,
    /// `built_in` as a whole percent of `present`; absent when there are none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ready_percent: Option<u32>,
}

/// Enabled mods split by whether they bring a DLL.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DataOnly {
    /// Enabled mods whose folder holds no DLL: data only, nothing for nv-rs to host.
    pub data_only: usize,
    /// Enabled mods that hold at least one DLL.
    pub with_dlls: usize,
    /// Enabled mods whose folder is missing.
    pub missing: usize,
}

/// Script commands of every extender `capabilities.json` lists, summed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CommandReadiness {
    /// Commands implemented.
    pub implemented: u64,
    /// Commands that exist.
    pub total: u64,
    /// `implemented` as a whole percent of `total`; absent when `total` is zero.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub percent: Option<u32>,
}

/// The readiness part of the nv-rs report (`schema_version` 2 of the Doctor's JSON).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Readiness {
    /// Plugin DLL categories, in report order; `unclassified` only when it is not empty.
    pub categories: Vec<CategoryReadiness>,
    /// The mods without DLLs.
    pub mods: DataOnly,
    /// Commands built, when `capabilities.json` was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commands: Option<CommandReadiness>,
}

fn percent(part: u64, whole: u64) -> Option<u32> {
    (whole > 0).then(|| u32::try_from(part * 100 / whole).unwrap_or(100))
}

/// Count the enabled mods of `profile` by whether their folder holds a DLL (walked to a bounded depth; links are
/// not followed).
#[must_use]
pub fn count_mods(instance: &NvmodInstance, profile: &str) -> DataOnly {
    let bytes = OsFs
        .read(&instance.profile_dir(profile).join("modlist.txt"))
        .unwrap_or_default();
    let names = enabled_names(&bytes);
    count_mods_on(&OsFs, &names, |name| instance.mod_dir(name))
}

/// The enabled mods of the `modlist.txt` in `bytes`, in file order.
fn enabled_names(bytes: &[u8]) -> Vec<String> {
    Modlist::parse(&decode(bytes))
        .enabled_mods()
        .map(|e| e.name.clone())
        .collect()
}

/// Count the mods `names` by whether the folder `mod_dir` gives for each is missing, holds a DLL, or holds none.
fn count_mods_on(
    fs: &dyn FileSystem,
    names: &[String],
    mod_dir: impl Fn(&str) -> PathBuf,
) -> DataOnly {
    let mut counts = DataOnly::default();
    for name in names {
        let dir = mod_dir(name);
        if !fs.stat(&dir).is_ok_and(|m| m.kind == FileKind::Dir) {
            counts.missing += 1;
        } else if has_dll(fs, &dir) {
            counts.with_dlls += 1;
        } else {
            counts.data_only += 1;
        }
    }
    counts
}

/// How many folders deep below a mod's folder a DLL is looked for.
const MAX_DEPTH: usize = 8;

fn has_dll(fs: &dyn FileSystem, dir: &Path) -> bool {
    Walk::new()
        .links(Links::Skip)
        .on_error(OnError::Skip)
        .max_depth(MAX_DEPTH)
        .max_files(1)
        .extensions(&["dll"])
        .run(fs, dir)
        .is_ok_and(|found| !found.files.is_empty())
}

/// Build the report from the staged DLL names, the catalogue, the coverage (when it was read) and the mod counts.
#[must_use]
pub fn build(
    catalog: &Catalog,
    dlls: &[String],
    caps: Option<&Capabilities>,
    mods: DataOnly,
) -> Readiness {
    let mut order: Vec<Option<Category>> = Category::ALL.iter().copied().map(Some).collect();
    order.push(None);
    let mut categories = Vec::new();
    for want in order {
        let mut row = CategoryReadiness {
            category: want.map_or(UNCLASSIFIED, Category::label).to_owned(),
            present: 0,
            built_in: 0,
            partial: 0,
            external: 0,
            absent: 0,
            ready_percent: None,
        };
        for dll in dlls {
            let entry = catalog.by_dll(dll);
            if entry.and_then(|p| p.category) != want {
                continue;
            }
            row.present += 1;
            let provided = entry.map(|p| &p.provided_by.nv_rs);
            match provided.map_or(Kind::External, |p| p.kind) {
                Kind::External => row.external += 1,
                Kind::Absent => row.absent += 1,
                kind => {
                    let coverage = provided
                        .and_then(|p| p.extender.as_deref())
                        .and_then(|id| caps.and_then(|c| c.extender(id)));
                    let complete = match coverage {
                        Some(c) => c.missing() == 0,
                        None => kind == Kind::BuiltinFull,
                    };
                    if complete {
                        row.built_in += 1;
                    } else {
                        row.partial += 1;
                    }
                }
            }
        }
        row.ready_percent = percent(row.built_in as u64, row.present as u64);
        if row.present > 0 || want.is_some() {
            categories.push(row);
        }
    }
    let commands = caps.map(|c| {
        let implemented = c.extenders.iter().map(|e| e.implemented).sum();
        let total = c.extenders.iter().map(|e| e.total).sum();
        CommandReadiness {
            implemented,
            total,
            percent: percent(implemented, total),
        }
    });
    Readiness {
        categories,
        mods,
        commands,
    }
}

impl Readiness {
    /// The report as lines of text for people.
    #[must_use]
    pub fn to_lines(&self) -> Vec<String> {
        let mut lines = vec!["nv-rs readiness:".to_owned()];
        for c in &self.categories {
            let pct = c
                .ready_percent
                .map_or(String::new(), |p| format!(", {p}% ready"));
            lines.push(format!(
                "  {}: {} present: {} built in, {} partial, {} external (unknown), {} absent{pct}",
                c.category, c.present, c.built_in, c.partial, c.external, c.absent
            ));
        }
        lines.push(format!(
            "  data-only mods: {} (mods with DLLs: {}, folder missing: {})",
            self.mods.data_only, self.mods.with_dlls, self.mods.missing
        ));
        if let Some(c) = &self.commands {
            let pct = c.percent.map_or(String::new(), |p| format!(" ({p}%)"));
            lines.push(format!(
                "  script commands: {} of {} implemented{pct}",
                c.implemented, c.total
            ));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{caps, catalog, entry};
    use nvbase_files::MemFs;

    fn provided(kind: &str, ext: &str, category: &str) -> String {
        let ext = if ext.is_empty() {
            String::new()
        } else {
            format!(", extender = \"{ext}\"")
        };
        let cat = if category.is_empty() {
            String::new()
        } else {
            format!("category = \"{category}\"\n")
        };
        format!("{cat}provided_by = {{ nv-rs = {{ kind = \"{kind}\"{ext} }} }}")
    }

    fn row<'a>(r: &'a Readiness, name: &str) -> &'a CategoryReadiness {
        r.categories.iter().find(|c| c.category == name).unwrap()
    }

    fn dlls(list: &[&str]) -> Vec<String> {
        list.iter().map(ToString::to_string).collect()
    }

    fn names(list: &[&str]) -> Vec<String> {
        dlls(list)
    }

    #[test]
    fn a_percent_is_whole_and_rounds_down_and_is_absent_for_a_whole_of_zero() {
        assert_eq!(percent(1, 3), Some(33));
        assert_eq!(percent(2, 3), Some(66));
        assert_eq!(percent(3, 3), Some(100));
        assert_eq!(percent(0, 5), Some(0));
        assert_eq!(percent(0, 0), None);
        assert_eq!(percent(5, 0), None);
    }

    #[test]
    fn the_four_categories_are_always_reported_in_order_and_unclassified_only_when_used() {
        let r = build(&catalog(&[]), &[], None, DataOnly::default());
        let labels: Vec<&str> = r.categories.iter().map(|c| c.category.as_str()).collect();
        assert_eq!(labels, ["script-extender", "render", "patch", "lod"]);
        assert!(
            r.categories
                .iter()
                .all(|c| c.present == 0 && c.ready_percent.is_none())
        );
    }

    #[test]
    fn a_dll_the_catalogue_does_not_know_is_unclassified_and_external() {
        let r = build(
            &catalog(&[]),
            &dlls(&["mystery.dll"]),
            None,
            DataOnly::default(),
        );
        let u = row(&r, UNCLASSIFIED);
        assert_eq!(
            (u.present, u.external, u.built_in, u.ready_percent),
            (1, 1, 0, Some(0))
        );
        assert_eq!(r.categories.last().unwrap().category, UNCLASSIFIED);
    }

    #[test]
    fn a_dll_the_catalogue_knows_without_a_category_is_unclassified_too() {
        let c = catalog(&[entry("k", "k.dll", "")]);
        let r = build(&c, &dlls(&["K.DLL"]), None, DataOnly::default());
        assert_eq!(row(&r, UNCLASSIFIED).present, 1);
    }

    #[test]
    fn dlls_are_counted_in_their_category_by_what_provides_them() {
        let c = catalog(&[
            entry("a", "a.dll", &provided("external", "", "render")),
            entry("b", "b.dll", &provided("absent", "", "render")),
            entry("c", "c.dll", &provided("builtin-full", "x", "render")),
        ]);
        let r = build(
            &c,
            &dlls(&["a.dll", "b.dll", "c.dll"]),
            None,
            DataOnly::default(),
        );
        let render = row(&r, "render");
        assert_eq!(
            (
                render.present,
                render.external,
                render.absent,
                render.built_in,
                render.partial
            ),
            (3, 1, 1, 1, 0)
        );
        assert_eq!(render.ready_percent, Some(33));
    }

    #[test]
    fn without_coverage_a_full_built_in_is_ready_and_a_partial_one_is_partial() {
        let c = catalog(&[
            entry("f", "f.dll", &provided("builtin-full", "x", "patch")),
            entry("p", "p.dll", &provided("builtin-partial", "y", "patch")),
        ]);
        let r = build(&c, &dlls(&["f.dll", "p.dll"]), None, DataOnly::default());
        assert_eq!(
            (row(&r, "patch").built_in, row(&r, "patch").partial),
            (1, 1)
        );
    }

    #[test]
    fn with_coverage_a_built_in_is_ready_only_when_no_command_is_missing_whatever_the_catalogue_says()
     {
        let c = catalog(&[
            entry("f", "f.dll", &provided("builtin-full", "x", "lod")),
            entry("p", "p.dll", &provided("builtin-partial", "y", "lod")),
            entry("q", "q.dll", &provided("builtin-partial", "z", "lod")),
        ]);
        let caps = caps(&[("x", 4, 5), ("y", 7, 7)]);
        let r = build(
            &c,
            &dlls(&["f.dll", "p.dll", "q.dll"]),
            Some(&caps),
            DataOnly::default(),
        );
        let lod = row(&r, "lod");
        // x lacks a command: partial. y is complete: built in. z is not in the file: the catalogue's kind decides.
        assert_eq!((lod.built_in, lod.partial), (1, 2));
    }

    #[test]
    fn the_command_figure_sums_every_extender_of_the_file() {
        let r = build(
            &catalog(&[]),
            &[],
            Some(&caps(&[("a", 1, 4), ("b", 2, 2)])),
            DataOnly::default(),
        );
        assert_eq!(
            r.commands,
            Some(CommandReadiness {
                implemented: 3,
                total: 6,
                percent: Some(50)
            })
        );
        let empty = build(&catalog(&[]), &[], Some(&caps(&[])), DataOnly::default());
        assert_eq!(empty.commands.unwrap().percent, None);
    }

    #[test]
    fn the_mod_counts_are_carried_into_the_report_unchanged() {
        let mods = DataOnly {
            data_only: 3,
            with_dlls: 2,
            missing: 1,
        };
        assert_eq!(build(&catalog(&[]), &[], None, mods.clone()).mods, mods);
    }

    #[test]
    fn the_lines_show_every_category_the_mod_counts_and_the_command_figure() {
        let c = catalog(&[entry(
            "a",
            "a.dll",
            &provided("builtin-full", "x", "render"),
        )]);
        let r = build(
            &c,
            &dlls(&["a.dll"]),
            Some(&caps(&[("x", 1, 2)])),
            DataOnly {
                data_only: 4,
                with_dlls: 5,
                missing: 6,
            },
        );
        let lines = r.to_lines();
        assert_eq!(lines[0], "nv-rs readiness:");
        assert!(lines.contains(&"  render: 1 present: 0 built in, 1 partial, 0 external (unknown), 0 absent, 0% ready".to_owned()));
        assert!(lines.contains(&"  script-extender: 0 present: 0 built in, 0 partial, 0 external (unknown), 0 absent".to_owned()));
        assert!(
            lines
                .contains(&"  data-only mods: 4 (mods with DLLs: 5, folder missing: 6)".to_owned())
        );
        assert_eq!(
            lines.last().unwrap(),
            "  script commands: 1 of 2 implemented (50%)"
        );
    }

    #[test]
    fn the_command_line_leaves_out_the_percent_when_there_are_no_commands_and_the_line_when_there_is_no_file()
     {
        let with = build(&catalog(&[]), &[], Some(&caps(&[])), DataOnly::default()).to_lines();
        assert_eq!(
            with.last().unwrap(),
            "  script commands: 0 of 0 implemented"
        );
        let without = build(&catalog(&[]), &[], None, DataOnly::default()).to_lines();
        assert!(without.iter().all(|l| !l.contains("script commands")));
    }

    #[test]
    fn the_enabled_mods_are_the_enabled_entries_in_file_order_without_separators_and_disabled_ones()
    {
        let bytes = b"# comment\r\n+B\r\n-Off\r\n+A\r\n+Sep_separator\r\n";
        assert_eq!(enabled_names(bytes), ["B", "A"]);
        assert_eq!(enabled_names(b""), Vec::<String>::new());
    }

    fn count(fs: &MemFs, list: &[&str]) -> DataOnly {
        count_mods_on(fs, &names(list), |n| PathBuf::from(format!("/mods/{n}")))
    }

    #[test]
    fn a_mod_with_a_dll_without_one_and_without_a_folder_are_counted_apart() {
        let fs = MemFs::new()
            .file("/mods/Dll/nvse/plugins/a.DLL", 1)
            .file("/mods/Data/textures/a.dds", 1)
            .dir("/mods/Empty");
        assert_eq!(
            count(&fs, &["Dll", "Data", "Empty", "Gone"]),
            DataOnly {
                data_only: 2,
                with_dlls: 1,
                missing: 1
            }
        );
    }

    #[test]
    fn a_mod_that_is_a_file_is_a_missing_folder() {
        let fs = MemFs::new().file("/mods/F", 1);
        assert_eq!(count(&fs, &["F"]).missing, 1);
    }

    #[test]
    fn a_dll_is_found_eight_folders_down_and_not_nine() {
        let deep = |n: usize| format!("/mods/M{}/a.dll", "/d".repeat(n));
        assert_eq!(count(&MemFs::new().file(deep(8), 1), &["M"]).with_dlls, 1);
        assert_eq!(count(&MemFs::new().file(deep(9), 1), &["M"]).with_dlls, 0);
    }

    #[test]
    fn a_dll_behind_a_link_does_not_count() {
        let fs = MemFs::new()
            .file("/elsewhere/a.dll", 1)
            .link("/mods/L/a.dll", "/elsewhere/a.dll")
            .link("/mods/L/dir", "/elsewhere");
        assert_eq!(
            count(&fs, &["L"]),
            DataOnly {
                data_only: 1,
                with_dlls: 0,
                missing: 0
            }
        );
    }

    #[test]
    fn a_folder_that_cannot_be_read_has_no_dll() {
        let fs = MemFs::new().file("/mods/U/a.dll", 1).unreadable("/mods/U");
        assert_eq!(count(&fs, &["U"]).data_only, 1);
    }

    #[test]
    fn a_file_that_only_ends_in_dll_text_is_not_a_dll() {
        let fs = MemFs::new()
            .file("/mods/M/notes.dll.txt", 1)
            .file("/mods/M/dll", 1);
        assert_eq!(count(&fs, &["M"]).with_dlls, 0);
    }
}
