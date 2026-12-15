// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The archives the install dialog offers: the ones in the player's Downloads folder and in the Instance's own
//! `downloads` folder, each with its size, whether it has install options (a FOMOD), and whether a Mod of the
//! Instance came from it. Nothing is guessed: an archive that cannot be looked into says nothing about options.

use nvmod_mo2::metaini::MetaIni;
use raul_ui_model::pages::mods_install::{Archive, is_archive};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The folders archives are looked for in: the Downloads folder of `home` (the window's home folder; none when it was
/// given none, as in a test, so no one's own files are searched), then the Instance's `downloads` folder.
#[must_use]
pub fn folders(instance: &Path, home: Option<&Path>) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = home.map(|h| h.join("Downloads")).into_iter().collect();
    folders.push(instance.join("downloads"));
    folders
}

/// The newest `limit` archives of `folders`, newest first, as the dialog lists them.
#[must_use]
pub fn scan(instance: &Path, folders: &[PathBuf], limit: usize) -> Vec<Archive> {
    let installed = installed_from(instance);
    let mut found: Vec<(std::time::SystemTime, PathBuf, u64)> = Vec::new();
    for folder in folders {
        let Ok(entries) = std::fs::read_dir(folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.is_file()
                && name.to_str().is_some_and(is_archive)
                && let Ok(at) = meta.modified()
            {
                found.push((at, path, meta.len()));
            }
        }
    }
    found.sort_by(|a, b| b.cmp(a));
    found.dedup_by(|a, b| a.1 == b.1);
    found
        .into_iter()
        .take(limit)
        .filter_map(|(_, path, size)| {
            let name = path.file_name()?.to_str()?.to_owned();
            let stem = stem_of(&name);
            Some(Archive {
                installed: installed.contains(&name.to_lowercase())
                    || installed.contains(&format!("folder:{}", stem.to_lowercase())),
                options: has_options(&path),
                path: path.to_str()?.to_owned(),
                name,
                size,
            })
        })
        .collect()
}

/// The folder name nvmod gives the Mod of an archive: its file name without the extension.
fn stem_of(name: &str) -> &str {
    let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
    stem.strip_suffix(".tar").unwrap_or(stem)
}

/// What the Instance's Mods came from: the lowercase file names their `meta.ini` records as `installationFile`, and
/// `folder:<name>` for each Mod folder (an archive installs into the folder named like it).
fn installed_from(instance: &Path) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    let Ok(entries) = std::fs::read_dir(instance.join("mods")) else {
        return set;
    };
    for entry in entries.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        set.insert(format!(
            "folder:{}",
            entry.file_name().to_string_lossy().to_lowercase()
        ));
        if let Ok(bytes) = std::fs::read(entry.path().join("meta.ini"))
            && let Some(file) = MetaIni::parse(&bytes).fields().installation_file
        {
            set.insert(file.to_lowercase());
        }
    }
    set
}

/// Whether the archive has `fomod/ModuleConfig.xml`, so installing it asks questions. `None` for a format this
/// does not look into (the archive may still install).
#[must_use]
pub fn has_options(path: &Path) -> Option<bool> {
    let is_config = |name: &str| {
        let n = name.replace('\\', "/").to_lowercase();
        n == "fomod/moduleconfig.xml" || n.ends_with("/fomod/moduleconfig.xml")
    };
    let mut magic = [0_u8; 6];
    let n = {
        use std::io::Read;
        std::fs::File::open(path).ok()?.read(&mut magic).ok()?
    };
    if magic[..n].starts_with(b"PK") {
        let file = std::fs::File::open(path).ok()?;
        let zip = zip::ZipArchive::new(std::io::BufReader::new(file)).ok()?;
        Some(zip.file_names().any(|n| n.is_ok_and(|n| is_config(&n))))
    } else if magic[..n].starts_with(b"7z\xbc\xaf\x27\x1c") {
        let archive = sevenz_rust2::Archive::open(path).ok()?;
        Some(archive.files.iter().any(|f| is_config(f.name())))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("raul-archives-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn zip_with(path: &Path, files: &[(&str, &[u8])]) {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (name, bytes) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
    }

    #[test]
    fn a_zip_with_a_module_config_has_options_and_one_without_has_none() {
        let dir = scratch("zip");
        zip_with(
            &dir.join("with.zip"),
            &[("fomod/ModuleConfig.xml", b"<x/>")],
        );
        zip_with(
            &dir.join("nested.zip"),
            &[("Mod/FOMOD/moduleconfig.XML", b"<x/>")],
        );
        zip_with(&dir.join("without.zip"), &[("a.esp", b"x")]);
        assert_eq!(has_options(&dir.join("with.zip")), Some(true));
        assert_eq!(has_options(&dir.join("nested.zip")), Some(true));
        assert_eq!(has_options(&dir.join("without.zip")), Some(false));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_7z_is_looked_into_and_other_files_say_nothing() {
        let dir = scratch("7z");
        let mut writer = sevenz_rust2::ArchiveWriter::create(dir.join("a.7z")).unwrap();
        writer
            .push_archive_entry(
                sevenz_rust2::ArchiveEntry::new_file("fomod/ModuleConfig.xml"),
                Some(&b"<x/>"[..]),
            )
            .unwrap();
        writer.finish().unwrap();
        assert_eq!(has_options(&dir.join("a.7z")), Some(true));
        std::fs::write(dir.join("b.rar"), b"Rar!\x1a\x07\x00").unwrap();
        assert_eq!(has_options(&dir.join("b.rar")), None);
        std::fs::write(dir.join("broken.zip"), b"PK\x03\x04 cut short").unwrap();
        assert_eq!(has_options(&dir.join("broken.zip")), None);
        assert_eq!(has_options(&dir.join("absent.zip")), None);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_scan_lists_archives_with_size_options_and_whether_they_are_installed() {
        let dir = scratch("scan");
        let instance = dir.join("instance");
        let downloads = dir.join("dl");
        std::fs::create_dir_all(instance.join("mods/Known Mod")).unwrap();
        std::fs::write(
            instance.join("mods/Known Mod/meta.ini"),
            b"[General]\r\ninstallationFile=Known-1-0-1-2.zip\r\n",
        )
        .unwrap();
        std::fs::create_dir_all(instance.join("mods/Plain")).unwrap();
        std::fs::create_dir_all(&downloads).unwrap();
        zip_with(&downloads.join("Known-1-0-1-2.zip"), &[("a.esp", b"x")]);
        zip_with(&downloads.join("Plain.zip"), &[("a.esp", b"x")]);
        zip_with(
            &downloads.join("New.zip"),
            &[("fomod/ModuleConfig.xml", b"<x/>")],
        );
        std::fs::write(downloads.join("notes.txt"), b"not an archive").unwrap();
        let list = scan(&instance, &[downloads.clone(), downloads.clone()], 8);
        assert_eq!(list.len(), 3);
        let by = |n: &str| list.iter().find(|a| a.name == n).unwrap();
        assert!(by("Known-1-0-1-2.zip").installed);
        assert!(by("Plain.zip").installed, "a folder named like the archive");
        assert!(!by("New.zip").installed);
        assert_eq!(by("New.zip").options, Some(true));
        assert_eq!(by("Plain.zip").options, Some(false));
        assert_eq!(
            by("New.zip").size,
            std::fs::metadata(&by("New.zip").path).unwrap().len()
        );
        assert_eq!(scan(&instance, &[downloads], 2).len(), 2);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_missing_folder_has_no_archives_and_the_folders_name_the_instance_downloads() {
        let dir = scratch("none");
        assert!(scan(&dir, &[dir.join("absent")], 8).is_empty());
        assert_eq!(folders(&dir, None), [dir.join("downloads")]);
        assert_eq!(
            folders(&dir, Some(&dir)),
            [dir.join("Downloads"), dir.join("downloads")]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_archive_name_gives_the_folder_it_installs_into() {
        assert_eq!(stem_of("A Mod-1.2.zip"), "A Mod-1.2");
        assert_eq!(stem_of("pack.tar.7z"), "pack");
        assert_eq!(stem_of("noext"), "noext");
    }
}
