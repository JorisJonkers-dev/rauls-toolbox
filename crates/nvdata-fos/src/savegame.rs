// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-formats
//! The header of a Fallout: New Vegas save (`.fos`): enough to list a save and read its plugin list. Read only and
//! bounded: nothing here allocates more than the limits below, and a short or damaged file is an error, never a
//! panic.
//!
//! **Unverified assumption.** The layout below is reconstructed from the community description of the Fallout 3
//! and New Vegas save format and from memory of MO2's save game reader. It has not been compared with a real save
//! and must be before anyone relies on it (the owner's machine, ADR-0002). The reader fails closed: a file that
//! does not match is reported as unreadable, and nothing is guessed. The layout, little endian:
//!
//! ```text
//! "FO3SAVEGAME"                                  11 bytes
//! u32 header size                                 (not used beyond the bound check)
//! u32 version  '|'
//! u32 width '|'  u32 height '|'  u32 save number '|'
//! string player name '|'   string title '|'   u32 level '|'   string location '|'   string play time '|'
//! width * height * 3 bytes of screenshot
//! u8 form version
//! u32 size of the plugin block
//! u8 plugin count
//! plugin count * ( string name '|' )
//! ```
//!
//! A `string` is a u16 length and that many bytes; `'|'` is the byte 0x7C.

use nvdata_text::decode;
use std::io::Read;
use std::path::Path;

/// The first bytes of a save.
pub const MAGIC: &[u8; 11] = b"FO3SAVEGAME";
/// The most of a save that is read: the header, the screenshot and the plugin block come first.
pub const MAX_READ: u64 = 16 * 1024 * 1024;
/// The largest width and height of the screenshot: the picture is only skipped, and one with both at the limit is
/// already three times as long as what is read.
const MAX_DIMENSION: u32 = 4096;
/// The longest text, in bytes. A choice of this reader, with much room for a name or a title; the length field could
/// ask for 16 times as much.
const MAX_STRING: u16 = 4096;

/// What a save header says.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SaveHeader {
    /// The format version field.
    pub version: u32,
    /// The save's own number.
    pub save_number: u32,
    /// The player's name.
    pub player: String,
    /// The player's level.
    pub level: u32,
    /// The plugins the save was made with, in order (masters first).
    pub plugins: Vec<String>,
}

/// Why a save header could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveError {
    /// The file ends inside the named part.
    Truncated(&'static str),
    /// The named part ends after the first [`MAX_READ`] bytes of the file, so it was not read whole.
    PastLimit(&'static str),
    /// It does not start with `FO3SAVEGAME`.
    BadMagic,
    /// The byte after a field is not the divider `|`.
    NoDivider {
        /// The field.
        after: &'static str,
        /// The offset of the byte.
        at: usize,
    },
    /// A size is larger than the reader accepts.
    TooLarge {
        /// What the size is of.
        what: &'static str,
        /// The offset of the size.
        at: usize,
        /// The largest that is accepted.
        limit: u32,
    },
    /// The file could not be opened or read.
    Io(String),
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveError::Truncated(part) => write!(f, "the file ends inside the {part}"),
            SaveError::BadMagic => f.write_str("not a Fallout save (no FO3SAVEGAME header)"),
            SaveError::PastLimit(part) => write!(
                f,
                "the {part} ends after the first {} MiB of the file, and no more is read",
                MAX_READ / (1024 * 1024)
            ),
            SaveError::NoDivider { after, at } => write!(
                f,
                "damaged header: expected the divider `|` after the {after}, at offset {at}"
            ),
            SaveError::TooLarge { what, at, limit } => write!(
                f,
                "damaged header: the {what}, at offset {at}, is over the limit of {limit}"
            ),
            SaveError::Io(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for SaveError {}

struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize, part: &'static str) -> Result<&'a [u8], SaveError> {
        let taken = self
            .at
            .checked_add(n)
            .and_then(|end| Some((end, self.bytes.get(self.at..end)?)));
        let Some((end, slice)) = taken else {
            // Exactly as many bytes as the limit are the start of a file (see `parse`), so they do not say that the file
            // ends there.
            let limited = u64::try_from(self.bytes.len()) == Ok(MAX_READ);
            return Err(if limited {
                SaveError::PastLimit(part)
            } else {
                SaveError::Truncated(part)
            });
        };
        self.at = end;
        Ok(slice)
    }
    fn u8(&mut self, part: &'static str) -> Result<u8, SaveError> {
        Ok(self.take(1, part)?[0])
    }
    fn u16(&mut self, part: &'static str) -> Result<u16, SaveError> {
        let b = self.take(2, part)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }
    fn u32(&mut self, part: &'static str) -> Result<u32, SaveError> {
        let b = self.take(4, part)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn divider(&mut self, after: &'static str) -> Result<(), SaveError> {
        let at = self.at;
        if self.u8(after)? == b'|' {
            Ok(())
        } else {
            Err(SaveError::NoDivider { after, at })
        }
    }
    /// A number and the divider after it.
    fn number(&mut self, part: &'static str) -> Result<u32, SaveError> {
        let number = self.u32(part)?;
        self.divider(part)?;
        Ok(number)
    }
    /// The width or the height of the screenshot and the divider after it.
    fn dimension(&mut self, part: &'static str) -> Result<u32, SaveError> {
        let at = self.at;
        let pixels = self.number(part)?;
        if pixels > MAX_DIMENSION {
            return Err(SaveError::TooLarge {
                what: part,
                at,
                limit: MAX_DIMENSION,
            });
        }
        Ok(pixels)
    }
    /// A text and the divider after it.
    fn string(&mut self, part: &'static str) -> Result<String, SaveError> {
        let at = self.at;
        let len = self.u16(part)?;
        if len > MAX_STRING {
            return Err(SaveError::TooLarge {
                what: part,
                at,
                limit: u32::from(MAX_STRING),
            });
        }
        let text = decode(self.take(usize::from(len), part)?);
        self.divider(part)?;
        Ok(text)
    }
}

/// Read the header of the save in `bytes`: the whole file, or its first [`MAX_READ`] bytes.
///
/// # Errors
/// [`SaveError`] for a short, foreign or damaged file.
pub fn parse(bytes: &[u8]) -> Result<SaveHeader, SaveError> {
    let mut c = Cursor { bytes, at: 0 };
    if c.take(MAGIC.len(), "magic")
        .map_err(|_| SaveError::BadMagic)?
        != MAGIC
    {
        return Err(SaveError::BadMagic);
    }
    let _header_size = c.u32("header size")?;
    let version = c.number("version")?;
    let width = c.dimension("width of the screenshot")?;
    let height = c.dimension("height of the screenshot")?;
    let save_number = c.number("save number")?;
    let player = c.string("player name")?;
    let _title = c.string("title")?;
    let level = c.number("level")?;
    let _location = c.string("location")?;
    let _play_time = c.string("play time")?;
    // Both are within the limit, so this is at most 48 MiB.
    let shot =
        usize::try_from(width * height * 3).map_err(|_| SaveError::PastLimit("screenshot"))?;
    c.take(shot, "screenshot")?;
    let _form_version = c.u8("form version")?;
    let _block = c.u32("plugin block size")?;
    let count = c.u8("plugin count")?;
    let mut plugins = Vec::with_capacity(usize::from(count));
    for _ in 0..count {
        plugins.push(c.string("name of a plugin")?);
    }
    Ok(SaveHeader {
        version,
        save_number,
        player,
        level,
        plugins,
    })
}

/// Read the header of the save file at `path`, reading at most [`MAX_READ`] bytes of it.
///
/// # Errors
/// [`SaveError`] when the file cannot be read or its header cannot be understood.
pub fn read_header(path: &Path) -> Result<SaveHeader, SaveError> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(MAX_READ).read_to_end(&mut bytes))
        .map_err(|e| SaveError::Io(format!("{}: {e}", path.display())))?;
    parse(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::{covers, ids};
    use proptest::prelude::*;

    /// The bytes of a synthetic save in the assumed layout.
    fn synthetic(plugins: &[&str]) -> Vec<u8> {
        let s = |out: &mut Vec<u8>, text: &str| {
            out.extend_from_slice(&u16::try_from(text.len()).unwrap().to_le_bytes());
            out.extend_from_slice(text.as_bytes());
            out.push(b'|');
        };
        let mut b = MAGIC.to_vec();
        b.extend_from_slice(&0_u32.to_le_bytes());
        b.extend_from_slice(&48_u32.to_le_bytes());
        b.push(b'|');
        for n in [2_u32, 2, 7] {
            b.extend_from_slice(&n.to_le_bytes());
            b.push(b'|');
        }
        s(&mut b, "Courier");
        s(&mut b, "Title");
        b.extend_from_slice(&12_u32.to_le_bytes());
        b.push(b'|');
        s(&mut b, "Goodsprings");
        s(&mut b, "01.02.03");
        b.extend_from_slice(&[0; 12]);
        b.push(0x30);
        b.extend_from_slice(&0_u32.to_le_bytes());
        b.push(u8::try_from(plugins.len()).unwrap());
        for p in plugins {
            s(&mut b, p);
        }
        b
    }

    #[test]
    fn a_synthetic_save_is_read() {
        covers(&[ids::formats::data_files::SAVE_GAME]);
        let h = parse(&synthetic(&["FalloutNV.esm", "Mod.esp"])).unwrap();
        assert_eq!(h.player, "Courier");
        assert_eq!((h.save_number, h.level, h.version), (7, 12, 48));
        assert_eq!(h.plugins, ["FalloutNV.esm", "Mod.esp"]);
    }

    #[test]
    fn every_truncation_is_an_error_not_a_panic() {
        covers(&[ids::formats::data_files::SAVE_GAME]);
        let full = synthetic(&["FalloutNV.esm", "Mod.esp"]);
        for cut in 0..full.len() {
            assert!(parse(&full[..cut]).is_err(), "cut at {cut}");
        }
        assert!(parse(&full).is_ok());
    }

    #[test]
    fn foreign_and_damaged_files_are_refused() {
        assert_eq!(parse(b"hello"), Err(SaveError::BadMagic));
        let mut bad = synthetic(&["A.esm"]);
        bad[19] = b'#';
        assert!(matches!(parse(&bad), Err(SaveError::NoDivider { .. })));
    }

    #[test]
    fn a_missing_divider_names_its_field() {
        covers(&[ids::formats::data_files::SAVE_GAME]);
        let full = synthetic(&["A.esm", "B.esp"]);
        let mut fields = Vec::new();
        for at in (0..full.len()).filter(|at| full[*at] == b'|') {
            let mut bad = full.clone();
            bad[at] = b'#';
            match parse(&bad) {
                Err(SaveError::NoDivider { after, at: named }) if named == at => fields.push(after),
                other => panic!("the divider at {at}: {other:?}"),
            }
        }
        assert_eq!(
            fields,
            [
                "version",
                "width of the screenshot",
                "height of the screenshot",
                "save number",
                "player name",
                "title",
                "level",
                "location",
                "play time",
                "name of a plugin",
                "name of a plugin",
            ]
        );
        let error = SaveError::NoDivider {
            after: "level",
            at: 61,
        };
        assert_eq!(
            error.to_string(),
            "damaged header: expected the divider `|` after the level, at offset 61"
        );
    }

    /// The places of the width, the height and the length of the player's name.
    const WIDTH: usize = 20;
    const HEIGHT: usize = 25;
    const PLAYER: usize = 35;

    fn with_u32(mut bytes: Vec<u8>, at: usize, value: u32) -> Vec<u8> {
        bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
        bytes
    }

    #[test]
    fn a_picture_past_what_is_read_is_not_called_the_end_of_the_file() {
        covers(&[ids::formats::data_files::SAVE_GAME]);
        // 4 096 by 4 096 pixels are 48 MiB.
        let large = with_u32(synthetic(&["A.esm"]), WIDTH, MAX_DIMENSION);
        let large = with_u32(large, HEIGHT, MAX_DIMENSION);
        // The file does end inside it.
        assert_eq!(parse(&large), Err(SaveError::Truncated("screenshot")));
        // As much as is read of a longer file.
        let mut start = large;
        start.resize(usize::try_from(MAX_READ).unwrap(), 0);
        let error = parse(&start).unwrap_err();
        // A whole file that is longer than that does end inside it.
        start.push(0);
        assert_eq!(parse(&start), Err(SaveError::Truncated("screenshot")));
        assert_eq!(error, SaveError::PastLimit("screenshot"));
        assert_eq!(
            error.to_string(),
            "the screenshot ends after the first 16 MiB of the file, and no more is read"
        );
    }

    #[test]
    fn a_size_over_its_limit_names_the_field_the_place_and_the_limit() {
        covers(&[ids::formats::data_files::SAVE_GAME]);
        let error = |bytes: Vec<u8>| parse(&bytes).unwrap_err().to_string();
        assert_eq!(
            error(with_u32(synthetic(&[]), WIDTH, MAX_DIMENSION + 1)),
            "damaged header: the width of the screenshot, at offset 20, is over the limit of 4096"
        );
        assert_eq!(
            error(with_u32(synthetic(&[]), HEIGHT, u32::MAX)),
            "damaged header: the height of the screenshot, at offset 25, is over the limit of 4096"
        );
        let mut long = synthetic(&[]);
        long[PLAYER..PLAYER + 2].copy_from_slice(&(MAX_STRING + 1).to_le_bytes());
        assert_eq!(
            error(long),
            "damaged header: the player name, at offset 35, is over the limit of 4096"
        );
    }

    #[test]
    fn one_changed_bit_is_read_or_refused_without_the_names_in_the_file() {
        covers(&[ids::formats::data_files::SAVE_GAME]);
        let full = synthetic(&["Madeup.esm", "Other.esp"]);
        let mut refused = 0;
        for bit in 0..full.len() * 8 {
            let mut bytes = full.clone();
            bytes[bit / 8] ^= 1 << (bit % 8);
            let Err(error) = parse(&bytes) else { continue };
            refused += 1;
            let text = error.to_string();
            for name in ["Madeup", "Other", "Title", "Courier"] {
                assert!(!text.contains(name), "bit {bit}: {text}");
            }
        }
        // At least the eleven bytes at the start and the eleven dividers.
        assert!(refused >= 22 * 8, "{refused}");
    }

    proptest! {
        #[test]
        fn random_bytes_never_panic(bytes in proptest::collection::vec(any::<u8>(), 0..400)) {
            let _ = parse(&bytes);
            let mut with_magic = MAGIC.to_vec();
            with_magic.extend(bytes);
            let _ = parse(&with_magic);
        }
    }
}
