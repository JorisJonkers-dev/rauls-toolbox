// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-bsa
//! A read-only reader of the directory of a BSA archive, version 104 (Fallout 3 and Fallout: New Vegas).
//!
//! It lists names and sizes. It never extracts, decompresses or hashes a file, and it never reads file data.
//! The layout is the one described in the public format notes (UESP, "Tes4Mod:BSA File Format"):
//!
//! ```text
//! header (36 bytes)  "BSA\0", version u32, folder records offset u32 (36), archive flags u32,
//!                    folder count u32, file count u32, total folder name length u32,
//!                    total file name length u32, file flags u16, padding u16
//! folder records     per folder: name hash u64, file count u32, offset u32      (16 bytes each)
//! file record blocks per folder: name (length byte, text, NUL), then per file: hash u64, size u32, offset u32
//! file names         every file name once, NUL terminated, in file record order
//! ```
//!
//! Every count and offset of the header is checked against the length of the file before anything is allocated
//! or read, so a hostile header cannot make the reader allocate more than the directory it describes, and the
//! directory cannot be larger than the file.
//!
//! # One parse, three views
//!
//! This crate holds one parse of the directory of an archive, `lod_reader::read_index` (crate private), and the
//! readers are views of it: [`read_directory`] and [`read_bytes`] (names and sizes, `/` as the separator),
//! [`lod_reader::Archive`] (entries, lookup and extraction, `\` as the separator) and
//! [`sorter_index::read_archive_from`] (one 64-bit key per file). They parse alike, validate alike and refuse the
//! same archives; each only says the error in its own words and makes its own form of the names. What each may
//! take is a choice of the view and not of the parse: `sorter_index` takes versions 103 and 105 too and refuses
//! tables over its own limit. The writers (`lod_writer`, `installer_archive`) and the size query of the installer on
//! `ba2` are not readers of the directory; the size query of the installer reads through [`lod_reader::Archive`]).
//!
//! # Damaged archives
//!
//! The rule for untrusted input is one for all views: **a damaged archive is refused whole with an error, and is
//! never listed in part.** An archive is damaged when
//!
//! - it is shorter than its header, or any table the counts of the header announce (folder records, folder blocks,
//!   file records, the name block) runs past the end of the file, or announces more than the limit of the view;
//! - the folder record offset of the header is not 36, the folder counts do not add up to the file count, or a folder
//!   record does not point at its block (the blocks follow the folder records one after the other, in the order of
//!   the records, the name block follows the last of them, and a record's offset counts the length of the file names);
//! - a file has no name (the name block holds fewer names than files, or a name of no characters);
//! - the data of a file, from its offset for its stored size, lies outside the file;
//! - the archive has the big-endian flag, or (version 104) the `XMem` flag, or stores no names of folders or files
//!   while it holds any.
//!
//! The directory never reads file data, so a wrong size that stays inside the file is not damage here: a compressed
//! entry whose stated size does not match its stream is found by [`lod_reader::Archive::extract`].
//! A name that is not text is read lossily. The total length of the folder names in the header (bytes 24 to 28) is
//! not used for a position or a limit: the folder records say where the blocks are, and the file names follow the
//! last block. Shipped archives disagree with their own total (observed in the game-data lane: a folder stored with
//! a zero length byte and no terminator counted as one byte), and a damaged header may say anything.
//!
//! Memory use is bounded by the directory size, not the file size: a 2 GB archive costs what its directory costs.
#![forbid(unsafe_code)]

mod file;
pub mod installer_archive;
pub mod lod_error;
pub mod lod_extract;
pub mod lod_path;
pub mod lod_reader;
pub mod lod_writer;
pub mod sorter_index;

pub use file::read_file;

use serde::Serialize;
use std::io::{Read, Seek, SeekFrom};

/// The header length of a version 104 archive.
pub const HEADER_LEN: u64 = 36;
/// The one version this reader understands.
pub const VERSION_104: u32 = 104;
/// The archive flag that says folder names are present.
pub const FLAG_FOLDER_NAMES: u32 = 0x1;
/// The archive flag that says file names are present.
pub const FLAG_FILE_NAMES: u32 = 0x2;
/// The archive flag that says files are compressed by default.
pub const FLAG_COMPRESSED: u32 = 0x4;
/// The bits of a file size field that hold the size.
const SIZE_MASK: u32 = 0x3FFF_FFFF;
/// The most a directory may hold. A real archive has well under 200 000 files; this is a ceiling for hostile
/// input, applied on top of the check against the file length.
pub const MAX_FILES: u32 = 4_000_000;
/// The most folders a directory may hold.
pub const MAX_FOLDERS: u32 = 1_000_000;

/// Why a directory could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BsaError {
    /// The bytes cannot be read.
    Io(String),
    /// The file does not start with `BSA\0`.
    NotBsa,
    /// A BSA of a version other than 104.
    UnsupportedVersion(u32),
    /// The header or directory is damaged or lies about the file (what is wrong).
    Corrupt(String),
}

impl std::fmt::Display for BsaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BsaError::Io(why) => write!(f, "cannot be read: {why}"),
            BsaError::NotBsa => write!(f, "does not start with the BSA signature"),
            BsaError::UnsupportedVersion(v) => {
                write!(f, "archive version {v} is not supported (104 is)")
            }
            BsaError::Corrupt(why) => write!(f, "damaged directory: {why}"),
        }
    }
}

impl std::error::Error for BsaError {}

/// One file of an archive's directory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    /// The path inside the archive: lowercased, `/` as the separator, as the Staging tree spells paths.
    pub path: String,
    /// Stored size in bytes (the compressed size for a compressed file).
    pub size: u32,
    /// Whether the file is stored compressed.
    pub compressed: bool,
}

/// The directory of an archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Directory {
    /// The archive flags of the header.
    pub flags: u32,
    /// Number of folders.
    pub folders: u32,
    /// The files, in archive order.
    pub files: Vec<Entry>,
}

/// The path of a file as this view spells it: the one name rule of the crate (`lod_path`), with `/` as the separator.
fn spelled(folder: &[u8], file: &[u8]) -> String {
    String::from_utf8_lossy(&lod_path::join(folder, file)).replace('\\', "/")
}

/// Read the directory of the archive behind `reader`, whose total length is `length`.
///
/// A view of the one reader of the index, [`lod_reader::Archive`] and this function parse the same way and refuse
/// the same archives.
///
/// # Errors
/// [`BsaError::NotBsa`], [`BsaError::UnsupportedVersion`], or [`BsaError::Corrupt`] when a count or an offset
/// does not fit the file, a name is missing, or the directory is cut short.
pub fn read_directory<R: Read + Seek>(reader: &mut R, length: u64) -> Result<Directory, BsaError> {
    reader
        .seek(SeekFrom::Start(0))
        .map_err(|e| BsaError::Io(e.to_string()))?;
    let index = match lod_reader::read_index(reader, length, lod_reader::Options::default()) {
        Ok(index) => index,
        Err(lod_error::Error::Truncated { what: "the index" }) => {
            return Err(counts_do_not_fit(reader, length));
        }
        Err(error) => return Err(bsa_error(&error)),
    };
    let mut out = Vec::with_capacity(index.files.len());
    let mut at = 0;
    for folder in &index.folders {
        for _ in 0..folder.count {
            let size_field = index.files[at].size_field;
            out.push(Entry {
                path: spelled(&folder.name, index.file_name(at)),
                size: size_field & SIZE_MASK,
                compressed: index.compressed(size_field),
            });
            at += 1;
        }
    }
    Ok(Directory {
        flags: index.flags,
        folders: u32::try_from(index.folders.len()).unwrap_or(u32::MAX),
        files: out,
    })
}

/// The error of the one reader as this reader says it.
fn bsa_error(error: &lod_error::Error) -> BsaError {
    use lod_error::Error;
    match error {
        Error::NotAnArchive => BsaError::NotBsa,
        Error::UnsupportedVersion(version) => BsaError::UnsupportedVersion(*version),
        Error::Io(kind) => BsaError::Io(kind.to_string()),
        other => BsaError::Corrupt(other.to_string()),
    }
}

/// The error for counts that do not fit the file: what the counts of the header need at least, by the arithmetic of the
/// check that refused them, against the length of the file. The header was read before, so it is read again for its
/// counts.
fn counts_do_not_fit<R: Read + Seek>(reader: &mut R, length: u64) -> BsaError {
    let mut header = [0_u8; 36];
    let read = reader
        .seek(SeekFrom::Start(0))
        .and_then(|_| reader.read_exact(&mut header));
    let word = |at: usize| {
        u64::from(u32::from_le_bytes([
            header[at],
            header[at + 1],
            header[at + 2],
            header[at + 3],
        ]))
    };
    match read {
        Ok(()) => BsaError::Corrupt(format!(
            "the counts need at least {} bytes, the file has {length}",
            HEADER_LEN
                + lod_reader::least_table_bytes(
                    lod_reader::FOLDER_RECORD_LEN,
                    word(16),
                    word(20),
                    word(28)
                )
        )),
        Err(error) => BsaError::Io(error.to_string()),
    }
}

/// Read the directory of an archive held in memory.
///
/// # Errors
/// See [`read_directory`].
pub fn read_bytes(bytes: &[u8]) -> Result<Directory, BsaError> {
    read_directory(&mut std::io::Cursor::new(bytes), bytes.len() as u64)
}
