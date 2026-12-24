// SPDX-License-Identifier: GPL-3.0-only

//! A fetcher that plays a script.

use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};

use nvbase_jobs::{CancelToken, ProgressSink};

use crate::receive::{Answer, Receiver};
use crate::request::FetchRequest;
use crate::temp::TempFile;
use crate::{FetchDone, FetchError, Fetcher};

/// How the script answers one request.
#[derive(Debug)]
pub enum Step {
    /// The server has this file. A request to go on gets the rest when it names the same validator.
    File {
        /// The whole file.
        bytes: Vec<u8>,
        /// What the server knows it by.
        validator: Option<String>,
        /// Whether the server says how long the file is.
        says_length: bool,
        /// The connection breaks when this many bytes of the file were sent.
        breaks_after: Option<usize>,
    },
    /// The request fails like this.
    Fails(FetchError),
}

impl Step {
    /// The server sends this file, all of it, and says how long it is.
    #[must_use]
    pub fn file(bytes: impl Into<Vec<u8>>) -> Self {
        Self::File {
            bytes: bytes.into(),
            validator: None,
            says_length: true,
            breaks_after: None,
        }
    }
}

/// Stands in for the network: it answers each request with the next step of its script, and remembers the requests.
#[derive(Debug, Default)]
pub struct ScriptedFetcher {
    script: Mutex<VecDeque<Step>>,
    asked: Mutex<Vec<FetchRequest>>,
}

impl ScriptedFetcher {
    /// A fetcher that plays `script`.
    #[must_use]
    pub fn new(script: impl IntoIterator<Item = Step>) -> Self {
        Self {
            script: Mutex::new(script.into_iter().collect()),
            asked: Mutex::default(),
        }
    }

    /// The requests so far.
    #[must_use]
    pub fn asked(&self) -> Vec<FetchRequest> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Fetcher for ScriptedFetcher {
    /// # Panics
    ///
    /// When the script has no step left: the code under test asks more often than the test expects.
    fn fetch(
        &self,
        request: &FetchRequest,
        into: &mut TempFile,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Result<FetchDone, FetchError> {
        self.asked
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(request.clone());
        let step = self
            .script
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front();
        let Some(step) = step else {
            panic!("the script has no answer for {request:?}");
        };
        let (file, validator, says_length, breaks_after) = match step {
            Step::Fails(error) => return Err(error),
            Step::File {
                bytes,
                validator,
                says_length,
                breaks_after,
            } => (bytes, validator, says_length, breaks_after),
        };
        let mut receiver = Receiver::new(request, into, progress, cancel)?;
        let from = request
            .resume
            .as_ref()
            .filter(|point| Some(point.validator()) == validator.as_deref())
            .and_then(|point| usize::try_from(point.bytes()).ok())
            .filter(|from| *from < file.len())
            .unwrap_or(0);
        receiver.answered(Answer {
            from: from as u64,
            total: says_length.then_some(file.len() as u64),
            validator,
        })?;
        let end = breaks_after.unwrap_or(file.len()).clamp(from, file.len());
        // More than one piece, as from a network.
        for piece in file[from..end].chunks(3) {
            receiver.bytes(piece)?;
        }
        receiver.ended(breaks_after.is_none())
    }
}
