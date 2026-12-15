// Ported-From: nvforever/nvforever-esm-container
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! Walking the bytes of a plugin into records and groups, and writing them back byte for byte.

use std::borrow::Cow;

use nvdata_resolve::RawFormId;

use super::error::{ContainerError, WriteError};
use super::record::{
    GROUP_HEADER_SIZE, GRUP, Group, GroupHeader, Limits, Node, Record, RecordHeader,
};
use crate::header::RECORD_HEADER_SIZE;

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    // The caller has checked that a whole header is there; a short slice reads as zero instead of panicking.
    bytes
        .get(at..at + 4)
        .and_then(|slice| slice.try_into().ok())
        .map_or(0, u32::from_le_bytes)
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    bytes
        .get(at..at + 2)
        .and_then(|slice| slice.try_into().ok())
        .map_or(0, u16::from_le_bytes)
}

struct Walk<'l> {
    limits: &'l Limits,
    nodes: usize,
}

/// Reads all of `data` as a sequence of records and groups, with the default [`Limits`] or the ones given. Record
/// data is a slice of `data`, not a copy. Whatever reads can be written back to the same bytes with
/// [`write_nodes`].
///
/// # Errors
/// [`ContainerError`] when a header is cut, a record or group declares more than its container holds, a group is
/// smaller than its header, groups nest deeper than `limits.max_depth`, or the file holds more than
/// `limits.max_nodes` records and groups. Input is untrusted: no input makes this panic.
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-esm/src/raw.rs: parse_nodes
pub fn parse_nodes<'a>(data: &'a [u8], limits: &Limits) -> Result<Vec<Node<'a>>, ContainerError> {
    let mut walk = Walk { limits, nodes: 0 };
    walk.nodes_in(data, 0, data.len(), 1)
}

impl Walk<'_> {
    fn nodes_in<'a>(
        &mut self,
        data: &'a [u8],
        start: usize,
        end: usize,
        depth: usize,
    ) -> Result<Vec<Node<'a>>, ContainerError> {
        let mut out = Vec::new();
        let mut pos = start;
        while pos < end {
            if end - pos < RECORD_HEADER_SIZE {
                return Err(ContainerError::TrailingBytes {
                    offset: pos as u64,
                    len: end - pos,
                });
            }
            self.nodes += 1;
            if self.nodes > self.limits.max_nodes {
                return Err(ContainerError::TooManyNodes {
                    limit: self.limits.max_nodes,
                });
            }
            let Some(header) = data.get(pos..pos + RECORD_HEADER_SIZE) else {
                return Err(ContainerError::TrailingBytes {
                    offset: pos as u64,
                    len: end - pos,
                });
            };
            let sig: [u8; 4] = [header[0], header[1], header[2], header[3]];
            let size = u32_at(header, 4);
            let declared = usize::try_from(size).unwrap_or(usize::MAX);
            if sig == GRUP {
                if depth > self.limits.max_depth {
                    return Err(ContainerError::TooDeep {
                        offset: pos as u64,
                        limit: self.limits.max_depth,
                    });
                }
                if declared < GROUP_HEADER_SIZE {
                    return Err(ContainerError::GroupTooSmall {
                        offset: pos as u64,
                        size,
                    });
                }
                let Some(group_end) = pos.checked_add(declared).filter(|&at| at <= end) else {
                    return Err(ContainerError::SizeOverrun {
                        offset: pos as u64,
                        signature: sig,
                        size,
                    });
                };
                let group_header = GroupHeader {
                    size,
                    label: [header[8], header[9], header[10], header[11]],
                    group_type: i32::from_le_bytes([
                        header[12], header[13], header[14], header[15],
                    ]),
                    stamp: u16_at(header, 16),
                    unknown1: u16_at(header, 18),
                    version: u16_at(header, 20),
                    unknown2: u16_at(header, 22),
                };
                let children =
                    self.nodes_in(data, pos + GROUP_HEADER_SIZE, group_end, depth + 1)?;
                out.push(Node::Group(Group {
                    header: group_header,
                    children,
                    offset: pos as u64,
                }));
                pos = group_end;
            } else {
                let record_header = RecordHeader {
                    sig,
                    data_size: size,
                    flags: u32_at(header, 8),
                    form_id: RawFormId::new(u32_at(header, 12)),
                    vc_info: u32_at(header, 16),
                    form_version: u16_at(header, 20),
                    vc_info2: u16_at(header, 22),
                };
                let data_start = pos + RECORD_HEADER_SIZE;
                let Some(raw) = data_start
                    .checked_add(declared)
                    .filter(|&at| at <= end)
                    .and_then(|data_end| data.get(data_start..data_end))
                else {
                    return Err(ContainerError::SizeOverrun {
                        offset: pos as u64,
                        signature: sig,
                        size,
                    });
                };
                out.push(Node::Record(Record {
                    header: record_header,
                    raw: Cow::Borrowed(raw),
                    offset: pos as u64,
                }));
                pos = data_start + declared;
            }
        }
        Ok(out)
    }
}

/// Appends the bytes of `nodes` to `out`. The size of every record is the length of its data and the size of every
/// group is worked out from what it holds, so a tree that was changed is written consistently, and one that was read
/// from a file is written back to the bytes it was read from.
///
/// # Errors
/// [`WriteError`] when a record's data or a group does not fit the 32 bits of its size field; `out` then holds a
/// part of the output.
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-esm/src/raw.rs: write_nodes
pub fn write_nodes(nodes: &[Node<'_>], out: &mut Vec<u8>) -> Result<(), WriteError> {
    for node in nodes {
        match node {
            Node::Record(record) => {
                let header = &record.header;
                let size =
                    u32::try_from(record.raw.len()).map_err(|_| WriteError::RecordTooLarge {
                        len: record.raw.len(),
                    })?;
                out.extend_from_slice(&header.sig);
                out.extend_from_slice(&size.to_le_bytes());
                out.extend_from_slice(&header.flags.to_le_bytes());
                out.extend_from_slice(&header.form_id.as_u32().to_le_bytes());
                out.extend_from_slice(&header.vc_info.to_le_bytes());
                out.extend_from_slice(&header.form_version.to_le_bytes());
                out.extend_from_slice(&header.vc_info2.to_le_bytes());
                out.extend_from_slice(&record.raw);
            }
            Node::Group(group) => {
                let start = out.len();
                let header = &group.header;
                out.extend_from_slice(&GRUP);
                out.extend_from_slice(&[0; 4]); // the size, patched below
                out.extend_from_slice(&header.label);
                out.extend_from_slice(&header.group_type.to_le_bytes());
                out.extend_from_slice(&header.stamp.to_le_bytes());
                out.extend_from_slice(&header.unknown1.to_le_bytes());
                out.extend_from_slice(&header.version.to_le_bytes());
                out.extend_from_slice(&header.unknown2.to_le_bytes());
                write_nodes(&group.children, out)?;
                let len = out.len() - start;
                let size = u32::try_from(len).map_err(|_| WriteError::GroupTooLarge { len })?;
                out[start + 4..start + 8].copy_from_slice(&size.to_le_bytes());
            }
        }
    }
    Ok(())
}

/// Visits every record, depth first, with the chain of the headers of the groups around it, outermost first.
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-esm/src/raw.rs: visit_records
pub fn visit_records<'a, F>(nodes: &'a [Node<'_>], visit: &mut F)
where
    F: FnMut(&'a Record<'_>, &[&'a GroupHeader]),
{
    fn go<'a, F>(nodes: &'a [Node<'_>], stack: &mut Vec<&'a GroupHeader>, visit: &mut F)
    where
        F: FnMut(&'a Record<'_>, &[&'a GroupHeader]),
    {
        for node in nodes {
            match node {
                Node::Record(record) => visit(record, stack),
                Node::Group(group) => {
                    stack.push(&group.header);
                    go(&group.children, stack, visit);
                    stack.pop();
                }
            }
        }
    }
    go(nodes, &mut Vec::new(), visit);
}

/// Visits every group, depth first, with its depth (0 for a top group).
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-esm/src/raw.rs: visit_groups
pub fn visit_groups<'a, F>(nodes: &'a [Node<'_>], visit: &mut F)
where
    F: FnMut(&'a Group<'_>, usize),
{
    fn go<'a, F>(nodes: &'a [Node<'_>], depth: usize, visit: &mut F)
    where
        F: FnMut(&'a Group<'_>, usize),
    {
        for node in nodes {
            if let Node::Group(group) = node {
                visit(group, depth);
                go(&group.children, depth + 1, visit);
            }
        }
    }
    go(nodes, 0, visit);
}
