// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-stage
//! What a program did to the Staging tree since it was built, told from the per-path records of the manifest.
//!
//! The tree is made of hard links, so a program that writes in place changes the Mod's own file, and one that
//! replaces a file (write a temporary, rename over it) breaks the link and leaves new content in the tree. This
//! module only looks: it classifies every path ([`scan`]); the files that matter are moved to Overwrite by
//! `raul mods overwrite sweep` (in `nvmod-install`), and building the tree again puts every provider's file back.

use crate::records::{Record, Stat};
use crate::{NvmodInstance, read_manifest};
use nvdata_vfs::limited::read_limited;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The file in a profile folder that lists the globs of paths staged as copies, one per line (`#` starts a
/// comment). It is `nvmod`'s own file; Mod Organizer ignores it.
pub const PROTECT_FILE: &str = "nvmod-protect.txt";

/// What happened to one path of the tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// The program created it: no provider has it.
    New,
    /// The program replaced it (the link broke): the content in the tree is new, the provider's file is intact.
    Replaced,
    /// The program wrote through the shared file: the provider's own file changed.
    ModifiedInPlace,
    /// The program removed it from the tree; the provider still has it.
    DeletedByProgram,
}

/// One path that differs from the record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Change {
    /// The path in the tree as it is on disk, `/` separated (for a deleted path, its lowercased key).
    pub path: String,
    /// What happened.
    pub kind: Kind,
    /// The Mod (or Overwrite, or the base copy) that provided the path when the tree was built.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// The path as the file should be spelled when it is moved out: the provider's spelling, or for a new file
    /// the spelling of the folders that already exist.
    pub spelled: String,
}

/// The globs of the profile's protected paths (see [`PROTECT_FILE`]); empty when there is no file.
#[must_use]
pub fn protected_globs(instance: &NvmodInstance, profile: &str) -> Vec<String> {
    read_limited(&instance.profile_dir(profile).join(PROTECT_FILE))
        .map_or_default(|bytes| parse_globs(&nvdata_text::decode(&bytes)))
}

/// The globs in the text of a protect file.
#[must_use]
pub fn parse_globs(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_owned)
        .collect()
}

fn walk(dir: &Path, prefix: &str, out: &mut Vec<(String, std::path::PathBuf)>) {
    let mut entries: Vec<_> = fs::read_dir(dir).into_iter().flatten().flatten().collect();
    entries.sort_by_key(fs::DirEntry::file_name);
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

/// The folder spellings the providers use, by lowercased folder path.
fn folder_spellings(records: &BTreeMap<String, Record>) -> BTreeMap<String, String> {
    let mut spelled = BTreeMap::new();
    for record in records.values() {
        let parts: Vec<&str> = record.source.split('/').collect();
        for end in 1..parts.len() {
            let dir = parts[..end].join("/");
            spelled.entry(dir.to_lowercase()).or_insert(dir);
        }
    }
    spelled
}

/// `real` with each folder spelled as a provider spells it, where one does.
fn spell_folders(real: &str, spellings: &BTreeMap<String, String>) -> String {
    let parts: Vec<&str> = real.split('/').collect();
    let mut out: Vec<String> = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        if i + 1 == parts.len() {
            out.push((*part).to_owned());
            break;
        }
        let key = parts[..=i].join("/").to_lowercase();
        let name = spellings.get(&key).map_or_else(
            || (*part).to_owned(),
            |s| s.rsplit('/').next().unwrap_or(part).to_owned(),
        );
        out.push(name);
    }
    out.join("/")
}

/// What a program did to a path of the tree that is still there, told from its record and what the file is now:
/// `None` when nothing. A different identity, or a changed file that had no other name, is a replacement (the link
/// broke); a changed file that was a hard link was written through.
fn classify(record: &Record, now: &Stat) -> Option<Kind> {
    let moved = now.id != record.id;
    let touched = now.size != record.size || now.mtime_ns != record.mtime_ns;
    if moved || (touched && record.links <= 1) {
        Some(Kind::Replaced)
    } else if touched {
        Some(Kind::ModifiedInPlace)
    } else {
        None
    }
}

/// Compare the tree of `profile` with the records of its manifest.
///
/// # Errors
/// The reason, when the profile has no Staging tree or its manifest has no records (built by an older nvmod:
/// stage it again).
pub fn scan(instance: &NvmodInstance, profile: &str) -> Result<Vec<Change>, String> {
    let manifest = read_manifest(instance, profile)
        .filter(|m| !m.records.is_empty() || m.files == 0)
        .ok_or_else(|| {
            format!("profile `{profile}` has no prepared mods with a record of their files; run `raul profile stage`")
        })?;
    if crate::incremental::journal_path(instance, profile).is_file() {
        return Err(format!(
            "the last preparation of the mods of profile `{profile}` did not finish; run `raul profile stage` first"
        ));
    }
    let data = instance.staging_dir(profile).join("data");
    if !data.is_dir() {
        return Err(format!(
            "profile `{profile}` has no prepared mods; run `raul profile stage`"
        ));
    }
    let spellings = folder_spellings(&manifest.records);
    let mut on_disk = Vec::new();
    walk(&data, "", &mut on_disk);
    let mut changes = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (real, path) in on_disk {
        let key = real.to_lowercase();
        seen.insert(key.clone());
        let Some(record) = manifest.records.get(&key) else {
            changes.push(Change {
                spelled: spell_folders(&real, &spellings),
                path: real,
                kind: Kind::New,
                provider: None,
            });
            continue;
        };
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        let Some(kind) = classify(record, &Stat::of(&path, &meta)) else {
            continue;
        };
        changes.push(Change {
            path: real,
            kind,
            provider: Some(record.provider.clone()),
            spelled: record.source.clone(),
        });
    }
    for (key, record) in &manifest.records {
        if !seen.contains(key) {
            changes.push(Change {
                path: key.clone(),
                kind: Kind::DeletedByProgram,
                provider: Some(record.provider.clone()),
                spelled: record.source.clone(),
            });
        }
    }
    Ok(changes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::scratch;
    use crate::{Options, stage};
    use nvdata_testkit::write_file;

    fn record(source: &str, links: u64) -> Record {
        Record {
            provider: "Mod".to_owned(),
            source: source.to_owned(),
            id: 7,
            size: 10,
            mtime_ns: 100,
            links,
            linked: true,
            from_id: 7,
            from_size: 10,
            from_mtime_ns: 100,
        }
    }

    fn stat(id: u64, size: u64, mtime_ns: u64) -> Stat {
        Stat {
            id,
            links: 2,
            size,
            mtime_ns,
        }
    }

    #[test]
    fn a_file_that_is_as_it_was_built_has_no_change() {
        assert_eq!(classify(&record("a", 2), &stat(7, 10, 100)), None);
    }

    #[test]
    fn a_file_with_another_identity_was_replaced_whatever_its_links() {
        assert_eq!(
            classify(&record("a", 2), &stat(8, 10, 100)),
            Some(Kind::Replaced)
        );
        assert_eq!(
            classify(&record("a", 1), &stat(8, 10, 100)),
            Some(Kind::Replaced)
        );
    }

    #[test]
    fn a_changed_hard_linked_file_with_the_same_identity_was_written_in_place() {
        assert_eq!(
            classify(&record("a", 2), &stat(7, 11, 100)),
            Some(Kind::ModifiedInPlace)
        );
        assert_eq!(
            classify(&record("a", 2), &stat(7, 10, 101)),
            Some(Kind::ModifiedInPlace)
        );
    }

    #[test]
    fn a_changed_copy_with_the_same_identity_counts_as_replaced() {
        assert_eq!(
            classify(&record("a", 1), &stat(7, 11, 100)),
            Some(Kind::Replaced)
        );
        assert_eq!(
            classify(&record("a", 0), &stat(7, 10, 101)),
            Some(Kind::Replaced)
        );
    }

    #[test]
    fn globs_come_one_per_line_without_blank_lines_comments_and_padding() {
        let text = "# keep logs\n  logs/*  \n\n   \n**/*.ini\n  # indented comment\n";
        assert_eq!(parse_globs(text), ["logs/*", "**/*.ini"]);
        assert_eq!(parse_globs(""), Vec::<String>::new());
    }

    #[test]
    fn folder_spellings_come_from_the_sources_of_the_records_first_spelling_wins() {
        let mut records = BTreeMap::new();
        records.insert("a".to_owned(), record("Meshes/Rocks/a.nif", 1));
        records.insert("b".to_owned(), record("meshes/other/b.nif", 1));
        records.insert("c".to_owned(), record("top.txt", 1));
        let spelled = folder_spellings(&records);
        assert_eq!(spelled.get("meshes").map(String::as_str), Some("Meshes"));
        assert_eq!(
            spelled.get("meshes/rocks").map(String::as_str),
            Some("Meshes/Rocks")
        );
        assert_eq!(
            spelled.get("meshes/other").map(String::as_str),
            Some("meshes/other")
        );
        assert_eq!(spelled.len(), 3, "a file at the top has no folder");
    }

    #[test]
    fn a_new_files_folders_take_the_spelling_the_providers_use_and_its_name_stays() {
        let mut spellings = BTreeMap::new();
        spellings.insert("meshes".to_owned(), "Meshes".to_owned());
        spellings.insert("meshes/rocks".to_owned(), "Meshes/Rocks".to_owned());
        assert_eq!(
            spell_folders("meshes/rocks/New.NIF", &spellings),
            "Meshes/Rocks/New.NIF"
        );
        assert_eq!(
            spell_folders("meshes/unknown/x.nif", &spellings),
            "Meshes/unknown/x.nif"
        );
        assert_eq!(spell_folders("top.txt", &spellings), "top.txt");
        assert_eq!(spell_folders("Other/x", &BTreeMap::new()), "Other/x");
    }

    fn staged() -> crate::scratch::Scratch {
        let s = scratch();
        stage(&s.instance, "Default", Options::default()).expect("stage");
        s
    }

    fn changes(s: &crate::scratch::Scratch) -> Vec<(String, Kind)> {
        scan(&s.instance, "Default")
            .expect("scan")
            .into_iter()
            .map(|c| (c.path, c.kind))
            .collect()
    }

    #[test]
    fn a_tree_just_built_has_no_change() {
        assert_eq!(changes(&staged()), []);
    }

    #[test]
    fn a_file_a_program_created_is_new_and_has_no_provider() {
        let s = staged();
        write_file(
            &s.instance.staging_dir("Default"),
            "data/logs/log.txt",
            b"out",
        );
        let found = scan(&s.instance, "Default").expect("scan");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, Kind::New);
        assert_eq!(found[0].provider, None);
        assert_eq!(found[0].path, "logs/log.txt");
        assert_eq!(found[0].spelled, "logs/log.txt");
    }

    #[test]
    fn a_file_a_program_removed_is_deleted_by_the_program_and_names_its_provider() {
        let s = staged();
        let tree = s.instance.staging_dir("Default").join("data");
        fs::remove_file(tree.join("meshes/pebble.nif")).expect("remove");
        let found = scan(&s.instance, "Default").expect("scan");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, Kind::DeletedByProgram);
        assert_eq!(found[0].path, "meshes/pebble.nif");
        assert_eq!(found[0].provider.as_deref(), Some("Rocks"));
        assert_eq!(
            found[0].spelled.to_lowercase(),
            "meshes/pebble.nif",
            "as the provider spells it"
        );
    }

    #[test]
    fn a_file_a_program_replaced_by_rename_is_replaced_and_the_mods_file_is_intact() {
        let s = staged();
        let tree = s.instance.staging_dir("Default").join("data");
        let target = tree.join("meshes/pebble.nif");
        fs::remove_file(&target).expect("break the link");
        fs::write(&target, b"program output").expect("write a new file");
        assert_eq!(
            changes(&s),
            [("meshes/pebble.nif".to_owned(), Kind::Replaced)]
        );
        assert_eq!(
            fs::read(s.instance.root.join("mods/Rocks/meshes/pebble.nif")).expect("read"),
            b"pebble"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_file_a_program_wrote_through_the_link_is_modified_in_place() {
        let s = staged();
        let tree = s.instance.staging_dir("Default").join("data");
        fs::write(tree.join("meshes/pebble.nif"), b"through the link").expect("write");
        assert_eq!(
            changes(&s),
            [("meshes/pebble.nif".to_owned(), Kind::ModifiedInPlace)]
        );
    }

    #[test]
    fn a_profile_that_was_never_staged_has_nothing_to_scan() {
        let s = scratch();
        let why = scan(&s.instance, "Default").expect_err("no tree");
        assert!(why.contains("run `raul profile stage`"), "{why}");
    }

    #[test]
    fn a_manifest_without_records_is_refused_unless_it_lists_no_files() {
        let s = staged();
        let path = s.instance.staging_dir("Default").with_extension("json");
        let mut m = read_manifest(&s.instance, "Default").expect("manifest");
        m.records.clear();
        fs::write(&path, serde_json::to_string(&m).expect("json")).expect("write");
        assert!(scan(&s.instance, "Default").is_err());
        m.files = 0;
        fs::write(&path, serde_json::to_string(&m).expect("json")).expect("write");
        assert!(scan(&s.instance, "Default").is_ok());
    }

    #[test]
    fn a_journal_left_by_an_unfinished_run_stops_the_scan() {
        let s = staged();
        let journal = crate::incremental::journal_path(&s.instance, "Default");
        fs::write(journal, "{}").expect("journal");
        let why = scan(&s.instance, "Default").expect_err("unfinished");
        assert!(why.contains("did not finish"), "{why}");
    }

    #[test]
    fn a_manifest_whose_tree_is_gone_is_refused() {
        let s = staged();
        fs::remove_dir_all(s.instance.staging_dir("Default")).expect("remove the tree");
        let why = scan(&s.instance, "Default").expect_err("no tree");
        assert!(why.contains("has no prepared mods;"), "{why}");
    }

    #[test]
    fn the_protected_globs_come_from_the_file_in_the_profile_folder() {
        let s = scratch();
        assert_eq!(
            protected_globs(&s.instance, "Default"),
            Vec::<String>::new()
        );
        s.put(
            "profiles/Default/nvmod-protect.txt",
            b"# x\nlogs/**\n*.ini\n",
        );
        assert_eq!(
            protected_globs(&s.instance, "Default"),
            ["logs/**", "*.ini"]
        );
    }
}
