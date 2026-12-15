// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! Unit tests of the pure part of `env`.

use super::*;
use loot_testkit::{covers, ids};

#[test]
fn crc32_matches_the_standard_check_value() {
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(crc32(b""), 0);
}

#[test]
fn plugins_txt_active_only_style() {
    covers(&[ids::load_order::input::PLUGINS_TXT_ACTIVE]);
    let slots = parse_plugins_txt("# header\r\nA.esm\r\n\r\nB.esp\r\n");
    assert_eq!(slots.len(), 2);
    assert!(slots.iter().all(|slot| slot.active));
}

#[test]
fn plugins_txt_starred_style() {
    covers(&[ids::load_order::input::PLUGINS_TXT_STAR]);
    let slots = parse_plugins_txt("*A.esm\n B.esp\n*C.esp\n");
    let flags: Vec<bool> = slots.iter().map(|slot| slot.active).collect();
    assert_eq!(flags, [true, false, true]);
    assert_eq!(slots[0].name, "A.esm");
}

fn slot(name: &str, active: bool) -> Slot {
    Slot {
        name: name.into(),
        active,
    }
}

fn reference_crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

#[test]
fn crc32_matches_a_bitwise_reference_on_known_inputs() {
    for input in [
        &b"a"[..],
        b"abc",
        b"The quick brown fox jumps over the lazy dog",
        &[0; 1000],
        &[0xFF; 257],
    ] {
        assert_eq!(crc32(input), reference_crc32(input));
    }
    assert_eq!(
        crc32(b"The quick brown fox jumps over the lazy dog"),
        0x414F_A339
    );
}

#[test]
fn plugins_txt_skips_comments_and_blank_lines_and_trims() {
    let slots = parse_plugins_txt("# comment\n\n  A.esm  \r\n\t\nB.esp\n");
    let names: Vec<&str> = slots.iter().map(|slot| slot.name.as_str()).collect();
    assert_eq!(names, ["A.esm", "B.esp"]);
    assert_eq!(parse_plugins_txt(""), []);
    assert_eq!(parse_plugins_txt("# only\n# comments\n"), []);
}

#[test]
fn plugins_txt_keeps_the_order_and_the_star_marks_active_only_in_the_star_style() {
    let slots = parse_plugins_txt("*B.esp\n*A.esp\nC.esp\n");
    assert_eq!(
        slots,
        [
            slot("B.esp", true),
            slot("A.esp", true),
            slot("C.esp", false)
        ]
    );
    let slots = parse_plugins_txt("* Spaced.esp\n");
    assert_eq!(slots, [slot("Spaced.esp", true)]);
}
