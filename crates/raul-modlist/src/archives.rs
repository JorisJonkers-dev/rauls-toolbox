// SPDX-License-Identifier: GPL-3.0-only
//! The archives of a downloads folder, and which Mod of a list each one is for.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use nvbase_digest::Sha256;

use crate::ModList;
use crate::install::{Chosen, wants_of};
use crate::matcher::{Md5Lookup, assign};
use crate::name::is_archive;
use crate::store::{HashCache, Known, cache_path, known_path};
use crate::watch::{Candidate, Entry, Wanted, looks_whole, md5_file};
use crate::way::may_be_saved_as;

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
    let mut done = Staged::default();
    for refused in found.refused {
        done.unfit.push(Unfit {
            id: refused.id,
            archive: candidates[refused.file].name.clone(),
            why: refused.why,
        });
    }
    for found in found.matches {
        let archive = candidates[found.file].name.clone();
        // The matcher does not know this checksum, and only a few files have one.
        let pinned = wants
            .iter()
            .find(|want| want.id == found.id && want.sha256.is_some());
        if let Some(Err(why)) = pinned.map(|want| check(&files[found.file].path, want)) {
            let id = found.id;
            done.unfit.push(Unfit { id, archive, why });
        } else {
            let by = found.by;
            done.chosen.insert(found.id, Chosen { archive, by });
        }
    }
    Ok(done)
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

/// Where a file called `name` goes in the downloads folder `folder`, which is made when it is not there.
///
/// # Errors
/// The name is not the name of an archive, a file with that name is there, or the folder cannot be made. A file of the
/// person is never replaced.
pub fn place_for(folder: &Path, name: &str) -> Result<PathBuf, String> {
    if !may_be_saved_as(name) {
        return Err(format!(
            "`{}` is no name that an archive can be saved under",
            name.escape_debug()
        ));
    }
    std::fs::create_dir_all(folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let place = folder.join(name);
    if std::fs::symlink_metadata(&place).is_ok() {
        return Err(format!(
            "another file called `{name}` is in the downloads folder. Move it away or give it another name"
        ));
    }
    Ok(place)
}

/// Copies `file`, the file of `want`, into the downloads folder `folder` as `name`. The copy is checked before it gets its
/// name, and `file` stays where it is.
///
/// # Errors
/// As [`place_for`], or the copy is not whole or not the file that the list means. Nothing of it stays then.
pub fn copy_in(file: &Path, folder: &Path, name: &str, want: &Wanted) -> Result<PathBuf, String> {
    let place = place_for(folder, name)?;
    let part = folder.join(format!("{name}.raul-part"));
    let copied = std::fs::copy(file, &part)
        .map_err(|error| format!("it cannot be copied: {error}"))
        .and_then(|copied| {
            let now = std::fs::metadata(file).map_err(|error| error.to_string())?;
            if now.len() != copied {
                Err("it is still being written".to_owned())
            } else if looks_whole(&part) {
                check(&part, want)
            } else {
                Err("it is no whole archive".to_owned())
            }
        })
        // A large file takes a while, and a file with its name can have come meanwhile.
        .and_then(|()| place_for(folder, name))
        .and_then(|_| std::fs::rename(&part, &place).map_err(|error| error.to_string()));
    match copied {
        Ok(()) => Ok(place),
        Err(why) => {
            let _ = std::fs::remove_file(&part);
            Err(why)
        }
    }
}

/// Keeps the size and the checksum of `file`, the file of the Mod `id`, for a list that names neither it nor its checksum:
/// the next look then knows it whatever it is called.
///
/// # Errors
/// The file cannot be read, or the note cannot be written.
pub fn remember(root: &Path, list: &str, id: &str, file: &Path) -> std::io::Result<()> {
    let mut known = Known::load(&known_path(root));
    known.record(list, id, &md5_file(file)?, std::fs::metadata(file)?.len());
    known.save()
}
