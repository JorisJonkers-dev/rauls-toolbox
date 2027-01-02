// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-fuzz
#![no_main]
//! Two modes, chosen by the first byte. Even: the rest is the file, as is. Odd: the rest is a list of
//! (offset, value) edits applied to a valid synthetic archive, which reaches the directory walk far faster than
//! random bytes can. Either way the file goes to every reader of the crate, and they must accept the same files:
//! they are views of one parse (versions 103 and 105 are taken by the loot reader only).
use libfuzzer_sys::fuzz_target;
use nvdata_bsa::lod_reader::Archive;
use nvdata_bsa::sorter_index::{MAX_ASSETS_TOTAL, PathIds, read_archive_from};
use nvdata_testkit::BsaBuilder;
use std::io::Cursor;

fn every_reader(bytes: &[u8]) {
    let directory = nvdata_bsa::read_bytes(bytes);
    let archive = Archive::open(&mut Cursor::new(bytes));
    let mut keys = Vec::new();
    let sorter = read_archive_from(
        Cursor::new(bytes),
        bytes.len() as u64,
        &PathIds::default(),
        &mut keys,
        &mut MAX_ASSETS_TOTAL.clone(),
    );
    assert_eq!(directory.is_ok(), archive.is_ok());
    let loot_only = bytes
        .get(4..8)
        .is_some_and(|v| matches!(u32::from_le_bytes([v[0], v[1], v[2], v[3]]), 103 | 105));
    if loot_only {
        return;
    }
    assert_eq!(directory.is_ok(), sorter.is_ok());
    if let (Ok(directory), Ok(archive)) = (&directory, &archive) {
        assert_eq!(directory.files.len(), archive.entries().len());
        assert_eq!(directory.files.len(), keys.len());
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&mode, rest)) = data.split_first() else {
        return;
    };
    if mode % 2 == 0 {
        every_reader(rest);
        return;
    }
    let mut file = BsaBuilder::new()
        .file("meshes/fake/a.nif", 5)
        .file("textures/fake/b.dds", 7)
        .file("c.txt", 1)
        .bytes();
    for edit in rest.chunks_exact(3) {
        let at = usize::from(u16::from_le_bytes([edit[0], edit[1]])) % file.len();
        file[at] = edit[2];
    }
    every_reader(&file);
});
