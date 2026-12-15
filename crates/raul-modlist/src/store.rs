// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! What the matcher keeps in the Instance between runs (`<Instance>/.raul/`), so a run does not read a big archive
//! again and learns from Nexus once.
//!
//! - [`HashCache`] (`hash-cache.json`): the md5 of each archive read, by path, size and modification time, and what Nexus
//!   answered for an md5 (also "no such file"), so a file is neither hashed nor asked about twice.
//! - [`Known`] (`modlist-files.json`): the md5 and size a lookup found for a Mod of a list. A bundled list cannot be
//!   written, so the finding is kept beside it, in the person's Instance, and filled in whenever the list is read: the
//!   next run matches that file by hash.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

use crate::matcher::NexusRef;
use crate::watch::{Wanted, md5_file};

/// Where the hash cache lives in an Instance.
#[must_use]
pub fn cache_path(root: &Path) -> PathBuf {
    root.join(".raul/hash-cache.json")
}

/// Where the md5 and size found for a list's Mods live in an Instance.
#[must_use]
pub fn known_path(root: &Path) -> PathBuf {
    root.join(".raul/modlist-files.json")
}

fn read_json<T: for<'de> Deserialize<'de> + Default>(path: &Path) -> T {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn write_json<T: Serialize>(path: &Path, doc: &T) -> std::io::Result<()> {
    let text = serde_json::to_string_pretty(doc).map_err(std::io::Error::other)?;
    nvbase_files::Atomic::new()
        .write(&nvbase_files::OsFs, path, format!("{text}\n").as_bytes())
        .map(|_| ())
        .map_err(|e| std::io::Error::new(e.io().kind(), e.to_string()))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Hashed {
    size: u64,
    mtime: u64,
    md5: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Answer {
    game: String,
    #[serde(rename = "mod")]
    mod_id: u64,
    file: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct CacheDoc {
    #[serde(default)]
    files: BTreeMap<String, Hashed>,
    /// md5 to what Nexus said; `null` when it knows no such file.
    #[serde(default)]
    lookups: BTreeMap<String, Option<Answer>>,
}

/// The md5 of archives and Nexus's answers about md5s, kept in a small file.
#[derive(Debug)]
pub struct HashCache {
    path: PathBuf,
    doc: CacheDoc,
    dirty: bool,
}

impl HashCache {
    /// The cache at `path`; an empty one when the file is not there or not readable.
    #[must_use]
    pub fn load(path: &Path) -> HashCache {
        HashCache {
            path: path.to_path_buf(),
            doc: read_json(path),
            dirty: false,
        }
    }

    /// The md5 of the file, read from the cache when its size and modification time are the ones it was read at.
    ///
    /// # Errors
    /// The file could not be read.
    pub fn md5_of(&mut self, file: &Path) -> std::io::Result<String> {
        let meta = std::fs::metadata(file)?;
        let size = meta.len();
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .and_then(|d| u64::try_from(d.as_nanos()).ok())
            .unwrap_or(0);
        let key = file.display().to_string();
        if let Some(h) = self.doc.files.get(&key)
            && h.size == size
            && h.mtime == mtime
        {
            return Ok(h.md5.clone());
        }
        let md5 = md5_file(file)?;
        self.doc.files.insert(
            key,
            Hashed {
                size,
                mtime,
                md5: md5.clone(),
            },
        );
        self.dirty = true;
        Ok(md5)
    }

    /// What Nexus answered for this md5 before: `Some(None)` when it knows no such file, `None` when it was not asked.
    #[must_use]
    pub fn answer(&self, md5: &str) -> Option<Option<NexusRef>> {
        self.doc.lookups.get(md5).map(|a| {
            a.as_ref().map(|a| NexusRef {
                game: a.game.clone(),
                mod_id: a.mod_id,
                file_id: a.file,
            })
        })
    }

    /// Keeps what Nexus answered for this md5.
    pub fn remember(&mut self, md5: &str, found: Option<&NexusRef>) {
        self.doc.lookups.insert(
            md5.to_owned(),
            found.map(|f| Answer {
                game: f.game.clone(),
                mod_id: f.mod_id,
                file: f.file_id,
            }),
        );
        self.dirty = true;
    }

    /// How many files have an md5 in the cache.
    #[must_use]
    pub fn len(&self) -> usize {
        self.doc.files.len()
    }

    /// Whether no file has an md5 in the cache.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.doc.files.is_empty()
    }

    /// Writes the cache when something was added; a cache that cannot be written is only slower next time.
    ///
    /// # Errors
    /// The file could not be written.
    pub fn save(&mut self) -> std::io::Result<()> {
        if !self.dirty {
            return Ok(());
        }
        write_json(&self.path, &self.doc)?;
        self.dirty = false;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Fact {
    md5: String,
    size: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct KnownDoc {
    #[serde(default)]
    schema: String,
    /// List id to Mod id to what is known of its file.
    #[serde(default)]
    lists: BTreeMap<String, BTreeMap<String, Fact>>,
}

/// The md5 and size found for the Mods of lists, kept in the Instance.
#[derive(Debug)]
pub struct Known {
    path: PathBuf,
    doc: KnownDoc,
}

impl Known {
    /// What is kept at `path`; nothing when the file is not there or not readable.
    #[must_use]
    pub fn load(path: &Path) -> Known {
        Known {
            path: path.to_path_buf(),
            doc: read_json(path),
        }
    }

    /// Fills in the md5 and size of the entries that have none, from what is kept for `list`.
    pub fn fill(&self, list: &str, wants: &mut [Wanted]) {
        let Some(facts) = self.doc.lists.get(list) else {
            return;
        };
        for w in wants {
            if let Some(f) = facts.get(&w.id) {
                if w.md5.is_none() {
                    w.md5 = Some(f.md5.clone());
                }
                if w.size.is_none() {
                    w.size = Some(f.size);
                }
            }
        }
    }

    /// Keeps the md5 and size of the file of a Mod.
    pub fn record(&mut self, list: &str, id: &str, md5: &str, size: u64) {
        self.doc.lists.entry(list.to_owned()).or_default().insert(
            id.to_owned(),
            Fact {
                md5: md5.to_lowercase(),
                size,
            },
        );
    }

    /// What is kept for the Mod of the list: the md5 and size.
    #[must_use]
    pub fn get(&self, list: &str, id: &str) -> Option<(&str, u64)> {
        self.doc
            .lists
            .get(list)
            .and_then(|m| m.get(id))
            .map(|f| (f.md5.as_str(), f.size))
    }

    /// Writes what is kept.
    ///
    /// # Errors
    /// The file could not be written.
    pub fn save(&mut self) -> std::io::Result<()> {
        "raul-modlist-files/1".clone_into(&mut self.doc.schema);
        write_json(&self.path, &self.doc)
    }
}
