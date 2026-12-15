// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! Unit tests of the walk of the resource directory and of the offsets it computes, which `inspect` and
//! `version_block` share, over synthetic trees built here, no game files.

use super::*;

/// A resource tree in a `Vec`, read the way `version_block` reads the file.
fn walk(tree: &[u8], size: u32) -> Result<Option<(u32, u32)>, &'static str> {
    find_version_entry(
        &mut |at, len| {
            let at = usize::try_from(at).map_err(|_| BROKEN_RESOURCE_DIRECTORY)?;
            tree.get(at..at + len)
                .map(<[u8]>::to_vec)
                .ok_or(BROKEN_RESOURCE_DIRECTORY)
        },
        size,
    )
}

fn section(virtual_address: u32, size: u32, raw_offset: u32) -> Section {
    Section {
        virtual_address,
        size,
        raw_offset,
    }
}

fn table(entries: &[(u32, u32)]) -> Vec<u8> {
    let mut out = vec![0; 12];
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&u16::try_from(entries.len()).expect("few").to_le_bytes());
    for (id, target) in entries {
        out.extend_from_slice(&id.to_le_bytes());
        out.extend_from_slice(&target.to_le_bytes());
    }
    out
}

fn leaf(rva: u32, size: u32) -> Vec<u8> {
    let mut out = rva.to_le_bytes().to_vec();
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&[0; 8]);
    out
}

#[test]
fn the_walk_takes_the_first_version_leaf_as_the_interpreter_does() {
    const T: u32 = 0x8000_0000;
    // root @0: icon (id 3) then RT_VERSION -> names @32; names: a data entry (skipped), then a table @56;
    // languages: a table (skipped), then a data entry @80; a second data entry @96 is never looked at.
    let mut tree = table(&[(3, T + 200), (16, T + 32)]); // 32 bytes
    tree.extend(table(&[(1, 40), (2, T + 56)])); // @32, 32 bytes
    tree.extend(table(&[(7, T + 200), (9, 80)])); // @64 ... see below
    let mut padded = tree.clone();
    padded.resize(256, 0);
    // fix the offsets: names table is at 32, its second entry points at 64, the languages table
    padded[32 + 16 + 8 + 4..32 + 16 + 8 + 8].copy_from_slice(&(T + 64).to_le_bytes());
    padded[64 + 16 + 8 + 4..64 + 16 + 8 + 8].copy_from_slice(&96u32.to_le_bytes());
    padded[96..112].copy_from_slice(&leaf(0x1234, 0x40));
    assert_eq!(walk(&padded, 256), Ok(Some((0x1234, 0x40))));
}

#[test]
fn the_walk_bounds_tables_entries_and_offsets() {
    const T: u32 = 0x8000_0000;
    assert_eq!(walk(&table(&[(5, 0)]), 1000), Ok(None), "no RT_VERSION");
    let wide = table(&vec![(1, 0); usize::from(MAX_TABLE_ENTRIES) + 1]);
    assert!(walk(&wide, 100_000).is_err(), "too many entries");
    assert!(
        walk(&table(&[(16, T + 5000)]), 64).is_err(),
        "table beyond the directory"
    );
    // A tree that points every entry back at the root is cut by the table budget.
    // (the depth is fixed at three, so two entries are cheap; ten make a hundred tables)
    assert!(walk(&table(&[(16, T), (16, T)]), 4096).is_ok());
    let looping = table(&[(16, T); 10]);
    assert_eq!(
        walk(&looping, 4096),
        Err("too many resource directory tables")
    );
    assert!(walk(&[], 0).is_err() || walk(&[], 0) == Ok(None));
}

#[test]
fn offsets_are_computed_in_64_bits() {
    let sections = [section(0x1000, 0x500, 0x200)];
    assert_eq!(locate(&sections, 0x1010, 0x20, 0x10000), Ok(Some(0x210)));
    assert_eq!(locate(&sections, u32::MAX, 0x20, 0x10000), Ok(None));
    assert_eq!(locate(&sections, 0x1000, u32::MAX, 0x10000), Ok(None));
    assert_eq!(
        locate(&sections, 0x1000, 0x20, 0x100),
        Err("data is cut off by the end of the file")
    );
    let high = [section(u32::MAX - 10, 100, u32::MAX)];
    assert_eq!(
        locate(&high, u32::MAX - 5, 4, u64::MAX),
        Ok(Some(u64::from(u32::MAX) + 5))
    );
}
