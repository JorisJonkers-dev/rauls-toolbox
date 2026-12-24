// SPDX-License-Identifier: GPL-3.0-only

//! Properties of classification and resolution that hold for every input.

mod common;

use common::{PATHS, picks, sources};
use nvmod_assets::{
    Classification, GroupId, MeshTextures, Reason, Resolution, RuleSet, Source, UseKind, UseTable,
    classify, resolve,
};
use proptest::prelude::*;

fn uses(table: &[(usize, usize)]) -> UseTable {
    let kinds = ["weapon", "tree", "junk", "misc"];
    let mut uses = UseTable::new();
    for (path, kind) in table {
        uses.add(PATHS[*path], UseKind::new(kinds[*kind]).unwrap())
            .unwrap();
    }
    uses
}

fn all_files(sources: &[Source]) -> Vec<&str> {
    sources
        .iter()
        .flat_map(|s| s.files.iter().map(String::as_str))
        .collect()
}

fn run(sources: &[Source], list: &nvmod_assets::Picks) -> (Classification, Resolution) {
    let classification = classify(all_files(sources), &RuleSet::shipped(), &UseTable::new());
    let resolution = resolve(sources, list, &classification, &MeshTextures::new());
    (classification, resolution)
}

proptest! {
    #[test]
    fn classification_is_total_deterministic_and_order_independent(
        mut files in prop::collection::vec("[a-zA-Z]{1,3}(/[a-zA-Z]{1,3}){0,3}(\\.dds|\\.nif|\\.wav)?", 0..12),
        table in prop::collection::vec((0usize..9, 0usize..4), 0..6),
        shuffle in any::<prop::sample::Index>(),
    ) {
        files.extend(PATHS.iter().map(|p| (*p).to_owned()));
        let rules = RuleSet::shipped();
        let table = uses(&table);
        let first = classify(&files, &rules, &table);
        // Total: every file that is a path is in exactly one group of the rule set.
        for placed in first.files().values() {
            prop_assert!(rules.group(&placed.group).is_some());
        }
        for file in &files {
            let folded = nvdata_vfs::VPath::new(file).unwrap();
            prop_assert!(first.get(folded.as_str()).is_some());
        }
        // Deterministic and independent of order and of the other files.
        prop_assert_eq!(&first, &classify(&files, &rules, &table));
        let by = shuffle.index(files.len());
        files.rotate_left(by);
        files.reverse();
        let again = classify(&files, &rules, &table);
        prop_assert_eq!(&first, &again);
        let alone = classify([&files[0]], &rules, &table);
        for (path, placed) in alone.files() {
            prop_assert_eq!(first.get(path), Some(placed));
        }
    }

    #[test]
    fn with_no_picks_the_winner_is_the_plain_priority_winner(list in sources()) {
        let (_, resolution) = run(&list, &nvmod_assets::Picks::default());
        for (path, resolved) in &resolution.files {
            prop_assert!(resolved.winner.rank.is_none());
            prop_assert_eq!(&resolved.reason, &Reason::NoPick);
            // The reference: the latest loose source; without one, the archive that loads first.
            let mut best: Option<(u8, usize, &Source)> = None;
            for (index, source) in list.iter().enumerate() {
                let has = source.files.iter().any(|f| nvdata_vfs::VPath::new(f).unwrap().as_str() == path);
                if !has { continue; }
                let last = list.len();
                let (layer, place) = match source.layer {
                    nvmod_assets::Layer::Loose => (3, index),
                    nvmod_assets::Layer::Archive(nvdata_vfs::ArchiveTier::IniList) => (2, last - index),
                    nvmod_assets::Layer::Archive(nvdata_vfs::ArchiveTier::Patch) => (1, last - index),
                    nvmod_assets::Layer::Archive(nvdata_vfs::ArchiveTier::Plugin) => (0, last - index),
                };
                if best.is_none_or(|(l, p, _)| (layer, place) > (l, p)) {
                    best = Some((layer, place, source));
                }
            }
            let (_, _, expected) = best.unwrap();
            prop_assert_eq!(&resolved.winner.mod_id, &expected.mod_id);
            prop_assert_eq!(resolved.winner.layer, expected.layer);
        }
    }

    #[test]
    fn a_pick_never_selects_a_file_its_mod_lacks(list in sources(), chosen in picks()) {
        let (classification, resolution) = run(&list, &chosen);
        for (path, resolved) in &resolution.files {
            let provided = list.iter().any(|s| {
                s.mod_id == resolved.winner.mod_id
                    && s.files.iter().any(|f| nvdata_vfs::VPath::new(f).unwrap().as_str() == path)
            });
            prop_assert!(provided, "{path}");
            if let Reason::Picked { place, passed } = &resolved.reason {
                let group = classification.group_of(path).unwrap();
                let mods: Vec<_> = chosen.for_group(group).collect();
                prop_assert_eq!(mods[*place], &resolved.winner.mod_id);
                prop_assert_eq!(passed.len(), *place);
            }
        }
    }

    #[test]
    fn removing_a_pick_restores_the_plain_winners_of_its_group(list in sources(), chosen in picks()) {
        let Some(first) = chosen.picks().first().cloned() else { return Ok(()); };
        let (classification, with) = run(&list, &chosen);
        let mut without_group = chosen.clone();
        without_group.clear_group(&first.group);
        let (_, without) = run(&list, &without_group);
        let (_, plain) = run(&list, &nvmod_assets::Picks::default());
        for (path, resolved) in &without.files {
            if classification.group_of(path) == Some(&first.group) {
                prop_assert_eq!(&resolved.winner, &plain.files[path].winner);
            }
        }
        // Other groups are not touched by the removal.
        for (path, resolved) in &with.files {
            if classification.group_of(path) != Some(&first.group) {
                prop_assert_eq!(&resolved.winner, &without.files[path].winner);
            }
        }
    }

    #[test]
    fn the_winner_of_a_picked_group_is_the_first_pick_that_provides_the_file(
        list in sources(),
        chosen in picks(),
    ) {
        let (classification, resolution) = run(&list, &chosen);
        let (_, plain) = run(&list, &nvmod_assets::Picks::default());
        for (path, resolved) in &resolution.files {
            let placed = classification.get(path).unwrap();
            let group: &GroupId = &placed.group;
            let pickable = placed.kind != nvmod_assets::FileKind::Other;
            let provider = |mod_id: &nvmod_assets::ModId| list.iter().any(|s| {
                &s.mod_id == mod_id
                    && s.files.iter().any(|f| nvdata_vfs::VPath::new(f).unwrap().as_str() == path)
            });
            let first = if pickable { chosen.for_group(group).find(|m| provider(m)) } else { None };
            if let Some(mod_id) = first {
                prop_assert_eq!(&resolved.winner.mod_id, mod_id);
            } else {
                prop_assert_eq!(&resolved.winner, &plain.files[path].winner);
            }
        }
    }
}
