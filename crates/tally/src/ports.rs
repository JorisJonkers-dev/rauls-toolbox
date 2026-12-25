// SPDX-License-Identifier: GPL-3.0-only
//! `ports/sources.toml`: the projects a repository takes work from. A feature names one with `ported_from`; one that names
//! none is the project's own work. tally reads the id and the licence of each and nothing else of the file.

use crate::catalogue::Error;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The name a reader sees for the file in a message.
pub const FILE: &str = "ports/sources.toml";

/// One source.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Port {
    /// An SPDX expression, or `none`.
    pub license: String,
}

/// The sources by id.
pub type Ports = BTreeMap<String, Port>;

/// Where the file is for the catalogues in `catalogues`, the folder that `tracks.toml` is in: `ports/sources.toml`
/// next to that folder.
#[must_use]
pub fn file(catalogues: &Path) -> PathBuf {
    catalogues
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .join("ports")
        .join("sources.toml")
}

/// Parses the text of the file. What it says beside the licences is not tally's to read.
///
/// # Errors
/// When it has no table of sources, or a source without a licence.
pub fn parse(text: &str) -> Result<Ports, String> {
    #[derive(Deserialize)]
    struct File {
        sources: Ports,
    }
    toml::from_str::<File>(text)
        .map(|f| f.sources)
        .map_err(|e| e.to_string().trim_end().to_string())
}

/// Reads the file.
///
/// # Errors
/// When it cannot be read or does not parse.
pub fn load(path: &Path) -> Result<Ports, Error> {
    let place = path.display().to_string();
    let text = fs::read_to_string(path).map_err(|e| Error::Run(e.to_string()).at(&place))?;
    parse(&text).map_err(|e| Error::Data(e).at(&place))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::own::{covers, ids};

    #[test]
    fn the_sources_of_this_repository_are_read() {
        covers(&[ids::check::progress::SOURCE]);
        let ports = parse(include_str!("../../../ports/sources.toml")).unwrap();
        for (id, license) in [
            ("loot-rs", "GPL-3.0-only"),
            ("lodwright-rs", "GPL-3.0-only"),
            ("ttwright-rs", "GPL-3.0-only"),
            ("tally", "GPL-3.0-only"),
        ] {
            assert_eq!(ports[id].license, license, "{id}");
        }
    }

    #[test]
    fn a_wrong_file_is_refused() {
        covers(&[ids::check::progress::SOURCE]);
        for (text, says) in [
            ("", "sources"),
            ("[sources.a]\nurl = \"https://example.org\"\n", "license"),
        ] {
            let e = parse(text).unwrap_err();
            assert!(e.contains(says), "{e}");
        }
    }

    #[test]
    fn the_file_stands_next_to_the_folder_of_the_catalogues() {
        covers(&[ids::check::progress::SOURCE]);
        let repo = Path::new("repo");
        for (catalogues, root) in [
            (repo.join("catalogue"), repo.to_path_buf()),
            (PathBuf::from("catalogue"), PathBuf::new()),
        ] {
            assert_eq!(file(&catalogues), root.join("ports").join("sources.toml"));
        }
    }

    #[test]
    fn a_missing_file_is_named() {
        let e = load(Path::new("no/such/sources.toml")).unwrap_err();
        assert!(
            matches!(&e, Error::Run(e) if e.starts_with("no/such/sources.toml: ")),
            "{e}"
        );
    }
}
