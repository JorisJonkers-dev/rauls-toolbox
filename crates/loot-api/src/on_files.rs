// SPDX-License-Identifier: GPL-3.0-only
//! The inputs of a sort or a check as files on disk: a masterlist, its prelude, a userlist and a `plugins.txt`. A
//! caller without an Instance names these files; the rules for reading them are the same in every program. An edge
//! file.

use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use loot_core::env::parse_plugins_txt;
use loot_core::metadata::{self, MAX_MASTERLIST_BYTES};

use crate::api::{Masterlist, MasterlistError, PluginSlot, Userlist};

/// Largest `plugins.txt` that is read, in bytes (a load order of 255 plugins is about 5 KB).
pub const MAX_PLUGINS_FILE: u64 = 1024 * 1024;

/// The files a load order and its rules are read from.
#[derive(Debug, Clone, Copy)]
pub struct FilePaths<'a> {
    /// The masterlist.
    pub masterlist: &'a Path,
    /// A prelude file that replaces the `prelude:` section of the masterlist.
    pub prelude: Option<&'a Path>,
    /// A userlist, merged over the masterlist.
    pub userlist: Option<&'a Path>,
    /// The `plugins.txt` that gives the load order.
    pub plugins: &'a Path,
}

/// What the files of a [`FilePaths`] hold.
#[derive(Debug, Clone)]
pub struct FromFiles {
    /// The masterlist, with its prelude.
    pub masterlist: Masterlist,
    /// The userlist, when one was named.
    pub userlist: Option<Userlist>,
    /// The load order.
    pub load_order: Vec<PluginSlot>,
}

/// Why a file could not be used. The text names the file.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FilesError {
    /// The masterlist or its prelude.
    Masterlist(MasterlistError),
    /// The userlist.
    Userlist(MasterlistError),
    /// The `plugins.txt`: it cannot be read, or is over [`MAX_PLUGINS_FILE`].
    Plugins(String),
}

impl fmt::Display for FilesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Masterlist(error) => write!(f, "{error}"),
            Self::Userlist(MasterlistError::Io(text)) => {
                write!(f, "cannot read the userlist: {text}")
            }
            Self::Userlist(MasterlistError::Invalid(text)) => write!(f, "invalid userlist: {text}"),
            Self::Plugins(text) => write!(f, "cannot read the load order: {text}"),
        }
    }
}

impl std::error::Error for FilesError {}

/// Read a file of at most `limit` bytes, never more than `limit + 1` into memory.
///
/// # Errors
/// The path and the reason, when it cannot be read or is larger.
pub fn read_limited(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let describe = |error: std::io::Error| format!("{}: {error}", path.display());
    let file = File::open(path).map_err(describe)?;
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(describe)?;
    if bytes.len() as u64 > limit {
        return Err(format!(
            "{}: larger than the limit of {limit} bytes",
            path.display()
        ));
    }
    Ok(bytes)
}

/// Read the masterlist, the userlist and the load order that `paths` name.
///
/// # Errors
/// [`FilesError`] for the first file that cannot be read or is not what it should be.
pub fn read(paths: &FilePaths<'_>) -> Result<FromFiles, FilesError> {
    let masterlist = match paths.prelude {
        Some(prelude) => Masterlist::from_file_with_prelude(paths.masterlist, prelude),
        None => Masterlist::from_file(paths.masterlist),
    }
    .map_err(FilesError::Masterlist)?;
    let userlist = paths
        .userlist
        .map(Userlist::from_file)
        .transpose()
        .map_err(FilesError::Userlist)?;
    let list = read_limited(paths.plugins, MAX_PLUGINS_FILE).map_err(FilesError::Plugins)?;
    let load_order = parse_plugins_txt(&String::from_utf8_lossy(&list))
        .into_iter()
        .map(|slot| PluginSlot::new(slot.name, slot.active))
        .collect();
    Ok(FromFiles {
        masterlist,
        userlist,
        load_order,
    })
}

/// How many messages the masterlist at `path` holds: its general messages and those of each plugin.
///
/// # Errors
/// [`FilesError::Masterlist`] when it cannot be read or is no masterlist.
pub fn count_messages(path: &Path) -> Result<u64, FilesError> {
    let bytes = read_limited(path, MAX_MASTERLIST_BYTES as u64)
        .map_err(|why| FilesError::Masterlist(MasterlistError::Io(why)))?;
    let metadata = metadata::parse(&String::from_utf8_lossy(&bytes))
        .map_err(|error| FilesError::Masterlist(MasterlistError::Invalid(error.0)))?;
    let of_plugins: usize = metadata.plugins.iter().map(|plugin| plugin.msg.len()).sum();
    Ok((metadata.globals.len() + of_plugins) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{SortOptions, sort_with};
    use loot_testkit::Fixture;

    const EMPTY: &str = "plugins: []\n";

    fn paths<'a>(masterlist: &'a Path, plugins: &'a Path) -> FilePaths<'a> {
        FilePaths {
            masterlist,
            prelude: None,
            userlist: None,
            plugins,
        }
    }

    #[test]
    fn the_files_give_a_load_order_that_sorts_by_the_userlist_over_the_masterlist() {
        let fixture = Fixture::new();
        fixture
            .plugin("FalloutNV.esm", &[])
            .plugin("A.esp", &[])
            .plugin("B.esp", &[]);
        let masterlist = fixture.masterlist(EMPTY);
        let plugins = fixture.plugins_txt("*FalloutNV.esm\n*A.esp\n*B.esp\n");
        fixture.file(
            "user.yaml",
            b"plugins:\n  - name: 'A.esp'\n    after: [B.esp]\n",
        );
        let userlist = fixture.data().join("user.yaml");
        let read = read(&FilePaths {
            userlist: Some(&userlist),
            ..paths(&masterlist, &plugins)
        })
        .unwrap();
        assert!(read.load_order.iter().all(|slot| slot.active));
        let sorted = sort_with(
            &read.load_order,
            &read.masterlist,
            read.userlist.as_ref(),
            &fixture.data(),
            &SortOptions::default(),
        )
        .unwrap();
        assert_eq!(sorted.order, ["FalloutNV.esm", "B.esp", "A.esp"]);
    }

    #[test]
    fn a_prelude_file_replaces_the_one_of_the_masterlist() {
        let fixture = Fixture::new();
        let masterlist = fixture
            .masterlist("prelude:\n  - &note 'old'\nglobals:\n  - {type: say, content: *note}\n");
        fixture.file("prelude.yaml", b"- &note 'new'\n");
        let prelude = fixture.data().join("prelude.yaml");
        let plugins = fixture.plugins_txt("");
        let read = read(&FilePaths {
            prelude: Some(&prelude),
            ..paths(&masterlist, &plugins)
        })
        .unwrap();
        assert!(read.masterlist.prelude_digest().is_some());
    }

    #[test]
    fn each_file_that_does_not_read_is_named_with_what_it_is() {
        let fixture = Fixture::new();
        let masterlist = fixture.masterlist(EMPTY);
        let plugins = fixture.plugins_txt("");
        let missing = Path::new("/made/up/none.yaml");
        let text = |paths: FilePaths<'_>| read(&paths).unwrap_err().to_string();
        let why = text(paths(missing, &plugins));
        assert!(
            why.starts_with("cannot read the masterlist: /made/up/none.yaml: "),
            "{why}"
        );
        let why = text(FilePaths {
            userlist: Some(missing),
            ..paths(&masterlist, &plugins)
        });
        assert!(why.starts_with("cannot read the userlist: "), "{why}");
        let why = text(paths(&masterlist, missing));
        assert!(why.starts_with("cannot read the load order: "), "{why}");
        fixture.file("bad.yaml", b"plugins: 3\n- x");
        let bad = fixture.data().join("bad.yaml");
        let why = text(FilePaths {
            userlist: Some(&bad),
            ..paths(&masterlist, &plugins)
        });
        assert!(why.starts_with("invalid userlist: "), "{why}");
    }

    #[test]
    fn a_plugins_file_over_the_limit_is_refused_and_one_at_the_limit_is_read() {
        let fixture = Fixture::new();
        let masterlist = fixture.masterlist(EMPTY);
        let size = usize::try_from(MAX_PLUGINS_FILE).unwrap();
        fixture.file("full.txt", &vec![b'#'; size]);
        fixture.file("over.txt", &vec![b'#'; size + 1]);
        let full = fixture.data().join("full.txt");
        let over = fixture.data().join("over.txt");
        assert!(read(&paths(&masterlist, &full)).is_ok());
        let why = read(&paths(&masterlist, &over)).unwrap_err().to_string();
        assert!(
            why.contains("larger than the limit of 1048576 bytes"),
            "{why}"
        );
    }

    #[test]
    fn the_messages_of_a_masterlist_are_the_general_ones_and_those_of_each_plugin() {
        let fixture = Fixture::new();
        let file = fixture.masterlist(
            "globals:\n  - {type: say, content: 'x'}\nplugins:\n  - name: 'A.esp'\n    msg:\n      - {type: warn, content: 'y'}\n      - {type: say, content: 'z'}\n",
        );
        assert_eq!(count_messages(&file), Ok(3));
        let bad = fixture.masterlist("- not\n- a masterlist\n");
        let why = count_messages(&bad).unwrap_err().to_string();
        assert!(why.starts_with("invalid masterlist: "), "{why}");
        assert!(count_messages(Path::new("/made/up")).is_err());
    }
}
