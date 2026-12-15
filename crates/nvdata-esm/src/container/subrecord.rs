// Ported-From: nvforever/nvforever-esm-container
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! The subrecords inside the data of a record: a signature, a 16-bit size and the data; a size marker (`XXXX`) in front
//! of one carries the real size of a subrecord longer than 65 535 bytes.

use super::XXXX;
use super::error::{SubrecordError, SubrecordFault, WriteError};

/// One subrecord, with its data copied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subrecord {
    /// The signature.
    pub sig: [u8; 4],
    /// The data.
    pub data: Vec<u8>,
    /// True when the size came from a size marker in front of it. Kept so that a rewrite gives the same bytes, also
    /// for a marker in front of a subrecord that would have fitted.
    pub extended: bool,
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        bytes.get(at..at.checked_add(2)?)?.try_into().ok()?,
    ))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

/// Parses the data of a record into subrecords, resolving the size markers.
///
/// # Errors
/// [`SubrecordError`] for a cut subrecord, a marker with a wrong size, a marker followed by a subrecord that has a
/// size of its own, or a marker at the end.
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-esm/src/raw.rs: parse_subrecords
pub fn parse_subrecords(data: &[u8]) -> Result<Vec<Subrecord>, SubrecordError> {
    let mut out = Vec::new();
    visit_sized(data, |sig, bytes, extended| {
        out.push(Subrecord {
            sig: *sig,
            data: bytes.to_vec(),
            extended,
        });
    })?;
    Ok(out)
}

/// Walks the subrecords of a record's data without copying them: `visit` gets each one's signature and data, in
/// order, by the rules and with the errors of [`parse_subrecords`]. On an error `visit` has seen the subrecords before
/// the wrong one.
///
/// # Errors
/// As [`parse_subrecords`].
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-esm/src/raw.rs: visit_subrecords
pub fn visit_subrecords(
    data: &[u8],
    mut visit: impl FnMut(&[u8; 4], &[u8]),
) -> Result<(), SubrecordError> {
    visit_sized(data, |sig, bytes, _| visit(sig, bytes))
}

// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-esm/src/raw.rs: visit_sized
fn visit_sized(
    data: &[u8],
    mut visit: impl FnMut(&[u8; 4], &[u8], bool),
) -> Result<(), SubrecordError> {
    let fail = |at: usize, fault: SubrecordFault| Err(SubrecordError { at, fault });
    let mut at = 0_usize;
    let mut pending: Option<usize> = None;
    while at < data.len() {
        let start = at;
        let (Some(sig), Some(small)) = (
            data.get(at..at + 4)
                .and_then(|s| <[u8; 4]>::try_from(s).ok()),
            u16_at(data, at + 4),
        ) else {
            return fail(start, SubrecordFault::HeaderCut);
        };
        at += 6;
        if sig == XXXX {
            if small != 4 {
                return fail(start, SubrecordFault::MarkerSize(small));
            }
            let Some(real) = u32_at(data, at) else {
                return fail(start, SubrecordFault::HeaderCut);
            };
            // A marker that declares more than the data holds is caught below, when its subrecord is cut.
            pending = Some(usize::try_from(real).unwrap_or(usize::MAX));
            at += 4;
            continue;
        }
        let (size, extended) = match pending.take() {
            Some(real) => {
                if small != 0 {
                    return fail(start, SubrecordFault::SizeAfterMarker(small));
                }
                (real, true)
            }
            None => (usize::from(small), false),
        };
        let Some(bytes) = at.checked_add(size).and_then(|end| data.get(at..end)) else {
            return fail(
                start,
                SubrecordFault::DataCut {
                    signature: sig,
                    size,
                },
            );
        };
        visit(&sig, bytes, extended);
        at += size;
    }
    if pending.is_some() {
        return fail(data.len(), SubrecordFault::MarkerAtEnd);
    }
    Ok(())
}

/// Writes subrecords back to the data of a record: the inverse of [`parse_subrecords`]. A subrecord longer than
/// 65 535 bytes, or one marked `extended`, gets a size marker in front.
///
/// # Errors
/// [`WriteError::SubrecordTooLarge`] for data longer than the 32 bits of a marker.
// Port of NVForever 0.9.2 (fe9e966b4c576b2809a0fd732417b2bf523808e7), crates/fnv-esm/src/raw.rs: write_subrecords
pub fn write_subrecords(subrecords: &[Subrecord]) -> Result<Vec<u8>, WriteError> {
    let mut out = Vec::new();
    for subrecord in subrecords {
        let len = subrecord.data.len();
        let too_large = WriteError::SubrecordTooLarge { len };
        match u16::try_from(len) {
            Ok(small) if !subrecord.extended => {
                out.extend_from_slice(&subrecord.sig);
                out.extend_from_slice(&small.to_le_bytes());
            }
            _ => {
                let real = u32::try_from(len).map_err(|_| too_large)?;
                out.extend_from_slice(&XXXX);
                out.extend_from_slice(&4_u16.to_le_bytes());
                out.extend_from_slice(&real.to_le_bytes());
                out.extend_from_slice(&subrecord.sig);
                out.extend_from_slice(&0_u16.to_le_bytes());
            }
        }
        out.extend_from_slice(&subrecord.data);
    }
    Ok(out)
}
