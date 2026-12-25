// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! The small files the API reads: a masterlist and the `.metadata.toml` next to it, a text file under `Data`, and the
//! home directory a copied error message hides. An edge file.

use crate::api::{MasterlistError, MasterlistSource};
use std::fmt;
use std::fs;
use std::io::Read;
use std::path::Path;

/// The home directory the environment names (`$HOME`, or `%USERPROFILE%` on Windows), when it is set.
pub(crate) fn home() -> Option<String> {
    ["HOME", "USERPROFILE"]
        .into_iter()
        .filter_map(|name| std::env::var(name).ok())
        .find(|home| !home.is_empty())
}

/// The text of the file at `path`, at most `limit` bytes of it; `None` when it cannot be read as text.
pub(crate) fn read_text_limited(path: &Path, limit: u64) -> Option<String> {
    let mut text = String::new();
    fs::File::open(path)
        .and_then(|file| file.take(limit).read_to_string(&mut text))
        .ok()?;
    Some(text)
}

/// Most bytes read from a `.metadata.toml` file.
const MAX_SOURCE_FILE: u64 = 64 * 1024;

/// A UTF-8 text file of at most [`loot_core::metadata::MAX_MASTERLIST_BYTES`] bytes.
pub(crate) fn read_text(path: &Path) -> Result<String, MasterlistError> {
    let io = |error: &dyn fmt::Display| MasterlistError::Io(format!("{}: {error}", path.display()));
    let limit = loot_core::metadata::MAX_MASTERLIST_BYTES as u64;
    let file = fs::File::open(path).map_err(|error| io(&error))?;
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| io(&error))?;
    if bytes.len() as u64 > limit {
        return Err(io(&format!("larger than the limit of {limit} bytes")));
    }
    String::from_utf8(bytes).map_err(|_| io(&"not valid UTF-8"))
}

/// `key = "value"` lines of LOOT's `.metadata.toml` file next to `masterlist`; `None` when there is no such file or
/// it names no `blob_sha1`.
pub(crate) fn read_source(masterlist: &Path) -> Option<MasterlistSource> {
    let mut name = masterlist.file_name()?.to_os_string();
    name.push(".metadata.toml");
    let file = fs::File::open(masterlist.with_file_name(name)).ok()?;
    let mut text = String::new();
    file.take(MAX_SOURCE_FILE).read_to_string(&mut text).ok()?;
    let value = |key: &str| {
        text.lines().find_map(|line| {
            let (name, value) = line.split_once('=')?;
            (name.trim() == key).then(|| {
                let value = value.trim();
                value
                    .strip_prefix('"')
                    .and_then(|v| v.strip_suffix('"'))
                    .or_else(|| value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
                    .unwrap_or(value)
                    .to_string()
            })
        })
    };
    Some(MasterlistSource {
        blob_sha1: value("blob_sha1")?.to_ascii_lowercase(),
        update_timestamp: value("update_timestamp"),
    })
}
