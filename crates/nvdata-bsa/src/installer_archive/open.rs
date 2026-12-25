// SPDX-License-Identifier: GPL-3.0-only
//! The one way to open an archive with `ba2`, and to unpack a file of it: with a check of the sizes that `ba2` trusts.
//!
//! In front of the data of a file an archive may store its name (one length byte and the text) and its unpacked
//! length (4 bytes), and the size in the file table counts both. `ba2` 3.0.1 takes them off that size without looking
//! whether they fit. On a damaged table it panics, or, in a build without overflow checks, reads a file of an archive
//! on disk as empty and says nothing. So the table is walked here first, in the order in which `ba2` walks it.
//!
//! `ba2` also sets memory aside for the unpacked length that a file states, which is any number up to 4 GB.
//! [`unpack`] refuses a length that the stored bytes cannot unpack to.
//!
//! # Known limit
//!
//! The check and the read are two passes over the file. A program that changes the file between them gets past the
//! check. A copy in memory would close that gap, but an archive can be larger than the memory of the machine.

use anyhow::{Context, Result, bail, ensure};
use ba2::tes4::{Archive, ArchiveOptions, File as ArchivedFile, FileCompressionOptions};
use ba2::{Borrowed, Reader};
use std::fs::File;
use std::io::{BufReader, Cursor, ErrorKind, Read, Seek, SeekFrom};
use std::path::Path;

/// The length of the header, which the header also states.
const HEADER_LEN: u32 = 36;
/// Header flag: every folder block starts with the name of the folder.
const FOLDER_NAMES: u32 = 1 << 0;
/// Header flag: files are compressed unless their size says otherwise.
const COMPRESSED: u32 = 1 << 2;
/// Header flag: the name of a file stands in front of its data. Version 103 has another use for it.
const NAMES_BEFORE_DATA: u32 = 1 << 8;
/// Bit of a file size: the file is compressed when the archive is not, and the other way round.
const COMPRESSION_FLIPPED: u32 = 1 << 30;
/// The bits of a file size that hold the size.
const SIZE_MASK: u32 = (1 << 30) - 1;
/// The bits of a file offset that hold the offset.
const OFFSET_MASK: u32 = (1 << 31) - 1;
/// The most bytes that one stored byte unpacks to. Versions 103 and 104 store zlib data, and that format cannot do
/// better than 1032 to 1 (<https://zlib.net/zlib_tech.html>, "Maximum Compression Factor"). Version 105 stores LZ4
/// frames, which stay under 256 to 1: a byte of a match length counts for at most 255 bytes.
const MOST_PER_STORED_BYTE: usize = 1032;

/// Open the archive at `path`.
///
/// # Errors
/// When the file cannot be read, is not an archive, or is damaged.
pub fn open_file(path: &Path) -> Result<(Archive<'static>, ArchiveOptions)> {
    let file = File::open(path)?;
    let is_archive = check_table(&mut BufReader::new(&file))?;
    explain(Archive::read(&file), is_archive)
}

/// Open an archive held in memory.
///
/// # Errors
/// When the bytes are not an archive, or a damaged one.
pub fn open_bytes(bytes: &[u8]) -> Result<(Archive<'_>, ArchiveOptions)> {
    let is_archive = check_table(&mut Cursor::new(bytes))?;
    explain(Archive::read(Borrowed(bytes)), is_archive)
}

/// The bytes of a file of an open archive, unpacked when it is stored compressed. `compression` comes from the options
/// that the archive was opened with.
///
/// # Errors
/// When the file states an unpacked size that its stored bytes cannot unpack to (no memory is set aside for it), or
/// does not unpack to the size it states.
pub fn unpack(file: &ArchivedFile<'_>, compression: &FileCompressionOptions) -> Result<Vec<u8>> {
    let stored = file.as_bytes();
    let Some(stated) = file.decompressed_len() else {
        return Ok(stored.to_vec());
    };
    let most = stored.len().saturating_mul(MOST_PER_STORED_BYTE);
    ensure!(
        stated <= most,
        "the file is damaged: it states an unpacked size of {stated} bytes, and its {} stored bytes unpack to at most \
         {most}",
        stored.len()
    );
    let mut unpacked = Vec::new();
    file.decompress_into(&mut unpacked, compression)
        .context("the file is damaged: its data does not unpack to the size it states")?;
    Ok(unpacked)
}

/// Say that the file is damaged when `ba2` refuses something that has the header of an archive.
fn explain<T>(read: ba2::tes4::Result<T>, is_archive: bool) -> Result<T> {
    match read {
        Err(error) if is_archive => Err(anyhow::Error::new(error).context("the file is damaged")),
        read => Ok(read?),
    }
}

/// Walk the file table and refuse a file whose size is smaller than what stands in front of its data.
///
/// Gives `false` for input without the header of an archive that `ba2` reads; `ba2` says what is wrong with it.
fn check_table(source: &mut (impl Read + Seek)) -> Result<bool> {
    let mut header = Vec::new();
    source
        .by_ref()
        .take(u64::from(HEADER_LEN))
        .read_to_end(&mut header)?;
    if !header.starts_with(b"BSA\0") {
        return Ok(false);
    }
    walk_table(source, &header).map_err(|error| {
        let ends_early = error
            .downcast_ref::<std::io::Error>()
            .is_some_and(|e| e.kind() == ErrorKind::UnexpectedEof);
        if ends_early {
            anyhow::anyhow!("the file is damaged: it ends before its file table does")
        } else {
            error
        }
    })
}

fn walk_table(source: &mut (impl Read + Seek), header: &[u8]) -> Result<bool> {
    let header: &[u8; HEADER_LEN as usize] = header
        .try_into()
        .ok()
        .context("the file is damaged: it is shorter than the header of an archive")?;
    let version = number(header, 4);
    let folder_record_len = match version {
        103 | 104 => 16,
        105 => 24,
        _ => return Ok(false),
    };
    if number(header, 8) != HEADER_LEN {
        return Ok(false);
    }
    let flags = number(header, 12);
    let names_before_data = version != 103 && flags & NAMES_BEFORE_DATA != 0;

    // Grows with the records that are there, not with the count that the header claims.
    let mut file_counts = Vec::new();
    for _ in 0..number(header, 16) {
        let mut record = [0; 24];
        source.read_exact(&mut record[..folder_record_len])?;
        file_counts.push(number(&record, 8));
    }

    let mut file_number = 0u64;
    for file_count in file_counts {
        if flags & FOLDER_NAMES != 0 {
            let name_len = read_byte(source)?;
            ensure!(
                name_len > 0,
                "the file is damaged: a folder in its table has no name"
            );
            source.seek(SeekFrom::Current(i64::from(name_len)))?;
        }
        for _ in 0..file_count {
            file_number += 1;
            let mut record = [0; 16];
            source.read_exact(&mut record)?;
            let size = number(&record, 8);
            let mut before_data = 0;
            if names_before_data {
                let next_record = source.stream_position()?;
                source.seek(SeekFrom::Start(u64::from(
                    number(&record, 12) & OFFSET_MASK,
                )))?;
                before_data += 1 + u32::from(read_byte(source)?);
                source.seek(SeekFrom::Start(next_record))?;
            }
            if (flags & COMPRESSED != 0) != (size & COMPRESSION_FLIPPED != 0) {
                before_data += 4;
            }
            let size = size & SIZE_MASK;
            if size < before_data {
                bail!(
                    "the file is damaged: its table gives file number {file_number} a size of {size} bytes, and at \
                     least {before_data} are needed"
                );
            }
        }
    }
    Ok(true)
}

/// The little-endian number at `at`.
fn number(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn read_byte(source: &mut impl Read) -> std::io::Result<u8> {
    let mut byte = [0];
    source.read_exact(&mut byte)?;
    Ok(byte[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An archive of one folder `d` with one file. `data` is what the file's offset points at; the table gives it `size`.
    fn archive(version: u32, flags: u32, size: u32, data: &[u8]) -> Vec<u8> {
        let record_len = if version == 105 { 24u32 } else { 16 };
        let data_at = 36 + record_len + 3 + 16 + 2;
        let mut bytes = b"BSA\0".to_vec();
        for value in [version, 36, flags, 1, 1, 2, 2, 0] {
            bytes.extend(value.to_le_bytes());
        }
        let mut folder = vec![0; record_len as usize];
        folder[8] = 1;
        bytes.extend(folder);
        bytes.extend(b"\x02d\0");
        bytes.extend([0; 8]);
        bytes.extend(size.to_le_bytes());
        bytes.extend(data_at.to_le_bytes());
        bytes.extend(b"f\0");
        assert_eq!(bytes.len(), data_at as usize);
        bytes.extend(data);
        bytes
    }

    const NAMES: u32 = 0b11;

    /// The bytes of the one file, or the whole error on one line.
    fn read(bytes: &[u8]) -> Result<Vec<u8>, String> {
        let (archive, _) = open_bytes(bytes).map_err(|error| format!("{error:#}"))?;
        let (_, folder) = archive.iter().next().unwrap();
        Ok(folder.iter().next().unwrap().1.as_bytes().to_vec())
    }

    #[test]
    fn a_size_that_just_holds_what_stands_before_the_data_is_read_and_one_less_is_damage() {
        // Version, flags, size bit, what stands before the data.
        let cases: [(u32, u32, u32, &[u8]); 7] = [
            (103, NAMES | COMPRESSED, 0, &[9, 0, 0, 0]),
            (104, NAMES | COMPRESSED, 0, &[9, 0, 0, 0]),
            (105, NAMES | COMPRESSED, 0, &[9, 0, 0, 0]),
            (104, NAMES, COMPRESSION_FLIPPED, &[9, 0, 0, 0]),
            (104, NAMES | NAMES_BEFORE_DATA, 0, b"\x03d\\f"),
            (
                104,
                NAMES | NAMES_BEFORE_DATA | COMPRESSED,
                0,
                b"\x03d\\f\x09\0\0\0",
            ),
            (
                103,
                NAMES | NAMES_BEFORE_DATA | COMPRESSED,
                0,
                &[9, 0, 0, 0],
            ),
        ];
        for (version, flags, bit, before) in cases {
            let needed = u32::try_from(before.len()).unwrap();
            let healthy = archive(version, flags, needed | bit, before);
            assert_eq!(read(&healthy), Ok(vec![]), "{version} {flags:b}");
            for size in 0..needed {
                let error = read(&archive(version, flags, size | bit, before)).unwrap_err();
                assert_eq!(
                    error,
                    format!(
                        "the file is damaged: its table gives file number 1 a size of {size} bytes, and at least \
                         {needed} are needed"
                    ),
                    "{version} {flags:b}"
                );
            }
        }
    }

    #[test]
    fn data_that_lies_past_the_end_of_the_archive_is_refused() {
        let whole = archive(104, NAMES, 3, b"abc");
        assert_eq!(read(&whole), Ok(b"abc".to_vec()));
        let offset_at = whole.len() - 3 - 2 - 4;
        let mut damaged = whole.clone();
        damaged[offset_at..offset_at + 4].copy_from_slice(&0x7F00_0000_u32.to_le_bytes());
        let too_long = archive(104, NAMES, 4, b"abc");
        let dir = nvdata_testkit::TempDir::new("open-past-the-end");
        for bytes in [damaged, too_long] {
            assert!(open_bytes(&bytes).is_err());
            nvdata_testkit::write_file(dir.path(), "a.bsa", &bytes);
            assert!(open_file(&dir.path().join("a.bsa")).is_err());
        }
    }

    /// What [`unpack`] gives for the one file, or the whole error on one line.
    fn unpacked(bytes: &[u8]) -> Result<Vec<u8>, String> {
        let (archive, options) = open_bytes(bytes).unwrap();
        let (_, folder) = archive.iter().next().unwrap();
        let (_, file) = folder.iter().next().unwrap();
        unpack(file, &(&options).into()).map_err(|error| format!("{error:#}"))
    }

    /// An archive whose one file is the zlib stream `stored` and states that it unpacks to `stated` bytes.
    fn compressed(stated: u32, stored: &[u8]) -> Vec<u8> {
        let data = [&stated.to_le_bytes(), stored].concat();
        archive(
            104,
            NAMES | COMPRESSED,
            u32::try_from(data.len()).unwrap(),
            &data,
        )
    }

    #[test]
    fn a_file_that_packs_as_well_as_zlib_can_is_unpacked() {
        // Zeros pack best. This much of them comes close to the limit, which must not refuse a healthy file.
        let zeros = vec![0; 8_000_000];
        let stored = miniz_oxide::deflate::compress_to_vec_zlib(&zeros, 9);
        assert!(stored.len() * 1000 < zeros.len(), "{}", stored.len());
        // Not `assert_eq!`: it would print 8 MB.
        assert!(unpacked(&compressed(8_000_000, &stored)).is_ok_and(|bytes| bytes == zeros));
        assert_eq!(unpacked(&archive(104, NAMES, 2, b"ab")), Ok(b"ab".to_vec()));
    }

    #[test]
    fn an_unpacked_size_that_the_stored_bytes_cannot_hold_is_damage() {
        let stored = miniz_oxide::deflate::compress_to_vec_zlib(b"data", 9);
        let most = u32::try_from(stored.len()).unwrap() * 1032;
        assert_eq!(unpacked(&compressed(4, &stored)), Ok(b"data".to_vec()));
        for stated in [most + 1, u32::MAX] {
            assert_eq!(
                unpacked(&compressed(stated, &stored)).unwrap_err(),
                format!(
                    "the file is damaged: it states an unpacked size of {stated} bytes, and its {} stored bytes unpack \
                     to at most {most}",
                    stored.len()
                )
            );
        }
        // Under the limit the size is only wrong, and `ba2` finds that when it has unpacked the file.
        for stated in [3, 5, most] {
            let error = unpacked(&compressed(stated, &stored)).unwrap_err();
            assert!(
                error.starts_with(
                    "the file is damaged: its data does not unpack to the size it states"
                ),
                "{error}"
            );
        }
    }

    #[test]
    fn a_file_with_no_stored_bytes_or_with_other_bytes_does_not_unpack() {
        for stored in [&b""[..], b"no zlib stream"] {
            let error = unpacked(&compressed(9, stored)).unwrap_err();
            assert!(error.starts_with("the file is damaged"), "{error}");
        }
    }

    #[test]
    fn an_archive_on_disk_is_checked_like_one_in_memory() {
        let dir = nvdata_testkit::TempDir::new("open-archive");
        let whole = archive(104, NAMES, 4, b"data");
        let damaged = archive(104, NAMES | COMPRESSED, 3, b"data");
        nvdata_testkit::write_file(dir.path(), "whole.bsa", &whole);
        nvdata_testkit::write_file(dir.path(), "damaged.bsa", &damaged);
        assert!(open_file(&dir.path().join("whole.bsa")).is_ok());
        let error = open_file(&dir.path().join("damaged.bsa")).err().unwrap();
        assert!(error.to_string().contains("size of 3 bytes"), "{error}");
        assert!(open_file(&dir.path().join("none.bsa")).is_err());
    }

    #[test]
    fn a_size_of_zero_is_fine_when_nothing_stands_before_the_data() {
        assert_eq!(read(&archive(104, NAMES, 0, b"")), Ok(vec![]));
        let flipped = archive(104, NAMES | COMPRESSED, COMPRESSION_FLIPPED | 2, b"ab");
        assert_eq!(read(&flipped), Ok(b"ab".to_vec()));
    }

    #[test]
    fn an_archive_cut_short_anywhere_is_damaged() {
        let whole = archive(104, NAMES, 4, b"data");
        assert_eq!(read(&whole), Ok(b"data".to_vec()));
        for len in 4..whole.len() {
            let error = read(&whole[..len]).unwrap_err();
            assert!(error.starts_with("the file is damaged"), "{len}: {error}");
        }
    }

    #[test]
    fn a_folder_without_a_name_is_damage() {
        let mut bytes = archive(104, NAMES, 4, b"data");
        bytes[52] = 0;
        assert_eq!(
            read(&bytes).unwrap_err(),
            "the file is damaged: a folder in its table has no name"
        );
    }

    #[test]
    fn a_header_that_claims_more_than_the_file_holds_is_damage() {
        let mut bytes = archive(104, NAMES, 4, b"data");
        bytes[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(read(&bytes).unwrap_err().contains("ends before"));
    }

    #[test]
    fn what_is_not_an_archive_is_not_called_damaged() {
        for (at, value) in [(0, b'X'), (4, 200), (8, 35)] {
            let mut bytes = archive(104, NAMES, 4, b"data");
            bytes[at] = value;
            let error = read(&bytes).unwrap_err();
            assert!(!error.contains("damaged"), "{error}");
        }
        assert!(!read(b"").unwrap_err().contains("damaged"));
    }
}
