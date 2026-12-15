// SPDX-License-Identifier: GPL-3.0-only

//! `nvmod_assets::resolve` and `nvdata-vfs` with the picks as override ranks must name the same
//! winners, and the same order of copies, for every input.

mod common;

use common::{picks, sources};
use nvdata_testkit::archive::FakeArchive;
use nvdata_vfs::{SourceKind, VfsBuilder};
use nvmod_assets::{
    Layer, MeshTextures, PickRanks, Picks, RuleSet, Source, UseTable, classify, resolve,
};
use nvmod_testkit::{covers, ids};
use proptest::prelude::*;

fn layer_of(kind: &SourceKind) -> Layer {
    match kind {
        SourceKind::Archive(tier) => Layer::Archive(*tier),
        SourceKind::Loose => Layer::Loose,
        SourceKind::Overwrite => unreachable!("no overwrite folder here"),
    }
}

fn build(list: &[Source], chosen: &Picks) -> nvdata_vfs::Vfs {
    let files: Vec<&str> = list
        .iter()
        .flat_map(|s| s.files.iter().map(String::as_str))
        .collect();
    let classification = classify(files, &RuleSet::shipped(), &UseTable::new());
    let ranks = PickRanks::new(chosen, &classification);
    let mut builder = VfsBuilder::new().override_ranks(ranks.into_fn());
    for source in list {
        let name = source.mod_id.as_str();
        builder = match source.layer {
            Layer::Loose => builder.loose_listing(name, source.files.clone()),
            Layer::Archive(tier) => {
                let mut archive = FakeArchive::new(name);
                for file in &source.files {
                    archive = archive.file(file);
                }
                builder.archive(tier, &archive)
            }
        };
    }
    builder.build()
}

proptest! {
    #[test]
    fn the_two_name_the_same_winners_and_the_same_order(list in sources(), chosen in picks()) {
        covers(&[ids::staging::asset_groups::AGREES_WITH_VFS]);
        let vfs = build(&list, &chosen);
        let files: Vec<&str> = list.iter().flat_map(|s| s.files.iter().map(String::as_str)).collect();
        let classification = classify(files, &RuleSet::shipped(), &UseTable::new());
        let resolution = resolve(&list, &chosen, &classification, &MeshTextures::new());
        prop_assert_eq!(vfs.len(), resolution.files.len());
        for (path, resolved) in &resolution.files {
            let providers = vfs.providers(path);
            prop_assert_eq!(providers.len(), resolved.order.len(), "{}", path);
            for (provider, candidate) in providers.iter().zip(&resolved.order) {
                prop_assert_eq!(provider.source.as_str(), candidate.mod_id.as_str());
                prop_assert_eq!(layer_of(&provider.kind), candidate.layer);
                prop_assert_eq!(provider.rank.map(|r| r.0), candidate.rank);
            }
            let winner = vfs.winner(path).unwrap();
            prop_assert_eq!(winner.source.as_str(), resolved.winner.mod_id.as_str());
        }
    }
}
