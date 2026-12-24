// SPDX-License-Identifier: GPL-3.0-only

//! Reading the body of one version of a record.

use std::borrow::Cow;
use std::fmt;
use std::io::{self, BufReader, Read, Seek, SeekFrom};

use nvdata_esm::RECORD_HEADER_SIZE;
use nvdata_esm::container::{MAX_DECOMPRESSED_RECORD, Record, record_flags};
use nvdata_resolve::RecordVersion;

use super::RecordPlace;
use super::scan::record_header;

/// Why the body of a record cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BodyError {
    /// The file cannot be read.
    Read(io::ErrorKind),
    /// The file no longer holds this record at this place: it was changed after the table was built, or the version
    /// belongs to another plugin.
    Changed,
    /// The body is larger than the limit.
    TooLarge {
        /// Its size.
        size: u32,
        /// The limit.
        limit: usize,
    },
}

impl fmt::Display for BodyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(error) => write!(f, "the file cannot be read ({error})"),
            Self::Changed => {
                f.write_str("the file does not hold the record where it was: the file was changed")
            }
            Self::TooLarge { size, limit } => {
                write!(
                    f,
                    "the record has {size} bytes, more than the limit of {limit}"
                )
            }
        }
    }
}

impl std::error::Error for BodyError {}

/// Reads the bodies of the records of one plugin file.
///
/// Versions can be read in any order. In the order of their places in the file the reader goes through it once, which
/// is much faster than jumping.
#[derive(Debug)]
pub struct BodyReader<R> {
    file: BufReader<R>,
    /// Where the next byte of `file` is; nothing at the start and after an error.
    at: Option<u64>,
    limit: usize,
}

impl<R: Read + Seek> BodyReader<R> {
    /// A reader for a plugin file, with a limit of 64 MiB for one body.
    pub fn new(source: R) -> Self {
        Self::with_limit(source, MAX_DECOMPRESSED_RECORD)
    }

    /// [`BodyReader::new`] with the most bytes that one body may have in the file.
    pub fn with_limit(source: R, limit: usize) -> Self {
        Self {
            file: BufReader::with_capacity(1 << 16, source),
            at: None,
            limit,
        }
    }

    /// The record of this version: its header and its data as stored. [`Record::payload`] inflates it and
    /// [`Record::subrecords`] splits it.
    ///
    /// # Errors
    /// [`BodyError`]. A file that holds another record at this place now is found out by the type, the id and the
    /// deleted mark. A body that was changed in place is not: whoever keeps a table while files can change compares
    /// their size and time.
    pub fn record(
        &mut self,
        version: &RecordVersion<RecordPlace>,
    ) -> Result<Record<'static>, BodyError> {
        let read = |error: io::Error| BodyError::Read(error.kind());
        let offset = version.handle.offset;
        self.go_to(offset).map_err(read)?;
        let mut bytes = [0; RECORD_HEADER_SIZE];
        self.file.read_exact(&mut bytes).map_err(read)?;
        let header = record_header(&bytes);
        if header.sig != version.kind.signature()
            || header.form_id.local() != version.id.local()
            || (header.flags & record_flags::DELETED != 0) != version.deleted
        {
            return Err(BodyError::Changed);
        }
        let size = header.data_size;
        let length = usize::try_from(size).unwrap_or(usize::MAX);
        if length > self.limit {
            return Err(BodyError::TooLarge {
                size,
                limit: self.limit,
            });
        }
        // Reserves no more than a buffer in advance: the size comes from the file.
        let mut raw = Vec::with_capacity(length.min(1 << 16));
        (&mut self.file)
            .take(u64::from(size))
            .read_to_end(&mut raw)
            .map_err(read)?;
        if raw.len() != length {
            return Err(BodyError::Changed);
        }
        self.at = Some(offset + RECORD_HEADER_SIZE as u64 + u64::from(size));
        Ok(Record {
            header,
            raw: Cow::Owned(raw),
            offset,
        })
    }

    /// Moves to an offset, inside the buffer when it is there.
    fn go_to(&mut self, offset: u64) -> io::Result<()> {
        let steps = self
            .at
            .take()
            .and_then(|at| i64::try_from(i128::from(offset) - i128::from(at)).ok());
        match steps {
            Some(steps) => self.file.seek_relative(steps),
            None => self.file.seek(SeekFrom::Start(offset)).map(|_| ()),
        }
    }
}
