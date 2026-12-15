// Ported-From: loot-rs/loot-rs
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Which archives a plugin loads and which files they hold follows libloot (https://github.com/loot/libloot,
// `src/archive/find.rs`, `bsa.rs` and `parse.rs`, GPL-3.0-or-later, Copyright (C) the libloot authors), for
// Fallout: New Vegas: the BSA files of the `Data` directory whose names begin with the plugin's name, read for
// the folder and file names they list. The reader is rewritten for this crate with every size checked against
// the file before anything is allocated by it, and then reduced to a view of the one parse of this crate
// (`lod_reader`: the reading and its checks are shared with the other readers), and the Fallout 4 and Starfield archives (BA2) and the other
// games' rules are left out. See NOTICE.md.

//! The files that the archives of a plugin hold, as far as sorting needs them: two plugins whose archives hold a
//! file with the same path are about the same assets, and the one that loads more of them goes first.
//!
//! A BSA (`BSA\0`, version 103, 104 or 105; New Vegas uses 104) starts with a header, then one record per folder
//! (name hash, file count, offset), then per folder its name and one 16-byte record per file, then the names of the
//! files, separated by zero bytes, in the order of the file records. Only these tables are read, never the data.
//!
//! The tables are read by the one parse of the crate (`lod_reader`), with versions 103 to 105 and a limit on the
//! tables; this module turns what it read into keys. A damaged archive is an error, never a part of its files (see the
//! crate docs).

use std::collections::HashMap;
use std::fmt;
use std::hash::{BuildHasherDefault, Hasher};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use nvbase_jobs::budget::{Holder, SharedBudget};

use crate::lod_error::Error;
use crate::lod_path::{fold, fold_into};
use crate::lod_reader::{Options, Versions, read_index};

/// Most bytes of tables read from one archive (a BSA with 300,000 files has about 10 MiB of tables).
pub const MAX_ARCHIVE_TABLES: u64 = 64 * 1024 * 1024;
/// Most distinct files kept for all plugins together: eight bytes each, and their names once.
pub const MAX_ASSETS_TOTAL: usize = 4_000_000;

/// Why an archive could not be read.
#[derive(Debug)]
#[non_exhaustive]
pub enum ArchiveError {
    /// The file could not be read.
    Io(io::Error),
    /// Not a BSA, or a version or kind this reader does not handle.
    Unsupported(String),
    /// The tables announce more than the file holds, or point outside themselves.
    Malformed(&'static str),
    /// Tables over [`MAX_ARCHIVE_TABLES`], or more files than [`MAX_ASSETS_TOTAL`] leaves room for.
    TooMuch,
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
            Self::Unsupported(text) => write!(f, "{text}"),
            Self::Malformed(text) => write!(f, "malformed archive: {text}"),
            Self::TooMuch => write!(f, "more than the limit"),
        }
    }
}

impl std::error::Error for ArchiveError {}

/// Folder names and file names as small numbers, so that a file is one `u64`. Shared by threads: the tables are
/// split into shards, each behind its own lock. Which number a name gets depends on which thread reads it first,
/// but two files have the same key exactly when their names are the same, which is all the sorter asks.
#[derive(Debug, Default)]
pub struct PathIds {
    folders: Interner,
    files: Interner,
}

const SHARDS: usize = 64;

/// Names of one shard and their numbers.
type Shard = HashMap<Box<[u8]>, u32, BuildHasherDefault<NameHasher>>;

#[derive(Debug)]
struct Interner {
    shards: Vec<Mutex<Shard>>,
}

impl Default for Interner {
    fn default() -> Self {
        Self {
            shards: (0..SHARDS).map(|_| Mutex::default()).collect(),
        }
    }
}

impl Interner {
    fn id(&self, name: &[u8]) -> u32 {
        let mut hasher = NameHasher::default();
        hasher.write(name);
        // `SHARDS` is a power of two; the low bits of the hash pick the shard.
        #[allow(clippy::cast_possible_truncation)]
        let shard = (hasher.finish() as usize) & (SHARDS - 1);
        let mut map = self.shards[shard]
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(&id) = map.get(name) {
            return id;
        }
        // The shard in the low bits keeps ids of different shards apart; a shard holds far fewer than 2^26 names
        // under `MAX_ASSETS_TOTAL`.
        let local = u32::try_from(map.len()).unwrap_or(u32::MAX >> 6);
        #[allow(clippy::cast_possible_truncation)]
        let id = local << 6 | shard as u32;
        map.insert(name.into(), id);
        id
    }
}

/// A fast hash for path bytes (`FxHash`'s multiply-rotate on eight bytes at a time). The input is the user's own
/// archive tables, bounded in size, so no protection against crafted collisions is needed beyond the size limits.
#[derive(Debug, Default)]
struct NameHasher(u64);

impl Hasher for NameHasher {
    fn write(&mut self, bytes: &[u8]) {
        const SEED: u64 = 0x51_7c_c1_b7_27_22_0a_95;
        let (chunks, rest) = bytes.as_chunks::<8>();
        for chunk in chunks {
            let word = u64::from_le_bytes(*chunk);
            self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(SEED);
        }
        for &byte in rest {
            self.0 = (self.0.rotate_left(5) ^ u64::from(byte)).wrapping_mul(SEED);
        }
        self.0 = (self.0.rotate_left(5) ^ bytes.len() as u64).wrapping_mul(SEED);
    }

    fn finish(&self) -> u64 {
        // Mix the high bits down: the shard is taken from the low ones.
        self.0 ^ (self.0 >> 29)
    }
}

impl PathIds {
    fn key(&self, folder: &[u8], file: &[u8]) -> u64 {
        u64::from(self.folders.id(folder)) << 32 | u64::from(self.files.id(file))
    }
}

/// The BSA files of some directories, listed once, so that finding the archives of each plugin of a load order does
/// not list a directory per plugin.
#[derive(Debug, Clone, Default)]
pub struct ArchiveIndex {
    /// Per directory, in the order given: the lower-case file name and the path of each BSA, sorted by path.
    dirs: Vec<Vec<(String, PathBuf)>>,
}

impl ArchiveIndex {
    /// The index of the files directly in some directories, as `(file name, path)` pairs, one list per directory in the
    /// order given. The BSA files are kept (by extension, without regard to case) and sorted by path.
    #[must_use]
    pub fn from_listings(listings: Vec<Vec<(String, PathBuf)>>) -> Self {
        let dirs = listings
            .into_iter()
            .map(|listing| {
                let mut found: Vec<(String, PathBuf)> = listing
                    .into_iter()
                    .filter_map(|(name, path)| {
                        let name = name.to_lowercase();
                        Path::new(&name)
                            .extension()
                            .is_some_and(|extension| extension.eq_ignore_ascii_case("bsa"))
                            .then_some((name, path))
                    })
                    .collect();
                found.sort_by(|a, b| a.1.cmp(&b.1));
                found
            })
            .collect();
        Self { dirs }
    }

    /// The archives `plugin_name` loads, directory by directory in the order given: those whose file names begin with
    /// the plugin's name without its extension, compared without regard to case. (A plugin `A.esp` therefore also
    /// loads `AB.bsa`, as in libloot.)
    #[must_use]
    pub fn archives_of(&self, plugin_name: &str) -> Vec<PathBuf> {
        let stem = Path::new(plugin_name)
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default()
            .to_lowercase();
        if stem.is_empty() {
            return Vec::new();
        }
        self.dirs
            .iter()
            .flatten()
            .filter(|(name, _)| name.starts_with(&stem))
            .map(|(_, path)| path.clone())
            .collect()
    }
}

/// [`read_archive`] on any reader that is `length` bytes long.
///
/// # Errors
/// As [`read_archive`].
pub fn read_archive_from<R: Read>(
    reader: R,
    length: u64,
    ids: &PathIds,
    keys: &mut Vec<u64>,
    budget: &mut usize,
) -> Result<(), ArchiveError> {
    let shared = SharedBudget::new(budget.saturating_sub(keys.len()), 1);
    let mut holder = shared.holder();
    read_archive_holder(reader, length, ids, keys, &mut holder)
}

/// Read the archive from `reader`, which is `length` bytes long, into `keys` (not sorted, may repeat), taking each
/// file from `holder`.
///
/// # Errors
/// As [`read_archive_from`]; on an error nothing is appended.
pub fn read_archive_holder<R: Read>(
    mut reader: R,
    length: u64,
    ids: &PathIds,
    keys: &mut Vec<u64>,
    holder: &mut Holder,
) -> Result<(), ArchiveError> {
    let options = Options {
        versions: Versions::V103To105,
        max_index_bytes: MAX_ARCHIVE_TABLES,
    };
    let index = read_index(&mut reader, length, options).map_err(|error| archive_error(&error))?;

    // File names in the order of the file records, which is the order of the folders, each folder repeated by its
    // file count.
    let before = keys.len();
    let mut file = Vec::new();
    let mut at = 0;
    for folder in &index.folders {
        let folder_name = fold(&folder.name);
        for _ in 0..folder.count {
            if !holder.take() {
                keys.truncate(before);
                return Err(ArchiveError::TooMuch);
            }
            fold_into(index.file_name(at), &mut file);
            keys.push(ids.key(&folder_name, &file));
            at += 1;
        }
    }
    Ok(())
}

/// The error of the one reader as this reader says it.
fn archive_error(error: &Error) -> ArchiveError {
    match error {
        Error::NotAnArchive => {
            ArchiveError::Unsupported("not a BSA (Fallout 4 archives are not read)".to_string())
        }
        Error::UnsupportedVersion(version) => {
            ArchiveError::Unsupported(format!("BSA version {version}"))
        }
        Error::Unsupported(what) => ArchiveError::Unsupported((*what).to_string()),
        Error::Io(kind) => ArchiveError::Io(io::Error::from(*kind)),
        Error::TooLarge { .. } => ArchiveError::TooMuch,
        Error::Truncated { .. } => ArchiveError::Malformed("the archive ends inside a table"),
        Error::Malformed(why) => ArchiveError::Malformed(why),
        Error::Decompress => ArchiveError::Malformed("damaged tables"),
    }
}

/// The files of the archives a plugin loads: sorted, each once, folders and files compared by their names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PluginAssets {
    /// One key per file, sorted, without repeats.
    pub keys: Vec<u64>,
}

/// The bytes of a BSA of the given version (103, 104 or 105) that holds `folders`, each a folder name with the names
/// of its files, for tests: no data, only the tables.
///
/// # Panics
/// If a name is longer than 254 bytes (tests only).
#[must_use]
pub fn synthetic_bsa(version: u32, folders: &[(&str, &[&str])]) -> Vec<u8> {
    let record_size: u32 = if version == 105 { 24 } else { 16 };
    let folder_count = u32::try_from(folders.len()).expect("fits");
    let file_count: usize = folders.iter().map(|(_, files)| files.len()).sum();
    let folder_names_length: usize = folders.iter().map(|(name, _)| name.len() + 1).sum();
    let file_names_length: usize = folders
        .iter()
        .flat_map(|(_, files)| files.iter())
        .map(|file| file.len() + 1)
        .sum();
    let baseline =
        36 + folder_count * record_size + u32::try_from(file_names_length).expect("fits");
    let mut head = Vec::new();
    head.extend_from_slice(b"BSA\0");
    for word in [
        version,
        36,
        3,
        folder_count,
        u32::try_from(file_count).expect("fits"),
        u32::try_from(folder_names_length).expect("fits"),
        u32::try_from(file_names_length).expect("fits"),
        0,
    ] {
        head.extend_from_slice(&word.to_le_bytes());
    }
    let mut records = Vec::new();
    let mut folder_records = Vec::new();
    for (name, files) in folders {
        let offset = baseline + u32::try_from(records.len()).expect("fits");
        folder_records.extend_from_slice(&[0; 8]);
        folder_records.extend_from_slice(&u32::try_from(files.len()).expect("fits").to_le_bytes());
        if version == 105 {
            folder_records.extend_from_slice(&[0; 4]);
        }
        folder_records.extend_from_slice(&offset.to_le_bytes());
        if version == 105 {
            folder_records.extend_from_slice(&[0; 4]);
        }
        records.push(u8::try_from(name.len() + 1).expect("short name"));
        records.extend_from_slice(name.as_bytes());
        records.push(0);
        records.resize(records.len() + files.len() * 16, 0);
    }
    let mut out = head;
    out.extend_from_slice(&folder_records);
    out.extend_from_slice(&records);
    for (_, files) in folders {
        for file in *files {
            out.extend_from_slice(file.as_bytes());
            out.push(0);
        }
    }
    out
}

#[cfg(test)]
#[path = "sorter_index_tests.rs"]
mod tests;
