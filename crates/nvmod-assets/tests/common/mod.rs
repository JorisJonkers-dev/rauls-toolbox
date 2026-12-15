// SPDX-License-Identifier: GPL-3.0-only

//! Generators shared by the property tests. Names are made up; the folders are the generic ones
//! of the shipped rule set.

#![allow(dead_code, missing_docs)]

use nvdata_vfs::ArchiveTier;
use nvmod_assets::{GroupId, Layer, ModId, Pick, Picks, Source};
use proptest::prelude::*;

pub const PATHS: [&str; 9] = [
    "textures/landscape/roads/a.dds",
    "textures/landscape/roads/a_n.dds",
    "textures/landscape/rocks/b.dds",
    "textures/landscape/c.dds",
    "textures/architecture/d.dds",
    "meshes/landscape/roads/m.nif",
    "meshes/architecture/n.nif",
    "textures/odd/e.dds",
    "sound/x.wav",
];

pub const GROUPS: [&str; 5] = ["roads", "rocks", "terrain", "architecture", "other"];

pub fn mod_id(index: usize) -> ModId {
    ModId::new(&format!("m{index}")).unwrap()
}

pub fn layer() -> impl Strategy<Value = Layer> {
    prop_oneof![
        Just(Layer::Loose),
        Just(Layer::Archive(ArchiveTier::IniList)),
        Just(Layer::Archive(ArchiveTier::Patch)),
        Just(Layer::Archive(ArchiveTier::Plugin)),
    ]
}

pub fn file_set() -> impl Strategy<Value = Vec<String>> {
    prop::collection::vec(prop::sample::select(PATHS.to_vec()), 0..7)
        .prop_map(|list| list.into_iter().map(str::to_owned).collect())
}

pub fn sources() -> impl Strategy<Value = Vec<Source>> {
    prop::collection::vec((0usize..4, layer(), file_set()), 0..8).prop_map(|list| {
        list.into_iter()
            .map(|(index, layer, files)| Source {
                mod_id: mod_id(index),
                layer,
                files,
            })
            .collect()
    })
}

pub fn picks() -> impl Strategy<Value = Picks> {
    prop::collection::vec((prop::sample::select(GROUPS.to_vec()), 0usize..5), 0..6).prop_map(
        |list| {
            let mut picks = Picks::default();
            for (group, index) in list {
                let _ = picks.add(Pick {
                    group: GroupId::new(group).unwrap(),
                    mod_id: mod_id(index),
                });
            }
            picks
        },
    )
}
