// SPDX-License-Identifier: GPL-3.0-only
//! The two resolvers of file precedence that this crate holds, fed the same sources: `Vfs` (built by `VfsBuilder`,
//! the one the engine and the mod manager use) and `lod_resolve::Resolver` (from lodwright).
//!
//! The one fact they share is which source supplies a game path. Where they must agree the test asserts it; where
//! they differ, each side's behaviour today is asserted, with the reason in a comment. `docs/components/nvdata.md`
//! ("Readers that overlap") summarises the outcome. Nothing here changes a resolver.

use nvdata_vfs::lod_resolve::{
    ArchiveListing as LodArchive, ConflictRule, Listing, Location, Resolver, vfs_order,
};
use nvdata_vfs::{ArchiveListing, ArchiveTier, Problem, SourceKind, Vfs, VfsBuilder};
use proptest::prelude::*;

struct Named(String, Vec<String>);

impl ArchiveListing for Named {
    fn name(&self) -> &str {
        &self.0
    }
    fn files(&self) -> Vec<String> {
        self.1.clone()
    }
}

fn lod_archive(name: &str, paths: &[&str]) -> LodArchive {
    LodArchive {
        name: name.to_owned(),
        paths: paths.iter().map(|p| (*p).to_owned()).collect(),
        has_override_marker: false,
    }
}

fn plugins(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

/// The same sources in a `Vfs`: the archives in the order the resolver loads them, all in the plugin tier, then the
/// loose files as one source.
fn vfs_of(listing: &Listing, resolver: &Resolver) -> Vfs {
    let mut builder = VfsBuilder::new();
    for &index in resolver.archive_load_order() {
        let archive = &listing.archives[index];
        builder = builder.archive(
            ArchiveTier::Plugin,
            &Named(archive.name.clone(), archive.paths.clone()),
        );
    }
    builder
        .loose_listing("loose", listing.loose.iter().cloned())
        .build()
}

/// Who supplies `path`, in terms both can say: the loose spelling, or the name of the archive.
fn source_in_resolver(
    resolver: &Resolver,
    listing: &Listing,
    path: &str,
) -> Option<(String, String)> {
    resolver.resolve(path).map(|location| match location {
        Location::Loose(spelling) => ("loose".to_owned(), spelling.clone()),
        Location::Archive { archive, path } => {
            (listing.archives[*archive].name.clone(), path.clone())
        }
    })
}

fn source_in_vfs(vfs: &Vfs, path: &str) -> Option<(String, String)> {
    vfs.winner(path)
        .map(|provider| (provider.source.clone(), provider.spelling.clone()))
}

fn assert_same_winner(listing: &Listing, rule: ConflictRule, plugin_names: &[&str], path: &str) {
    let resolver = Resolver::new(listing, &plugins(plugin_names), rule);
    let vfs = vfs_of(listing, &resolver);
    assert_eq!(
        source_in_resolver(&resolver, listing, path),
        source_in_vfs(&vfs, path),
        "{path}"
    );
}

#[test]
fn a_loose_file_beats_an_archive_in_both() {
    let listing = Listing {
        loose: vec!["textures/a.dds".into()],
        archives: vec![lod_archive("A.bsa", &["textures\\a.dds"])],
    };
    assert_same_winner(
        &listing,
        ConflictRule::FirstWins,
        &["A.esm"],
        "Textures\\A.DDS",
    );
    let vfs = vfs_of(
        &listing,
        &Resolver::new(&listing, &plugins(&["A.esm"]), ConflictRule::FirstWins),
    );
    assert_eq!(
        vfs.winner("textures/a.dds").unwrap().kind,
        SourceKind::Loose
    );
}

#[test]
fn the_archive_of_an_earlier_plugin_beats_a_later_one_in_both() {
    let listing = Listing {
        loose: vec![],
        archives: vec![
            lod_archive("B.bsa", &["x\\f.nif", "x\\only_b.nif"]),
            lod_archive("A.bsa", &["x\\f.nif"]),
        ],
    };
    for path in ["x/f.nif", "X\\Only_B.nif", "x/none.nif"] {
        assert_same_winner(&listing, ConflictRule::FirstWins, &["A.esm", "B.esp"], path);
    }
    let resolver = Resolver::new(
        &listing,
        &plugins(&["A.esm", "B.esp"]),
        ConflictRule::FirstWins,
    );
    assert_eq!(
        source_in_vfs(&vfs_of(&listing, &resolver), "x/f.nif")
            .unwrap()
            .0,
        "A.bsa"
    );
}

#[test]
fn the_resolver_derives_the_order_of_archives_and_the_vfs_is_told_it() {
    // The resolver puts the game's own archives first, in name order, then each plugin's archives. `Vfs`
    // takes archives in the order the caller adds them, inside tiers. So the Vfs holds whatever order it is handed;
    // fed the resolver's order it agrees (all the tests here), fed the listing order it can differ.
    let listing = Listing {
        loose: vec![],
        archives: vec![
            lod_archive("Plugin - Textures.bsa", &["f.dds"]),
            lod_archive("Fallout - Made up.bsa", &["f.dds"]),
        ],
    };
    let resolver = Resolver::new(&listing, &plugins(&["Plugin.esm"]), ConflictRule::FirstWins);
    assert_eq!(resolver.archive_load_order(), [1, 0]);
    assert_eq!(
        source_in_resolver(&resolver, &listing, "f.dds").unwrap().0,
        "Fallout - Made up.bsa"
    );
    let in_listing_order = VfsBuilder::new()
        .archive(
            ArchiveTier::Plugin,
            &Named("Plugin - Textures.bsa".into(), vec!["f.dds".into()]),
        )
        .archive(
            ArchiveTier::Plugin,
            &Named("Fallout - Made up.bsa".into(), vec!["f.dds".into()]),
        )
        .build();
    assert_eq!(
        source_in_vfs(&in_listing_order, "f.dds").unwrap().0,
        "Plugin - Textures.bsa"
    );
}

#[test]
fn the_override_marker_rule_is_not_in_the_vfs_and_is_put_in_front_of_it_by_vfs_order() {
    let mut late = lod_archive("B.bsa", &["f.nif"]);
    let listing = Listing {
        loose: vec![],
        archives: vec![lod_archive("A.bsa", &["f.nif"]), late.clone()],
    };
    let resolver = Resolver::new(
        &listing,
        &plugins(&["A.esm", "B.esp"]),
        ConflictRule::OverrideMarker,
    );
    // Without the marker the archive loaded first wins, in both.
    assert_eq!(
        source_in_resolver(&resolver, &listing, "f.nif").unwrap().0,
        "A.bsa"
    );
    assert_eq!(
        source_in_vfs(&vfs_of(&listing, &resolver), "f.nif")
            .unwrap()
            .0,
        "A.bsa"
    );
    late.has_override_marker = true;
    let listing = Listing {
        archives: vec![lod_archive("A.bsa", &["f.nif"]), late],
        ..listing
    };
    let resolver = Resolver::new(
        &listing,
        &plugins(&["A.esm", "B.esp"]),
        ConflictRule::OverrideMarker,
    );
    // With it the later archive wins in the resolver; the Vfs has no such rule.
    assert_eq!(
        source_in_resolver(&resolver, &listing, "f.nif").unwrap().0,
        "B.bsa"
    );
    assert_eq!(
        source_in_vfs(&vfs_of(&listing, &resolver), "f.nif")
            .unwrap()
            .0,
        "A.bsa"
    );
}

/// The `Vfs` of the listing with its archives given in the order `vfs_order` returns for `rule`, then the loose files.
fn vfs_in_adapter_order(listing: &Listing, plugin_names: &[String], rule: ConflictRule) -> Vfs {
    let mut builder = VfsBuilder::new();
    for index in vfs_order(&listing.archives, plugin_names, rule) {
        let archive = &listing.archives[index];
        builder = builder.archive(
            ArchiveTier::Plugin,
            &Named(archive.name.clone(), archive.paths.clone()),
        );
    }
    builder
        .loose_listing("loose", listing.loose.iter().cloned())
        .build()
}

#[test]
fn the_marker_rule_in_front_of_the_vfs_gives_the_resolvers_winner() {
    let marked = |name: &str, paths: &[&str], marker: bool| LodArchive {
        has_override_marker: marker,
        ..lod_archive(name, paths)
    };
    // A holds f and g, B (marked) f, C (not marked) f and g, D (marked) g.
    let listing = Listing {
        loose: vec![],
        archives: vec![
            marked("A.bsa", &["f", "g"], false),
            marked("B.bsa", &["f"], true),
            marked("C.bsa", &["f", "g"], false),
            marked("D.bsa", &["g"], true),
        ],
    };
    let names = plugins(&["A.esm", "B.esm", "C.esm", "D.esm"]);
    for path in ["f", "g", "h"] {
        let resolver = Resolver::new(&listing, &names, ConflictRule::OverrideMarker);
        let vfs = vfs_in_adapter_order(&listing, &names, ConflictRule::OverrideMarker);
        assert_eq!(
            source_in_resolver(&resolver, &listing, path),
            source_in_vfs(&vfs, path),
            "{path}"
        );
    }
    // f: B (marked) replaces A and C does not replace B; g: D (marked) is the last marked one.
    let vfs = vfs_in_adapter_order(&listing, &names, ConflictRule::OverrideMarker);
    assert_eq!(source_in_vfs(&vfs, "f").unwrap().0, "B.bsa");
    assert_eq!(source_in_vfs(&vfs, "g").unwrap().0, "D.bsa");
    // Without the marker rule the order is the load order.
    assert_eq!(
        vfs_order(&listing.archives, &names, ConflictRule::FirstWins),
        [0, 1, 2, 3]
    );
}

#[test]
fn the_vfs_has_tiers_and_loose_folders_in_priority_order_and_the_resolver_has_neither() {
    let vfs = VfsBuilder::new()
        .archive(
            ArchiveTier::Plugin,
            &Named("plugin.bsa".into(), vec!["f".into(), "g".into()]),
        )
        .archive(
            ArchiveTier::IniList,
            &Named("ini.bsa".into(), vec!["f".into()]),
        )
        .loose_listing("mod a", ["h".to_owned()])
        .loose_listing("mod b", ["h".to_owned()])
        .build();
    assert_eq!(vfs.winner("f").unwrap().source, "ini.bsa");
    assert_eq!(vfs.winner("g").unwrap().source, "plugin.bsa");
    assert_eq!(vfs.winner("h").unwrap().source, "mod b");
    assert_eq!(
        vfs.providers("h").len(),
        2,
        "every provider, not only the winner"
    );
}

#[test]
fn the_two_fold_paths_differently_outside_ascii_and_in_the_parts_they_refuse() {
    // `Vfs` folds with Unicode lower case, drops empty and `.` parts and refuses `..`, absolute paths and control
    // characters (reported as problems). The resolver folds ASCII only, trims the separators at the ends and refuses
    // nothing.
    let listing = Listing {
        loose: vec!["Textures/\u{c9}cole.dds".into()],
        archives: vec![],
    };
    let resolver = Resolver::new(&listing, &[], ConflictRule::FirstWins);
    let vfs = vfs_of(&listing, &resolver);
    assert!(vfs.winner("textures/\u{e9}cole.dds").is_some());
    assert!(resolver.resolve("textures/\u{e9}cole.dds").is_none());
    assert!(resolver.resolve("textures/\u{c9}cole.dds").is_some());

    let listing = Listing {
        loose: vec!["a/./b.nif".into(), "../up.nif".into(), "/abs.nif".into()],
        archives: vec![],
    };
    let resolver = Resolver::new(&listing, &[], ConflictRule::FirstWins);
    assert!(resolver.resolve("a/./b.nif").is_some());
    assert!(resolver.resolve("a/b.nif").is_none());
    assert!(resolver.resolve("../up.nif").is_some());
    assert!(
        resolver.resolve("abs.nif").is_some(),
        "the leading separator is trimmed"
    );
    let vfs = vfs_of(&listing, &resolver);
    assert!(vfs.winner("a/b.nif").is_some());
    assert!(vfs.winner("up.nif").is_none());
    assert_eq!(
        vfs.problems()
            .iter()
            .filter(|p| matches!(p, Problem::Refused { .. }))
            .count(),
        2
    );
}

#[test]
fn two_loose_spellings_of_one_path_keep_the_one_that_sorts_first_in_both() {
    let listing = Listing {
        loose: vec!["Meshes/B.nif".into(), "meshes/b.nif".into()],
        archives: vec![],
    };
    assert_same_winner(&listing, ConflictRule::FirstWins, &[], "meshes/b.nif");
    let resolver = Resolver::new(&listing, &[], ConflictRule::FirstWins);
    assert_eq!(
        source_in_vfs(&vfs_of(&listing, &resolver), "meshes/b.nif")
            .unwrap()
            .1,
        "Meshes/B.nif"
    );
    // Only the Vfs says that it collided.
    assert!(matches!(
        vfs_of(&listing, &resolver).problems()[0],
        Problem::CaseCollision { .. }
    ));
}

#[test]
fn two_names_equal_once_folded_inside_one_archive_are_picked_differently() {
    // Found by the agreement property below. The resolver inserts the paths of an archive in the order listed, so
    // the last spelling wins; `Vfs` sorts the spellings of a source and keeps the one that sorts first (and reports
    // a `CaseCollision`). The archive readers (`read_bytes`, `lod_reader`) list both entries in file order and
    // choose neither. A merge keeps the `Vfs` rule: the order of entries in an archive follows name hashes, so
    // "last" or "first as listed" is not something an archive author controls, while "sorts first" does not depend
    // on it and is reported.
    let listing = Listing {
        loose: vec![],
        archives: vec![lod_archive("P0.bsa", &["A.b", "a.b"])],
    };
    let resolver = Resolver::new(&listing, &plugins(&["P0.esm"]), ConflictRule::FirstWins);
    assert_eq!(source_in_resolver(&resolver, &listing, "A"), None);
    assert_eq!(
        source_in_resolver(&resolver, &listing, "a.b"),
        Some(("P0.bsa".into(), "a.b".into()))
    );
    let vfs = vfs_of(&listing, &resolver);
    assert_eq!(
        source_in_vfs(&vfs, "a.b"),
        Some(("P0.bsa".into(), "A.b".into()))
    );
    assert!(matches!(vfs.problems()[0], Problem::CaseCollision { .. }));
}

/// The paths of one archive, none twice once folded (case and separator): what one archive holds is one entry per
/// path in the agreement property below. A duplicate inside one archive is the recorded difference above.
fn unique_in_one_archive() -> impl Strategy<Value = Vec<String>> {
    proptest::collection::vec(path(), 0..5).prop_map(|paths| {
        let mut seen = std::collections::BTreeSet::new();
        paths
            .into_iter()
            .filter(|p| seen.insert(p.replace('\\', "/").to_lowercase()))
            .collect()
    })
}

fn path() -> impl Strategy<Value = String> {
    "[a-cA-C]{1,2}([/\\\\][a-cA-C]{1,2}){0,2}(\\.[a-c]{1,2})?"
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn they_pick_the_same_source_for_any_ascii_paths_in_any_number_of_archives(
        loose in proptest::collection::vec(path(), 0..5),
        archives in proptest::collection::vec(unique_in_one_archive(), 0..4),
        queries in proptest::collection::vec(path(), 1..8),
    ) {
        let listing = Listing {
            loose,
            archives: archives
                .iter()
                .enumerate()
                .map(|(i, paths)| LodArchive { name: format!("P{i}.bsa"), paths: paths.clone(), has_override_marker: false })
                .collect(),
        };
        let names: Vec<String> = (0..archives.len()).map(|i| format!("P{i}.esm")).collect();
        let resolver = Resolver::new(&listing, &names, ConflictRule::FirstWins);
        let vfs = vfs_of(&listing, &resolver);
        for query in queries {
            let by_resolver = source_in_resolver(&resolver, &listing, &query);
            // Which source: the same. The spelling: the same for archives; for loose files the resolver keeps the
            // first in sorted order of all loose, the Vfs the same after folding, so also the same.
            prop_assert_eq!(by_resolver, source_in_vfs(&vfs, &query), "{}", query);
        }
        // Every path the Vfs knows, the resolver knows, and the other way round.
        for (folded, provider) in vfs.winners() {
            prop_assert_eq!(
                source_in_resolver(&resolver, &listing, folded.as_str()),
                Some((provider.source.clone(), provider.spelling.clone()))
            );
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn with_vfs_order_the_vfs_gives_the_resolvers_winner_under_both_rules_and_any_markers(
        loose in proptest::collection::vec(path(), 0..3),
        archives in proptest::collection::vec((unique_in_one_archive(), any::<bool>()), 0..5),
        owners in proptest::collection::vec(0usize..4, 5),
        queries in proptest::collection::vec(path(), 1..8),
        marker_rule in any::<bool>(),
    ) {
        let rule = if marker_rule { ConflictRule::OverrideMarker } else { ConflictRule::FirstWins };
        // Archives named after one of four plugins or after none, so that the load order is not the list order.
        let listing = Listing {
            loose,
            archives: archives
                .iter()
                .enumerate()
                .map(|(i, (paths, marker))| LodArchive {
                    name: if owners[i] < 3 { format!("P{} - {i}.bsa", owners[i]) } else { format!("Z{i}.bsa") },
                    paths: paths.clone(),
                    has_override_marker: *marker,
                })
                .collect(),
        };
        let names: Vec<String> = (0..3).map(|i| format!("P{i}.esm")).collect();
        let resolver = Resolver::new(&listing, &names, rule);
        let vfs = vfs_in_adapter_order(&listing, &names, rule);
        for query in queries {
            prop_assert_eq!(
                source_in_resolver(&resolver, &listing, &query),
                source_in_vfs(&vfs, &query),
                "{}",
                query
            );
        }
        // The order is a permutation of the archives.
        let mut order = vfs_order(&listing.archives, &names, rule);
        order.sort_unstable();
        prop_assert_eq!(order, (0..listing.archives.len()).collect::<Vec<_>>());
    }
}
