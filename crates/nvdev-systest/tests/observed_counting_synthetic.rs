// SPDX-License-Identifier: GPL-3.0-only
//! Test level T1 for the counting of the observation tests: the same functions the game-data lane runs on the
//! player's files, run on bytes built here. No game file is read.

#[path = "observed_counting/mod.rs"]
mod counting;

use std::collections::BTreeMap;
use std::io::Cursor;

use counting::{
    Walk, block_surface, bump, frame, full_chain, header_facts, raw_walk, read_directory,
    settings_classes,
};
use nvdata_bsa::sorter_index::synthetic_bsa;

fn record(sig: [u8; 4], data: &[u8], header: usize) -> Vec<u8> {
    let mut out = sig.to_vec();
    out.extend_from_slice(&u32::try_from(data.len()).unwrap().to_le_bytes());
    out.resize(header, 0);
    out.extend_from_slice(data);
    out
}

fn group(children: &[u8], header: usize) -> Vec<u8> {
    let mut out = b"GRUP".to_vec();
    out.extend_from_slice(
        &u32::try_from(header + children.len())
            .unwrap()
            .to_le_bytes(),
    );
    out.resize(header, 0);
    out.extend_from_slice(children);
    out
}

fn plugin(header: usize) -> Vec<u8> {
    let mut bytes = record(*b"TES4", &[1, 2, 3, 4, 5, 6], header);
    let inner = [
        record(*b"WEAP", &[9; 10], header),
        record(*b"WEAP", &[], header),
    ]
    .concat();
    bytes.extend(group(&inner, header));
    bytes
}

#[test]
fn a_walk_with_the_right_header_sizes_tiles_a_plugin_and_counts_its_items() {
    let bytes = plugin(24);
    let mut seen = Walk::default();
    assert!(raw_walk(&bytes, 0, bytes.len(), 24, 24, 0, &mut seen));
    assert_eq!((seen.records, seen.groups), (3, 1));
}

#[test]
fn a_walk_with_a_wrong_header_size_does_not_tile_the_same_plugin() {
    let bytes = plugin(24);
    for (record_header, group_header) in [(20, 20), (20, 24), (24, 20)] {
        let mut seen = Walk::default();
        assert!(
            !raw_walk(
                &bytes,
                0,
                bytes.len(),
                record_header,
                group_header,
                0,
                &mut seen
            ),
            "{record_header} and {group_header} must not tile"
        );
    }
}

#[test]
fn a_walk_tiles_a_plugin_written_with_20_byte_headers_only_with_20() {
    let bytes = plugin(20);
    let mut seen = Walk::default();
    assert!(raw_walk(&bytes, 0, bytes.len(), 20, 20, 0, &mut seen));
    assert!(!raw_walk(
        &bytes,
        0,
        bytes.len(),
        24,
        24,
        0,
        &mut Walk::default()
    ));
}

#[test]
fn a_walk_refuses_a_group_that_is_smaller_than_its_own_header() {
    let mut bytes = plugin(24);
    let at = bytes.len()
        - group(
            &[record(*b"WEAP", &[9; 10], 24), record(*b"WEAP", &[], 24)].concat(),
            24,
        )
        .len();
    bytes[at + 4..at + 8].copy_from_slice(&8_u32.to_le_bytes());
    assert!(!raw_walk(
        &bytes,
        0,
        bytes.len(),
        24,
        24,
        0,
        &mut Walk::default()
    ));
}

fn sub(sig: [u8; 4], size: u16, data: &[u8]) -> Vec<u8> {
    let mut out = sig.to_vec();
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(data);
    out
}

#[test]
fn subrecords_that_follow_one_another_tile_the_data() {
    let data = [sub(*b"EDID", 3, &[1, 2, 3]), sub(*b"DATA", 0, &[])].concat();
    assert_eq!(frame(&data), (2, 0, 0, true));
}

#[test]
fn an_extended_size_marker_is_counted_and_its_next_size_must_be_zero() {
    let big = vec![7_u8; 70_000];
    let mut data = sub(*b"XXXX", 4, &70_000_u32.to_le_bytes());
    data.extend(sub(*b"VHGT", 0, &big));
    data.extend(sub(*b"EDID", 1, &[1]));
    assert_eq!(frame(&data), (2, 1, 1, true));
    // The same marker followed by a subrecord whose own size is not zero.
    let mut wrong = sub(*b"XXXX", 4, &4_u32.to_le_bytes());
    wrong.extend(sub(*b"EDID", 4, &[1, 2, 3, 4]));
    let (_, extended, ok, _) = frame(&wrong);
    assert_eq!((extended, ok), (1, 0));
}

#[test]
fn subrecords_that_overrun_the_data_do_not_tile() {
    let mut data = sub(*b"EDID", 9, &[1, 2, 3]);
    data.truncate(9);
    assert!(!frame(&data).3);
}

#[test]
fn the_directory_of_a_synthetic_archive_is_counted_folder_by_folder() {
    let bytes = synthetic_bsa(
        104,
        &[
            ("meshes\\a", &["one.nif", "two.nif"][..]),
            ("textures", &["x.dds"][..]),
        ],
    );
    let dir = read_directory(&mut Cursor::new(&bytes), bytes.len() as u64).expect("a directory");
    assert_eq!(dir.header.version, 104);
    assert_eq!(dir.header.folders_at, 36);
    assert_eq!(dir.folders.len(), 2);
    assert_eq!(dir.names, ["one.nif", "two.nif", "x.dds"]);
    assert_eq!(dir.folders[0].name, "meshes\\a");
    assert_eq!(dir.folders[0].records.len(), 2);
    assert!(dir.folders.iter().all(|f| f.block_where_record_says));
    assert_eq!(
        dir.folder_name_bytes,
        u64::from(dir.header.folder_names_len)
    );
}

#[test]
fn a_directory_that_runs_past_the_file_is_refused() {
    let bytes = synthetic_bsa(104, &[("a", &["b.nif"][..])]);
    assert!(read_directory(&mut Cursor::new(&bytes[..60]), 60).is_none());
    assert!(read_directory(&mut Cursor::new(&bytes[..20]), 20).is_none());
}

fn dds(width: u32, height: u32, mips: u32, four_cc: [u8; 4], block: usize, cube: bool) -> Vec<u8> {
    let mut head = vec![0_u8; 128];
    head[0..4].copy_from_slice(b"DDS ");
    head[4..8].copy_from_slice(&124_u32.to_le_bytes());
    head[8..12].copy_from_slice(&0x0002_1007_u32.to_le_bytes());
    head[12..16].copy_from_slice(&height.to_le_bytes());
    head[16..20].copy_from_slice(&width.to_le_bytes());
    head[28..32].copy_from_slice(&mips.to_le_bytes());
    head[76..80].copy_from_slice(&32_u32.to_le_bytes());
    head[80..84].copy_from_slice(&4_u32.to_le_bytes());
    head[84..88].copy_from_slice(&four_cc);
    if cube {
        head[112..116].copy_from_slice(&0xFE00_u32.to_le_bytes());
    }
    let surfaces = if cube { 6 } else { 1 };
    let size: u64 = (0..mips)
        .map(|l| block_surface((width >> l).max(1), (height >> l).max(1), block as u64))
        .sum::<u64>()
        * surfaces;
    head.resize(128 + usize::try_from(size).unwrap(), 0);
    head
}

#[test]
fn a_full_chain_dxt1_texture_is_counted_as_such() {
    let mut table = BTreeMap::new();
    header_facts(&dds(64, 32, 7, *b"DXT1", 8, false), false, &mut table);
    assert_eq!(table["pixel_format.fourcc.DXT1"], 1);
    assert_eq!(table["mips.full_chain"], 1);
    assert_eq!(
        table["data_length_against_the_surfaces_of_the_header.equal"],
        1
    );
    assert_eq!(table["cube_map.false"], 1);
    assert_eq!(table["sides.block_compressed.both_powers_of_two.true"], 1);
    assert_eq!(table["sides.equal.false"], 1);
}

#[test]
fn a_short_chain_a_cube_map_and_a_cut_file_are_told_apart() {
    let mut table = BTreeMap::new();
    header_facts(&dds(64, 64, 3, *b"DXT5", 16, false), false, &mut table);
    assert_eq!(table["mips.shorter_than_full_chain"], 1);
    assert_eq!(table["mips.levels_short_of_full_chain.4"], 1);
    let mut cube = BTreeMap::new();
    header_facts(&dds(16, 16, 5, *b"DXT1", 8, true), false, &mut cube);
    assert_eq!(cube["cube_map.true"], 1);
    assert_eq!(cube["cube_map.pixel_format.fourcc.DXT1"], 1);
    let mut cut = dds(16, 16, 5, *b"DXT1", 8, false);
    cut.truncate(140);
    let mut short = BTreeMap::new();
    header_facts(&cut, false, &mut short);
    assert_eq!(
        short["data_length_against_the_surfaces_of_the_header.shorter"],
        1
    );
}

#[test]
fn a_texture_without_a_mip_count_flag_is_counted_by_where_it_lives() {
    let mut bytes = dds(8, 8, 1, *b"DXT1", 8, false);
    bytes[8..12].copy_from_slice(&0x0000_1007_u32.to_le_bytes());
    let mut table = BTreeMap::new();
    header_facts(&bytes, true, &mut table);
    assert_eq!(table["mips.mip_count_flag_absent"], 1);
    assert_eq!(
        table["mips.absent.texture_is_under_the_interface_folder.true"],
        1
    );
}

#[test]
fn bytes_that_are_not_a_texture_are_counted_as_that() {
    let mut table = BTreeMap::new();
    header_facts(&[0; 16], false, &mut table);
    header_facts(&[b'X'; 200], false, &mut table);
    assert_eq!(table["not_a_dds_header"], 2);
}

#[test]
fn the_full_chain_stops_at_one_pixel_on_the_longer_side() {
    assert_eq!(full_chain(1, 1), 1);
    assert_eq!(full_chain(256, 256), 9);
    assert_eq!(full_chain(512, 4), 10);
    assert_eq!(block_surface(1, 1, 8), 8);
    assert_eq!(block_surface(8, 4, 16), 32);
}

#[test]
fn the_words_of_a_settings_file_are_put_in_classes_and_never_quoted() {
    let mut data = Vec::new();
    for word in [4_i32, 0, 2, -3, 70_000, 0x3fa0_0000] {
        data.extend_from_slice(&word.to_le_bytes());
    }
    let mut table = BTreeMap::new();
    settings_classes(&data, &mut table);
    assert_eq!(table["dlodsettings.word_0.equals_4"], 1);
    assert_eq!(table["dlodsettings.word_1.zero"], 1);
    assert_eq!(table["dlodsettings.word_3.negative_whole_number"], 1);
    assert_eq!(table["dlodsettings.word_5.float_with_a_fraction"], 1);
    assert_eq!(table.len(), 6);
}

#[test]
fn bump_adds_one_each_time() {
    let mut table = BTreeMap::new();
    bump(&mut table, "a");
    bump(&mut table, String::from("a"));
    assert_eq!(table["a"], 2);
}
