// SPDX-License-Identifier: GPL-3.0-only
//! The archives of a downloads folder, and which Mod of a list each one is for.

use std::collections::BTreeMap;
use std::path::Path;

use nvbase_digest::Sha256;

use crate::ModList;
use crate::install::{Chosen, wants_of};
use crate::matcher::{Md5Lookup, assign};
use crate::name::is_archive;
use crate::store::{HashCache, Known, cache_path, known_path};
use crate::watch::{Candidate, Entry, Wanted, md5_file};

/// The files of `folder` that can be archives, by name. A folder that is not there has none.
///
/// # Errors
/// The folder cannot be listed.
pub fn files_in(folder: &Path) -> std::io::Result<Vec<Entry>> {
    let mut files = Vec::new();
    let entries = match std::fs::read_dir(folder) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(files),
        entries => entries?,
    };
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        // A file that goes away while the folder is read is none.
        let Ok(about) = std::fs::metadata(entry.path()) else {
            continue;
        };
        if about.is_file() && is_archive(&name) {
            files.push(Entry {
                path: entry.path(),
                size: about.len(),
            });
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(files)
}

/// A file that has the name of a Mod of the list and is not the file that the list means.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unfit {
    /// The id of the Mod.
    pub id: String,
    /// The name of the file.
    pub archive: String,
    /// What differs.
    pub why: String,
}

/// The archives of a downloads folder that a list asks for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Staged {
    /// The archive of each Mod that has one, by the id of the Mod.
    pub chosen: BTreeMap<String, Chosen>,
    /// The files that are not used, and why.
    pub unfit: Vec<Unfit>,
}

/// Which Mod of `list` each archive in `folder` is for: by its checksum, its name, its page, its version or its size.
/// The checksums that were read are kept in the Instance `root` when `keep` says so, so the next look is quick.
///
/// # Errors
/// The folder cannot be listed.
pub fn staged(
    root: &Path,
    folder: &Path,
    list: &ModList,
    lookup: &dyn Md5Lookup,
    keep: bool,
) -> std::io::Result<Staged> {
    let files = files_in(folder)?;
    let candidates: Vec<Candidate> = files
        .iter()
        .map(|file| Candidate {
            name: file.name(),
            size: file.size,
        })
        .collect();
    let mut wants = wants_of(list);
    Known::load(&known_path(root)).fill(&list.id, &mut wants);
    let mut cache = HashCache::load(&cache_path(root));
    let mut hash = |file: usize| cache.md5_of(&files[file].path).ok();
    let found = assign(&wants, &candidates, &mut hash, lookup);
    if keep {
        // Without the cache the next look is slower, and nothing else.
        let _ = cache.save();
    }
    Ok(Staged {
        chosen: found
            .matches
            .into_iter()
            .map(|found| {
                let archive = candidates[found.file].name.clone();
                (
                    found.id,
                    Chosen {
                        archive,
                        by: found.by,
                    },
                )
            })
            .collect(),
        unfit: found
            .refused
            .into_iter()
            .map(|refused| Unfit {
                id: refused.id,
                archive: candidates[refused.file].name.clone(),
                why: refused.why,
            })
            .collect(),
    })
}

/// Whether the content of `file` is what `want` says, as far as the list knows its size and checksums.
///
/// # Errors
/// What differs, or that the file cannot be read.
pub fn check(file: &Path, want: &Wanted) -> Result<(), String> {
    let unread = |error: std::io::Error| format!("it cannot be read: {error}");
    let size = std::fs::metadata(file).map_err(unread)?.len();
    if let Some(wanted) = want.size.filter(|wanted| *wanted != size) {
        return Err(format!("it has {size} bytes, and the list says {wanted}"));
    }
    let differs = |kind: &str, got: &str, wanted: &str| {
        if got.eq_ignore_ascii_case(wanted) {
            Ok(())
        } else {
            Err(format!("its {kind} is {got}, and the list says {wanted}"))
        }
    };
    if let Some(wanted) = &want.md5 {
        differs("md5", &md5_file(file).map_err(unread)?, wanted)?;
    }
    if let Some(wanted) = &want.sha256 {
        let (_, got) = std::fs::File::open(file)
            .and_then(Sha256::of_reader)
            .map_err(unread)?;
        differs("sha256", &got.to_hex(), wanted)?;
    }
    Ok(())
}
