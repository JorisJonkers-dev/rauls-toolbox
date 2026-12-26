// SPDX-License-Identifier: GPL-3.0-only

//! A synthetic plugin goes from the testkit through the reader, and an ownership record is
//! tied to the data folder that holds it.

use nvdata_esm::{Encoding, read_header};
use nvdata_testkit::plugin::PluginBuilder;
use nvplay_ownership::{DEFAULT_OFFLINE_SECONDS, Invalid, OwnershipRecord, Store};

/// A made-up identity for a data folder: the sorted plugin names and their sizes.
fn data_folder_id(plugins: &[(&str, &[u8])]) -> String {
    let mut parts: Vec<String> = plugins
        .iter()
        .map(|(name, bytes)| format!("{name}:{}", bytes.len()))
        .collect();
    parts.sort();
    parts.join("|")
}

#[test]
fn a_generated_load_order_reads_back_with_its_masters_in_order() {
    let base = PluginBuilder::new()
        .master_flag(true)
        .record_count(3)
        .build();
    let patch = PluginBuilder::new()
        .master("Made Up Base.esm")
        .master("Made Up Addition.esm")
        .record_count(1)
        .build();

    let base_header = read_header(&base).unwrap();
    assert!(base_header.is_master());
    assert_eq!(base_header.record_count, Some(3));
    assert_eq!(base_header.master_names(Encoding::Utf8Lossy).len(), 0);

    let patch_header = read_header(&patch).unwrap();
    assert!(!patch_header.is_master());
    assert_eq!(
        patch_header.master_names(Encoding::Utf8Lossy),
        ["Made Up Base.esm", "Made Up Addition.esm"]
    );
}

#[test]
fn an_ownership_record_covers_only_the_data_folder_it_was_made_for() {
    let base = PluginBuilder::new().master_flag(true).build();
    let other = PluginBuilder::new()
        .master_flag(true)
        .record_count(9)
        .master("X.esm")
        .build();
    let folder = data_folder_id(&[("Made Up Base.esm", &base)]);
    let other_folder = data_folder_id(&[("Made Up Base.esm", &other)]);
    assert_ne!(folder, other_folder);

    let checked_at = 1_797_120_000;
    let record = OwnershipRecord {
        store: Store::Gog,
        account_hash: "made-up-hash".to_owned(),
        checked_at,
        data_folder_id: folder.clone(),
        games: Vec::new(),
    };
    let a_day_later = checked_at + 86_400;
    assert_eq!(
        record.validate(a_day_later, &folder, DEFAULT_OFFLINE_SECONDS),
        Ok(())
    );
    assert_eq!(
        record.validate(a_day_later, &other_folder, DEFAULT_OFFLINE_SECONDS),
        Err(Invalid::OtherDataFolder)
    );
    assert_eq!(
        record.validate(
            checked_at + DEFAULT_OFFLINE_SECONDS + 1,
            &folder,
            DEFAULT_OFFLINE_SECONDS
        ),
        Err(Invalid::Expired)
    );
}

#[test]
fn a_truncated_plugin_is_an_error_not_a_panic() {
    let bytes = PluginBuilder::new().master("Made Up Base.esm").build();
    for length in 0..bytes.len() {
        assert!(read_header(&bytes[..length]).is_err(), "length {length}");
    }
}
