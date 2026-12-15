// Ported-From: nvforever/nvforever-esm-container
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! The types of the container: record and group headers, records, groups and the limits on reading them.

use std::borrow::Cow;

use nvdata_inflate::{Trailer, zlib_decompress_ex, zlib_store};
use nvdata_resolve::RawFormId;

use super::error::{ContainerError, SubrecordError, WriteError};
use super::signature_text;
use super::subrecord::{Subrecord, parse_subrecords, visit_subrecords};

/// The bytes of a group header.
pub const GROUP_HEADER_SIZE: usize = 24;
/// The signature of a group.
pub const GRUP: [u8; 4] = *b"GRUP";
/// The signature of a size marker inside the data of a record.
pub const XXXX: [u8; 4] = *b"XXXX";

/// The flag bits the container itself relies on.
pub mod record_flags {
    /// The plugin is a master file (the header record only).
    pub const MASTER: u32 = 0x0000_0001;
    /// The record is marked deleted.
    pub const DELETED: u32 = 0x0000_0020;
    /// The data is a 32-bit inflated size followed by a zlib stream.
    pub const COMPRESSED: u32 = 0x0004_0000;
}

/// The types of group, by number.
pub mod group_type {
    /// All top-level records of one type; the label is the record type.
    pub const TOP: i32 = 0;
    /// The children of a worldspace; the label is its form id.
    pub const WORLD_CHILDREN: i32 = 1;
    /// A block of interior cells; the label is a block number.
    pub const INTERIOR_CELL_BLOCK: i32 = 2;
    /// A sub-block of interior cells; the label is a sub-block number.
    pub const INTERIOR_CELL_SUBBLOCK: i32 = 3;
    /// A block of exterior cells; the label is two grid coordinates.
    pub const EXTERIOR_CELL_BLOCK: i32 = 4;
    /// A sub-block of exterior cells; the label is two grid coordinates.
    pub const EXTERIOR_CELL_SUBBLOCK: i32 = 5;
    /// The children of a cell; the label is its form id.
    pub const CELL_CHILDREN: i32 = 6;
    /// The children of a dialogue topic; the label is its form id.
    pub const TOPIC_CHILDREN: i32 = 7;
    /// The persistent references of a cell; the label is its form id.
    pub const CELL_PERSISTENT_CHILDREN: i32 = 8;
    /// The temporary references of a cell; the label is its form id.
    pub const CELL_TEMPORARY_CHILDREN: i32 = 9;
    /// The visible-distant children of a cell; the label is its form id.
    pub const CELL_VISIBLE_DISTANT_CHILDREN: i32 = 10;

    /// A name for a group type, for reports.
    #[must_use]
    pub fn name(group_type: i32) -> &'static str {
        match group_type {
            TOP => "top",
            WORLD_CHILDREN => "world_children",
            INTERIOR_CELL_BLOCK => "interior_cell_block",
            INTERIOR_CELL_SUBBLOCK => "interior_cell_subblock",
            EXTERIOR_CELL_BLOCK => "exterior_cell_block",
            EXTERIOR_CELL_SUBBLOCK => "exterior_cell_subblock",
            CELL_CHILDREN => "cell_children",
            TOPIC_CHILDREN => "topic_children",
            CELL_PERSISTENT_CHILDREN => "cell_persistent_children",
            CELL_TEMPORARY_CHILDREN => "cell_temporary_children",
            CELL_VISIBLE_DISTANT_CHILDREN => "cell_visible_distant_children",
            _ => "unknown",
        }
    }

    /// Whether the label of a group of this type is a form id.
    #[must_use]
    pub const fn label_is_form_id(group_type: i32) -> bool {
        matches!(
            group_type,
            WORLD_CHILDREN
                | CELL_CHILDREN
                | TOPIC_CHILDREN
                | CELL_PERSISTENT_CHILDREN
                | CELL_TEMPORARY_CHILDREN
                | CELL_VISIBLE_DISTANT_CHILDREN
        )
    }
}

/// The limits on reading the container of a plugin. A plugin file is untrusted input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The deepest nesting of groups; a top group is at depth 1.
    pub max_depth: usize,
    /// The most records and groups together in one file.
    pub max_nodes: usize,
    /// The largest inflated size a compressed record may declare, and the most it may inflate to.
    pub max_decompressed_record: usize,
}

impl Limits {
    /// The limits [`crate::container::parse_nodes`] and [`crate::Plugin::parse`] use.
    pub const DEFAULT: Self = Self {
        max_depth: MAX_GROUP_DEPTH,
        max_nodes: MAX_NODES,
        max_decompressed_record: MAX_DECOMPRESSED_RECORD,
    };
}

impl Default for Limits {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The deepest nesting of groups that is read: the groups of a plugin nest to about 6 levels, and 16 leaves room.
pub const MAX_GROUP_DEPTH: usize = 16;
/// The most records and groups read from one file: 4 million, the bound [`crate::loot_records`] puts on the records
/// of one plugin, so that a file of empty records cannot ask for more memory than that.
pub const MAX_NODES: usize = 4_000_000;
/// The largest inflated size a compressed record may declare: 64 MiB, far above any record of a real plugin and low
/// enough that a few megabytes of stream cannot inflate to gigabytes.
pub const MAX_DECOMPRESSED_RECORD: usize = 64 << 20;

/// The header of a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordHeader {
    /// The record type.
    pub sig: [u8; 4],
    /// The size of the data as stored: the compressed size, for a compressed record. A rewrite takes the length of
    /// the data instead.
    pub data_size: u32,
    /// The flags.
    pub flags: u32,
    /// The record's form id as the file stores it: its top byte counts in the masters of that file.
    pub form_id: RawFormId,
    /// The version-control information, kept as it is.
    pub vc_info: u32,
    /// The format version of the record.
    pub form_version: u16,
    /// The second version-control field, kept as it is.
    pub vc_info2: u16,
}

/// The header of a group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupHeader {
    /// The size of the group, its header included. A rewrite works it out again.
    pub size: u32,
    /// The label: a record type, a form id, a number or two grid coordinates, by [`GroupHeader::group_type`].
    pub label: [u8; 4],
    /// The type of the group (see [`group_type`]).
    pub group_type: i32,
    /// A date stamp, kept as it is.
    pub stamp: u16,
    /// Kept as it is.
    pub unknown1: u16,
    /// Kept as it is.
    pub version: u16,
    /// Kept as it is.
    pub unknown2: u16,
}

impl GroupHeader {
    /// The label as a signed number: a block or sub-block number of an interior cell.
    #[must_use]
    pub fn label_i32(&self) -> i32 {
        i32::from_le_bytes(self.label)
    }

    /// The label as the grid coordinates `(x, y)` of an exterior cell block or sub-block (stored as y, then x).
    #[must_use]
    pub fn label_grid(&self) -> (i16, i16) {
        let y = i16::from_le_bytes([self.label[0], self.label[1]]);
        let x = i16::from_le_bytes([self.label[2], self.label[3]]);
        (x, y)
    }

    /// The label as a form id as the file stores it, for the group types whose label is one.
    #[must_use]
    pub fn label_form_id(&self) -> Option<RawFormId> {
        group_type::label_is_form_id(self.group_type)
            .then(|| RawFormId::new(u32::from_le_bytes(self.label)))
    }
}

/// A record: its header and its data as stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record<'a> {
    /// The header.
    pub header: RecordHeader,
    /// The data exactly as stored (still compressed when the flag says so). A slice of the file when parsed from one.
    pub raw: Cow<'a, [u8]>,
    /// Where the header starts in the file, for reports. Zero for a record that was not read from a file.
    pub offset: u64,
}

/// A group: its header and what it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group<'a> {
    /// The header.
    pub header: GroupHeader,
    /// The records and groups inside, in order.
    pub children: Vec<Node<'a>>,
    /// Where the header starts in the file, for reports. Zero for a group that was not read from a file.
    pub offset: u64,
}

/// A record or a group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node<'a> {
    /// A record.
    Record(Record<'a>),
    /// A group.
    Group(Group<'a>),
}

impl Record<'_> {
    /// The signature as text; bytes that are not printable ASCII are written as `\xNN`.
    #[must_use]
    pub fn sig_text(&self) -> String {
        signature_text(&self.header.sig)
    }

    /// Whether the data is compressed.
    #[must_use]
    pub fn is_compressed(&self) -> bool {
        self.header.flags & record_flags::COMPRESSED != 0
    }

    /// The subrecord bytes, inflated when the record is compressed, with a limit of [`MAX_DECOMPRESSED_RECORD`].
    /// A trailer that is missing or wrong is accepted when the size is right, as the game's files need (see
    /// [`Record::payload_checked`] to be told).
    ///
    /// # Errors
    /// As [`Record::payload_checked`].
    pub fn payload(&self) -> Result<Cow<'_, [u8]>, ContainerError> {
        self.payload_checked().map(|(bytes, _)| bytes)
    }

    /// [`Record::payload`] and what was found after the deflate data ([`Trailer::Verified`] for a record that is not
    /// compressed).
    ///
    /// # Errors
    /// As [`Record::payload_limited`].
    pub fn payload_checked(&self) -> Result<(Cow<'_, [u8]>, Trailer), ContainerError> {
        self.payload_limited(MAX_DECOMPRESSED_RECORD)
    }

    /// [`Record::payload_checked`] with the limit of the inflated size given by the caller.
    ///
    /// # Errors
    /// [`ContainerError::CompressedTooShort`] for data shorter than its size field,
    /// [`ContainerError::DeclaredSizeOverLimit`] for a declared size above `limit` (checked before anything is
    /// inflated or reserved), and [`ContainerError::Decompress`] for a stream that is invalid, cut, or not of the
    /// declared size.
    // Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-esm/src/raw.rs: payload_checked
    pub fn payload_limited(
        &self,
        limit: usize,
    ) -> Result<(Cow<'_, [u8]>, Trailer), ContainerError> {
        if !self.is_compressed() {
            return Ok((Cow::Borrowed(&self.raw), Trailer::Verified));
        }
        let (offset, form_id) = (self.offset, self.header.form_id);
        let Some((size, stream)) = self.raw.split_first_chunk::<4>() else {
            return Err(ContainerError::CompressedTooShort { offset, form_id });
        };
        let declared = usize::try_from(u32::from_le_bytes(*size)).unwrap_or(usize::MAX);
        if declared > limit {
            return Err(ContainerError::DeclaredSizeOverLimit {
                offset,
                form_id,
                declared,
                limit,
            });
        }
        zlib_decompress_ex(stream, Some(declared))
            .map(|(bytes, trailer)| (Cow::Owned(bytes), trailer))
            .map_err(|error| ContainerError::Decompress {
                offset,
                form_id,
                error,
            })
    }

    /// The subrecords, copied.
    ///
    /// # Errors
    /// The errors of [`Record::payload`], and [`ContainerError::Subrecord`].
    pub fn subrecords(&self) -> Result<Vec<Subrecord>, ContainerError> {
        let payload = self.payload()?;
        parse_subrecords(&payload).map_err(|error| self.subrecord_error(error))
    }

    /// [`Record::subrecords`] without copying them: `visit` gets each one's signature and data, in order.
    ///
    /// # Errors
    /// As [`Record::subrecords`]; `visit` has then seen the subrecords before the wrong one.
    pub fn visit_subrecords(
        &self,
        visit: impl FnMut(&[u8; 4], &[u8]),
    ) -> Result<(), ContainerError> {
        let payload = self.payload()?;
        visit_subrecords(&payload, visit).map_err(|error| self.subrecord_error(error))
    }

    fn subrecord_error(&self, error: SubrecordError) -> ContainerError {
        ContainerError::Subrecord {
            record_offset: self.offset,
            signature: self.header.sig,
            error,
        }
    }
}

impl Record<'static> {
    /// A record that holds `payload`, not compressed. The size in the header is the length of the data.
    ///
    /// # Errors
    /// [`WriteError::RecordTooLarge`] for data that does not fit the size field.
    pub fn new(header: RecordHeader, payload: Vec<u8>) -> Result<Self, WriteError> {
        Self::with_raw(header, payload)
    }

    /// A record that holds `payload` compressed: the flag is set and the data is the inflated size and a stream of
    /// stored blocks ([`zlib_store`]).
    ///
    /// # Errors
    /// [`WriteError::RecordTooLarge`] for data that does not fit the size field.
    pub fn compressed(mut header: RecordHeader, payload: &[u8]) -> Result<Self, WriteError> {
        let declared = u32::try_from(payload.len())
            .map_err(|_| WriteError::RecordTooLarge { len: payload.len() })?;
        let mut raw = declared.to_le_bytes().to_vec();
        raw.extend_from_slice(&zlib_store(payload));
        header.flags |= record_flags::COMPRESSED;
        Self::with_raw(header, raw)
    }

    fn with_raw(mut header: RecordHeader, raw: Vec<u8>) -> Result<Self, WriteError> {
        header.data_size =
            u32::try_from(raw.len()).map_err(|_| WriteError::RecordTooLarge { len: raw.len() })?;
        Ok(Self {
            header,
            raw: Cow::Owned(raw),
            offset: 0,
        })
    }
}
