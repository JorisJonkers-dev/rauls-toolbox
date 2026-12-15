// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! The load order that conditions and rules are evaluated against: its slots, the `plugins.txt` that lists them, a
//! checksum, and [`LoadOrderEnv`], the seam through which [`crate::check`] and [`crate::validate`] ask what is
//! installed. The file-system implementation (`FsEnv`) lives in `loot-api`.
//!
//! Paths in metadata are relative to the `Data` directory and are matched case-insensitively
//! (the game's file system is, a Linux one is not).

use crate::condition::Env;

/// One line of the plugin list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    /// Plugin file name as written.
    pub name: String,
    /// Whether the plugin is active.
    pub active: bool,
}

/// Parse a `plugins.txt`. Blank lines and `#` comments are skipped. When any line starts with
/// `*`, only starred lines are active (the `*` style); otherwise every listed plugin is
/// active (the active-only style MO2 writes for New Vegas). The list order is the load order.
#[must_use]
pub fn parse_plugins_txt(text: &str) -> Vec<Slot> {
    let lines: Vec<&str> = text
        .split('\n')
        .map(|line| line.trim_end_matches('\r').trim())
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let starred = lines.iter().any(|line| line.starts_with('*'));
    lines
        .iter()
        .map(|line| match line.strip_prefix('*') {
            Some(name) => Slot {
                name: name.trim().to_string(),
                active: true,
            },
            None => Slot {
                name: (*line).to_string(),
                active: !starred,
            },
        })
        .collect()
}

#[allow(clippy::cast_possible_truncation)]
const fn crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut index = 0;
    while index < 256 {
        let mut value = index as u32; // index < 256
        let mut bit = 0;
        while bit < 8 {
            value = if value & 1 != 0 {
                0xEDB8_8320 ^ (value >> 1)
            } else {
                value >> 1
            };
            bit += 1;
        }
        table[index] = value;
        index += 1;
    }
    table
}

/// Slicing-by-8 tables: `CRC_TABLES[k][b]` is the CRC of byte `b` followed by `k` zero bytes.
const fn crc_tables() -> [[u32; 256]; 8] {
    let mut tables = [[0u32; 256]; 8];
    tables[0] = crc_table();
    let mut k = 1;
    while k < 8 {
        let mut index = 0;
        while index < 256 {
            let previous = tables[k - 1][index];
            tables[k][index] = (previous >> 8) ^ tables[0][(previous & 0xFF) as usize];
            index += 1;
        }
        k += 1;
    }
    tables
}

static CRC_TABLES: [[u32; 256]; 8] = crc_tables();

/// Continue a CRC-32 (in its inverted running form) over `bytes`, eight bytes per step.
#[must_use]
pub fn crc32_update(mut crc: u32, bytes: &[u8]) -> u32 {
    let t = &CRC_TABLES;
    let (chunks, rest) = bytes.as_chunks::<8>();
    for chunk in chunks {
        let low = crc ^ u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        let high = u32::from_le_bytes([chunk[4], chunk[5], chunk[6], chunk[7]]);
        let [l0, l1, l2, l3] = low.to_le_bytes();
        let [h0, h1, h2, h3] = high.to_le_bytes();
        crc = t[7][usize::from(l0)]
            ^ t[6][usize::from(l1)]
            ^ t[5][usize::from(l2)]
            ^ t[4][usize::from(l3)]
            ^ t[3][usize::from(h0)]
            ^ t[2][usize::from(h1)]
            ^ t[1][usize::from(h2)]
            ^ t[0][usize::from(h3)];
    }
    for &byte in rest {
        crc = t[0][usize::from(crc.to_le_bytes()[0] ^ byte)] ^ (crc >> 8);
    }
    crc
}

/// CRC-32 (IEEE, as used by zip and by LOOT's file checksums) of `bytes`.
#[must_use]
pub fn crc32(bytes: &[u8]) -> u32 {
    !crc32_update(!0, bytes)
}

/// What [`crate::check`] and [`crate::validate`] need to know of a load order and of the `Data` directory it is
/// installed in, on top of what conditions ask ([`Env`]). `loot-api` implements it over the files on disk.
pub trait LoadOrderEnv: Env {
    /// The load order.
    fn slots(&self) -> &[Slot];
    /// Position of `name` in the load order, case-insensitively.
    fn position(&self, name: &str) -> Option<usize>;
    /// True when `name` is installed in the `Data` directory.
    fn installed(&self, name: &str) -> bool;
    /// True when `name` is in the plugin list, active, and installed.
    fn is_active(&self, name: &str) -> bool;
    /// The text of the file at the `/`-separated path `relative` under `Data`, at most `limit` bytes of it; `None`
    /// when the file is missing or cannot be read as text.
    fn data_text(&self, relative: &str, limit: u64) -> Option<String>;
}

#[cfg(test)]
#[path = "env_tests.rs"]
mod tests;
