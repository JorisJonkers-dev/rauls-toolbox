// SPDX-License-Identifier: GPL-3.0-only

//! The resolved view: who provides each path.

use std::path::{Path, PathBuf};

use nvdata_precedence::{OverrideRank, PathRefused, SourceKind, VPath, parts};

/// What an archive reader must offer: a name and the names of its files.
///
/// File names are text. An archive reader decodes them before it lists them.
pub trait ArchiveListing {
    /// The archive's own name, for reports.
    fn name(&self) -> &str;
    /// The file name of the archive in the data folder, which gives its override file its name
    /// ([`override_file`](crate::override_file)). Without an answer of its own it is the last part of
    /// [`ArchiveListing::name`], so that a name may be a whole path.
    fn file_name(&self) -> &str {
        let name = self.name();
        name.rsplit(['/', '\\']).next().unwrap_or(name)
    }
    /// The paths of the files inside the archive, as the archive spells them.
    fn files(&self) -> Vec<String>;
}

/// One source's copy of a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provider {
    /// The name of the source: the mod, the archive, or `overwrite`.
    pub source: String,
    /// What kind of source it is.
    pub kind: SourceKind,
    /// The path as the source spells it.
    pub spelling: String,
    /// Where the file is on disk. `None` for a file inside an archive or a listing.
    pub disk_path: Option<PathBuf>,
    /// The override rank the caller gave this copy, if any. Always `None` for the overwrite
    /// folder and when no ranks were given.
    pub rank: Option<OverrideRank>,
}

/// Something a source held that was not mounted, or was mounted with a warning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// Two files of one source differ only in case. The spelling that sorts first is used.
    CaseCollision {
        /// The source.
        source: String,
        /// The spelling that is used.
        kept: String,
        /// The spelling that is ignored.
        ignored: String,
    },
    /// A path was refused.
    Refused {
        /// The source.
        source: String,
        /// The path as the source spells it.
        path: String,
        /// Why.
        reason: PathRefused,
    },
    /// A symbolic link points outside its mod folder. It is not mounted.
    SymlinkEscape {
        /// The source.
        source: String,
        /// The link, relative to the mod folder.
        path: String,
    },
    /// A symbolic link to a folder. It is not followed.
    SymlinkFolderSkipped {
        /// The source.
        source: String,
        /// The link, relative to the mod folder.
        path: String,
    },
    /// A native code plugin (`.dll`). It is never loaded and not mounted.
    NativePluginIgnored {
        /// The source.
        source: String,
        /// The file, relative to the mod folder.
        path: String,
    },
    /// A file name is not valid Unicode. It is not mounted.
    NotUnicode {
        /// The source.
        source: String,
        /// The name, with replacement characters.
        path: String,
    },
    /// A folder could not be read.
    Unreadable {
        /// The source.
        source: String,
        /// The folder, relative to the mod folder; empty for the mod folder itself.
        path: String,
        /// The error text.
        detail: String,
    },
}

/// Why there is nowhere to write a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteRefused {
    /// No overwrite folder was given.
    NoOverwriteFolder,
    /// The path was refused.
    Path(PathRefused),
}

/// The resolved view of every source.
#[derive(Debug, Clone, Default)]
pub struct Vfs {
    /// Every path with its copies, sorted by path.
    pub(crate) files: Vec<(VPath, Vec<Provider>)>,
    /// The paths of which [`Vfs::wins_by_override_file`] is true, sorted.
    pub(crate) lifted: Vec<VPath>,
    pub(crate) problems: Vec<Problem>,
    pub(crate) overwrite: Option<PathBuf>,
}

impl Vfs {
    /// Every source's copy of the path, weakest first. The last one wins. Without override ranks
    /// this is the usual order (archives by [`ArchiveStrength`](nvdata_precedence::ArchiveStrength),
    /// those with an [override file](crate::override_file) above the others, then loose folders in
    /// the order added, then the overwrite folder); with them, see [`OverrideRank`]. Empty when no
    /// source has the path, or when the path is refused.
    #[must_use]
    pub fn providers(&self, path: &str) -> &[Provider] {
        VPath::new(path)
            .ok()
            .and_then(|folded| {
                self.files
                    .binary_search_by(|(held, _)| held.cmp(&folded))
                    .ok()
            })
            .map_or(&[], |at| self.files[at].1.as_slice())
    }

    /// The copy of the path that is used.
    #[must_use]
    pub fn winner(&self, path: &str) -> Option<&Provider> {
        self.providers(path).last()
    }

    /// Whether the copy that is used comes from an archive that wins here only through its
    /// [override file](crate::override_file): without those files another archive would supply it.
    #[must_use]
    pub fn wins_by_override_file(&self, path: &str) -> bool {
        !self.lifted.is_empty()
            && VPath::new(path).is_ok_and(|path| self.lifted.binary_search(&path).is_ok())
    }

    /// Every path with every source's copy of it, weakest first, sorted by path.
    pub fn paths(&self) -> impl Iterator<Item = (&VPath, &[Provider])> {
        self.files
            .iter()
            .map(|(path, providers)| (path, providers.as_slice()))
    }

    /// [`Vfs::paths`] for a caller that is done with the view: every path is handed over with its copies, and what the
    /// caller drops is free before the next one comes.
    pub fn into_paths(self) -> impl Iterator<Item = (VPath, Vec<Provider>)> {
        self.files.into_iter()
    }

    /// Every path with its winner, sorted by path.
    pub fn winners(&self) -> impl Iterator<Item = (&VPath, &Provider)> {
        self.files
            .iter()
            .filter_map(|(path, providers)| providers.last().map(|winner| (path, winner)))
    }

    /// Every path in a folder and deeper in it, with its copies, sorted by path. The folder is in lower case, with `/` and with one
    /// at its end.
    pub fn below(&self, folder: &str) -> impl Iterator<Item = (&VPath, &[Provider])> {
        let first = self
            .files
            .partition_point(|(path, _)| path.as_str() < folder);
        self.files[first..]
            .iter()
            .take_while(move |(path, _)| path.as_str().starts_with(folder))
            .map(|(path, providers)| (path, providers.as_slice()))
    }

    /// Every path that more than one source provides, with its providers, sorted by path.
    pub fn conflicts(&self) -> impl Iterator<Item = (&VPath, &[Provider])> {
        self.files
            .iter()
            .filter(|(_, providers)| providers.len() > 1)
            .map(|(path, providers)| (path, providers.as_slice()))
    }

    /// How many paths have a provider.
    #[must_use]
    pub fn len(&self) -> usize {
        self.files.len()
    }

    /// Whether no path has a provider.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// What was not mounted, in the order the sources were added.
    #[must_use]
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    /// Where a file written at run time goes: below the overwrite folder, never into a mod or
    /// the game's own folder. The path keeps the spelling it is given.
    ///
    /// # Errors
    ///
    /// Returns [`WriteRefused`] when there is no overwrite folder or the path is refused.
    pub fn write_target(&self, path: &str) -> Result<PathBuf, WriteRefused> {
        let root: &Path = self
            .overwrite
            .as_deref()
            .ok_or(WriteRefused::NoOverwriteFolder)?;
        let mut target = root.to_path_buf();
        for part in parts(path).map_err(WriteRefused::Path)? {
            target.push(part);
        }
        Ok(target)
    }
}
