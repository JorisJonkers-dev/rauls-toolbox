// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-assets
//! BSA version 104 reader: header, folder and file records, names and optional zlib compression.
//!
//! Opening an archive reads only the index (header, records, names), never the file data, so a multi-gigabyte
//! archive costs memory in proportion to its file count. [`Archive::extract`] then reads one entry, refusing to
//! allocate more than a caller-given cap.
//!
//! Derived from: the UESP archive-format pages (`provenance/sources.toml`: `bsa-v104-header`,
//! `bsa-v104-folder-records`, `bsa-v104-file-records`, `bsa-v104-data-blocks`, `bsa-path-form`). Never from
//! decompiled or unlicensed code.

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};

use crate::lod_error::Error;
use crate::lod_path::{join, normalise};

// source: bsa-v104-header
const HEADER_LEN: usize = 36;
// source: bsa-v104-header
const VERSION: u32 = 104;
// source: bsa-v104-header
const FLAG_DIR_NAMES: u32 = 0x1;
// source: bsa-v104-header
const FLAG_FILE_NAMES: u32 = 0x2;
// source: bsa-v104-header
const FLAG_COMPRESSED: u32 = 0x4;
// source: bsa-v104-header
const FLAG_BIG_ENDIAN: u32 = 0x40;
// source: bsa-v104-header
const FLAG_EMBED_NAMES: u32 = 0x100;
// source: bsa-v104-header
const FLAG_XMEM: u32 = 0x200;
// source: bsa-v104-folder-records
pub(crate) const FOLDER_RECORD_LEN: usize = 16;
// source: bsa-v104-folder-records
const FOLDER_RECORD_LEN_V105: usize = 24;
// source: bsa-v104-file-records
const FILE_RECORD_LEN: usize = 16;
// source: bsa-v104-file-records
const SIZE_INVERT: u32 = 0x4000_0000;
// source: bsa-v104-file-records
const SIZE_MASK: u32 = 0x3FFF_FFFF;

/// One file in an archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    path: String,
    offset: u32,
    stored_size: u32,
    compressed: bool,
}

impl Entry {
    /// The full lower-case path, `folder\name`.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Whether the data is stored zlib-compressed.
    #[must_use]
    pub fn is_compressed(&self) -> bool {
        self.compressed
    }

    /// Bytes the entry occupies in the archive from its offset: with archive flag 0x100 the embedded path (one
    /// length byte plus the path) is counted, then, for a compressed file, the length word and the zlib stream
    /// (measured on 34355 files of the game's own archives, row `bsa-v104-data-blocks`).
    #[must_use]
    pub fn stored_size(&self) -> u32 {
        self.stored_size
    }
}

/// The index of an opened archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archive {
    entries: Vec<Entry>,
    lookup: HashMap<String, usize>,
    embedded_names: bool,
    length: u64,
}

fn read_exact<R: Read>(reader: &mut R, len: usize, what: &'static str) -> Result<Vec<u8>, Error> {
    let mut buffer = vec![0_u8; len];
    reader
        .read_exact(&mut buffer)
        .map_err(|e| Error::from_io(&e, what))?;
    Ok(buffer)
}

fn seek<R: Seek>(reader: &mut R, to: u64, what: &'static str) -> Result<(), Error> {
    reader
        .seek(SeekFrom::Start(to))
        .map(|_| ())
        .map_err(|e| Error::from_io(&e, what))
}

fn le_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

/// Which versions the reader of the index takes. Fallout 3 and New Vegas write 104; the archives that the sorter
/// meets may also be 103 (Oblivion) or 105 (Skyrim Special Edition), whose folder records are 24 bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Versions {
    /// Version 104 only.
    V104,
    /// Versions 103, 104 and 105.
    V103To105,
}

/// What the one reader of an index accepts, and the most it may take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// The versions taken; any other is [`Error::UnsupportedVersion`].
    pub versions: Versions,
    /// The most bytes of tables (folder records, folder blocks and names) the counts of the header may need, refused
    /// with [`Error::TooLarge`] before anything is allocated. After the check against the file length.
    pub max_index_bytes: u64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            versions: Versions::V104,
            max_index_bytes: u64::MAX,
        }
    }
}

/// One folder of an index: its name as stored (without the terminator) and its number of files.
pub(crate) struct RawFolder {
    pub name: Vec<u8>,
    pub count: usize,
}

/// One file record of an index.
pub(crate) struct RawFile {
    /// The size field: the size and the compression toggle bit.
    pub size_field: u32,
    pub offset: u32,
    /// Where its name is in `Index::names`.
    name: std::ops::Range<usize>,
}

/// The index of an archive as stored: the one parse that every reader of this crate is a view of. Names are bytes
/// (what a view makes of them is its own affair); the files are in the order of the file records, which is the order
/// of the folders.
pub(crate) struct Index {
    pub flags: u32,
    pub folders: Vec<RawFolder>,
    pub files: Vec<RawFile>,
    names: Vec<u8>,
}

impl Index {
    /// The stored name of file `i` (not empty).
    pub fn file_name(&self, i: usize) -> &[u8] {
        &self.names[self.files[i].name.clone()]
    }

    /// Whether the file with this size field is stored compressed.
    pub fn compressed(&self, size_field: u32) -> bool {
        (self.flags & FLAG_COMPRESSED != 0) != (size_field & SIZE_INVERT != 0)
    }
}

/// Sequential reading, checked against the length of the archive before anything is allocated.
struct Take<'a, R> {
    reader: &'a mut R,
    position: u64,
    length: u64,
}

impl<R: Read> Take<'_, R> {
    fn take(&mut self, len: u64, what: &'static str) -> Result<Vec<u8>, Error> {
        if len > self.length.saturating_sub(self.position) {
            return Err(Error::Truncated { what });
        }
        let mut buffer = vec![0_u8; usize::try_from(len).map_err(|_| Error::Malformed(what))?];
        self.reader
            .read_exact(&mut buffer)
            .map_err(|e| Error::from_io(&e, what))?;
        self.position += len;
        Ok(buffer)
    }
}

/// The counts and flags of a checked header.
struct Header {
    flags: u32,
    folder_record_len: usize,
    folder_count: u64,
    file_count: u64,
    file_names_len: u64,
}

/// The least bytes that the tables behind the header take with these counts: a record and the length byte of a name
/// for each folder, a record for each file, and the names of the files. A folder name that is empty may be the length
/// byte alone, without a terminator.
pub(crate) const fn least_table_bytes(
    folder_record_len: usize,
    folders: u64,
    files: u64,
    file_names_len: u64,
) -> u64 {
    (folder_record_len as u64 + 1) * folders + FILE_RECORD_LEN as u64 * files + file_names_len
}

/// Check a header against the archive's length and the options, before anything is allocated for what it counts.
fn check_header(header: &[u8], length: u64, options: Options) -> Result<Header, Error> {
    // source: bsa-v104-header
    if &header[0..4] != b"BSA\0" {
        return Err(Error::NotAnArchive);
    }
    let version = le_u32(header, 4);
    let folder_record_len = match (version, options.versions) {
        (VERSION, _) | (103, Versions::V103To105) => FOLDER_RECORD_LEN,
        (105, Versions::V103To105) => FOLDER_RECORD_LEN_V105,
        _ => return Err(Error::UnsupportedVersion(version)),
    };
    if u64::from(le_u32(header, 8)) != HEADER_LEN as u64 {
        return Err(Error::Malformed("folder records do not follow the header"));
    }
    let flags = le_u32(header, 12);
    if flags & FLAG_BIG_ENDIAN != 0 || (version == VERSION && flags & FLAG_XMEM != 0) {
        return Err(Error::Unsupported("big-endian or XMem archive"));
    }
    let (folder_count, file_count) = (u64::from(le_u32(header, 16)), u64::from(le_u32(header, 20)));
    // The total of the folder name lengths (bytes 24 to 28) is not used: shipped archives get it wrong.
    let file_names_len = u64::from(le_u32(header, 28));

    // Every count must fit in the archive, and in the limit, before anything is allocated for it.
    let tables = least_table_bytes(folder_record_len, folder_count, file_count, file_names_len);
    if tables > length.saturating_sub(HEADER_LEN as u64) {
        return Err(Error::Truncated { what: "the index" });
    }
    if tables > options.max_index_bytes {
        return Err(Error::TooLarge {
            claimed: tables,
            cap: options.max_index_bytes,
        });
    }
    if folder_count > u64::from(crate::MAX_FOLDERS) || file_count > u64::from(crate::MAX_FILES) {
        return Err(Error::Malformed("more folders or files than is believable"));
    }
    // An empty archive (the invalidation archive of MO2 is one) has no names to store.
    let names_required = FLAG_DIR_NAMES | FLAG_FILE_NAMES;
    if (folder_count > 0 || file_count > 0) && flags & names_required != names_required {
        return Err(Error::Unsupported("archive without folder or file names"));
    }
    Ok(Header {
        flags,
        folder_record_len,
        folder_count,
        file_count,
        file_names_len,
    })
}

/// The folders and file records, read from the folder records and the blocks behind them. The blocks follow the folder
/// records one after the other, in the order of the records; a record's offset counts the length of the file names,
/// and must be where its block is.
fn read_blocks<R: Read>(
    input: &mut Take<'_, R>,
    header: &Header,
) -> Result<(Vec<RawFolder>, Vec<RawFile>), Error> {
    // source: bsa-v104-folder-records
    let records = input.take(
        header.folder_record_len as u64 * header.folder_count,
        "the folder records",
    )?;
    // The offset follows the count; a 24-byte record has four bytes of padding between them.
    let record_len = header.folder_record_len;
    let offset_at = record_len - 4 - usize::from(record_len > FOLDER_RECORD_LEN) * 4;
    let folder_records: Vec<(u64, u64)> = records
        .chunks_exact(record_len)
        .map(|record| {
            (
                u64::from(le_u32(record, 8)),
                u64::from(le_u32(record, offset_at)),
            )
        })
        .collect();
    if folder_records.iter().map(|(count, _)| count).sum::<u64>() != header.file_count {
        return Err(Error::Malformed("folder file counts do not add up"));
    }
    let mut folders = Vec::with_capacity(folder_records.len());
    let mut files = Vec::with_capacity(usize::try_from(header.file_count).unwrap_or(0));
    for (count, offset) in folder_records {
        if offset != input.position + header.file_names_len {
            return Err(Error::Malformed(
                "a folder record does not point at its block",
            ));
        }
        let name_len = input.take(1, "a folder name")?[0];
        let raw = input.take(u64::from(name_len), "a folder name")?;
        let name = raw.strip_suffix(&[0]).unwrap_or(&raw).to_vec();
        // source: bsa-v104-file-records
        let block = input.take(count * FILE_RECORD_LEN as u64, "the file records")?;
        for record in block.as_chunks::<FILE_RECORD_LEN>().0 {
            files.push(RawFile {
                size_field: le_u32(record, 8),
                offset: le_u32(record, 12),
                name: 0..0,
            });
        }
        folders.push(RawFolder {
            name,
            count: usize::try_from(count).map_err(|_| Error::Malformed("too many files"))?,
        });
    }
    Ok((folders, files))
}

/// Give each file its name from the name block, in order, and check that its data lies inside the archive.
fn name_files(files: &mut [RawFile], names: &[u8], length: u64) -> Result<(), Error> {
    let mut from = 0;
    for file in files {
        if from >= names.len() {
            return Err(Error::Malformed("a file has no name"));
        }
        let to = names[from..]
            .iter()
            .position(|b| *b == 0)
            .map_or(names.len(), |at| from + at);
        if to == from {
            return Err(Error::Malformed("a file has no name"));
        }
        file.name = from..to;
        from = to + 1;
        // The directory never reads the data, but a file whose data lies outside the archive is damage.
        if u64::from(file.offset) + u64::from(file.size_field & SIZE_MASK) > length {
            return Err(Error::Truncated {
                what: "a file's data",
            });
        }
    }
    Ok(())
}

/// Read the index of the archive that `reader` is at the start of, `length` bytes long. Every damage has one answer:
/// the archive is refused with an error (see the crate docs), never listed in part. Reads the tables only, in order,
/// to the end of the name block.
pub(crate) fn read_index<R: Read>(
    reader: &mut R,
    length: u64,
    options: Options,
) -> Result<Index, Error> {
    let mut input = Take {
        reader,
        position: 0,
        length,
    };
    let header = check_header(
        &input.take(HEADER_LEN as u64, "the header")?,
        length,
        options,
    )?;
    let (folders, mut files) = read_blocks(&mut input, &header)?;
    let names = input.take(header.file_names_len, "the file names")?;
    name_files(&mut files, &names, length)?;
    Ok(Index {
        flags: header.flags,
        folders,
        files,
        names,
    })
}

impl Archive {
    /// Read the index of the archive in `reader`, which takes version 104 only.
    ///
    /// # Errors
    /// [`Error::NotAnArchive`], [`Error::UnsupportedVersion`], [`Error::Unsupported`] (big-endian or `XMem` archives,
    /// or an archive without folder or file names), [`Error::Truncated`] when the archive ends early or a table or
    /// a file's data runs past its end, and [`Error::Malformed`] when its counts, offsets or names contradict each
    /// other: a damaged archive is refused whole.
    pub fn open<R: Read + Seek>(reader: &mut R) -> Result<Self, Error> {
        Self::open_with(reader, Options::default())
    }

    /// [`Archive::open`] with the versions and the limit of `options`.
    ///
    /// # Errors
    /// As [`Archive::open`], and [`Error::TooLarge`] over the limit.
    pub fn open_with<R: Read + Seek>(reader: &mut R, options: Options) -> Result<Self, Error> {
        let length = reader
            .seek(SeekFrom::End(0))
            .map_err(|e| Error::from_io(&e, "the archive"))?;
        reader
            .seek(SeekFrom::Start(0))
            .map_err(|e| Error::from_io(&e, "the header"))?;
        let index = read_index(reader, length, options)?;
        let mut entries = Vec::with_capacity(index.files.len());
        let mut lookup = HashMap::with_capacity(index.files.len());
        let mut at = 0;
        for folder in &index.folders {
            for _ in 0..folder.count {
                let file = &index.files[at];
                let path =
                    String::from_utf8_lossy(&join(&folder.name, index.file_name(at))).into_owned();
                let entry = Entry {
                    path: path.clone(),
                    offset: file.offset,
                    stored_size: file.size_field & SIZE_MASK,
                    compressed: index.compressed(file.size_field),
                };
                // The first entry of a path wins if an archive repeats one.
                lookup.entry(path).or_insert(entries.len());
                entries.push(entry);
                at += 1;
            }
        }
        Ok(Self {
            entries,
            lookup,
            embedded_names: index.flags & FLAG_EMBED_NAMES != 0,
            length,
        })
    }

    /// Every file, in archive order.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The entry for `path` (case-insensitive, either separator).
    #[must_use]
    pub fn find(&self, path: &str) -> Option<&Entry> {
        self.lookup.get(&normalise(path)).map(|i| &self.entries[*i])
    }

    /// Bytes of the entry's data as stored, without the path that archive flag 0x100 embeds in front of it (one
    /// length byte and the path, read from the archive). For a compressed file the length word and the stream are
    /// both counted. Reads one byte at most.
    ///
    /// # Errors
    /// [`Error::Truncated`] when the entry lies outside the archive or its embedded path is longer than the entry.
    // source: bsa-v104-data-blocks
    pub fn stored_data_size<R: Read + Seek>(
        &self,
        reader: &mut R,
        entry: &Entry,
    ) -> Result<u64, Error> {
        let stored = u64::from(entry.stored_size);
        u64::from(entry.offset)
            .checked_add(stored)
            .filter(|end| *end <= self.length)
            .ok_or(Error::Truncated { what: "an entry" })?;
        if !self.embedded_names {
            return Ok(stored);
        }
        seek(reader, u64::from(entry.offset), "an entry")?;
        let name_len = u64::from(read_exact(reader, 1, "an embedded path")?[0]);
        stored.checked_sub(1 + name_len).ok_or(Error::Truncated {
            what: "an embedded path",
        })
    }

    /// Read one entry's bytes, inflating them when stored compressed. Never allocates more than about `cap`
    /// bytes for the result and the stored data.
    ///
    /// # Errors
    /// [`Error::TooLarge`] when the entry claims more than `cap` bytes (decompressed, or stored plus slack),
    /// [`Error::Truncated`] when the data lies outside the archive, [`Error::Decompress`] when a compressed
    /// stream does not inflate to exactly the size it claims.
    pub fn extract<R: Read + Seek>(
        &self,
        reader: &mut R,
        entry: &Entry,
        cap: u64,
    ) -> Result<Vec<u8>, Error> {
        let stored = u64::from(entry.stored_size);
        u64::from(entry.offset)
            .checked_add(stored)
            .filter(|end| *end <= self.length)
            .ok_or(Error::Truncated { what: "an entry" })?;
        // An incompressible file compresses to slightly more than itself; allow for that and the length word.
        let stored_cap = cap.saturating_add(cap / 8).saturating_add(4096);
        if stored > stored_cap {
            return Err(Error::TooLarge {
                claimed: stored,
                cap,
            });
        }
        seek(reader, u64::from(entry.offset), "an entry")?;
        let mut block = read_exact(
            reader,
            usize::try_from(stored).map_err(|_| Error::Malformed("entry size"))?,
            "an entry",
        )?;
        // source: bsa-v104-data-blocks
        if self.embedded_names {
            let name_len = usize::from(*block.first().ok_or(Error::Truncated {
                what: "an embedded path",
            })?);
            if 1 + name_len > block.len() {
                return Err(Error::Truncated {
                    what: "an embedded path",
                });
            }
            block.drain(..=name_len);
        }
        if !entry.compressed {
            return if block.len() as u64 > cap {
                Err(Error::TooLarge {
                    claimed: block.len() as u64,
                    cap,
                })
            } else {
                Ok(block)
            };
        }
        let (size_bytes, stream) = block.split_first_chunk::<4>().ok_or(Error::Truncated {
            what: "a compressed block",
        })?;
        let claimed = u64::from(u32::from_le_bytes(*size_bytes));
        if claimed > cap {
            return Err(Error::TooLarge { claimed, cap });
        }
        let claimed = usize::try_from(claimed).map_err(|_| Error::Decompress)?;
        let plain = match miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(stream, claimed) {
            Ok(plain) => plain,
            // The game's own archives hold a file of no bytes as the length word alone, and short files whose
            // stream ends after the last byte with no trailer. The stream ran out ("cannot make progress"), and
            // what came out is checked against the size the entry claims: all of it must have been written.
            Err(error)
                if error.status == miniz_oxide::inflate::TINFLStatus::FailedCannotMakeProgress =>
            {
                inflate_short_stream(stream, claimed).ok_or(Error::Decompress)?
            }
            Err(_) => return Err(Error::Decompress),
        };
        if plain.len() != claimed {
            return Err(Error::Decompress);
        }
        Ok(plain)
    }
}

/// Inflate a zlib stream that may end before its closing check value, into exactly `claimed` bytes: `Some` only when
/// the stream produced all of them.
fn inflate_short_stream(stream: &[u8], claimed: usize) -> Option<Vec<u8>> {
    use miniz_oxide::inflate::core::{DecompressorOxide, decompress, inflate_flags};
    let mut out = vec![0_u8; claimed];
    let mut state = Box::<DecompressorOxide>::default();
    let flags = inflate_flags::TINFL_FLAG_PARSE_ZLIB_HEADER
        | inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF;
    let (_, _, written) = decompress(&mut state, stream, &mut out, 0, flags);
    (written == claimed).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::Archive;
    use crate::lod_error::Error;
    use nvdata_testkit::lod_bsa::BsaBuilder;
    use nvdata_testkit::rng::Rng;
    use nvdata_testkit::{covers, ids};
    use std::io::Cursor;

    const CAP: u64 = 1 << 20;

    fn files() -> Vec<(&'static str, Vec<u8>)> {
        vec![
            ("textures\\landscape\\dirt.dds", vec![7; 300]),
            ("textures\\landscape\\sand.dds", (0..=255).collect()),
            ("meshes\\rock.nif", b"rock".to_vec()),
            ("meshes\\empty.nif", Vec::new()),
        ]
    }

    fn build(builder: BsaBuilder) -> Vec<u8> {
        files()
            .iter()
            .fold(builder, |b, (path, data)| b.file(path, data))
            .build()
    }

    fn read_back(bytes: &[u8]) {
        let mut cursor = Cursor::new(bytes);
        let archive = Archive::open(&mut cursor).unwrap();
        assert_eq!(archive.entries().len(), files().len());
        for (path, data) in files() {
            let entry = archive.find(path).unwrap();
            assert_eq!(archive.extract(&mut cursor, entry, CAP).unwrap(), data);
        }
    }

    #[test]
    fn an_uncompressed_archive_reads_back_exactly() {
        covers(&[ids::formats::plugins::ARCHIVE_READER]);
        read_back(&build(BsaBuilder::new()));
    }

    #[test]
    fn a_compressed_archive_reads_back_exactly() {
        covers(&[ids::formats::plugins::ARCHIVE_READER]);
        let bytes = build(BsaBuilder::new().compressed());
        read_back(&bytes);
        let archive = Archive::open(&mut Cursor::new(&bytes)).unwrap();
        assert!(archive.entries().iter().all(super::Entry::is_compressed));
    }

    #[test]
    fn embedded_names_are_skipped_in_both_modes() {
        covers(&[ids::formats::plugins::ARCHIVE_READER]);
        read_back(&build(BsaBuilder::new().embed_names()));
        read_back(&build(BsaBuilder::new().compressed().embed_names()));
    }

    #[test]
    fn the_stored_size_counts_the_embedded_path() {
        covers(&[ids::formats::plugins::ARCHIVE_READER]);
        // The measured rule: with flag 0x100 the stored size is the path (one length byte and the path), plus the
        // length word and the zlib stream when compressed. The expected sizes are computed here, not by the builder.
        let path = "a\\b.bin";
        let data = [9_u8; 40];
        let plain = BsaBuilder::new().embed_names().file(path, &data).build();
        let archive = Archive::open(&mut Cursor::new(&plain)).unwrap();
        let entry = archive.find(path).unwrap();
        assert_eq!(entry.stored_size() as usize, 1 + path.len() + data.len());
        let zipped = BsaBuilder::new()
            .compressed()
            .embed_names()
            .file(path, &data)
            .build();
        let archive = Archive::open(&mut Cursor::new(&zipped)).unwrap();
        let entry = archive.find(path).unwrap();
        // The independent check of the measurement: the last block ends where the archive ends, and the stream
        // consumes everything after the length word.
        let body = entry.stored_size() as usize - (1 + path.len() + 4);
        assert_eq!(
            &zipped[zipped.len() - body..zipped.len() - body + 2],
            &[0x78, 0x9c][..],
            "a zlib header follows the path and the length word"
        );
        // The last block ends at the end of the archive: no byte after the counted size.
        assert_eq!(
            u64::from(entry.offset) + u64::from(entry.stored_size()),
            zipped.len() as u64
        );
    }

    /// Where the size field of the first file record sits in an archive with one folder named `a`.
    const SIZE_FIELD: usize = 36 + 16 + (1 + 2) + 8;

    /// The one-file archive of the three tests below, with the stored size of its file set to `stored` (the file
    /// data sits at the end of the archive, so a smaller size only leaves bytes unused).
    fn compressed_archive_with_stored_size(data: &[u8], stored: impl Fn(u32) -> u32) -> Vec<u8> {
        let mut bytes = BsaBuilder::new()
            .compressed()
            .file("a\\e.bin", data)
            .build();
        let at = SIZE_FIELD;
        let size = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        bytes[at..at + 4].copy_from_slice(&stored(size).to_le_bytes());
        bytes
    }

    fn extract_only_entry(bytes: &[u8]) -> Result<Vec<u8>, Error> {
        let mut cursor = Cursor::new(bytes);
        let archive = Archive::open(&mut cursor).unwrap();
        archive.extract(&mut cursor, &archive.entries()[0], CAP)
    }

    /// Lane finding (game-data lane, archives, class `bsa.extract.decompress`): a compressed file of no bytes
    /// whose block is the length word alone, with no stream after it.
    #[test]
    fn a_compressed_file_of_no_bytes_stored_as_the_length_word_alone_extracts_empty() {
        let bytes = compressed_archive_with_stored_size(&[], |_| 4);
        assert_eq!(extract_only_entry(&bytes), Ok(Vec::new()));
    }

    #[test]
    fn a_compressed_file_of_no_bytes_with_a_whole_stream_extracts_empty() {
        let bytes = compressed_archive_with_stored_size(&[], |size| size);
        assert_eq!(extract_only_entry(&bytes), Ok(Vec::new()));
    }

    /// Lane finding (game-data lane, archives, class `bsa.extract.decompress`): a short compressed file whose
    /// stream ends right after its last byte, without the four-byte check value that closes a zlib stream.
    #[test]
    fn a_compressed_stream_that_ends_before_its_check_value_extracts_what_it_claims() {
        let bytes = compressed_archive_with_stored_size(&[7, 7, 7, 7], |size| size - 4);
        assert_eq!(extract_only_entry(&bytes), Ok(vec![7; 4]));
    }

    #[test]
    fn a_compressed_stream_cut_before_it_has_produced_the_claimed_bytes_is_refused() {
        let data: Vec<u8> = (0..=255).collect();
        let bytes = compressed_archive_with_stored_size(&data, |size| size - 12);
        assert_eq!(extract_only_entry(&bytes), Err(Error::Decompress));
    }

    #[test]
    fn a_compressed_file_claiming_more_bytes_than_its_stream_holds_is_refused() {
        // The length word says 9; the stream (four bytes, trailer included) holds 4.
        let mut bytes = compressed_archive_with_stored_size(&[7, 7, 7, 7], |size| size);
        let archive = Archive::open(&mut Cursor::new(&bytes)).unwrap();
        let word = archive.entries()[0].offset as usize;
        bytes[word..word + 4].copy_from_slice(&9_u32.to_le_bytes());
        assert_eq!(extract_only_entry(&bytes), Err(Error::Decompress));
    }

    /// Lane finding (game-data lane, archives, class `disagree.paths`): an archive whose only folder has a zero
    /// length byte and no terminator, while the header counts one byte of folder names. The names block follows the
    /// folder block, not the header's count, so the file keeps its whole name.
    fn archive_with_an_unterminated_empty_folder_name() -> Vec<u8> {
        nvdata_testkit::lod_bsa::archive_with_an_unterminated_empty_folder_name("e.bin")
    }

    #[test]
    fn the_names_follow_the_folder_block_when_the_header_counts_a_folder_name_byte_more() {
        let bytes = archive_with_an_unterminated_empty_folder_name();
        let archive = Archive::open(&mut Cursor::new(&bytes)).unwrap();
        assert_eq!(archive.entries().len(), 1);
        assert_eq!(archive.entries()[0].path(), "e.bin");
    }

    #[test]
    fn the_other_directory_reader_reads_the_same_name_from_that_archive() {
        let bytes = archive_with_an_unterminated_empty_folder_name();
        let directory = crate::read_bytes(&bytes).unwrap();
        assert_eq!(directory.files.len(), 1);
        assert_eq!(directory.files[0].path, "e.bin");
    }

    #[test]
    fn an_embedded_path_longer_than_its_block_is_truncated() {
        let mut bytes = BsaBuilder::new()
            .embed_names()
            .file("a\\b.bin", &[1; 8])
            .build();
        // Point the length byte of the one block past the end of the archive.
        let archive = Archive::open(&mut Cursor::new(&bytes)).unwrap();
        let at = archive.entries()[0].offset as usize;
        bytes[at] = 255;
        let mut cursor = Cursor::new(&bytes);
        let archive = Archive::open(&mut cursor).unwrap();
        let entry = &archive.entries()[0];
        assert!(matches!(
            archive.extract(&mut cursor, entry, CAP),
            Err(Error::Truncated { .. })
        ));
    }

    #[test]
    fn a_file_can_invert_the_archive_default() {
        for compressed in [false, true] {
            let mut builder = BsaBuilder::new();
            if compressed {
                builder = builder.compressed();
            }
            let bytes = builder
                .file("a\\plain.bin", &[1; 64])
                .file_inverted("a\\flipped.bin", &[2; 64])
                .build();
            let mut cursor = Cursor::new(&bytes);
            let archive = Archive::open(&mut cursor).unwrap();
            assert_eq!(
                archive.find("a\\plain.bin").unwrap().is_compressed(),
                compressed
            );
            let flipped = archive.find("a\\flipped.bin").unwrap();
            assert_eq!(flipped.is_compressed(), !compressed);
            assert_eq!(
                archive.extract(&mut cursor, flipped, CAP).unwrap(),
                vec![2; 64]
            );
        }
    }

    #[test]
    fn lookup_ignores_case_and_separator_style() {
        covers(&[ids::formats::plugins::ARCHIVE_READER]);
        let bytes = build(BsaBuilder::new());
        let archive = Archive::open(&mut Cursor::new(&bytes)).unwrap();
        assert!(archive.find("Textures/Landscape/DIRT.dds").is_some());
        assert!(archive.find("textures\\landscape\\missing.dds").is_none());
    }

    #[test]
    fn an_empty_archive_opens_with_no_entries() {
        let bytes = BsaBuilder::new().build();
        let archive = Archive::open(&mut Cursor::new(&bytes)).unwrap();
        assert_eq!(archive.entries(), []);
    }

    #[test]
    fn the_wrong_magic_is_not_an_archive() {
        covers(&[ids::formats::plugins::ARCHIVE_HOSTILE_INPUT]);
        let mut bytes = build(BsaBuilder::new());
        bytes[0] = b'X';
        assert_eq!(
            Archive::open(&mut Cursor::new(&bytes)),
            Err(Error::NotAnArchive)
        );
    }

    #[test]
    fn other_versions_are_refused_by_number() {
        covers(&[ids::formats::plugins::ARCHIVE_HOSTILE_INPUT]);
        for version in [103, 105] {
            let bytes = build(BsaBuilder::new().version(version));
            assert_eq!(
                Archive::open(&mut Cursor::new(&bytes)),
                Err(Error::UnsupportedVersion(version))
            );
        }
    }

    #[test]
    fn a_big_endian_archive_is_unsupported() {
        let bytes = build(BsaBuilder::new().big_endian_flag());
        assert!(matches!(
            Archive::open(&mut Cursor::new(&bytes)),
            Err(Error::Unsupported(_))
        ));
    }

    #[test]
    fn every_truncation_of_an_archive_is_a_typed_error_or_a_readable_archive() {
        covers(&[ids::formats::plugins::ARCHIVE_HOSTILE_INPUT]);
        let bytes = build(BsaBuilder::new().compressed());
        for len in 0..bytes.len() {
            let mut cursor = Cursor::new(&bytes[..len]);
            match Archive::open(&mut cursor) {
                Ok(archive) => {
                    for entry in archive.entries() {
                        let _ = archive.extract(&mut cursor, entry, CAP);
                    }
                }
                Err(error) => assert!(
                    matches!(
                        error,
                        Error::Truncated { .. } | Error::Malformed(_) | Error::NotAnArchive
                    ),
                    "unexpected {error:?} at {len}"
                ),
            }
        }
    }

    #[test]
    fn cutting_the_data_refuses_the_archive_and_a_later_short_read_is_a_truncated_entry() {
        let bytes = build(BsaBuilder::new());
        let full = Archive::open(&mut Cursor::new(&bytes)).unwrap();
        let last = full
            .entries()
            .iter()
            .filter(|e| e.stored_size() > 0)
            .max_by_key(|e| u64::from(e.offset) + u64::from(e.stored_size))
            .unwrap()
            .clone();
        let short = &bytes[..bytes.len() - 1];
        // The index says the data is there: the archive is refused whole.
        assert_eq!(
            Archive::open(&mut Cursor::new(short)).err(),
            Some(Error::Truncated {
                what: "a file's data"
            })
        );
        // An index read earlier, a file read later from a reader that lost its end.
        assert_eq!(
            full.extract(&mut Cursor::new(short), &last, CAP),
            Err(Error::Truncated { what: "an entry" })
        );
    }

    #[test]
    fn random_corruption_never_panics() {
        covers(&[ids::formats::plugins::ARCHIVE_HOSTILE_INPUT]);
        let original = build(BsaBuilder::new().compressed().embed_names());
        let mut rng = Rng::new(0x00B5_A104);
        for _ in 0..400 {
            let mut bytes = original.clone();
            for _ in 0..=rng.below(4) {
                let at = usize::try_from(rng.below(u32::try_from(bytes.len()).unwrap())).unwrap();
                bytes[at] = u8::try_from(rng.below(256)).unwrap();
            }
            let mut cursor = Cursor::new(&bytes);
            if let Ok(archive) = Archive::open(&mut cursor) {
                for entry in archive.entries() {
                    let _ = archive.extract(&mut cursor, entry, CAP);
                }
            }
        }
    }

    #[test]
    fn an_entry_claiming_more_than_the_cap_is_refused_before_inflating() {
        covers(&[ids::formats::plugins::ARCHIVE_HOSTILE_INPUT]);
        let bytes = BsaBuilder::new()
            .compressed()
            .file("a\\zeros.bin", &vec![0_u8; 100_000])
            .build();
        let mut cursor = Cursor::new(&bytes);
        let archive = Archive::open(&mut cursor).unwrap();
        let entry = archive.find("a\\zeros.bin").unwrap();
        assert_eq!(
            archive.extract(&mut cursor, entry, 1000),
            Err(Error::TooLarge {
                claimed: 100_000,
                cap: 1000
            })
        );
        assert_eq!(
            archive.extract(&mut cursor, entry, 100_000).unwrap().len(),
            100_000
        );
    }

    #[test]
    fn a_stream_that_inflates_past_its_claimed_size_is_a_decompression_error() {
        // a bomb: the length word says 16 bytes, the stream holds 100 000
        let mut bytes = BsaBuilder::new()
            .compressed()
            .file("a\\bomb.bin", &vec![0_u8; 100_000])
            .build();
        let archive = Archive::open(&mut Cursor::new(&bytes)).unwrap();
        let at = usize::try_from(archive.entries()[0].offset).unwrap();
        bytes[at..at + 4].copy_from_slice(&16_u32.to_le_bytes());
        let mut cursor = Cursor::new(&bytes);
        let archive = Archive::open(&mut cursor).unwrap();
        assert_eq!(
            archive.extract(&mut cursor, &archive.entries()[0], CAP),
            Err(Error::Decompress)
        );
    }

    #[test]
    fn a_huge_claimed_size_never_allocates() {
        covers(&[ids::formats::plugins::ARCHIVE_HOSTILE_INPUT]);
        let mut bytes = BsaBuilder::new()
            .compressed()
            .file("a\\x.bin", &[1; 10])
            .build();
        let archive = Archive::open(&mut Cursor::new(&bytes)).unwrap();
        let at = usize::try_from(archive.entries()[0].offset).unwrap();
        bytes[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        let mut cursor = Cursor::new(&bytes);
        let archive = Archive::open(&mut cursor).unwrap();
        assert_eq!(
            archive.extract(&mut cursor, &archive.entries()[0], CAP),
            Err(Error::TooLarge {
                claimed: u64::from(u32::MAX),
                cap: CAP
            })
        );
    }

    #[test]
    fn an_oversized_stored_entry_is_refused_by_its_stored_size() {
        let bytes = BsaBuilder::new()
            .file("a\\big.bin", &vec![9; 50_000])
            .build();
        let mut cursor = Cursor::new(&bytes);
        let archive = Archive::open(&mut cursor).unwrap();
        let entry = &archive.entries()[0];
        assert!(matches!(
            archive.extract(&mut cursor, entry, 100),
            Err(Error::TooLarge { .. })
        ));
        // within the slack for incompressible data, but over the cap after the path is dropped
        let bytes = BsaBuilder::new().file("a\\mid.bin", &[9; 600]).build();
        let mut cursor = Cursor::new(&bytes);
        let archive = Archive::open(&mut cursor).unwrap();
        assert!(matches!(
            archive.extract(&mut cursor, &archive.entries()[0], 500),
            Err(Error::TooLarge {
                claimed: 600,
                cap: 500
            })
        ));
    }

    #[test]
    fn counts_that_exceed_the_archive_are_refused_without_allocating() {
        covers(&[ids::formats::plugins::ARCHIVE_HOSTILE_INPUT]);
        let mut bytes = build(BsaBuilder::new());
        bytes[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(
            Archive::open(&mut Cursor::new(&bytes)),
            Err(Error::Truncated { what: "the index" })
        );
    }
}

#[cfg(test)]
#[path = "lod_reader_damage_tests.rs"]
mod damage_tests;
