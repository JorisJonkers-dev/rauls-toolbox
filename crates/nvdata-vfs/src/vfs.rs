// SPDX-License-Identifier: GPL-3.0-only

//! The resolved view: who provides each path.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::path::{PathRefused, VPath, parts};

/// What an archive reader must offer: a name and the names of its files.
///
/// File names are text. An archive reader decodes them before it lists them.
pub trait ArchiveListing {
    /// The archive's own name, for reports.
    fn name(&self) -> &str;
    /// The paths of the files inside the archive, as the archive spells them.
    fn files(&self) -> Vec<String>;
}

/// When an archive is loaded: the tiers are in the order they load, the first one first.
///
/// Which tier wins follows from that; see [`ArchiveStrength`]. The order of the tiers is a
/// `[hypothesis]`; see the README.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ArchiveTier {
    /// An archive named by the INI archive list.
    IniList,
    /// The patch archive.
    Patch,
    /// An archive that belongs to a plugin.
    Plugin,
}

/// How strong an archive is among archives that hold the same file: of two, the greater one
/// supplies the file.
///
/// **The rule between archives is decided here and nowhere else**: the archive that is loaded
/// first wins, inside a tier and between tiers. [`Vfs`], [`crate::lod_resolve`] and every other
/// crate that ranks archives compare these values and keep no rule of their own.
///
/// `[documented: geckwiki.com "BSA Files"]`, claim C24 of `specs/bsa/archive-layout.md`. Two other
/// public pages say something else (claims C25 and C26) and nobody has observed it yet, so it is
/// a working rule and is shown to the player as not verified.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ArchiveStrength(Reverse<(ArchiveTier, usize)>);

impl ArchiveStrength {
    /// The strength of the archive that is loaded at `position` (smaller is earlier) of `tier`.
    #[must_use]
    pub const fn new(tier: ArchiveTier, position: usize) -> Self {
        Self(Reverse((tier, position)))
    }
}

/// What kind of source provides a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceKind {
    /// An archive.
    Archive(ArchiveTier),
    /// A folder of loose files: the game's own data folder or a mod.
    Loose,
    /// The overwrite folder.
    Overwrite,
}

/// A rank that overrides the usual order for one file of one source: the third ordering input,
/// next to mod priority and archive order.
///
/// The caller computes it (for a pick, from the pick's place in its list); this crate only
/// orders by it, so it knows nothing of what a rank means. **A smaller number is stronger**:
/// rank 0 is the strongest. The rules, in order of strength:
///
/// 1. A copy of the overwrite folder always wins; a rank on it is ignored.
/// 2. A copy with a rank beats every copy without one, whatever kind of source holds it.
/// 3. Of two ranked copies, the smaller number wins.
/// 4. Copies of the same rank (or both without one) keep the usual order: any loose file beats
///    any archive, a later loose folder beats an earlier one, and archives are ordered by
///    [`ArchiveStrength`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OverrideRank(pub u64);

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
    pub(crate) files: BTreeMap<VPath, Vec<Provider>>,
    pub(crate) problems: Vec<Problem>,
    pub(crate) overwrite: Option<PathBuf>,
}

impl Vfs {
    /// Every source's copy of the path, weakest first. The last one wins. Without override ranks
    /// this is the usual order (archives by [`ArchiveStrength`], then loose folders in the order
    /// added, then the overwrite folder); with them, see [`OverrideRank`]. Empty when
    /// no source has the path, or when the path is refused.
    #[must_use]
    pub fn providers(&self, path: &str) -> &[Provider] {
        VPath::new(path)
            .ok()
            .and_then(|folded| self.files.get(&folded))
            .map_or(&[], Vec::as_slice)
    }

    /// The copy of the path that is used.
    #[must_use]
    pub fn winner(&self, path: &str) -> Option<&Provider> {
        self.providers(path).last()
    }

    /// Every path with every source's copy of it, weakest first, sorted by path.
    pub fn paths(&self) -> impl Iterator<Item = (&VPath, &[Provider])> {
        self.files
            .iter()
            .map(|(path, providers)| (path, providers.as_slice()))
    }

    /// Every path with its winner, sorted by path.
    pub fn winners(&self) -> impl Iterator<Item = (&VPath, &Provider)> {
        self.files
            .iter()
            .filter_map(|(path, providers)| providers.last().map(|winner| (path, winner)))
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

#[cfg(test)]
mod tests {
    use super::{ArchiveStrength, ArchiveTier};

    #[test]
    fn the_archive_loaded_first_is_the_strongest_inside_a_tier_and_between_tiers() {
        let mut weakest_first = [
            ArchiveStrength::new(ArchiveTier::Plugin, 0),
            ArchiveStrength::new(ArchiveTier::IniList, 1),
            ArchiveStrength::new(ArchiveTier::Patch, 0),
            ArchiveStrength::new(ArchiveTier::Plugin, 1),
            ArchiveStrength::new(ArchiveTier::IniList, 0),
        ];
        weakest_first.sort_unstable();
        assert_eq!(
            weakest_first,
            [
                ArchiveStrength::new(ArchiveTier::Plugin, 1),
                ArchiveStrength::new(ArchiveTier::Plugin, 0),
                ArchiveStrength::new(ArchiveTier::Patch, 0),
                ArchiveStrength::new(ArchiveTier::IniList, 1),
                ArchiveStrength::new(ArchiveTier::IniList, 0),
            ]
        );
    }
}
