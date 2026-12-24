// SPDX-License-Identifier: GPL-3.0-only

//! Properties of the precedence core that hold for every set of sources.

use nvdata_testkit::archive::FakeArchive;
use nvdata_vfs::{ArchiveTier, OverrideRank, SourceKind, VPath, VfsBuilder};
use proptest::prelude::*;

/// A small alphabet, so that sources collide often.
fn file_name() -> impl Strategy<Value = String> {
    "[aAbB]{1,2}(/[cCdD]{1,2}){0,2}"
}

fn listing() -> impl Strategy<Value = Vec<String>> {
    prop::collection::vec(file_name(), 0..6)
}

fn rank(kind: &SourceKind) -> u8 {
    match kind {
        SourceKind::Archive(ArchiveTier::Plugin) => 0,
        SourceKind::Archive(ArchiveTier::Patch) => 1,
        SourceKind::Archive(ArchiveTier::IniList) => 2,
        SourceKind::Loose => 3,
        SourceKind::Overwrite => 4,
    }
}

proptest! {
    #[test]
    fn folding_is_idempotent_and_ignores_case(raw in "[a-zA-Z./\\\\ ]{1,24}") {
        if let Ok(folded) = VPath::new(&raw) {
            prop_assert_eq!(VPath::new(folded.as_str()).unwrap(), folded.clone());
            prop_assert_eq!(VPath::new(&raw.to_uppercase()).unwrap(), folded);
        }
    }

    #[test]
    fn providers_are_in_rising_order_and_no_source_is_named_twice(
        ini in prop::collection::vec(listing(), 0..3),
        plugin in prop::collection::vec(listing(), 0..3),
        loose in prop::collection::vec(listing(), 0..4),
    ) {
        // Added in the "wrong" order on purpose: loose first, then plugin archives, then INI.
        let mut builder = VfsBuilder::new();
        for (index, files) in loose.iter().enumerate() {
            builder = builder.loose_listing(&format!("loose {index}"), files.clone());
        }
        for (tier, label, lists) in [
            (ArchiveTier::Plugin, "plugin", &plugin),
            (ArchiveTier::IniList, "ini", &ini),
        ] {
            for (index, files) in lists.iter().enumerate() {
                let mut archive = FakeArchive::new(&format!("{label} {index}"));
                for file in files {
                    archive = archive.file(file);
                }
                builder = builder.archive(tier, &archive);
            }
        }
        let vfs = builder.build();

        for (path, winner) in vfs.winners() {
            let providers = vfs.providers(path.as_str());
            prop_assert_eq!(providers.last(), Some(winner));
            let ranks: Vec<u8> = providers.iter().map(|p| rank(&p.kind)).collect();
            prop_assert!(ranks.is_sorted(), "{:?}", ranks);
            let mut names: Vec<&str> = providers.iter().map(|p| p.source.as_str()).collect();
            let count = names.len();
            names.sort_unstable();
            names.dedup();
            prop_assert_eq!(names.len(), count);
            // Any loose file beats any archive.
            if providers.iter().any(|p| p.kind == SourceKind::Loose) {
                prop_assert_eq!(&winner.kind, &SourceKind::Loose);
            }
        }
        // Every file that was listed has a provider.
        for files in ini.iter().chain(&plugin).chain(&loose) {
            for file in files {
                prop_assert!(vfs.winner(file).is_some());
            }
        }
    }
}

/// The order without override ranks: the kind first, then the first added of two archives and the last added of two
/// loose folders.
fn reference_winner(sources: &[(String, SourceKind)], has: &[bool]) -> Option<String> {
    sources
        .iter()
        .zip(has)
        .enumerate()
        .filter(|(_, (_, has))| **has)
        .max_by_key(|(index, ((_, kind), _))| {
            let place = isize::try_from(*index).unwrap();
            let archive = matches!(kind, SourceKind::Archive(_));
            (rank(kind), if archive { -place } else { place })
        })
        .map(|(_, ((name, _), _))| name.clone())
}

proptest! {
    /// Any input with every rank absent gives the winners the order had before ranks existed.
    #[test]
    fn with_every_rank_absent_the_winners_are_the_unranked_ones(
        ini in prop::collection::vec(listing(), 0..3),
        plugin in prop::collection::vec(listing(), 0..3),
        loose in prop::collection::vec(listing(), 0..4),
    ) {
        let make = |with_function: bool| {
            let mut builder = VfsBuilder::new();
            if with_function {
                builder = builder.override_ranks(|_, _, _| None);
            }
            for (index, files) in loose.iter().enumerate() {
                builder = builder.loose_listing(&format!("loose {index}"), files.clone());
            }
            for (tier, label, lists) in [
                (ArchiveTier::Plugin, "plugin", &plugin),
                (ArchiveTier::IniList, "ini", &ini),
            ] {
                for (index, files) in lists.iter().enumerate() {
                    let mut archive = FakeArchive::new(&format!("{label} {index}"));
                    for file in files {
                        archive = archive.file(file);
                    }
                    builder = builder.archive(tier, &archive);
                }
            }
            builder.build()
        };
        let plain = make(false);
        let none = make(true);
        let paths: Vec<_> = plain.winners().map(|(path, _)| path.clone()).collect();
        prop_assert_eq!(plain.len(), none.len());
        for path in paths {
            let before: Vec<_> = plain.providers(path.as_str()).iter().map(|p| &p.source).collect();
            let after: Vec<_> = none.providers(path.as_str()).iter().map(|p| &p.source).collect();
            prop_assert_eq!(before, after);
            prop_assert!(none.providers(path.as_str()).iter().all(|p| p.rank.is_none()));
        }
        // The winner is the one the rule without ranks names.
        let mut order: Vec<(String, SourceKind)> = Vec::new();
        let mut files: Vec<Vec<String>> = Vec::new();
        for (index, list) in ini.iter().enumerate() {
            order.push((format!("ini {index}"), SourceKind::Archive(ArchiveTier::IniList)));
            files.push(list.iter().map(|f| VPath::new(f).unwrap().to_string()).collect());
        }
        for (index, list) in plugin.iter().enumerate() {
            order.push((format!("plugin {index}"), SourceKind::Archive(ArchiveTier::Plugin)));
            files.push(list.iter().map(|f| VPath::new(f).unwrap().to_string()).collect());
        }
        for (index, list) in loose.iter().enumerate() {
            order.push((format!("loose {index}"), SourceKind::Loose));
            files.push(list.iter().map(|f| VPath::new(f).unwrap().to_string()).collect());
        }
        for (path, winner) in none.winners() {
            let has: Vec<bool> = files.iter().map(|list| list.iter().any(|f| f == path.as_str())).collect();
            prop_assert_eq!(reference_winner(&order, &has), Some(winner.source.clone()));
        }
    }

    /// A ranked copy never loses to an unranked one, and ties inside one rank follow the old order.
    #[test]
    fn a_ranked_copy_beats_every_unranked_copy(
        loose in prop::collection::vec(listing(), 1..5),
        ranked in prop::collection::vec(prop::option::of(0u64..3), 1..5),
    ) {
        let table: Vec<Option<u64>> = (0..loose.len()).map(|i| ranked.get(i).copied().flatten()).collect();
        let lookup = table.clone();
        let mut builder = VfsBuilder::new().override_ranks(move |name, _, _| {
            let index: usize = name.strip_prefix("loose ")?.parse().ok()?;
            lookup[index].map(OverrideRank)
        });
        for (index, files) in loose.iter().enumerate() {
            builder = builder.loose_listing(&format!("loose {index}"), files.clone());
        }
        let vfs = builder.build();
        for (path, winner) in vfs.winners() {
            let providers = vfs.providers(path.as_str());
            if providers.iter().any(|p| p.rank.is_some()) {
                let best = providers.iter().filter_map(|p| p.rank).min();
                prop_assert_eq!(winner.rank, best);
            }
        }
    }
}
