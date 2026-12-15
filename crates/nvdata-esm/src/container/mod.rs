// Ported-From: nvforever/nvforever-esm-container
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! The container of a plugin file: records, groups and subrecords, read from bytes without knowing what any record
//! means, and written back to the same bytes.
//!
//! - [`parse_nodes`] reads the bytes into a tree of [`Node`]s; the data of a record is a slice of the input. The
//!   [`Limits`] bound the depth, the number of nodes and the size a compressed record may inflate to.
//! - [`write_nodes`] writes a tree back. What was read from a file is written to the bytes it was read from.
//! - [`Record::payload`] inflates a compressed record through [`nvdata_inflate`]; [`Record::subrecords`] and
//!   [`visit_subrecords`] split the data into subrecords.
//! - Form ids are the file's own ([`nvdata_resolve::RawFormId`]): this crate never resolves one. A caller turns them
//!   into session ids with a `MasterMap` of `nvdata-resolve`.
//!
//! The layout facts are in `specs/esm/container.md`. Opening a file, and memory mapping it, is the caller's job: this
//! crate takes bytes.

mod error;
mod record;
mod subrecord;
mod walk;

pub use error::{ContainerError, SubrecordError, SubrecordFault, WriteError};
pub use record::{
    GROUP_HEADER_SIZE, GRUP, Group, GroupHeader, Limits, MAX_DECOMPRESSED_RECORD, MAX_GROUP_DEPTH,
    MAX_NODES, Node, Record, RecordHeader, XXXX, group_type, record_flags,
};
pub use subrecord::{Subrecord, parse_subrecords, visit_subrecords, write_subrecords};
pub use walk::{parse_nodes, visit_groups, visit_records, write_nodes};

/// A four-byte signature as text; a byte that is not printable ASCII is written as `\xNN`.
#[must_use]
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-util/src/lib.rs: tag_str
pub fn signature_text(signature: &[u8; 4]) -> String {
    use std::fmt::Write;
    let mut text = String::new();
    for &byte in signature {
        if (0x20..0x7F).contains(&byte) {
            text.push(char::from(byte));
        } else {
            let _ = write!(text, "\\x{byte:02x}");
        }
    }
    text
}

#[cfg(test)]
mod tests;
