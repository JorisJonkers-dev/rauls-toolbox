// Ported-From: loot-rs/loot-rs
// SPDX-License-Identifier: MIT
//
//! Tests of `plugin`: the header of a plugin file on disk.

use loot_api::plugin::read_header;
use nvdata_esm::MAX_HEADER_DATA;
use nvdata_esm::synthetic::synthetic_plugin;
use std::io;
use std::path::Path;

fn header_bytes(size: u32) -> Vec<u8> {
    let mut bytes = Vec::from(*b"TES4");
    bytes.extend_from_slice(&size.to_le_bytes());
    bytes.extend_from_slice(&[0; 16]);
    bytes
}

#[test]
fn read_header_reads_a_file() {
    let dir = loot_testkit::TempDir::new();
    let path = dir.plugin("Mod.esm", &["FalloutNV.esm"]);
    let header = read_header(&path).expect("reads");
    assert!(header.is_master());
    assert_eq!(header.masters, ["FalloutNV.esm"]);
}

fn kind(path: &Path) -> io::ErrorKind {
    read_header(path).expect_err("fails").kind()
}

#[test]
fn read_header_reports_missing_short_foreign_and_truncated_files() {
    let dir = loot_testkit::TempDir::new();
    assert_eq!(
        kind(&dir.path().join("absent.esp")),
        io::ErrorKind::NotFound
    );
    assert_eq!(
        kind(&dir.file("empty.esp", b"")),
        io::ErrorKind::InvalidData
    );
    assert_eq!(
        kind(&dir.file("text.esp", b"this is not a plugin at all, just text")),
        io::ErrorKind::InvalidData
    );
    let good = synthetic_plugin(0, &["A.esm"], None);
    let cut = dir.file("cut.esp", &good[..good.len() - 4]);
    let error = read_header(&cut).expect_err("truncated");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(error.to_string().contains("truncated"), "{error}");
}

#[test]
fn read_header_on_a_directory_is_an_error() {
    let dir = loot_testkit::TempDir::new();
    assert!(read_header(dir.path()).is_err());
}

#[test]
fn a_size_field_larger_than_the_file_is_refused_before_allocating_by_it() {
    let dir = loot_testkit::TempDir::new();
    let mut claim = header_bytes(u32::try_from(MAX_HEADER_DATA).expect("fits"));
    claim.extend_from_slice(b"MAST");
    let path = dir.file("claims.esp", &claim);
    let error = read_header(&path).expect_err("truncated");
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
}
