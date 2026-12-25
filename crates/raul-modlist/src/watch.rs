// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! Recognising a manually downloaded archive (ADR-0023, "Manual is the floor"). What a list wants is [`Wanted`], a file
//! in a folder is a [`Candidate`], and which is which is the one matcher of [`crate::matcher`], shared with the install
//! plan. [`Poller`] decides, from successive listings of a folder, which archives are new and finished. The only disk
//! access is [`md5_file`].

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Read;
use std::path::{Path, PathBuf};

use md5::{Digest, Md5};

pub use crate::matcher::{By, Md5Lookup, NexusRef, NoLookup};
use crate::model::{ModEntry, ModList, Source};
pub use crate::name::{is_archive, is_partial, normalize};

/// A file the list still wants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    /// The Mod's id in the list.
    pub id: String,
    /// The Mod folder name, for display and for naming the install.
    pub name: String,
    /// The archive's name, when the list has it.
    pub file_name: Option<String>,
    /// The pattern for the archive's name (`file_pattern`), when the list has one instead of, or beside, the name.
    pub pattern: Option<String>,
    /// The upload time of the Nexus file (Unix seconds), when the list has it.
    pub uploaded: Option<u64>,
    /// The archive's size, when the list has it.
    pub size: Option<u64>,
    /// The archive's md5 (lower case hex), when the list has it.
    pub md5: Option<String>,
    /// For a Nexus source: the game domain, the mod id and the file id (when known).
    pub nexus: Option<(String, u64, Option<u64>)>,
    /// The page or address the list gives for the file, when it gives one.
    pub url: Option<String>,
    /// The file's SHA-256 (lower case hex), when the list has one (a `url` source).
    pub sha256: Option<String>,
}

/// The files `list` wants for the Mods in `missing_ids`: only enabled Mods with a source that is a file.
#[must_use]
pub fn wanted(list: &ModList, missing_ids: &BTreeSet<String>) -> Vec<Wanted> {
    list.mods
        .iter()
        .filter(|m| m.enabled && missing_ids.contains(&m.id))
        .filter_map(want_of)
        .collect()
}

/// The file the Mod `m` wants, when its source is a file and says something to recognise it by.
#[must_use]
pub fn want_of(m: &ModEntry) -> Option<Wanted> {
    let (file_name, size, md5, nexus, url, sha256, uploaded) = match &m.source {
        Source::Nexus {
            game,
            mod_id,
            file,
            file_name,
            size,
            md5,
            uploaded,
            ..
        } => (
            file_name.clone(),
            *size,
            md5.as_ref().map(|h| h.to_lowercase()),
            Some((game.clone(), *mod_id, *file)),
            None,
            None,
            *uploaded,
        ),
        Source::Url {
            file_name,
            url,
            sha256,
            ..
        } => (
            file_name.clone().or_else(|| name_of_url(url)),
            None,
            None,
            None,
            Some(url.clone()),
            Some(sha256.to_lowercase()),
            None,
        ),
        Source::Manual { file_name, url, .. } => {
            (file_name.clone(), None, None, None, url.clone(), None, None)
        }
        _ => return None,
    };
    let pattern = m.source.file_pattern().map(str::to_owned);
    if file_name.is_none()
        && pattern.is_none()
        && size.is_none()
        && md5.is_none()
        && nexus.is_none()
        && url.is_none()
    {
        return None; // nothing to recognise it by
    }
    Some(Wanted {
        id: m.id.clone(),
        name: m.name.clone(),
        file_name,
        pattern,
        uploaded,
        size,
        md5,
        nexus,
        url,
        sha256,
    })
}

/// A downloaded file as the matcher sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// The file name, without a folder.
    pub name: String,
    /// The size in bytes.
    pub size: u64,
}

/// The md5 of a file as lower case hex.
///
/// # Errors
/// The file could not be read.
pub fn md5_file(path: &Path) -> std::io::Result<String> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Md5::new();
    let mut buf = vec![0_u8; 1 << 16];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let mut hex = String::with_capacity(32);
    for b in hasher.finalize() {
        let _ = write!(hex, "{b:02x}");
    }
    Ok(hex)
}

/// A file seen in a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The full path.
    pub path: PathBuf,
    /// The size in bytes.
    pub size: u64,
}

impl Entry {
    /// The file name.
    #[must_use]
    pub fn name(&self) -> String {
        self.path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
    }
}

/// Decides which archives of successive listings are new and finished. A browser's partial files (`.crdownload`,
/// `.part`) are not archives by name; an archive written in place is finished once two polls see the same size.
#[derive(Debug, Default)]
pub struct Poller {
    known: BTreeSet<PathBuf>,
    pending: BTreeMap<PathBuf, u64>,
}

impl Poller {
    /// A poller that treats nothing as known.
    #[must_use]
    pub fn new() -> Poller {
        Poller::default()
    }

    /// Mark what is already in the folder, so only later arrivals count.
    pub fn baseline(&mut self, listing: &[Entry]) {
        self.known.extend(listing.iter().map(|e| e.path.clone()));
    }

    /// The new, finished archives of this listing.
    pub fn poll(&mut self, listing: &[Entry]) -> Vec<Entry> {
        let mut ready = Vec::new();
        let present: BTreeSet<&PathBuf> = listing.iter().map(|e| &e.path).collect();
        self.pending.retain(|p, _| present.contains(p));
        for e in listing {
            if self.known.contains(&e.path) || e.size == 0 || !is_archive(&e.name()) {
                continue;
            }
            if self.pending.get(&e.path) == Some(&e.size) {
                self.pending.remove(&e.path);
                self.known.insert(e.path.clone());
                ready.push(e.clone());
            } else {
                self.pending.insert(e.path.clone(), e.size);
            }
        }
        ready
    }

    /// Every archive of the listing not yet handled, without waiting for the size to settle (a single scan).
    pub fn take_all(&mut self, listing: &[Entry]) -> Vec<Entry> {
        let mut out = Vec::new();
        for e in listing {
            if !self.known.contains(&e.path) && e.size > 0 && is_archive(&e.name()) {
                self.known.insert(e.path.clone());
                out.push(e.clone());
            }
        }
        out
    }
}

/// The folders a browser may save to: the XDG download folder (`user_dirs` is the text of `user-dirs.dirs`), the
/// folder `Downloads` of the home, and the Instance's own downloads folder. `env` reads an environment variable.
#[must_use]
pub fn download_dirs(
    env: &dyn Fn(&str) -> Option<String>,
    user_dirs: Option<&str>,
    instance_downloads: Option<PathBuf>,
) -> Vec<PathBuf> {
    let home = env("HOME")
        .or_else(|| env("USERPROFILE"))
        .map(PathBuf::from);
    let mut dirs = Vec::new();
    if let Some(dir) = env("XDG_DOWNLOAD_DIR") {
        dirs.push(PathBuf::from(dir));
    }
    if let (Some(text), Some(home)) = (user_dirs, &home)
        && let Some(rel) = xdg_download(text, home)
    {
        dirs.push(rel);
    }
    if let Some(home) = &home {
        dirs.push(home.join("Downloads"));
    }
    dirs.extend(instance_downloads);
    let mut seen = BTreeSet::new();
    dirs.retain(|d| seen.insert(d.clone()));
    dirs
}

/// The folders below `home` that a browser may save to and that are there: the one that the desktop names, and
/// `Downloads`.
#[must_use]
pub fn browser_folders(home: &Path) -> Vec<PathBuf> {
    let user_dirs = std::fs::read_to_string(home.join(".config/user-dirs.dirs")).ok();
    let env = |name: &str| (name == "HOME").then(|| home.to_string_lossy().into_owned());
    let mut folders = download_dirs(&env, user_dirs.as_deref(), None);
    folders.retain(|folder| folder.is_dir());
    folders
}

fn xdg_download(text: &str, home: &Path) -> Option<PathBuf> {
    let line = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("XDG_DOWNLOAD_DIR="))?;
    let value = line.trim().trim_matches('"');
    let path = value.strip_prefix("$HOME").map_or_else(
        || PathBuf::from(value),
        |r| home.join(r.trim_start_matches('/')),
    );
    Some(path)
}

/// Whether the file is an archive that is whole as far as its first bytes and its size can tell: it starts with the
/// signature of a `.7z`, `.zip` or `.rar` and has more than the signature in it. A page a site answered instead of
/// the file (HTML) is not whole.
#[must_use]
pub fn looks_whole(path: &Path) -> bool {
    let mut head = [0_u8; 8];
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let Ok(n) = file.read(&mut head) else {
        return false;
    };
    let head = &head[..n];
    n > 6
        && (head.starts_with(b"PK")
            || head.starts_with(b"7z\xbc\xaf\x27\x1c")
            || head.starts_with(b"Rar!"))
}

/// Whether an address names an archive itself and can be fetched without a person: `https`, and a path that ends in
/// an archive name or is a GitHub release asset. A page of a mod site is not one.
#[must_use]
pub fn is_direct(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let path = path.split(['?', '#']).next().unwrap_or("");
    let host = host.to_lowercase();
    is_archive(path.rsplit('/').next().unwrap_or(""))
        || (host == "github.com" && path.contains("/releases/download/"))
}

/// The name a direct address saves under: its last path segment, decoded for `%20` only.
#[must_use]
pub fn name_of_url(url: &str) -> Option<String> {
    let path = url.split(['?', '#']).next()?;
    let last = path.rsplit('/').next()?.replace("%20", " ");
    (is_archive(&last) && !last.contains(['/', '\\'])).then_some(last)
}

/// What the matcher says of one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// The file is for this entry.
    Match {
        /// The entry's id.
        id: String,
        /// How it was recognised.
        by: By,
    },
    /// The name fits an entry but the content does not: not imported.
    Rejected {
        /// The entry's id.
        id: String,
        /// Why.
        why: String,
    },
    /// No entry wants this file.
    Unmatched,
}

/// Which entry of `wanted` the candidate is for. `hash` reads the candidate's md5 and is called at most once, and only
/// when a decision needs it.
pub fn classify(
    candidate: &Candidate,
    wanted: &[Wanted],
    hash: &mut dyn FnMut() -> Option<String>,
    lookup: &dyn Md5Lookup,
) -> Verdict {
    let files = [candidate.clone()];
    let outcome = crate::matcher::assign(wanted, &files, &mut |_| hash(), lookup);
    if let Some(m) = outcome.matches.first() {
        return Verdict::Match {
            id: m.id.clone(),
            by: m.by,
        };
    }
    match outcome.refused.first() {
        Some(r) => Verdict::Rejected {
            id: r.id.clone(),
            why: r.why.clone(),
        },
        None => Verdict::Unmatched,
    }
}
