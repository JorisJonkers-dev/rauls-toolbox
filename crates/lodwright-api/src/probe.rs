// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-cli
//! Numbers and structure of one file, never its content.

use std::path::Path;

use lodwright_core::probe::{self, MAX_FILE_BYTES, flat};

pub use lodwright_core::probe::Value;

use crate::Error;
use crate::generate::inside_git_tree;
use crate::load::{file_size, read_start};

/// Which reader to use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A mesh: its header and shapes.
    Nif,
    /// A texture: its header and channel statistics.
    Dds,
    /// The LOD settings file of a world: its size and leading numbers.
    Settings,
    /// A tree list (`.dtl`): its size and leading numbers.
    Dtl,
}

impl Kind {
    /// The kind called `word`: `nif`, `dds`, `settings` or `dtl`.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "nif" => Some(Self::Nif),
            "dds" => Some(Self::Dds),
            "settings" => Some(Self::Settings),
            "dtl" => Some(Self::Dtl),
            _ => None,
        }
    }
}

/// Read `file` as `kind`.
///
/// # Errors
/// `file_in_repo` for a file inside a git working tree, unless `allow_in_repo` says so, and `probe_failed` for one that
/// cannot be read, is over the limit of [`MAX_FILE_BYTES`] or is not of that kind. No error names the path.
pub fn probe(kind: Kind, file: &Path, allow_in_repo: bool) -> Result<Value, Error> {
    if !allow_in_repo && inside_git_tree(file) {
        return Err(Error::new(
            "file_in_repo",
            "refusing to read a file inside a git working tree (a report about game data must not be taken from a \
             repository checkout)",
        ));
    }
    read(kind, file).map_err(|problem| Error::new("probe_failed", problem))
}

fn read(kind: Kind, file: &Path) -> Result<Value, String> {
    let size = file_size(file)?;
    match kind {
        Kind::Settings | Kind::Dtl => {
            flat::probe(size, &read_start(file, flat::LEADING_BYTES as u64)?)
        }
        _ if size > MAX_FILE_BYTES => return Err("the file is too large to probe".to_owned()),
        Kind::Nif => probe::nif::probe(&read_start(file, MAX_FILE_BYTES)?),
        Kind::Dds => probe::dds::probe(&read_start(file, MAX_FILE_BYTES)?),
    }
    .map_err(|e| e.to_string())
}
