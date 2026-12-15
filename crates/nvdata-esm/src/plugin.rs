// Ported-From: nvforever/nvforever-esm-container
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! A whole plugin file: the header record and the top-level groups and records after it.

use nvdata_resolve::RawFormId;

use crate::container::{
    ContainerError, Limits, Node, Record, WriteError, parse_nodes, visit_groups, visit_records,
    write_nodes,
};
use crate::{HeaderError, PluginHeader, Rules, header};

/// What the header record holds besides what [`PluginHeader`] reads: the fields a tool that edits plugins needs.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct HeaderExtras {
    /// The next object id of `HEDR`, when that field is long enough to hold one.
    pub next_object_id: Option<u32>,
    /// The `ONAM` list: forms of the masters that this plugin overrides, as the file stores their ids.
    pub overridden: Vec<RawFormId>,
    /// For each master, in order, the number in the `DATA` field that follows its name, when that field is there and
    /// is eight bytes.
    pub master_data: Vec<Option<u64>>,
    /// The signatures of the header's subrecords that are none of `HEDR`, `CNAM`, `SNAM`, `MAST`, `DATA`, `ONAM`.
    pub other: Vec<[u8; 4]>,
}

/// The counts of what a plugin holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// All records, the header record included.
    pub records: usize,
    /// All groups, nested ones included.
    pub groups: usize,
}

/// A plugin file read as a tree of records and groups, the first of which is the header record `TES4`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plugin<'a> {
    nodes: Vec<Node<'a>>,
}

impl<'a> Plugin<'a> {
    /// Reads a plugin from its bytes with the default [`Limits`]. The records are slices of `bytes`: map a file and
    /// read it in place, or read it whole, as the caller likes.
    ///
    /// # Errors
    /// [`ContainerError`], and [`ContainerError::NotAPlugin`] when the file does not start with a `TES4` record.
    // Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-esm/src/plugin.rs: parse_bytes
    pub fn parse(bytes: &'a [u8]) -> Result<Self, ContainerError> {
        Self::parse_with(bytes, &Limits::DEFAULT)
    }

    /// [`Plugin::parse`] with the limits given.
    ///
    /// # Errors
    /// As [`Plugin::parse`].
    pub fn parse_with(bytes: &'a [u8], limits: &Limits) -> Result<Self, ContainerError> {
        Self::from_nodes(parse_nodes(bytes, limits)?)
    }

    /// A plugin of a tree that was built or changed.
    ///
    /// # Errors
    /// [`ContainerError::NotAPlugin`] when the first node is not a `TES4` record.
    pub fn from_nodes(nodes: Vec<Node<'a>>) -> Result<Self, ContainerError> {
        match nodes.first() {
            Some(Node::Record(record)) if &record.header.sig == b"TES4" => Ok(Self { nodes }),
            _ => Err(ContainerError::NotAPlugin),
        }
    }

    /// The records and groups of the file, the header record first.
    #[must_use]
    pub fn nodes(&self) -> &[Node<'a>] {
        &self.nodes
    }

    /// The nodes, to change.
    #[must_use]
    pub fn into_nodes(self) -> Vec<Node<'a>> {
        self.nodes
    }

    /// The header record.
    ///
    /// # Panics
    /// Never: [`Plugin::from_nodes`] checks that the first node is a record.
    #[must_use]
    pub fn header_record(&self) -> &Record<'a> {
        match self.nodes.first() {
            Some(Node::Record(record)) => record,
            _ => unreachable!("a plugin's first node is its header record"),
        }
    }

    /// The header as [`crate::read_header_with`] reads it: one reader, with the choices of its callers in `rules`.
    ///
    /// # Errors
    /// [`HeaderError`], as `rules` say.
    pub fn header(&self, rules: Rules) -> Result<PluginHeader, HeaderError> {
        let mut bytes = Vec::new();
        write_nodes(&self.nodes[..1], &mut bytes).map_err(|_| HeaderError::Truncated)?;
        header::parse(&bytes, rules)
    }

    /// The fields of the header record that [`Plugin::header`] does not keep.
    ///
    /// # Errors
    /// The errors of [`Record::subrecords`] for the header record.
    pub fn header_extras(&self) -> Result<HeaderExtras, ContainerError> {
        let record = self.header_record();
        let mut extras = HeaderExtras::default();
        record.visit_subrecords(|sig, data| match sig {
            b"HEDR" => {
                extras.next_object_id = data
                    .get(8..12)
                    .and_then(|bytes| bytes.try_into().ok())
                    .map(u32::from_le_bytes);
            }
            b"MAST" => extras.master_data.push(None),
            b"DATA" => {
                if let (Some(last), Ok(bytes)) =
                    (extras.master_data.last_mut(), <[u8; 8]>::try_from(data))
                {
                    *last = Some(u64::from_le_bytes(bytes));
                }
            }
            b"ONAM" => {
                extras.overridden = data
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|chunk| RawFormId::new(u32::from_le_bytes(*chunk)))
                    .collect();
            }
            b"CNAM" | b"SNAM" => {}
            _ => extras.other.push(*sig),
        })?;
        Ok(extras)
    }

    /// The bytes of the plugin: what was read, or what was built or changed, written consistently.
    ///
    /// # Errors
    /// [`WriteError`].
    pub fn to_bytes(&self) -> Result<Vec<u8>, WriteError> {
        let mut out = Vec::new();
        write_nodes(&self.nodes, &mut out)?;
        Ok(out)
    }

    /// How many records and groups the plugin holds.
    #[must_use]
    pub fn counts(&self) -> Counts {
        let mut counts = Counts {
            records: 0,
            groups: 0,
        };
        visit_records(&self.nodes, &mut |_, _| counts.records += 1);
        visit_groups(&self.nodes, &mut |_, _| counts.groups += 1);
        counts
    }
}
