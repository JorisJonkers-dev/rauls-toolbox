// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! Tests of `records`: the record ids of a plugin file on disk.

use loot_api::records::read_records;
use nvdata_esm::loot_records::{NameIds, RecordsError, synthetic_records};

#[test]
fn records_are_read_from_a_file_and_a_missing_file_is_an_error() {
    let dir = std::env::temp_dir().join(format!("loot-rs-records-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create");
    let path = dir.join("A.esp");
    std::fs::write(
        &path,
        synthetic_records(0, &["M.esm"], &[(*b"NPC_", &[(0x0000_0800, 3)])]),
    )
    .expect("write");
    let mut names = NameIds::default();
    let mut budget = 10;
    let masters = vec!["M.esm".to_string()];
    let result = read_records(&path, "A.esp", &masters, &mut names, &mut budget).expect("reads");
    assert_eq!((result.keys.len(), result.overridden), (1, 1));
    let missing = read_records(
        &dir.join("none.esp"),
        "none.esp",
        &[],
        &mut names,
        &mut budget,
    );
    assert!(matches!(missing, Err(RecordsError::Io(_))));
    std::fs::remove_dir_all(&dir).expect("remove");
}
