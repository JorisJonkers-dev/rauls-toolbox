// SPDX-License-Identifier: GPL-3.0-only
//! The lists that a name can mean: the ones Raul carries, and the ones that were saved on this machine, such as a
//! collection that was read. A saved list is a file `<id>.toml` in one folder. A name is only ever compared with the
//! names that are there and never becomes a path, so it reaches no other file.

use std::fmt;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use crate::{BUNDLED_IDS, ModList, bundled};

/// The most bytes that a file with a list may have. The largest known collection is far below it.
const MAX_BYTES: u64 = 16 * 1024 * 1024;

/// Where a list comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Raul carries it.
    Bundled,
    /// It was saved on this machine.
    Saved,
}

/// One list of the library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shelf {
    /// The name of the list, its id.
    pub id: String,
    /// Where it comes from.
    pub origin: Origin,
    /// The list, or why its file cannot be read.
    pub list: Result<ModList, String>,
}

/// Why there is no list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryError {
    /// No list has this name.
    Unknown {
        /// The name.
        name: String,
        /// The names that there are.
        known: Vec<String>,
    },
    /// The file cannot be read, or it holds no list.
    Unreadable(String),
    /// The list cannot be saved.
    NotSaved(String),
}

impl fmt::Display for LibraryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown { name, known } => write!(
                f,
                "no Mod list is called `{name}` (known: {})",
                known.join(", ")
            ),
            Self::Unreadable(why) | Self::NotSaved(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for LibraryError {}

/// The lists of this machine.
#[derive(Debug, Clone, Default)]
pub struct Library {
    folder: Option<PathBuf>,
}

impl Library {
    /// The lists that Raul carries, and those saved in `folder`. The folder need not exist.
    #[must_use]
    pub fn new(folder: Option<PathBuf>) -> Self {
        Self { folder }
    }

    /// The names of the saved lists, sorted. A name that Raul carries itself means that list, so a file cannot take
    /// its place.
    fn saved(&self) -> Vec<(String, PathBuf)> {
        let Some(folder) = &self.folder else {
            return Vec::new();
        };
        let mut found: Vec<(String, PathBuf)> = std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|end| end == "toml") && path.is_file())
            .filter_map(|path| Some((path.file_stem()?.to_str()?.to_owned(), path)))
            .filter(|(id, _)| !BUNDLED_IDS.contains(&id.as_str()))
            .collect();
        found.sort();
        found
    }

    /// Every list, those that Raul carries first.
    #[must_use]
    pub fn lists(&self) -> Vec<Shelf> {
        let carried = BUNDLED_IDS.iter().filter_map(|id| {
            Some(Shelf {
                id: (*id).to_owned(),
                origin: Origin::Bundled,
                list: bundled(id)?.map_err(|error| error.to_string()),
            })
        });
        let saved = self.saved().into_iter().map(|(id, path)| Shelf {
            id,
            origin: Origin::Saved,
            list: read_list(&path).map_err(|error| error.to_string()),
        });
        carried.chain(saved).collect()
    }

    /// The list called `name`.
    ///
    /// # Errors
    /// [`LibraryError::Unknown`] when there is none, [`LibraryError::Unreadable`] when its file cannot be read.
    pub fn get(&self, name: &str) -> Result<ModList, LibraryError> {
        if let Some(list) = bundled(name) {
            return list.map_err(|error| LibraryError::Unreadable(error.to_string()));
        }
        let saved = self.saved();
        match saved.iter().find(|(id, _)| id == name) {
            Some((_, path)) => read_list(path),
            None => Err(LibraryError::Unknown {
                name: name.to_owned(),
                known: BUNDLED_IDS
                    .iter()
                    .map(|id| (*id).to_owned())
                    .chain(saved.into_iter().map(|(id, _)| id))
                    .collect(),
            }),
        }
    }

    /// The file that `list` is saved in: one with its id.
    ///
    /// # Errors
    /// [`LibraryError::NotSaved`] when this machine has no folder for lists, Raul carries a list with this id, or the
    /// list breaks a rule of the format.
    pub fn place(&self, list: &ModList) -> Result<PathBuf, LibraryError> {
        let not_saved =
            |why: String| LibraryError::NotSaved(format!("the list is not saved: {why}"));
        let folder = self
            .folder
            .as_ref()
            .ok_or_else(|| not_saved("this machine has no folder for the settings".to_owned()))?;
        if BUNDLED_IDS.contains(&list.id.as_str()) {
            return Err(not_saved(format!(
                "Raul carries a list called `{}` already",
                list.id
            )));
        }
        if let Some(problem) = list.problems().first() {
            return Err(not_saved(problem.clone()));
        }
        Ok(folder.join(format!("{}.toml", list.id)))
    }

    /// Saves `list` under its id, in the place of an earlier one with that id, and returns the file.
    ///
    /// # Errors
    /// [`LibraryError::NotSaved`] as [`Library::place`], or when the file cannot be written.
    pub fn save(&self, list: &ModList) -> Result<PathBuf, LibraryError> {
        let path = self.place(list)?;
        let not_saved =
            |why: String| LibraryError::NotSaved(format!("the list is not saved: {why}"));
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)
                .map_err(|error| not_saved(format!("{}: {error}", folder.display())))?;
        }
        write_text(&path, &list.to_text()).map_err(|error| not_saved(error.to_string()))?;
        Ok(path)
    }
}

/// The list in the file `path`.
///
/// # Errors
/// [`LibraryError::Unreadable`] when the file cannot be read or holds no list; it names the file.
pub fn read_list(path: &Path) -> Result<ModList, LibraryError> {
    let unreadable = |why: String| LibraryError::Unreadable(format!("{}: {why}", path.display()));
    let mut text = String::new();
    std::fs::File::open(path)
        .and_then(|file| file.take(MAX_BYTES + 1).read_to_string(&mut text))
        .map_err(|error| unreadable(error.to_string()))?;
    if text.len() as u64 > MAX_BYTES {
        return Err(unreadable(format!(
            "it is larger than {MAX_BYTES} bytes, so it is no Mod list"
        )));
    }
    ModList::parse(&text).map_err(|error| unreadable(error.to_string()))
}

/// `list` with every Mod switched on, as another list beside it.
#[must_use]
pub fn all_enabled(mut list: ModList) -> ModList {
    list.id.push_str("-all");
    list.name.push_str(" (all enabled)");
    for entry in &mut list.mods {
        entry.enabled = true;
        entry.why_off = None;
    }
    list
}

/// Writes `text`, a list, to `path`, whole or not at all.
///
/// # Errors
/// [`LibraryError::NotSaved`] when the file cannot be written; it names the file.
pub fn write_text(path: &Path, text: &str) -> Result<(), LibraryError> {
    nvbase_files::Atomic::new()
        .write(&nvbase_files::OsFs, path, text.as_bytes())
        .map(|_| ())
        .map_err(|error| LibraryError::NotSaved(format!("{}: {error}", path.display())))
}
