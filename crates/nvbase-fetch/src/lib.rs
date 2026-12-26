// SPDX-License-Identifier: GPL-3.0-only

//! One trait for fetching a file from the network.
//!
//! - An adapter implements [`Fetcher`]. It moves bytes and hands them to a [`Receiver`], which holds the rules that
//!   every adapter shares: the size limit, the digest, resuming, and when a download counts as cut off.
//! - The bytes go to a [`TempFile`], which removes itself unless it is accepted or kept for another try.
//! - [`Retries`] tries again what can work a little later, and goes on where a download was cut off.
//! - An [`Asker`] is for a server that answers a [`Question`] with a short text: it gives the status, the headers and the
//!   text, also when the server says no.
//! - [`ScriptedFetcher`] and [`ScriptedAsker`] stand in for the network in tests.
//!
//! What may be fetched, and from where, is up to the caller.

#![forbid(unsafe_code)]

mod ask;
mod receive;
mod request;
mod retries;
mod scripted;
mod temp;

use std::fmt;
use std::io;

use nvbase_digest::Sha256;
use nvbase_jobs::{CancelToken, ProgressSink};

pub use ask::{Asker, Question, Reply, ScriptedAsker, form};
pub use receive::{Answer, Receiver};
pub use request::{BadBody, BadHeader, BadUrl, Body, FetchRequest, Header, ResumePoint, Url};
pub use retries::Retries;
pub use scripted::{ScriptedFetcher, Step};
pub use temp::{Expected, NotAccepted, TempFile};

/// Something that fetches the bytes behind an address.
pub trait Fetcher {
    /// Fetches what `request` names into `into`. A request that does not resume starts the file anew.
    ///
    /// # Errors
    ///
    /// Returns a [`FetchError`]. What came before the error is still in `into`.
    fn fetch(
        &self,
        request: &FetchRequest,
        into: &mut TempFile,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Result<FetchDone, FetchError>;
}

/// A file that came whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FetchDone {
    /// Its size.
    pub bytes: u64,
    /// Its digest. It is always computed; whether it is the right one is for [`TempFile::accept`] to decide.
    pub sha256: Sha256,
    /// Whether the server said how long the file is. If it did not, a download that was cut off can look whole, so
    /// without a pinned digest the caller has to look into the file before it is accepted.
    pub length_known: bool,
}

/// Why a file did not come.
#[derive(Debug)]
pub enum FetchError {
    /// The server could not be reached, or no secure connection could be made. Another try can help.
    Offline(String),
    /// The server answered with this status instead of the file.
    Refused(u16),
    /// The file is larger than the request allows.
    TooLarge {
        /// The most bytes that the request allows.
        limit: u64,
    },
    /// The connection ended early. The download can go on from this point.
    CutOff(ResumePoint),
    /// The file on the server is another one than the one that was begun. Start again without a point to resume from.
    Changed,
    /// The caller cancelled.
    Stopped,
    /// A disk, a program or the answer itself failed.
    Io(io::Error),
}

impl FetchError {
    /// Whether the same request, or its rest after [`FetchError::CutOff`], can work a little later: not when the server
    /// says no, yes when it is busy or cannot be reached.
    #[must_use]
    pub const fn is_worth_retrying(&self) -> bool {
        match self {
            Self::Offline(_) | Self::CutOff(_) => true,
            Self::Refused(status) => matches!(status, 408 | 429 | 500..),
            // The same request would find the same other file.
            Self::Changed | Self::TooLarge { .. } | Self::Stopped | Self::Io(_) => false,
        }
    }
}

impl fmt::Display for FetchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Offline(why) => write!(f, "the server could not be reached: {why}"),
            Self::Refused(status) => write!(f, "the server answered with status {status}"),
            Self::TooLarge { limit } => write!(f, "the file is larger than {limit} bytes"),
            Self::CutOff(point) => {
                write!(f, "the connection ended after {} bytes", point.bytes())
            }
            Self::Changed => f.write_str("the file on the server has changed"),
            Self::Stopped => f.write_str("the download was cancelled"),
            Self::Io(error) => write!(f, "the download failed: {error}"),
        }
    }
}

impl std::error::Error for FetchError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for FetchError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_that_says_no_is_not_asked_again_and_a_busy_one_is() {
        for (status, retry) in [
            (400, false),
            (403, false),
            (404, false),
            (429, true),
            (503, true),
        ] {
            assert_eq!(
                FetchError::Refused(status).is_worth_retrying(),
                retry,
                "{status}"
            );
        }
        assert!(FetchError::Offline(String::new()).is_worth_retrying());
        assert!(!FetchError::Changed.is_worth_retrying());
        assert!(!FetchError::Stopped.is_worth_retrying());
    }
}
