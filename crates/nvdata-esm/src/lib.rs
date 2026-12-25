// SPDX-License-Identifier: GPL-3.0-only

//! Reader and writer for the plugin container of an ESM or ESP file: the header ([`read_header`]), and the whole file
//! as records, groups and subrecords ([`Plugin`], [`container`]) with compressed record bodies and a writer that gives
//! the bytes back.
//!
//! The header reader takes a few kilobytes; the container reader takes the whole file as bytes and never opens a file
//! (a caller maps or reads it). Form ids are the file's own ([`nvdata_resolve::RawFormId`]); resolving them is the
//! caller's job through a `MasterMap`.
//!
//! # Layout
//!
//! The facts below come from public format documentation and are tagged as the copyright
//! rules require.
//!
//! - A plugin starts with one record of type `TES4`. `[documented: fopdoc, "Plugin File
//!   Format", https://tes5edit.github.io/fopdoc/]`
//! - A record header is 24 bytes: type (4 bytes), data size (u32), flags (u32), form id (u32),
//!   revision (u32), version (u16), unknown (u16). All integers are little-endian.
//!   `[documented: fopdoc, "Records"]`
//! - Flag bit `0x1` on the header record marks a master file. `[documented: fopdoc, "TES4"]`
//! - The record's data is a list of fields: type (4 bytes), data size (u16), data.
//!   `[documented: fopdoc, "Fields"]`
//! - Field `HEDR` holds a version (f32), the number of records (u32) and the next object id
//!   (u32). Each `MAST` field holds one master file name, ended by a zero byte, in load order.
//!   `[documented: fopdoc, "TES4"]`
//! - Names are stored in a single-byte encoding. The reader keeps the bytes and the caller picks the text view
//!   ([`Encoding`]); the plugins of the game are Windows-1252, which `[hypothesis]` (read from the loot and
//!   `esplugin` readers, not yet confirmed by observation). The README of this crate says who picks which.
//! - A subrecord `XXXX` holds the real size (u32) of the subrecord after it, for a field that is longer than 65 535
//!   bytes. `[hypothesis]`

#![forbid(unsafe_code)]

pub mod container;
pub mod header;
pub mod lod_stub;
pub mod loot_records;
pub mod plugin;
pub mod script_units;
pub mod scripts;
pub mod synthetic;

use std::fmt;

pub use plugin::{Counts, HeaderExtras, Plugin};

pub use header::{
    FLAG_ESL, FLAG_ESM, FLAG_LOCALIZED, MAX_HEADER_DATA, RECORD_HEADER_SIZE, Rules,
    header_data_size, read_header_from,
};

/// How the bytes of a name or a text in a plugin are shown as text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    /// UTF-8, bytes that are not valid replaced by U+FFFD. For files that a tool of this repository wrote.
    Utf8Lossy,
    /// Windows-1252, every byte a character: how the game's own plugins are read.
    Windows1252,
}

impl Encoding {
    /// The text for `bytes`.
    #[must_use]
    pub fn decode(self, bytes: &[u8]) -> String {
        match self {
            Self::Utf8Lossy => String::from_utf8_lossy(bytes).into_owned(),
            Self::Windows1252 => header::windows_1252(bytes),
        }
    }
}

/// What the header of a plugin file says. Text fields are the bytes the file holds, up to the first zero.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PluginHeader {
    /// Record flags.
    pub flags: u32,
    /// Form version from the record header (the version-control info is not kept).
    pub form_version: u16,
    /// `HEDR` version float, if the subrecord was present.
    pub version: Option<f32>,
    /// `HEDR` record count, if the subrecord was present and whole. [`read_header`] always has it.
    pub record_count: Option<u32>,
    /// Author (`CNAM`).
    pub author: Option<Vec<u8>>,
    /// Description (`SNAM`).
    pub description: Option<Vec<u8>>,
    /// The names of the plugin's masters, in order.
    pub masters: Vec<Vec<u8>>,
}

impl PluginHeader {
    /// True when the ESM flag is set.
    #[must_use]
    pub const fn is_master(&self) -> bool {
        self.flags & FLAG_ESM != 0
    }

    /// True when the ESL flag is set.
    #[must_use]
    pub const fn is_light(&self) -> bool {
        self.flags & FLAG_ESL != 0
    }

    /// The master names as text.
    #[must_use]
    pub fn master_names(&self, encoding: Encoding) -> Vec<String> {
        self.masters
            .iter()
            .map(|name| encoding.decode(name))
            .collect()
    }

    /// The author as text.
    #[must_use]
    pub fn author_text(&self, encoding: Encoding) -> Option<String> {
        self.author.as_deref().map(|bytes| encoding.decode(bytes))
    }

    /// The description as text.
    #[must_use]
    pub fn description_text(&self, encoding: Encoding) -> Option<String> {
        self.description
            .as_deref()
            .map(|bytes| encoding.decode(bytes))
    }
}

/// Why a file could not be read as a plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderError {
    /// The file does not start with a header record.
    NotAPlugin,
    /// The file ends before the header record does, or (with [`Rules::refuse_cut_field`]) a field is cut.
    Truncated,
    /// The header record says that it is larger than [`MAX_HEADER_DATA`].
    TooLarge,
    /// The header record has no `HEDR` field, or the field is too short (with [`Rules::require_hedr`]).
    MissingHeaderField,
}

impl fmt::Display for HeaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotAPlugin => "the file does not start with a plugin header record",
            Self::Truncated => "the file ends inside its header record",
            Self::TooLarge => {
                return write!(
                    f,
                    "the header record says that it is larger than {MAX_HEADER_DATA} bytes, the most that is read"
                );
            }
            Self::MissingHeaderField => "the header record has no usable HEDR field",
        })
    }
}

impl std::error::Error for HeaderError {}

/// Reads the header of a plugin from the start of its bytes, [`Rules::STRICT`]: a header with no `HEDR` field and a
/// header whose size ends inside a field are errors.
///
/// Only the header record is looked at, so the first few kilobytes of a file are enough.
///
/// # Errors
///
/// Returns a [`HeaderError`] when the bytes are not a plugin or the header record is cut short
/// or incomplete. Input is untrusted: no input makes this function panic.
pub fn read_header(bytes: &[u8]) -> Result<PluginHeader, HeaderError> {
    read_header_with(bytes, Rules::STRICT)
}

/// [`read_header`] with the choice of what to do with the two structural faults of a header.
///
/// # Errors
///
/// As [`read_header`], for the faults `rules` refuse.
pub fn read_header_with(bytes: &[u8], rules: Rules) -> Result<PluginHeader, HeaderError> {
    header::parse(bytes, rules)
}

/// Check that every master named by a plugin that is also in `plugins` loads before it (names compared without
/// regard to case). `plugins` is in load order, as `(name, master names)`.
///
/// # Errors
/// A message naming the plugin and the master that loads too late.
pub fn check_master_order(plugins: &[(String, Vec<String>)]) -> Result<(), String> {
    for (i, (name, masters)) in plugins.iter().enumerate() {
        for master in masters {
            let later = plugins[i..]
                .iter()
                .any(|(other, _)| other.eq_ignore_ascii_case(master));
            if later {
                return Err(format!(
                    "plugin {name} loads before its master {master}: masters must come first"
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin::PluginBuilder;
    use nvdata_testkit::{covers, ids};

    use super::*;

    #[test]
    fn reads_a_generated_plugin() {
        let bytes = PluginBuilder::new()
            .master_flag(true)
            .record_count(7)
            .master("MadeUpBase.esm")
            .master("MadeUpPatch.esp")
            .build();
        let header = read_header(&bytes).unwrap();
        assert!(header.is_master());
        assert_eq!(header.record_count, Some(7));
        assert_eq!(
            header.master_names(Encoding::Utf8Lossy),
            ["MadeUpBase.esm", "MadeUpPatch.esp"]
        );
    }

    #[test]
    fn a_plugin_without_the_flag_is_not_a_master() {
        let header = read_header(&PluginBuilder::new().build()).unwrap();
        assert!(!header.is_master());
        assert_eq!(header.masters, Vec::<Vec<u8>>::new());
    }

    #[test]
    fn other_files_and_cut_files_are_refused_without_a_panic() {
        assert_eq!(read_header(b""), Err(HeaderError::NotAPlugin));
        assert_eq!(
            read_header(b"not a plugin at all, just text."),
            Err(HeaderError::NotAPlugin)
        );
        let bytes = PluginBuilder::new().master("MadeUpBase.esm").build();
        for cut in 4..bytes.len() {
            assert_eq!(
                read_header(&bytes[..cut]),
                Err(HeaderError::Truncated),
                "cut at {cut}"
            );
        }
    }

    #[test]
    fn a_header_record_without_its_header_field_is_refused() {
        let mut bytes = b"TES4".to_vec();
        bytes.extend_from_slice(&[0; 20]);
        assert_eq!(read_header(&bytes), Err(HeaderError::MissingHeaderField));
    }

    #[test]
    fn masters_are_read_in_header_order() {
        covers(&[ids::formats::plugins::PLUGIN_HEADER_MASTERS]);
        let bytes = PluginBuilder::new().master("A.esm").master("B.esm").build();
        let header = read_header(&bytes).unwrap();
        assert_eq!(
            header.master_names(Encoding::Windows1252),
            ["A.esm", "B.esm"]
        );
    }

    #[test]
    fn text_is_not_a_plugin() {
        assert!(read_header(b"just some text, not a plugin").is_err());
    }

    #[test]
    fn the_encoding_is_the_callers_choice_and_the_bytes_are_kept() {
        // The testkit writes UTF-8; the game's plugins are Windows-1252. The bytes are the same either way.
        let utf8 = PluginBuilder::new().master("Caf\u{e9}.esm").build();
        let header = read_header(&utf8).unwrap();
        assert_eq!(header.masters, [b"Caf\xC3\xA9.esm".to_vec()]);
        assert_eq!(header.master_names(Encoding::Utf8Lossy), ["Caf\u{e9}.esm"]);
        assert_eq!(
            header.master_names(Encoding::Windows1252),
            ["Caf\u{c3}\u{a9}.esm"]
        );
        let mut latin = PluginBuilder::new().master("AAAA.esm").build();
        let at = latin.windows(4).position(|w| w == b"AAAA").unwrap();
        latin[at] = 0xE9;
        let header = read_header(&latin).unwrap();
        assert_eq!(
            header.master_names(Encoding::Utf8Lossy),
            ["\u{fffd}AAA.esm"]
        );
        assert_eq!(
            header.master_names(Encoding::Windows1252),
            ["\u{e9}AAA.esm"]
        );
    }

    #[test]
    fn the_text_fields_come_with_the_header() {
        let bytes = synthetic::synthetic_plugin(FLAG_ESL, &["A.esm"], Some("About this"));
        let header = read_header(&bytes).unwrap();
        assert!(header.is_light() && !header.is_master());
        assert_eq!(
            header.author_text(Encoding::Windows1252).as_deref(),
            Some("tester")
        );
        assert_eq!(
            header.description_text(Encoding::Windows1252).as_deref(),
            Some("About this")
        );
        assert!((header.version.unwrap() - 1.34).abs() < 1e-6);
        assert_eq!(header.form_version, 15);
    }

    #[test]
    fn the_rules_decide_what_a_header_with_no_hedr_is() {
        let mut bytes = PluginBuilder::new().master("A.esm").build();
        let at = bytes.windows(4).position(|w| w == b"HEDR").unwrap();
        bytes[at..at + 4].copy_from_slice(b"HEDX");
        assert_eq!(read_header(&bytes), Err(HeaderError::MissingHeaderField));
        let header = read_header_with(&bytes, Rules::TOLERANT).unwrap();
        assert_eq!(header.record_count, None);
        assert_eq!(header.master_names(Encoding::Utf8Lossy), ["A.esm"]);
    }

    fn masters(names: &[&str]) -> Vec<(String, Vec<String>)> {
        names
            .iter()
            .map(|name| ((*name).to_owned(), Vec::new()))
            .collect()
    }

    #[test]
    fn a_master_after_its_dependent_is_an_error() {
        covers(&[ids::formats::plugins::PLUGIN_HEADER_MASTERS]);
        let mut list = masters(&["Patch.esp", "Base.esm"]);
        list[0].1.push("base.esm".to_owned());
        let err = check_master_order(&list).unwrap_err();
        assert!(
            err.contains("Patch.esp") && err.contains("base.esm"),
            "{err}"
        );
    }

    #[test]
    fn masters_first_is_accepted_and_an_absent_master_is_left_to_the_caller() {
        let mut list = masters(&["Base.esm", "Patch.esp"]);
        list[1].1 = vec!["Base.esm".to_owned(), "Gone.esm".to_owned()];
        assert!(check_master_order(&list).is_ok());
    }
}
