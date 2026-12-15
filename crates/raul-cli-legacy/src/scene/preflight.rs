// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
//! The check before any stability, benchmark or pictures run: every plugin of the load order has its masters. A plugin whose
//! master is not installed stops the game in its first frame, in every place alike; the run stops at once with one line
//! instead of finding that out place by place.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The master files a plugin names, in order; empty for a file that cannot be read as a plugin.
#[must_use]
pub fn masters_of(file: &Path) -> Vec<String> {
    let Ok(bytes) = std::fs::read(file) else {
        return Vec::new();
    };
    // The TES4 record: its name, the size of its data (u32) and 24 - 8 more bytes of header, then the subrecords.
    if bytes.len() < 24 || &bytes[..4] != b"TES4" {
        return Vec::new();
    }
    let size = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
    let end = (24 + size).min(bytes.len());
    let mut at = 24;
    let mut masters = Vec::new();
    while at + 6 <= end {
        let kind = &bytes[at..at + 4];
        let len = usize::from(u16::from_le_bytes([bytes[at + 4], bytes[at + 5]]));
        let data = &bytes[(at + 6).min(end)..(at + 6 + len).min(end)];
        if kind == b"MAST" {
            let name = data.split(|b| *b == 0).next().unwrap_or_default();
            masters.push(String::from_utf8_lossy(name).into_owned());
        }
        at += 6 + len;
    }
    masters
}

/// The files of the data folders by lower-case name: a folder named first wins over a later one.
fn files_of(dirs: &[PathBuf]) -> BTreeMap<String, PathBuf> {
    let mut files = BTreeMap::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir) else {
            continue;
        };
        for e in entries.flatten() {
            files
                .entry(e.file_name().to_string_lossy().to_lowercase())
                .or_insert_with(|| e.path());
        }
    }
    files
}

/// Checks that every plugin of `plugins` has all its masters in the data folders `dirs`.
///
/// # Errors
/// The first plugin with a missing master, in one line: `<plugin> needs <master>, which is not installed` (with how many
/// more plugins have the same trouble).
pub fn check_masters(plugins: &[String], dirs: &[PathBuf]) -> Result<(), String> {
    let files = files_of(dirs);
    let mut broken: Vec<(String, String)> = Vec::new();
    for plugin in plugins {
        let Some(file) = files.get(&plugin.to_lowercase()) else {
            continue;
        };
        for master in masters_of(file) {
            if !files.contains_key(&master.to_lowercase()) {
                broken.push((plugin.clone(), master));
                break;
            }
        }
    }
    let Some((plugin, master)) = broken.first() else {
        return Ok(());
    };
    let more = broken.len() - 1;
    let tail = match more {
        0 => String::new(),
        1 => " (and 1 more plugin has a missing master)".to_owned(),
        n => format!(" (and {n} more plugins have a missing master)"),
    };
    Err(format!(
        "{plugin} needs {master}, which is not installed{tail}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plugin file with these masters: the TES4 record and nothing else.
    fn plugin(masters: &[&str]) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend(b"HEDR");
        data.extend(12u16.to_le_bytes());
        data.extend([0u8; 12]);
        for m in masters {
            data.extend(b"MAST");
            data.extend(u16::try_from(m.len() + 1).unwrap().to_le_bytes());
            data.extend(m.as_bytes());
            data.push(0);
            data.extend(b"DATA");
            data.extend(8u16.to_le_bytes());
            data.extend([0u8; 8]);
        }
        let mut file = b"TES4".to_vec();
        file.extend(u32::try_from(data.len()).unwrap().to_le_bytes());
        file.extend([0u8; 16]);
        file.extend(data);
        file
    }

    #[test]
    fn a_plugin_whose_master_is_not_installed_stops_the_run_with_one_line() {
        let dir = nvdata_testkit::TempDir::new("preflight");
        let data = dir.path().join("Data");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("FalloutNV.esm"), plugin(&[])).unwrap();
        std::fs::write(
            data.join("TaleOfTwoWastelands.esm"),
            plugin(&["FalloutNV.esm"]),
        )
        .unwrap();
        std::fs::write(
            data.join("Tale of Bi Wastelands + TTW Reputations Patch.esm"),
            plugin(&[
                "FalloutNV.esm",
                "TaleOfTwoWastelands.esm",
                "TTW Reputations.esm",
            ]),
        )
        .unwrap();
        std::fs::write(
            data.join("Other Patch.esp"),
            plugin(&["ttw reputations.esm"]),
        )
        .unwrap();
        let names = |l: &[&str]| l.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            masters_of(&data.join("TaleOfTwoWastelands.esm")),
            ["FalloutNV.esm"]
        );
        let ok = check_masters(
            &names(&["FalloutNV.esm", "TaleOfTwoWastelands.esm"]),
            std::slice::from_ref(&data),
        );
        assert_eq!(ok, Ok(()));
        let all = names(&[
            "FalloutNV.esm",
            "TaleOfTwoWastelands.esm",
            "Tale of Bi Wastelands + TTW Reputations Patch.esm",
            "Other Patch.esp",
        ]);
        assert_eq!(
            check_masters(&all, std::slice::from_ref(&data)),
            Err("Tale of Bi Wastelands + TTW Reputations Patch.esm needs TTW Reputations.esm, which is not installed (and 1 more plugin has a missing master)".to_owned())
        );
        // The master in another folder of the stack is installed; names compare without case.
        let other = dir.path().join("mod");
        std::fs::create_dir_all(&other).unwrap();
        std::fs::write(
            other.join("ttw reputations.ESM"),
            plugin(&["FalloutNV.esm"]),
        )
        .unwrap();
        assert_eq!(check_masters(&all, &[data, other]), Ok(()));
    }

    #[test]
    fn a_file_that_is_no_plugin_has_no_masters() {
        let dir = nvdata_testkit::TempDir::new("preflight-none");
        std::fs::write(dir.path().join("x.esp"), b"not a plugin").unwrap();
        assert_eq!(masters_of(&dir.path().join("x.esp")), [] as [String; 0]);
        assert_eq!(masters_of(&dir.path().join("gone.esp")), [] as [String; 0]);
    }
}
