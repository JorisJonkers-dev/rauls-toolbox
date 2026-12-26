// SPDX-License-Identifier: GPL-3.0-only
//! The lists that a name can mean: the ones Raul carries, and the ones that were saved on this machine, such as a
//! collection that was read. A saved list is a file `<id>.toml` in one folder. A name is only ever compared with the
//! names that are there and never becomes a path, so it reaches no other file.

use std::fmt;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use nvbase_digest::Sha256;
use serde::{Deserialize, Serialize};

use crate::layer::Layer;
use crate::parse::is_slug;
use crate::stack::{Stack, below, resolve};
use crate::{BUNDLED_IDS, ModList, bundled_layer};

/// The most bytes that a file with a list may have. The largest known collection is far below it.
const MAX_BYTES: u64 = 16 * 1024 * 1024;

/// The folder beside the saved lists that keeps those that were deleted.
const DELETED: &str = "deleted";

/// What the name of a file with a list ends in.
const ENDING: &str = "toml";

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
    /// The whole list, or why it cannot be read.
    pub list: Result<Stack, String>,
}

/// The move of a file that deletes a list or puts one back. A plan keeps it: when it is another one later, a file that it
/// names is not the same any longer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Move {
    /// The file with the list.
    pub from: PathBuf,
    /// Where it goes.
    pub to: PathBuf,
    /// The SHA-256 of the file.
    pub sha256: String,
    /// The SHA-256 of the file that is there, which this one replaces.
    pub replaces: Option<String>,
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
    /// The list cannot be deleted, or cannot be put back.
    NotMoved(String),
}

impl fmt::Display for LibraryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown { name, known } if known.is_empty() => {
                write!(f, "no Mod list is called `{name}`")
            }
            Self::Unknown { name, known } => write!(
                f,
                "no Mod list is called `{name}` (known: {})",
                known.join(", ")
            ),
            Self::Unreadable(why) | Self::NotSaved(why) | Self::NotMoved(why) => f.write_str(why),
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
        self.folder.as_deref().map_or_else(Vec::new, files_in)
    }

    /// The deleted lists that are kept, as [`Library::saved`] has the others.
    fn kept(&self) -> Vec<(String, PathBuf)> {
        let kept = self.folder.as_ref().map(|folder| folder.join(DELETED));
        kept.as_deref().map_or_else(Vec::new, files_in)
    }

    /// The names of the lists that were deleted and can come back, sorted.
    #[must_use]
    pub fn deleted(&self) -> Vec<String> {
        self.kept().into_iter().map(|(id, _)| id).collect()
    }

    /// What [`Library::delete`] does with the saved list called `name`.
    ///
    /// # Errors
    /// [`LibraryError::Unknown`] when no list has the name, [`LibraryError::NotMoved`] when Raul carries the list or a
    /// file cannot be read.
    pub fn may_delete(&self, name: &str) -> Result<Move, LibraryError> {
        if BUNDLED_IDS.contains(&name) {
            return Err(LibraryError::NotMoved(format!(
                "Raul carries the list `{name}` itself, so it is not deleted"
            )));
        }
        let from = file_of(self.saved(), name)?;
        let to = from
            .with_file_name(DELETED)
            .join(format!("{name}.{ENDING}"));
        move_of(from, to)
    }

    /// Deletes the saved list called `name`. Its file is kept aside, in the place of an earlier one of that name, and
    /// [`Library::put_back`] brings it back. Returns where it is kept.
    ///
    /// # Errors
    /// Those of [`Library::may_delete`], and [`LibraryError::NotMoved`] when the file cannot be moved.
    pub fn delete(&self, name: &str) -> Result<PathBuf, LibraryError> {
        moved(self.may_delete(name)?)
    }

    /// What [`Library::put_back`] does with the deleted list called `name`.
    ///
    /// # Errors
    /// [`LibraryError::Unknown`] when no list of that name was deleted, [`LibraryError::NotMoved`] when a list has the
    /// name again or a file cannot be read.
    pub fn may_put_back(&self, name: &str) -> Result<Move, LibraryError> {
        let from = file_of(self.kept(), name)?;
        let folder = self.folder.clone().unwrap_or_default();
        // The file system says whether the place is free: for some, `Tiny` and `tiny` are one name.
        let there = move_of(from, folder.join(format!("{name}.{ENDING}")))?;
        if there.replaces.is_some() {
            return Err(LibraryError::NotMoved(format!(
                "there is a list called `{name}` again, so the deleted one is not put back; it stays in {}",
                there.from.display()
            )));
        }
        Ok(there)
    }

    /// Puts the list called `name` back that was deleted last, and returns its file.
    ///
    /// # Errors
    /// Those of [`Library::may_put_back`], and [`LibraryError::NotMoved`] when the file cannot be moved. Then both
    /// stay where they are.
    pub fn put_back(&self, name: &str) -> Result<PathBuf, LibraryError> {
        moved(self.may_put_back(name)?)
    }

    /// Every list, those that Raul carries first.
    #[must_use]
    pub fn lists(&self) -> Vec<Shelf> {
        let read = |id: String, origin| Shelf {
            list: self.stack(&id).map_err(|error| error.to_string()),
            id,
            origin,
        };
        let carried = BUNDLED_IDS
            .iter()
            .map(|id| read((*id).to_owned(), Origin::Bundled));
        let saved = self.saved().into_iter();
        carried
            .chain(saved.map(|(id, _)| read(id, Origin::Saved)))
            .collect()
    }

    /// What the file of the list called `name` says, without the lists that it builds on.
    ///
    /// # Errors
    /// [`LibraryError::Unknown`] when there is none, [`LibraryError::Unreadable`] when its file cannot be read.
    pub fn layer(&self, name: &str) -> Result<Layer, LibraryError> {
        if let Some(list) = bundled_layer(name) {
            return list.map_err(|error| LibraryError::Unreadable(error.to_string()));
        }
        let saved = self.saved();
        match saved.iter().find(|(id, _)| id == name) {
            Some((_, path)) => read_layer(path),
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

    /// The whole list that `top` makes with the lists of this machine that it builds on.
    ///
    /// # Errors
    /// [`LibraryError::Unreadable`] when a list that it builds on is not there or cannot be read, or they do not go
    /// together.
    pub fn whole(&self, top: &Layer) -> Result<Stack, LibraryError> {
        let lists = below(top, |id| match self.layer(id) {
            Err(LibraryError::Unknown { .. }) => Ok(None),
            found => found.map(Some),
        })?;
        resolve(top, &lists).map_err(|error| LibraryError::Unreadable(error.to_string()))
    }

    /// The whole list called `name`, with what each list below it brought.
    ///
    /// # Errors
    /// Those of [`Library::layer`] and [`Library::whole`].
    pub fn stack(&self, name: &str) -> Result<Stack, LibraryError> {
        self.whole(&self.layer(name)?)
    }

    /// The whole list in the file `path`, which can build on the lists of this machine.
    ///
    /// # Errors
    /// Those of [`read_layer`] and [`Library::whole`]; it names the file.
    pub fn stack_in(&self, path: &Path) -> Result<Stack, LibraryError> {
        self.whole(&read_layer(path)?)
            .map_err(|error| LibraryError::Unreadable(format!("{}: {error}", path.display())))
    }

    /// The whole list called `name`.
    ///
    /// # Errors
    /// Those of [`Library::stack`].
    pub fn get(&self, name: &str) -> Result<ModList, LibraryError> {
        self.stack(name).map(|stack| stack.list)
    }

    /// The names of the saved lists that build on the list called `name`, sorted.
    #[must_use]
    pub fn built_on(&self, name: &str) -> Vec<String> {
        let builds = |path: &Path| {
            read_layer(path).is_ok_and(|layer| layer.based_on.iter().any(|id| id == name))
        };
        let saved = self.saved().into_iter();
        saved
            .filter(|(_, path)| builds(path))
            .map(|(id, _)| id)
            .collect()
    }

    /// The file that `list` is saved in: one with its id.
    ///
    /// # Errors
    /// [`LibraryError::NotSaved`] when this machine has no folder for lists, Raul carries a list with this id, or the
    /// list breaks a rule of the format.
    pub fn place(&self, list: &ModList) -> Result<PathBuf, LibraryError> {
        let path = self.file_for(&list.id)?;
        match list.problems().first() {
            None => Ok(path),
            Some(why) => Err(LibraryError::NotSaved(format!(
                "the list is not saved: {why}"
            ))),
        }
    }

    /// The file that a list with this `id` is saved in.
    ///
    /// # Errors
    /// [`LibraryError::NotSaved`] when this machine has no folder for lists, Raul carries a list with this id, or it is not
    /// the id of a list.
    pub fn file_for(&self, id: &str) -> Result<PathBuf, LibraryError> {
        let not_saved =
            |why: String| LibraryError::NotSaved(format!("the list is not saved: {why}"));
        let folder = self
            .folder
            .as_ref()
            .ok_or_else(|| not_saved("this machine has no folder for the settings".to_owned()))?;
        if BUNDLED_IDS.contains(&id) {
            return Err(not_saved(format!(
                "Raul carries a list called `{id}` already"
            )));
        }
        // It becomes the name of a file.
        if !is_slug(id) {
            return Err(not_saved(format!(
                "the list id `{id}` may only have a-z, 0-9 and -"
            )));
        }
        Ok(folder.join(format!("{id}.{ENDING}")))
    }

    /// Saves `list` under its id, in the place of an earlier one with that id, and returns the file.
    ///
    /// # Errors
    /// [`LibraryError::NotSaved`] as [`Library::place`], or when the file cannot be written.
    pub fn save(&self, list: &ModList) -> Result<PathBuf, LibraryError> {
        self.place(list)?;
        self.save_text(&list.id, &list.to_text())
    }

    /// Saves `text`, a list that was read already, under `id`, in the place of an earlier one with that id, and returns the
    /// file.
    ///
    /// # Errors
    /// [`LibraryError::NotSaved`] as [`Library::file_for`], or when the file cannot be written.
    pub fn save_text(&self, id: &str, text: &str) -> Result<PathBuf, LibraryError> {
        let path = self.file_for(id)?;
        let not_saved =
            |why: String| LibraryError::NotSaved(format!("the list is not saved: {why}"));
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)
                .map_err(|error| not_saved(format!("{}: {error}", folder.display())))?;
        }
        write_text(&path, text).map_err(|error| not_saved(error.to_string()))?;
        Ok(path)
    }
}

/// The files with a list in `folder`, by the name of the list, sorted. A name that Raul carries itself does not count.
fn files_in(folder: &Path) -> Vec<(String, PathBuf)> {
    let mut found: Vec<(String, PathBuf)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|end| end == ENDING) && path.is_file())
        .filter_map(|path| Some((path.file_stem()?.to_str()?.to_owned(), path)))
        .filter(|(id, _)| !BUNDLED_IDS.contains(&id.as_str()))
        .collect();
    found.sort();
    found
}

/// The file of the list called `name` among `files`.
fn file_of(files: Vec<(String, PathBuf)>, name: &str) -> Result<PathBuf, LibraryError> {
    match files.iter().find(|(id, _)| id == name) {
        Some((_, path)) => Ok(path.clone()),
        None => Err(LibraryError::Unknown {
            name: name.to_owned(),
            known: files.into_iter().map(|(id, _)| id).collect(),
        }),
    }
}

/// The move of `from` to `to`, with what both files are now.
fn move_of(from: PathBuf, to: PathBuf) -> Result<Move, LibraryError> {
    let digest = |file: &Path| {
        std::fs::File::open(file)
            .and_then(Sha256::of_reader)
            .map(|(_, digest)| digest.to_hex())
    };
    let unread = |file: &Path, error: &std::io::Error| {
        LibraryError::NotMoved(format!(
            "{} cannot be read, so nothing changed: {error}",
            file.display()
        ))
    };
    let sha256 = digest(&from).map_err(|error| unread(&from, &error))?;
    let replaces = match digest(&to) {
        Ok(there) => Some(there),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(unread(&to, &error)),
    };
    Ok(Move {
        from,
        to,
        sha256,
        replaces,
    })
}

/// Moves a file, in the place of what is there, and returns where it is now.
fn moved(what: Move) -> Result<PathBuf, LibraryError> {
    let Move { from, to, .. } = what;
    to.parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::rename(&from, &to))
        .map_err(|error| {
            LibraryError::NotMoved(format!(
                "{} cannot be moved, so nothing changed: {error}",
                from.display()
            ))
        })?;
    Ok(to)
}

/// The whole list in the file `path`, which builds on no other list than those that Raul carries.
///
/// # Errors
/// Those of [`Library::stack_in`].
pub fn read_list(path: &Path) -> Result<ModList, LibraryError> {
    Library::default().stack_in(path).map(|stack| stack.list)
}

/// What the file `path` says, without the lists that it builds on.
///
/// # Errors
/// [`LibraryError::Unreadable`] when the file cannot be read or holds no list; it names the file.
pub fn read_layer(path: &Path) -> Result<Layer, LibraryError> {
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
    Layer::parse(&text).map_err(|error| unreadable(error.to_string()))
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
