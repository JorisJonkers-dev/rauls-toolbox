// SPDX-License-Identifier: GPL-3.0-only

//! The rules that every adapter shares.

use std::io;

use nvbase_jobs::{CancelToken, Event, ProgressSink};

use crate::request::{FetchRequest, ResumePoint};
use crate::temp::TempFile;
use crate::{FetchDone, FetchError};

/// What the server said before the bytes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Answer {
    /// The bytes start here in the file: 0 for the whole file, and for a rest what the server says about it.
    pub from: u64,
    /// The length of the whole file, when the server knows it.
    pub total: Option<u64>,
    /// What the server knows the file by, such as its `ETag`.
    pub validator: Option<String>,
}

/// Takes the bytes of one download from an adapter. The adapter reports what the server said with
/// [`Receiver::answered`], hands over the bytes, and says that they ended.
pub struct Receiver<'a> {
    request: &'a FetchRequest,
    into: &'a mut TempFile,
    progress: &'a mut dyn ProgressSink,
    cancel: &'a CancelToken,
    total: Option<u64>,
}

impl<'a> Receiver<'a> {
    /// Starts to receive `request` into `into`.
    ///
    /// # Errors
    ///
    /// Returns [`FetchError::Changed`] when `into` does not hold the bytes that the request goes on from,
    /// [`FetchError::TooLarge`] when it holds more than the request allows, [`FetchError::Stopped`] when the job is
    /// cancelled already, and [`FetchError::Io`] when the file cannot be started anew.
    pub fn new(
        request: &'a FetchRequest,
        into: &'a mut TempFile,
        progress: &'a mut dyn ProgressSink,
        cancel: &'a CancelToken,
    ) -> Result<Self, FetchError> {
        if cancel.is_cancelled() {
            return Err(FetchError::Stopped);
        }
        match &request.resume {
            Some(point) if point.bytes() != into.bytes() => return Err(FetchError::Changed),
            Some(point) if point.bytes() > request.max_bytes => {
                return Err(FetchError::TooLarge {
                    limit: request.max_bytes,
                });
            }
            Some(point) => into.belongs_to(Some(point.validator().to_owned())),
            None => into.restart()?,
        }
        Ok(Self {
            request,
            into,
            progress,
            cancel,
            total: None,
        })
    }

    /// Takes what the server said. A server that sends the whole file although a rest was asked for either cannot send
    /// a rest or has another file now, so the download starts again.
    ///
    /// # Errors
    ///
    /// Returns [`FetchError::Changed`] when the rest belongs to another file or the server does not say so, and
    /// [`FetchError::TooLarge`] when the server says that the file is larger than allowed.
    pub fn answered(&mut self, answer: Answer) -> Result<(), FetchError> {
        let known = self.request.resume.as_ref().map(ResumePoint::validator);
        if answer.from != 0 {
            // A server that does not say which file the rest belongs to may have another one now.
            if answer.from != self.into.bytes() || answer.validator.as_deref() != known {
                return Err(FetchError::Changed);
            }
        } else if self.into.bytes() != 0 {
            self.into.restart()?;
        }
        if answer
            .total
            .is_some_and(|total| total > self.request.max_bytes)
        {
            return Err(self.too_large());
        }
        self.into.belongs_to(answer.validator);
        self.total = answer.total;
        self.report();
        Ok(())
    }

    const fn too_large(&self) -> FetchError {
        FetchError::TooLarge {
            limit: self.request.max_bytes,
        }
    }

    fn report(&mut self) {
        let event = Event::new("downloading", self.into.bytes(), self.total.unwrap_or(0));
        self.progress.report(&event);
    }

    /// Takes the next bytes. After an error the adapter has to end the transfer.
    ///
    /// # Errors
    ///
    /// Returns [`FetchError::Stopped`] when the job is cancelled, [`FetchError::TooLarge`] when there are more bytes
    /// than allowed, and [`FetchError::Io`] when they cannot be written or are more than the server announced.
    pub fn bytes(&mut self, bytes: &[u8]) -> Result<(), FetchError> {
        if self.cancel.is_cancelled() {
            return Err(FetchError::Stopped);
        }
        let after = self.into.bytes().saturating_add(bytes.len() as u64);
        if after > self.request.max_bytes {
            return Err(self.too_large());
        }
        if self.total.is_some_and(|total| after > total) {
            return Err(FetchError::Io(io::Error::new(
                io::ErrorKind::InvalidData,
                "the server sent more bytes than it announced",
            )));
        }
        self.into.write(bytes)?;
        self.report();
        Ok(())
    }

    /// The bytes ended. `clean` says whether the connection ended as it should.
    ///
    /// # Errors
    ///
    /// Returns [`FetchError::CutOff`] when bytes are missing and the download can go on later, and
    /// [`FetchError::Offline`] when it has to start again.
    pub fn ended(self, clean: bool) -> Result<FetchDone, FetchError> {
        if self.cancel.is_cancelled() {
            return Err(FetchError::Stopped);
        }
        let bytes = self.into.bytes();
        // A connection can break after the last byte. The file is whole then.
        if self.total.map_or(clean, |total| bytes == total) {
            return Ok(FetchDone {
                bytes,
                sha256: self.into.sha256(),
                length_known: self.total.is_some(),
            });
        }
        Err(self.into.point().map_or_else(
            || FetchError::Offline("the connection ended early".to_owned()),
            FetchError::CutOff,
        ))
    }
}
