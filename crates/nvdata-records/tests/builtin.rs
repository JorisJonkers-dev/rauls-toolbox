// SPDX-License-Identifier: GPL-3.0-only

//! The layouts that ship: they load, validate, state their origins, and the Fallout 3 overlay replaces only what it
//! names.

use nvdata_records::builtin::own_files;
use nvdata_records::schema::{Basis, Confidence, TypeDef};
use nvdata_records::{Game, Schema};
use nvdata_testkit::{covers, ids};

fn fnv() -> Schema {
    Schema::builtin(Game::FalloutNewVegas).expect("the shipped layouts load")
}

fn fo3() -> Schema {
    Schema::builtin(Game::Fallout3).expect("the shipped layouts load")
}

#[test]
fn the_shipped_layouts_load_and_validate() {
    covers(&[ids::formats::record_layouts::BUILTIN_LAYOUTS]);
    let schema = fnv();
    assert!(
        schema.records.len() >= 100,
        "{} record types",
        schema.records.len()
    );
    assert!(schema.common.contains_key(b"EDID"));
    assert!(
        schema.types.is_empty(),
        "the shipped data inlines its types"
    );
    assert_eq!(schema.files.len(), own_files(Game::FalloutNewVegas).len());
}

#[test]
fn every_record_type_is_a_file_named_for_its_signature() {
    for stem in own_files(Game::FalloutNewVegas) {
        if stem == "_common" {
            continue;
        }
        let sig: Vec<u8> = stem.bytes().map(|b| b.to_ascii_uppercase()).collect();
        let sig: [u8; 4] = sig.try_into().expect("four letters");
        assert!(fnv().records.contains_key(&sig), "{stem}");
    }
    let mut stems = own_files(Game::FalloutNewVegas);
    stems.sort_unstable();
    assert_eq!(
        stems,
        own_files(Game::FalloutNewVegas),
        "sorted by the build"
    );
}

#[test]
fn every_subrecord_states_a_public_origin_and_counts_are_as_taken() {
    covers(&[ids::formats::record_layouts::BUILTIN_LAYOUTS]);
    let schema = fnv();
    let mut bases = std::collections::BTreeMap::new();
    let mut alternatives = 0_usize;
    let mut subs = 0_usize;
    let all = schema
        .common
        .values()
        .chain(schema.records.values().flat_map(|r| r.subrecords.values()));
    for def in all {
        subs += 1;
        assert_ne!(def.origin.len(), 0);
        for origin in &def.origin {
            *bases.entry(origin.basis.name()).or_insert(0_usize) += 1;
            assert!(["nvforever", "nvre"].contains(&origin.source.as_str()));
        }
        if !def.alternatives.is_empty() {
            alternatives += 1;
            // A disagreement lowers the confidence of both layouts.
            assert!(
                def.confidence < Confidence::Documented,
                "a layout with an alternative is not documented"
            );
            for alternative in &def.alternatives {
                assert!(alternative.confidence < Confidence::Documented);
                assert_ne!(alternative.ty, def.ty);
            }
        }
    }
    assert!(subs > 700, "{subs}");
    assert_eq!(
        alternatives, 15,
        "the subrecords where nvforever and nvre disagree"
    );
    assert!(bases.contains_key("xedit") && bases.contains_key("own_reading"));
    let with_flags_alternatives = schema
        .records
        .values()
        .filter(|r| {
            r.header_flags
                .as_ref()
                .is_some_and(|h| !h.alternatives.is_empty())
        })
        .count();
    assert_eq!(
        with_flags_alternatives, 7,
        "the record types whose header flag names disagree"
    );
    assert!(!bases.contains_key("decompilation"));
    assert!(matches!(Basis::Xedit, Basis::Xedit));
}

#[test]
fn the_fallout_3_overlay_replaces_the_records_it_names_and_nothing_else() {
    covers(&[ids::formats::record_layouts::BUILTIN_LAYOUTS]);
    let (new_vegas, fallout_3) = (fnv(), fo3());
    let own = own_files(Game::Fallout3);
    assert_eq!(own, ["cont", "dobj", "pack", "regn"]);
    assert_eq!(new_vegas.records.len(), fallout_3.records.len());
    for (sig, def) in &new_vegas.records {
        let name = String::from_utf8_lossy(sig).to_lowercase();
        let replaced = own.contains(&name.as_str());
        assert_eq!(fallout_3.records[sig] != *def, replaced, "{name}");
    }
    assert_eq!(new_vegas.common, fallout_3.common);
    // A subrecord the overlay replaced has the layout of the game: its size shows.
    let size = |schema: &Schema| {
        let def = schema.lookup(*b"DOBJ", *b"DATA").expect("DOBJ DATA");
        match &def.ty {
            TypeDef::Array { .. } | TypeDef::Struct(_) => schema.fixed_size(&def.ty),
            _ => None,
        }
    };
    assert_ne!(size(&new_vegas), size(&fallout_3));
}

#[test]
fn the_layouts_decode_a_made_up_record_of_each_shape() {
    covers(&[ids::formats::record_layouts::BUILTIN_LAYOUTS]);
    let schema = fnv();
    // For every fixed-size subrecord layout, zero bytes of its size decode to exactly that many bytes.
    let mut checked = 0_usize;
    for (rec, record) in &schema.records {
        for (sig, def) in &record.subrecords {
            if let Some(size) = schema.fixed_size(&def.ty) {
                let sub = nvdata_esm::container::Subrecord {
                    sig: *sig,
                    data: vec![0; size],
                    extended: false,
                };
                let decoded = nvdata_records::decode::decode_sub(&schema, *rec, &sub, None);
                assert_eq!(
                    decoded.status,
                    nvdata_records::decode::SubStatus::Ok,
                    "{}.{}",
                    String::from_utf8_lossy(rec),
                    String::from_utf8_lossy(sig)
                );
                checked += 1;
            }
        }
    }
    assert!(checked > 300, "{checked}");
}
