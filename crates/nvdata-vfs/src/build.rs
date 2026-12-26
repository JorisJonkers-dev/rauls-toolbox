// SPDX-License-Identifier: GPL-3.0-only

//! Collecting sources and resolving them.

use std::cmp::Reverse;
use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use nvdata_precedence::{ArchiveStrength, ArchiveTier, OverrideRank, SourceKind, VPath};

use crate::override_file::{Packed, is_marker, marker_name, weakest_first};
use crate::scan::walk;
use crate::vfs::{ArchiveListing, Problem, Provider, Vfs};

/// One file of a source, before folding.
struct RawFile {
    spelling: String,
    disk_path: Option<PathBuf>,
}

struct Source {
    name: String,
    kind: SourceKind,
    files: Vec<RawFile>,
}

/// An archive before its place among the others is known.
struct Added {
    usual: ArchiveStrength,
    /// The name of its override file, folded.
    marker: Option<VPath>,
    source: Source,
}

/// What the caller gives to rank a file: the source's name, its kind and the folded path.
type RankFn = Box<dyn Fn(&str, &SourceKind, &VPath) -> Option<OverrideRank>>;

/// Collects sources and resolves them into a [`Vfs`].
///
/// Add loose folders lowest priority first: the game's own data folder before any mod. Add
/// archives in the order they are loaded: an earlier INI entry before a later one, the archive of
/// an earlier plugin before that of a later one; [`ArchiveStrength`] says which of them wins. The
/// kinds themselves are ordered by [`VfsBuilder::build`], whatever order they were added in.
///
/// An archive with an override file beside it ([`override_file`](crate::override_file)) wins over
/// those without one. The builder finds that file by itself among the loose files and those of the
/// overwrite folder, whichever source has it: in the game they are all one folder.
#[derive(Default)]
pub struct VfsBuilder {
    ranks: Option<RankFn>,
    archives: Vec<Added>,
    loose: Vec<Source>,
    overwrite: Option<PathBuf>,
    overwrite_listing: Option<Source>,
    pinned: BTreeSet<String>,
    keep_native_plugins: bool,
    ignore_override_files: bool,
    problems: Vec<Problem>,
}

/// Whether the file is a native code plugin.
fn is_native_plugin(spelling: &str) -> bool {
    Path::new(spelling)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("dll"))
}

/// How strong a copy is, weakest smallest: unranked, then ranked (a smaller rank is stronger),
/// then a pinned source, then the overwrite folder.
fn strength(provider: &Provider, pinned: &BTreeSet<String>) -> (u8, Reverse<u64>) {
    match (&provider.kind, provider.rank) {
        (SourceKind::Overwrite, _) => (3, Reverse(0)),
        _ if pinned.contains(&provider.source) => (2, Reverse(0)),
        (_, Some(OverrideRank(rank))) => (1, Reverse(rank)),
        (_, None) => (0, Reverse(0)),
    }
}

/// The copies of one path while the sources are put together.
struct Copies {
    providers: Vec<Provider>,
    /// The place of the source that gave the last one.
    last: usize,
    /// Whether that source is an archive that only its override file puts above the others here.
    lifted: bool,
}

fn raw_files<P: Into<Option<PathBuf>>>(
    files: impl IntoIterator<Item = (String, P)>,
) -> Vec<RawFile> {
    files
        .into_iter()
        .map(|(spelling, disk_path)| RawFile {
            spelling,
            disk_path: disk_path.into(),
        })
        .collect()
}

impl VfsBuilder {
    /// A builder with no sources.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an archive in the given tier, loaded after the archives already added to that tier.
    #[must_use]
    pub fn archive(mut self, tier: ArchiveTier, archive: &dyn ArchiveListing) -> Self {
        self.archives.push(Added {
            usual: ArchiveStrength::new(tier, self.archives.len()),
            marker: VPath::new(&marker_name(archive.file_name())).ok(),
            source: Source {
                name: archive.name().to_owned(),
                kind: SourceKind::Archive(tier),
                files: raw_files(archive.files().into_iter().map(|spelling| (spelling, None))),
            },
        });
        self
    }

    /// Adds a folder of loose files, above the folders already added. The folder is walked
    /// now. A folder that cannot be read adds a problem and no files.
    #[must_use]
    pub fn loose_folder(mut self, name: &str, root: &Path) -> Self {
        let files = self.scan(name, root);
        self.loose.push(Source {
            name: name.to_owned(),
            kind: SourceKind::Loose,
            files,
        });
        self
    }

    /// Adds loose files by name only, above the folders already added. Nothing is read from
    /// disk; this is for callers that already hold a file index.
    #[must_use]
    pub fn loose_listing(mut self, name: &str, files: impl IntoIterator<Item = String>) -> Self {
        self.loose.push(Source {
            name: name.to_owned(),
            kind: SourceKind::Loose,
            files: files
                .into_iter()
                .map(|spelling| RawFile {
                    spelling,
                    disk_path: None,
                })
                .collect(),
        });
        self
    }

    /// Adds loose files with the place each one has on disk, above the folders already added.
    /// Nothing is read from disk; this is for callers that already walked the folder and know
    /// which of its files are game files. The place may be left out (`None`) for a file that the
    /// caller finds by its name: a place for every copy of every file is a lot of memory.
    #[must_use]
    pub fn loose_files<P: Into<Option<PathBuf>>>(
        mut self,
        name: &str,
        files: impl IntoIterator<Item = (String, P)>,
    ) -> Self {
        self.loose.push(Source {
            name: name.to_owned(),
            kind: SourceKind::Loose,
            files: raw_files(files),
        });
        self
    }

    /// Gives the overwrite folder as a listing of file names, under `name`, in place of walking
    /// the folder given to [`VfsBuilder::overwrite_folder`]. It is read above every other
    /// source. Nothing is read from disk.
    #[must_use]
    pub fn overwrite_listing(
        mut self,
        name: &str,
        files: impl IntoIterator<Item = String>,
    ) -> Self {
        self.overwrite_listing = Some(Source {
            name: name.to_owned(),
            kind: SourceKind::Overwrite,
            files: raw_files(files.into_iter().map(|spelling| (spelling, None))),
        });
        self
    }

    /// [`VfsBuilder::overwrite_listing`] with the place each file has on disk.
    #[must_use]
    pub fn overwrite_files<P: Into<Option<PathBuf>>>(
        mut self,
        name: &str,
        files: impl IntoIterator<Item = (String, P)>,
    ) -> Self {
        self.overwrite_listing = Some(Source {
            name: name.to_owned(),
            kind: SourceKind::Overwrite,
            files: raw_files(files),
        });
        self
    }

    /// Pins the sources named `names` on top: a copy of a pinned source beats every copy of an
    /// unpinned one, ranked or not, loose or archive, and a rank on it is ignored. Only the
    /// overwrite folder beats it. Pinned copies keep the usual order among themselves (a loose
    /// file beats an archive, a later folder beats an earlier one). This is for layers that
    /// must stay above whatever else decides a winner, such as a generated mod.
    #[must_use]
    pub fn pin_on_top(mut self, names: impl IntoIterator<Item = String>) -> Self {
        self.pinned.extend(names);
        self
    }

    /// Mounts native code plugins (`.dll`) of loose folders like any other file, instead of
    /// ignoring and reporting them. For callers that list or deploy files and never load them.
    #[must_use]
    pub fn keep_native_plugins(mut self) -> Self {
        self.keep_native_plugins = true;
        self
    }

    /// Leaves the usual order of the archives as it is, whatever override file lies beside one. This
    /// is what the original game does without the plugin that reads those files.
    #[must_use]
    pub fn ignore_override_files(mut self) -> Self {
        self.ignore_override_files = true;
        self
    }

    /// Sets the overwrite folder: where run-time writes go, read above every mod. A folder
    /// that does not exist yet is fine; it has no files.
    #[must_use]
    pub fn overwrite_folder(mut self, root: &Path) -> Self {
        self.overwrite = Some(root.to_path_buf());
        self
    }

    fn scan(&mut self, name: &str, root: &Path) -> Vec<RawFile> {
        walk(name, root, &mut self.problems)
            .into_iter()
            .map(|found| RawFile {
                spelling: found.spelling,
                disk_path: Some(found.disk_path),
            })
            .collect()
    }

    /// Gives every copy of every file an optional [`OverrideRank`], computed by the caller from
    /// the source's name, its kind and the folded path. This is the third ordering input; see
    /// [`OverrideRank`] for the rules. Without it, or when it answers `None` everywhere, the
    /// order is exactly the usual one.
    #[must_use]
    pub fn override_ranks(
        mut self,
        ranks: impl Fn(&str, &SourceKind, &VPath) -> Option<OverrideRank> + 'static,
    ) -> Self {
        self.ranks = Some(Box::new(ranks));
        self
    }

    /// The overwrite folder as a source: its listing when there is one, else what is in it.
    fn overwrite_source(&mut self) -> Option<Source> {
        if let Some(listing) = self.overwrite_listing.take() {
            return Some(listing);
        }
        let root = self.overwrite.clone()?;
        let files = if root.is_dir() {
            self.scan("overwrite", &root)
        } else {
            Vec::new()
        };
        Some(Source {
            name: "overwrite".to_owned(),
            kind: SourceKind::Overwrite,
            files,
        })
    }

    /// The archives with the place that each has in the usual order (counted from 1), the weakest
    /// first when the override files of `loose` count.
    fn archives_weakest_first(&mut self, loose: &[Source]) -> Vec<(usize, Source)> {
        let mut archives = std::mem::take(&mut self.archives);
        archives.sort_by_key(|archive| archive.usual);
        let markers: HashSet<VPath> = if self.ignore_override_files || archives.is_empty() {
            HashSet::new()
        } else {
            let files = loose.iter().flat_map(|source| &source.files);
            files
                .filter(|file| is_marker(&file.spelling))
                .filter_map(|file| VPath::new(&file.spelling).ok())
                .collect()
        };
        let archives = (1..).zip(archives).map(|(place, archive)| {
            let Source { name, kind, files } = archive.source;
            Packed {
                usual: archive.usual,
                marked: archive.marker.is_some_and(|name| markers.contains(&name)),
                known_by: (place, name, kind),
                files,
            }
        });
        let ordered = weakest_first(archives, |file: &RawFile| &file.spelling).into_iter();
        ordered
            .map(|((place, name, kind), files)| (place, Source { name, kind, files }))
            .collect()
    }

    /// Resolves the sources.
    #[must_use]
    pub fn build(mut self) -> Vfs {
        let mut loose = std::mem::take(&mut self.loose);
        loose.extend(self.overwrite_source());
        let (mut places, mut sources): (Vec<usize>, Vec<Source>) =
            self.archives_weakest_first(&loose).into_iter().unzip();
        places.resize(places.len() + loose.len(), 0);
        sources.append(&mut loose);

        let mut problems = self.problems;
        // One map for all sources, sorted once at the end.
        let mut files: HashMap<VPath, Copies> = HashMap::new();
        for (at, source) in sources.into_iter().enumerate() {
            let loose = !matches!(source.kind, SourceKind::Archive(_));
            let mut source_files = source.files;
            // Sorted, so the spelling kept in a case collision does not depend on the order a
            // file system or an archive lists its files in.
            source_files.sort_by(|left, right| left.spelling.cmp(&right.spelling));
            for file in source_files {
                if loose && !self.keep_native_plugins && is_native_plugin(&file.spelling) {
                    problems.push(Problem::NativePluginIgnored {
                        source: source.name.clone(),
                        path: file.spelling,
                    });
                    continue;
                }
                let folded = match VPath::new(&file.spelling) {
                    Ok(folded) => folded,
                    Err(reason) => {
                        problems.push(Problem::Refused {
                            source: source.name.clone(),
                            path: file.spelling,
                            reason,
                        });
                        continue;
                    }
                };
                let copy = |path: &VPath, file: RawFile| Provider {
                    source: source.name.clone(),
                    kind: source.kind.clone(),
                    spelling: file.spelling,
                    disk_path: file.disk_path,
                    rank: match (&self.ranks, &source.kind) {
                        (_, SourceKind::Overwrite) | (None, _) => None,
                        (Some(ranks), kind) => ranks(&source.name, kind, path),
                    },
                };
                match files.entry(folded) {
                    Entry::Vacant(place) => {
                        let first = copy(place.key(), file);
                        place.insert(Copies {
                            providers: vec![first],
                            last: at,
                            lifted: false,
                        });
                    }
                    Entry::Occupied(held) if held.get().last == at => {
                        problems.push(Problem::CaseCollision {
                            source: source.name.clone(),
                            kept: held.get().providers[held.get().providers.len() - 1]
                                .spelling
                                .clone(),
                            ignored: file.spelling,
                        });
                    }
                    Entry::Occupied(mut held) => {
                        let next = copy(held.key(), file);
                        let copies = held.get_mut();
                        copies.providers.push(next);
                        // Of the copies before this one, the last is the strongest without override
                        // files, unless it is lifted itself, and then it would win over this one.
                        copies.lifted = !loose && places[copies.last] > places[at];
                        copies.last = at;
                    }
                }
            }
        }
        let ranked = self.ranks.is_some() || !self.pinned.is_empty();
        let mut lifted = Vec::new();
        let mut files: Vec<(VPath, Vec<Provider>)> = files
            .into_iter()
            .map(|(path, mut copies)| {
                let providers = &mut copies.providers;
                providers.shrink_to_fit();
                if ranked {
                    // Stable: copies of one strength keep the usual order.
                    providers.sort_by_cached_key(|provider| strength(provider, &self.pinned));
                    // A rank or a pin decided, and no override file.
                    copies.lifted &= providers
                        .last()
                        .is_some_and(|winner| strength(winner, &self.pinned).0 == 0);
                }
                if copies.lifted {
                    lifted.push(path.clone());
                }
                (path, copies.providers)
            })
            .collect();
        files.sort_unstable_by(|(left, _), (right, _)| left.cmp(right));
        lifted.sort_unstable();
        Vfs {
            files,
            lifted,
            problems,
            overwrite: self.overwrite,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    /// An archive that lists the files it is given.
    struct Listing(&'static str, Vec<String>);

    impl ArchiveListing for Listing {
        fn name(&self) -> &str {
            self.0
        }
        fn files(&self) -> Vec<String> {
            self.1.clone()
        }
    }

    fn pack() -> Listing {
        Listing("pack", vec![FILE.to_owned()])
    }

    const FILE: &str = "textures/made/up.dds";

    /// Ranks by source name; a source not in the table has no rank.
    fn by_name(
        table: &[(&str, u64)],
    ) -> impl Fn(&str, &SourceKind, &VPath) -> Option<OverrideRank> + use<> {
        let table: BTreeMap<String, u64> = table
            .iter()
            .map(|(name, rank)| ((*name).to_owned(), *rank))
            .collect();
        move |name, _, _| table.get(name).copied().map(OverrideRank)
    }

    fn sources(vfs: &Vfs) -> Vec<String> {
        vfs.providers(FILE)
            .iter()
            .map(|p| p.source.clone())
            .collect()
    }

    fn winner(vfs: &Vfs) -> String {
        vfs.winner(FILE).expect("provided").source.clone()
    }

    fn three_loose() -> VfsBuilder {
        VfsBuilder::new()
            .loose_listing("low", [FILE.to_owned()])
            .loose_listing("mid", [FILE.to_owned()])
            .loose_listing("high", [FILE.to_owned()])
    }

    #[test]
    fn without_a_rank_function_the_order_is_the_usual_one() {
        let vfs = three_loose().build();
        assert_eq!(sources(&vfs), ["low", "mid", "high"]);
        assert!(vfs.providers(FILE).iter().all(|p| p.rank.is_none()));
    }

    #[test]
    fn a_rank_function_that_answers_none_changes_nothing() {
        let plain = three_loose().build();
        let none = three_loose().override_ranks(|_, _, _| None).build();
        assert_eq!(sources(&plain), sources(&none));
    }

    #[test]
    fn a_ranked_copy_beats_unranked_copies_whatever_their_priority() {
        let vfs = three_loose().override_ranks(by_name(&[("low", 0)])).build();
        assert_eq!(sources(&vfs), ["mid", "high", "low"]);
        assert_eq!(winner(&vfs), "low");
        assert_eq!(vfs.winner(FILE).unwrap().rank, Some(OverrideRank(0)));
    }

    #[test]
    fn of_two_ranked_copies_the_smaller_rank_wins() {
        let vfs = three_loose()
            .override_ranks(by_name(&[("low", 1), ("high", 0), ("mid", 2)]))
            .build();
        assert_eq!(sources(&vfs), ["mid", "low", "high"]);
    }

    #[test]
    fn copies_of_the_same_rank_keep_the_usual_order() {
        let vfs = three_loose()
            .override_ranks(by_name(&[("low", 5), ("mid", 5)]))
            .build();
        assert_eq!(sources(&vfs), ["high", "low", "mid"]);
        assert_eq!(winner(&vfs), "mid");
    }

    #[test]
    fn a_loose_file_beats_an_archive_of_the_same_rank() {
        let archive = pack();
        let vfs = VfsBuilder::new()
            .loose_listing("folder", [FILE.to_owned()])
            .archive(ArchiveTier::Plugin, &archive)
            .override_ranks(by_name(&[("folder", 3), ("pack", 3)]))
            .build();
        assert_eq!(sources(&vfs), ["pack", "folder"]);
    }

    #[test]
    fn a_ranked_archive_beats_an_unranked_loose_file() {
        let archive = pack();
        let vfs = VfsBuilder::new()
            .archive(ArchiveTier::IniList, &archive)
            .loose_listing("folder", [FILE.to_owned()])
            .override_ranks(by_name(&[("pack", 0)]))
            .build();
        assert_eq!(winner(&vfs), "pack");
    }

    #[test]
    fn the_overwrite_folder_wins_and_ignores_a_rank() {
        let temp = tempfile::tempdir().unwrap();
        let overwrite = temp.path().join("ow");
        std::fs::create_dir_all(overwrite.join("textures/made")).unwrap();
        std::fs::write(overwrite.join(FILE), b"x").unwrap();
        let vfs = three_loose()
            .overwrite_folder(&overwrite)
            .override_ranks(by_name(&[("low", 0), ("overwrite", 0)]))
            .build();
        assert_eq!(winner(&vfs), "overwrite");
        assert_eq!(vfs.winner(FILE).unwrap().rank, None);
    }

    #[test]
    fn the_rank_function_gets_the_source_its_kind_and_the_folded_path() {
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let log = std::rc::Rc::clone(&seen);
        let _ = VfsBuilder::new()
            .loose_listing("folder", ["Textures\\Made\\UP.dds".to_owned()])
            .override_ranks(move |name, kind, path| {
                log.borrow_mut()
                    .push((name.to_owned(), kind.clone(), path.to_string()));
                None
            })
            .build();
        assert_eq!(
            *seen.borrow(),
            [("folder".to_owned(), SourceKind::Loose, FILE.to_owned())]
        );
    }

    #[test]
    fn a_path_only_one_source_has_is_untouched_by_ranks() {
        let vfs = VfsBuilder::new()
            .loose_listing("a", ["only/a.nif".to_owned()])
            .loose_listing("b", ["only/b.nif".to_owned()])
            .override_ranks(by_name(&[("a", 0)]))
            .build();
        assert_eq!(vfs.winner("only/a.nif").unwrap().source, "a");
        assert_eq!(vfs.winner("only/b.nif").unwrap().source, "b");
    }

    fn pinned(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn a_pinned_source_beats_unpinned_ones_without_any_rank_function() {
        let vfs = three_loose().pin_on_top(pinned(&["low"])).build();
        assert_eq!(sources(&vfs), ["mid", "high", "low"]);
        assert_eq!(winner(&vfs), "low");
    }

    #[test]
    fn a_pinned_source_beats_a_ranked_copy_and_ignores_its_own_rank() {
        let vfs = three_loose()
            .override_ranks(by_name(&[("mid", 0), ("low", 7)]))
            .pin_on_top(pinned(&["low"]))
            .build();
        assert_eq!(sources(&vfs), ["high", "mid", "low"]);
    }

    #[test]
    fn pinned_sources_keep_the_usual_order_among_themselves() {
        let vfs = three_loose()
            .override_ranks(by_name(&[("high", 0), ("low", 1)]))
            .pin_on_top(pinned(&["low", "mid"]))
            .build();
        assert_eq!(sources(&vfs), ["high", "low", "mid"]);
    }

    #[test]
    fn a_ranked_or_pinned_archive_wins_whatever_the_order_the_archives_load_in() {
        let (early, late) = (
            Listing("early", vec![FILE.to_owned()]),
            Listing("late", vec![FILE.to_owned()]),
        );
        for chosen in ["early", "late"] {
            let archives = || {
                VfsBuilder::new()
                    .archive(ArchiveTier::Plugin, &early)
                    .archive(ArchiveTier::Plugin, &late)
            };
            let ranked = archives().override_ranks(by_name(&[(chosen, 0)])).build();
            assert_eq!(winner(&ranked), chosen);
            assert_eq!(
                winner(&archives().pin_on_top(pinned(&[chosen])).build()),
                chosen
            );
        }
    }

    #[test]
    fn a_pinned_archive_beats_an_unpinned_loose_file_but_not_a_pinned_loose_one() {
        let archive = pack();
        let vfs = VfsBuilder::new()
            .archive(ArchiveTier::Plugin, &archive)
            .loose_listing("folder", [FILE.to_owned()])
            .pin_on_top(pinned(&["pack"]))
            .build();
        assert_eq!(sources(&vfs), ["folder", "pack"]);
        let vfs = VfsBuilder::new()
            .archive(ArchiveTier::Plugin, &archive)
            .loose_listing("pack", [FILE.to_owned()])
            .pin_on_top(pinned(&["pack"]))
            .build();
        assert_eq!(vfs.winner(FILE).unwrap().kind, SourceKind::Loose);
    }

    #[test]
    fn the_overwrite_folder_beats_a_pinned_source() {
        let vfs = three_loose()
            .overwrite_listing("ow", [FILE.to_owned()])
            .pin_on_top(pinned(&["high"]))
            .build();
        assert_eq!(sources(&vfs), ["low", "mid", "high", "ow"]);
        assert_eq!(vfs.winner(FILE).unwrap().kind, SourceKind::Overwrite);
    }

    #[test]
    fn an_overwrite_listing_is_read_above_every_source_and_takes_the_place_of_the_folder() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(temp.path().join("textures/made")).unwrap();
        std::fs::write(temp.path().join(FILE), b"x").unwrap();
        let vfs = three_loose()
            .overwrite_folder(temp.path())
            .overwrite_listing("Overwrite", ["Textures/Made/Other.dds".to_owned()])
            .build();
        assert_eq!(sources(&vfs), ["low", "mid", "high"]);
        assert_eq!(
            vfs.winner("textures/made/other.dds").unwrap().source,
            "Overwrite"
        );
        // the folder is still where run-time writes go
        assert!(vfs.write_target("a.txt").unwrap().starts_with(temp.path()));
    }

    #[test]
    fn loose_files_and_overwrite_files_keep_the_place_each_file_has_on_disk() {
        let vfs = VfsBuilder::new()
            .loose_files(
                "m",
                [("Meshes/A.nif".to_owned(), PathBuf::from("/m/Meshes/A.nif"))],
            )
            .overwrite_files(
                "ow",
                [("meshes/a.nif".to_owned(), PathBuf::from("/ow/meshes/a.nif"))],
            )
            .build();
        let providers = vfs.providers("meshes/a.nif");
        assert_eq!(
            providers[0].disk_path,
            Some(PathBuf::from("/m/Meshes/A.nif"))
        );
        assert_eq!(providers[0].spelling, "Meshes/A.nif");
        assert_eq!(
            providers[1].disk_path,
            Some(PathBuf::from("/ow/meshes/a.nif"))
        );
    }

    #[test]
    fn a_native_plugin_is_ignored_unless_the_builder_keeps_them() {
        let files = ["nvse/plugins/a.DLL".to_owned()];
        let ignored = VfsBuilder::new().loose_listing("m", files.clone()).build();
        assert!(ignored.is_empty());
        assert_eq!(ignored.problems().len(), 1);
        let kept = VfsBuilder::new()
            .keep_native_plugins()
            .loose_listing("m", files)
            .build();
        assert_eq!(kept.winner("nvse/plugins/a.dll").unwrap().source, "m");
        assert_eq!(kept.problems(), []);
    }

    #[test]
    fn paths_lists_every_path_with_every_copy_weakest_first() {
        let vfs = three_loose()
            .loose_listing("solo", ["a/only.nif".to_owned()])
            .build();
        let seen: Vec<(String, usize)> = vfs
            .paths()
            .map(|(path, providers)| (path.to_string(), providers.len()))
            .collect();
        assert_eq!(seen, [("a/only.nif".to_owned(), 1), (FILE.to_owned(), 3)]);
    }

    #[test]
    fn without_ranks_or_pins_a_loose_file_beats_an_archive_and_the_overwrite_folder_beats_both() {
        let archive = pack();
        let vfs = VfsBuilder::new()
            .overwrite_listing("ow", [FILE.to_owned()])
            .loose_listing("folder", [FILE.to_owned()])
            .archive(ArchiveTier::Plugin, &archive)
            .build();
        assert_eq!(sources(&vfs), ["pack", "folder", "ow"]);
    }

    #[test]
    fn the_archive_loaded_first_wins_inside_a_tier_and_between_tiers() {
        let (a, b, c, d) = (
            Listing("plugin-a", vec![FILE.to_owned()]),
            Listing("ini-late", vec![FILE.to_owned()]),
            Listing("patch", vec![FILE.to_owned()]),
            Listing("ini-early", vec![FILE.to_owned()]),
        );
        // added in no order that helps
        let vfs = VfsBuilder::new()
            .archive(ArchiveTier::Plugin, &a)
            .archive(ArchiveTier::IniList, &d)
            .archive(ArchiveTier::Patch, &c)
            .archive(ArchiveTier::IniList, &b)
            .build();
        assert_eq!(
            sources(&vfs),
            ["plugin-a", "patch", "ini-late", "ini-early"]
        );
        assert_eq!(winner(&vfs), "ini-early");
    }

    #[test]
    fn two_spellings_of_one_path_in_a_source_keep_the_one_that_sorts_first_and_report_the_other() {
        let vfs = VfsBuilder::new()
            .loose_listing("m", ["Textures/Made/UP.dds".to_owned(), FILE.to_owned()])
            .build();
        assert_eq!(vfs.winner(FILE).unwrap().spelling, "Textures/Made/UP.dds");
        assert_eq!(
            vfs.problems(),
            [Problem::CaseCollision {
                source: "m".to_owned(),
                kept: "Textures/Made/UP.dds".to_owned(),
                ignored: FILE.to_owned(),
            }]
        );
    }

    #[test]
    fn a_pin_names_the_source_so_an_unpinned_source_of_another_name_is_not_lifted() {
        let vfs = three_loose().pin_on_top(pinned(&["mid"])).build();
        assert_eq!(sources(&vfs), ["low", "high", "mid"]);
        let vfs = three_loose().pin_on_top(pinned(&["nobody"])).build();
        assert_eq!(sources(&vfs), ["low", "mid", "high"]);
    }
}
