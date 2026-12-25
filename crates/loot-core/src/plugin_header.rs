// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: loot-rs/loot-rs
//! The header of a plugin as loot reads it: the bytes are read by `nvdata_esm` (the walk of the `TES4` record, with
//! [`Rules::TOLERANT`]), and this module gives them the form the rules of loot use: the texts decoded as
//! Windows-1252, and the three sentences loot has always given for a header that cannot be read.
//!
//! Nothing here opens a file: [`read_header_from`] takes a reader, which `loot-api` opens.

use nvdata_esm::{
    Encoding, FLAG_ESL, FLAG_ESM, HeaderError, RECORD_HEADER_SIZE, Rules, header,
    read_header_from as read_bytes,
};
use std::fmt;
use std::io::{self, Read};

/// The parts of a plugin header the load order needs.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct PluginHeader {
    /// Record flags.
    pub flags: u32,
    /// Form version from the record header (the version-control info is not kept).
    pub form_version: u16,
    /// `HEDR` version float, if the subrecord was present.
    pub version: Option<f32>,
    /// `HEDR` record count.
    pub record_count: Option<u32>,
    /// Author (`CNAM`).
    pub author: Option<String>,
    /// Description (`SNAM`).
    pub description: Option<String>,
    /// Master file names in the order the plugin lists them.
    pub masters: Vec<String>,
}

impl PluginHeader {
    /// The header as loot reads it, from what the reader of the data crate found: texts in Windows-1252.
    #[must_use]
    pub fn from_raw(raw: &nvdata_esm::PluginHeader) -> Self {
        let encoding = Encoding::Windows1252;
        Self {
            flags: raw.flags,
            form_version: raw.form_version,
            version: raw.version,
            record_count: raw.record_count,
            author: raw.author_text(encoding),
            description: raw.description_text(encoding),
            masters: raw.master_names(encoding),
        }
    }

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
}

/// What can be wrong with a plugin header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginError {
    /// Fewer bytes than a record header.
    TooShort,
    /// The first record is not `TES4`.
    BadMagic([u8; 4]),
    /// The declared data size runs past the end of the input or past `MAX_HEADER_DATA`.
    Truncated,
}

impl fmt::Display for PluginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort => write!(f, "file is shorter than a record header"),
            Self::BadMagic(magic) => write!(
                f,
                "first record is {:?}, expected \"TES4\"",
                String::from_utf8_lossy(magic)
            ),
            Self::Truncated => write!(f, "header record data is truncated or implausibly large"),
        }
    }
}

impl std::error::Error for PluginError {}

/// The fault loot names for `error`, given the first bytes of the file (at most a record header of them) and
/// whether the file ends before a record header does.
fn fault(error: HeaderError, start: &[u8]) -> PluginError {
    if start.len() < RECORD_HEADER_SIZE {
        return PluginError::TooShort;
    }
    match error {
        HeaderError::NotAPlugin => PluginError::BadMagic([start[0], start[1], start[2], start[3]]),
        // Rules::TOLERANT never says the header field is missing.
        HeaderError::Truncated | HeaderError::TooLarge | HeaderError::MissingHeaderField => {
            PluginError::Truncated
        }
    }
}

/// Number of header-data bytes announced by the first 24 bytes of a plugin.
///
/// # Errors
/// Returns [`PluginError`] when the bytes are not a `TES4` record header or the size is implausible.
pub fn header_data_size(record_header: &[u8]) -> Result<usize, PluginError> {
    header::header_data_size(record_header).map_err(|error| fault(error, record_header))
}

/// Parse the header from the start of a plugin file's bytes.
///
/// Subrecords that run past the header data end the walk; whatever was read before is kept.
///
/// # Errors
/// Returns [`PluginError`] when the bytes do not start with a complete `TES4` record.
pub fn parse_header(bytes: &[u8]) -> Result<PluginHeader, PluginError> {
    nvdata_esm::read_header_with(bytes, Rules::TOLERANT)
        .map(|raw| PluginHeader::from_raw(&raw))
        .map_err(|error| fault(error, bytes))
}

/// A reader that remembers the first bytes it hands out, to say what was wrong with a header that is refused.
struct Head<R> {
    inner: R,
    start: Vec<u8>,
}

impl<R: Read> Read for Head<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let read = self.inner.read(buffer)?;
        let room = RECORD_HEADER_SIZE.saturating_sub(self.start.len());
        self.start.extend_from_slice(&buffer[..read.min(room)]);
        Ok(read)
    }
}

/// Read and parse the header of a plugin from `reader`, which holds `length` bytes, reading only as many bytes as
/// needed.
///
/// # Errors
/// Returns an I/O error for a reader that fails; malformed headers become [`io::ErrorKind::InvalidData`] wrapping a
/// [`PluginError`].
pub fn read_header_from<R: Read>(reader: R, length: u64) -> io::Result<PluginHeader> {
    let mut head = Head {
        inner: reader,
        start: Vec::new(),
    };
    match read_bytes(&mut head, length, Rules::TOLERANT) {
        Ok(raw) => Ok(PluginHeader::from_raw(&raw)),
        Err(error) => {
            let wrapped = error
                .get_ref()
                .and_then(|inner| inner.downcast_ref::<HeaderError>())
                .copied();
            match wrapped {
                Some(cause) => Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    fault(cause, &head.start),
                )),
                None => Err(error),
            }
        }
    }
}

#[cfg(test)]
#[path = "plugin_header_tests.rs"]
mod tests;
