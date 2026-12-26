// SPDX-License-Identifier: GPL-3.0-only

//! What orders the copies of one file: the kind of source, the strength of an archive and the rank a
//! caller gives.

use std::cmp::Reverse;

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
/// first wins, inside a tier and between tiers. `nvdata-vfs` and every other crate that ranks
/// archives compare these values and keep no rule of their own. One thing can turn this order
/// round, a file beside the archive, and `nvdata_vfs::override_file` has that rule for all.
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
