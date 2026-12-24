// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-assets
//! The loose-over-archive resolver: given a listing of what is on disk, which source supplies a path.
//!
//! The resolver is a pure function of its inputs (no file system access), so its rules are testable with plain
//! strings. Rules, from `fnv-archive-loading` (guide text, unverified): loose files override archive contents; an
//! archive loads with the plugin that shares its name; the archives of one plugin load alphanumerically; with an
//! empty `.override` file next to it an archive can replace files of earlier archives. [`marker_name`] gives the name
//! of that file and [`MARKER_READER`] the plugin that reads it: without the plugin the file changes nothing.
//!
//! Two points the source leaves open, both decided here and listed in `docs/design.md`:
//!
//! * "Shares its name": an archive belongs to a plugin when its file stem equals the plugin's stem or continues it
//!   with ` - ` (for example `Plugin - Textures.bsa`). The game's own archives, known by their names, load first.
//!   Any other archive that belongs to no listed plugin comes last: the resolver does not see the INI, so it cannot
//!   know that the game loads such an archive, and the archive must not win over one that does load.
//! * Conflicts between archives: [`ConflictRule::FirstWins`] (the default) orders them by [`ArchiveStrength`], the
//!   one place that decides it: the archive loaded first wins. [`ConflictRule::OverrideMarker`] adds the exception of
//!   the script extender plugin JIP LN: a later archive replaces an earlier one when it has the `.override` marker.

use std::collections::HashMap;

use nvdata_bsa::lod_path::normalise;
use nvdata_bsa::lod_reader::Archive;
use nvdata_precedence::{ArchiveStrength, ArchiveTier};

/// The file of JIP LN, the script extender plugin that reads the marker of an archive, below the data folder. The
/// marker needs that plugin: [documented: geckwiki.com "BSA Files"]. Its folder and base name are those of its settings
/// file: [documented: geckwiki.com, `SetOptionalPatch`].
pub const MARKER_READER: &str = "NVSE/Plugins/jip_nvse.dll";

/// The name of the marker of the archive `archive`: `Made up - Textures.override` for `Made up - Textures.bsa`. The
/// `.bsa` is left out, as in the examples of the page: [documented: geckwiki.com "BSA Files", as edited on
/// 2026-03-24].
#[must_use]
pub fn marker_name(archive: &str) -> String {
    format!("{}.override", stem(archive))
}

/// An archive as the resolver sees it: a name, the paths inside, and whether its marker exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveListing {
    /// File name, for example `Fallout - Textures.bsa`.
    pub name: String,
    /// Paths inside the archive, in any case and either separator.
    pub paths: Vec<String>,
    /// Whether the file [`marker_name`] sits next to the archive.
    pub has_override_marker: bool,
}

impl ArchiveListing {
    /// The listing of an opened archive.
    #[must_use]
    pub fn from_archive(name: &str, archive: &Archive, has_override_marker: bool) -> Self {
        Self {
            name: name.to_owned(),
            paths: archive
                .entries()
                .iter()
                .map(|e| e.path().to_owned())
                .collect(),
            has_override_marker,
        }
    }
}

/// What is on disk: loose files (paths relative to the data folder) and archives.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listing {
    /// Loose file paths relative to the data folder.
    pub loose: Vec<String>,
    /// Archives, in any order.
    pub archives: Vec<ArchiveListing>,
}

/// How archives that hold the same path are ordered.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ConflictRule {
    /// The archive loaded first wins, as [`ArchiveStrength`] says; markers change nothing.
    #[default]
    FirstWins,
    /// The same, but an archive with the `.override` marker replaces the archives loaded before it. Only the
    /// script extender plugin JIP LN reads the marker, so this is right only for a game that runs it.
    OverrideMarker,
}

/// Where a path resolves to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Location {
    /// A loose file, as listed (original spelling).
    Loose(String),
    /// A file inside the archive at this index of [`Listing::archives`].
    Archive {
        /// Index into the listing's archives.
        archive: usize,
        /// The path inside the archive, as listed.
        path: String,
    },
}

/// Resolves paths against a [`Listing`].
#[derive(Debug, Clone, Default)]
pub struct Resolver {
    winners: HashMap<String, Location>,
    load_order: Vec<usize>,
    weakest_first: Vec<usize>,
}

fn stem(file_name: &str) -> &str {
    file_name
        .rsplit_once('.')
        .map_or(file_name, |(stem, _)| stem)
}

fn belongs_to(archive: &str, plugin: &str) -> bool {
    let archive = stem(archive).to_ascii_lowercase();
    let plugin = stem(plugin).to_ascii_lowercase();
    archive == plugin || archive.starts_with(&format!("{plugin} - "))
}

/// Whether the game loads `archive` through its INI and not through a plugin, by its name: [hypothesis], because the
/// name is all the resolver has.
fn is_game_archive(archive: &str) -> bool {
    let name = archive.to_ascii_lowercase();
    name.starts_with("fallout - ") || name.starts_with("fallout3 - ") || name == "update.bsa"
}

/// Indexes of `archives` in the order they load (earliest first): the game's own archives in name order, then the
/// archives of each plugin of `plugins` (the plugin file names in load order), each plugin's alphanumerically, then
/// every other archive in name order. The order a [`Resolver`] loads archives in, as a function of its own.
#[must_use]
pub fn load_order(archives: &[ArchiveListing], plugins: &[String]) -> Vec<usize> {
    // source: fnv-archive-loading
    let mut order: Vec<usize> = Vec::new();
    let mut placed = vec![false; archives.len()];
    let by_name = |a: &usize, b: &usize| {
        let key = |i: &usize| archives[*i].name.to_ascii_lowercase();
        key(a).cmp(&key(b))
    };
    let mut unowned: Vec<usize> = (0..archives.len())
        .filter(|i| !plugins.iter().any(|p| belongs_to(&archives[*i].name, p)))
        .collect();
    unowned.sort_by(by_name);
    let (games, strangers): (Vec<usize>, Vec<usize>) = unowned
        .into_iter()
        .partition(|i| is_game_archive(&archives[*i].name));
    for i in games {
        placed[i] = true;
        order.push(i);
    }
    for plugin in plugins {
        let mut owned: Vec<usize> = (0..archives.len())
            .filter(|i| !placed[*i] && belongs_to(&archives[*i].name, plugin))
            .collect();
        owned.sort_by(by_name);
        for i in owned {
            placed[i] = true;
            order.push(i);
        }
    }
    order.extend(strangers);
    order
}

/// How strong the archive loaded at `position` is. The resolver knows no tiers: the game's own archives are
/// the first in its load order.
fn strength(position: usize) -> ArchiveStrength {
    ArchiveStrength::new(ArchiveTier::Plugin, position)
}

/// Indexes of `archives`, `loaded` in load order, from the weakest to the strongest under `rule`. A marked archive
/// is above every one without a marker, and of two marked ones the later is the stronger.
fn weakest_first(archives: &[ArchiveListing], loaded: &[usize], rule: ConflictRule) -> Vec<usize> {
    let mut order: Vec<(usize, usize)> = loaded.iter().copied().enumerate().collect();
    order.sort_by_key(|&(position, index)| {
        let marked = rule == ConflictRule::OverrideMarker && archives[index].has_override_marker;
        (marked.then_some(position), strength(position))
    });
    order.into_iter().map(|(_, index)| index).collect()
}

/// Indexes of `archives` in the order a [`crate::Vfs`] should be given them (all in one tier), so that the `Vfs`
/// supplies every path from the archive that a [`Resolver`] built with the same `rule` supplies it from. Under
/// [`ConflictRule::FirstWins`] this is the load order of [`load_order`]. Under [`ConflictRule::OverrideMarker`] it
/// puts the marker rule, which the `Vfs` does not have, in front of it.
#[must_use]
pub fn vfs_order(
    archives: &[ArchiveListing],
    plugins: &[String],
    rule: ConflictRule,
) -> Vec<usize> {
    let mut order = load_order(archives, plugins);
    let by_rule = weakest_first(archives, &order, rule);
    // The places of the `Vfs`, weakest first: each takes the archive that is as strong here.
    let mut places: Vec<usize> = (0..order.len()).collect();
    places.sort_by_key(|&position| strength(position));
    for (place, index) in places.into_iter().zip(by_rule) {
        order[place] = index;
    }
    order
}

impl Resolver {
    /// Build a resolver. `plugins` are the plugin file names in load order.
    #[must_use]
    pub fn new(listing: &Listing, plugins: &[String], rule: ConflictRule) -> Self {
        let order = load_order(&listing.archives, plugins);

        let weakest_first = weakest_first(&listing.archives, &order, rule);

        let mut winners: HashMap<String, Location> = HashMap::new();
        for &index in &weakest_first {
            for path in &listing.archives[index].paths {
                winners.insert(
                    normalise(path),
                    Location::Archive {
                        archive: index,
                        path: path.clone(),
                    },
                );
            }
        }
        // source: fnv-archive-loading
        let mut loose: Vec<&String> = listing.loose.iter().collect();
        loose.sort();
        for path in loose.into_iter().rev() {
            // reverse sorted insertion: the first spelling in sorted order is the one kept
            winners.insert(normalise(path), Location::Loose(path.clone()));
        }
        Self {
            winners,
            load_order: order,
            weakest_first,
        }
    }

    /// The source that supplies `path` (case-insensitive, either separator), if any.
    #[must_use]
    pub fn resolve(&self, path: &str) -> Option<&Location> {
        self.winners.get(&normalise(path))
    }

    /// Indexes of the listing's archives in the order they load (earliest first).
    #[must_use]
    pub fn archive_load_order(&self) -> &[usize] {
        &self.load_order
    }

    /// Indexes of the listing's archives from the weakest to the strongest: of the archives that hold a path, the
    /// last one here supplies it.
    #[must_use]
    pub fn archives_weakest_first(&self) -> &[usize] {
        &self.weakest_first
    }
}

#[cfg(test)]
mod tests {
    use super::{ArchiveListing, ConflictRule, Listing, Location, Resolver, load_order, vfs_order};
    use nvdata_testkit::{covers, ids};

    fn archive(name: &str, paths: &[&str], marker: bool) -> ArchiveListing {
        ArchiveListing {
            name: name.to_owned(),
            paths: paths.iter().map(|p| (*p).to_owned()).collect(),
            has_override_marker: marker,
        }
    }

    fn plugins(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).to_owned()).collect()
    }

    fn archive_index(resolver: &Resolver, path: &str) -> usize {
        match resolver.resolve(path) {
            Some(Location::Archive { archive, .. }) => *archive,
            other => panic!("expected an archive, got {other:?}"),
        }
    }

    #[test]
    fn a_loose_file_beats_an_archive() {
        covers(&[ids::formats::plugins::ASSET_RESOLUTION]);
        let listing = Listing {
            loose: vec!["textures/a.dds".into()],
            archives: vec![archive("A.bsa", &["textures\\a.dds"], false)],
        };
        let resolver = Resolver::new(&listing, &plugins(&["A.esm"]), ConflictRule::FirstWins);
        assert_eq!(
            resolver.resolve("Textures\\A.DDS"),
            Some(&Location::Loose("textures/a.dds".into()))
        );
    }

    #[test]
    fn an_earlier_plugins_archive_beats_a_later_one() {
        covers(&[ids::formats::plugins::ASSET_RESOLUTION]);
        let listing = Listing {
            loose: vec![],
            archives: vec![
                archive("B.bsa", &["x\\f.nif", "x\\only_b.nif"], false),
                archive("A.bsa", &["x\\f.nif"], false),
            ],
        };
        let resolver = Resolver::new(
            &listing,
            &plugins(&["A.esm", "B.esp"]),
            ConflictRule::FirstWins,
        );
        assert_eq!(archive_index(&resolver, "x\\f.nif"), 1);
        assert_eq!(archive_index(&resolver, "x\\only_b.nif"), 0);
        assert_eq!(resolver.archive_load_order(), [1, 0]);
        assert_eq!(resolver.archives_weakest_first(), [0, 1]);
    }

    #[test]
    fn archives_of_one_plugin_load_alphanumerically() {
        covers(&[ids::formats::plugins::ASSET_RESOLUTION]);
        let listing = Listing {
            loose: vec![],
            archives: vec![
                archive("A - Textures.bsa", &["t\\f.dds"], false),
                archive("A - Meshes.bsa", &["t\\f.dds"], false),
                archive("a.bsa", &["t\\f.dds"], false),
            ],
        };
        let resolver = Resolver::new(&listing, &plugins(&["A.esm"]), ConflictRule::FirstWins);
        // "a - meshes" < "a - textures" < "a"? compare whole names: "a - meshes.bsa", "a - textures.bsa", "a.bsa"
        assert_eq!(resolver.archive_load_order(), [1, 0, 2]);
        assert_eq!(archive_index(&resolver, "t\\f.dds"), 1);
    }

    #[test]
    fn an_archive_of_the_game_wins_and_one_that_nothing_loads_wins_over_no_other() {
        let listing = Listing {
            loose: vec![],
            archives: vec![
                archive("A.bsa", &["p\\f", "p\\g"], false),
                archive("Fallout - Made up.bsa", &["p\\f"], false),
                // Its plugin is not in the list, and its name comes before every other name.
                archive("0 Idle.bsa", &["p\\f", "p\\g", "p\\h"], false),
            ],
        };
        let resolver = Resolver::new(&listing, &plugins(&["A.esm"]), ConflictRule::FirstWins);
        assert_eq!(resolver.archive_load_order(), [1, 0, 2]);
        assert_eq!(archive_index(&resolver, "p\\f"), 1);
        assert_eq!(archive_index(&resolver, "p\\g"), 0);
        assert_eq!(archive_index(&resolver, "p\\h"), 2);
    }

    #[test]
    fn without_the_marker_the_literal_rule_keeps_the_earlier_archive() {
        covers(&[ids::formats::plugins::ASSET_RESOLUTION]);
        let listing = Listing {
            loose: vec![],
            archives: vec![
                archive("A.bsa", &["p\\f"], false),
                archive("B.bsa", &["p\\f", "p\\g"], false),
            ],
        };
        let resolver = Resolver::new(
            &listing,
            &plugins(&["A.esm", "B.esm"]),
            ConflictRule::OverrideMarker,
        );
        assert_eq!(archive_index(&resolver, "p\\f"), 0);
        assert_eq!(archive_index(&resolver, "p\\g"), 1);
    }

    #[test]
    fn with_the_marker_the_literal_rule_lets_a_later_archive_replace() {
        covers(&[ids::formats::plugins::ASSET_RESOLUTION]);
        let listing = Listing {
            loose: vec![],
            archives: vec![
                archive("A.bsa", &["p\\f"], false),
                archive("B.bsa", &["p\\f"], true),
            ],
        };
        let resolver = Resolver::new(
            &listing,
            &plugins(&["A.esm", "B.esm"]),
            ConflictRule::OverrideMarker,
        );
        assert_eq!(archive_index(&resolver, "p\\f"), 1);
        // The usual rule does not read the marker.
        let usual = Resolver::new(
            &listing,
            &plugins(&["A.esm", "B.esm"]),
            ConflictRule::FirstWins,
        );
        assert_eq!(archive_index(&usual, "p\\f"), 0);
    }

    #[test]
    fn of_two_marked_archives_the_later_wins_and_both_beat_the_ones_without_a_marker() {
        let archives = vec![
            archive("A.bsa", &["f"], false),
            archive("B.bsa", &["f"], true),
            archive("C.bsa", &["f"], false),
            archive("D.bsa", &["f"], true),
        ];
        let listing = Listing {
            loose: vec![],
            archives,
        };
        let names = plugins(&["A.esm", "B.esm", "C.esm", "D.esm"]);
        let resolver = Resolver::new(&listing, &names, ConflictRule::OverrideMarker);
        assert_eq!(resolver.archives_weakest_first(), [2, 0, 1, 3]);
        assert_eq!(archive_index(&resolver, "f"), 3);
    }

    #[test]
    fn lookup_ignores_case_and_separators_and_misses_return_none() {
        covers(&[ids::formats::plugins::ASSET_RESOLUTION]);
        let listing = Listing {
            loose: vec![],
            archives: vec![archive("A.bsa", &["Meshes\\Rock.NIF"], false)],
        };
        let resolver = Resolver::new(&listing, &plugins(&["A.esm"]), ConflictRule::default());
        assert!(resolver.resolve("meshes/rock.nif").is_some());
        assert!(resolver.resolve("meshes/other.nif").is_none());
    }

    #[test]
    fn loose_spellings_that_collide_resolve_deterministically() {
        let listing = Listing {
            loose: vec!["B/x.dds".into(), "a/X.dds".into(), "A/x.dds".into()],
            archives: vec![],
        };
        let resolver = Resolver::new(&listing, &[], ConflictRule::default());
        assert_eq!(
            resolver.resolve("a/x.dds"),
            Some(&Location::Loose("A/x.dds".into()))
        );
    }

    #[test]
    fn the_load_order_is_a_function_of_the_names_and_the_plugins() {
        let archives = [
            archive("A.bsa", &[], false),
            archive("Fallout - Made up.bsa", &[], false),
            archive("B - Meshes.bsa", &[], false),
            archive("B.bsa", &[], false),
        ];
        assert_eq!(
            load_order(&archives, &plugins(&["A.esm", "B.esm"])),
            [1, 0, 2, 3]
        );
        assert_eq!(load_order(&[], &plugins(&["A.esm"])), Vec::<usize>::new());
    }

    #[test]
    fn the_vfs_order_puts_the_marker_rule_in_front_of_a_first_wins_consumer() {
        let archives = [
            archive("A.bsa", &[], false),
            archive("B.bsa", &[], true),
            archive("C.bsa", &[], false),
            archive("D.bsa", &[], true),
        ];
        let names = plugins(&["A.esm", "B.esm", "C.esm", "D.esm"]);
        assert_eq!(
            vfs_order(&archives, &names, ConflictRule::FirstWins),
            [0, 1, 2, 3]
        );
        // The marked archives last loaded first, then the unmarked ones in load order.
        assert_eq!(
            vfs_order(&archives, &names, ConflictRule::OverrideMarker),
            [3, 1, 0, 2]
        );
    }

    #[test]
    fn an_empty_listing_resolves_nothing() {
        let resolver = Resolver::new(&Listing::default(), &[], ConflictRule::default());
        assert!(resolver.resolve("a").is_none());
        assert_eq!(resolver.archive_load_order(), [] as [usize; 0]);
    }

    #[test]
    fn listings_come_from_opened_archives() {
        use nvdata_testkit::lod_bsa::BsaBuilder;
        let bytes = BsaBuilder::new().file("A\\B.dds", &[1]).build();
        let archive =
            nvdata_bsa::lod_reader::Archive::open(&mut std::io::Cursor::new(&bytes)).unwrap();
        let listing = ArchiveListing::from_archive("X.bsa", &archive, true);
        assert_eq!(listing.paths, ["a\\b.dds"]);
        assert!(listing.has_override_marker);
    }
}
