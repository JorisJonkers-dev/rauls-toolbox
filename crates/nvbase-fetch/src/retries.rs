// SPDX-License-Identifier: GPL-3.0-only

//! Trying again.

use std::thread;
use std::time::Duration;

use nvbase_jobs::{CancelToken, ProgressSink};

use crate::{FetchDone, FetchError, FetchRequest, Fetcher, TempFile};

/// How soon a cancel is noticed while nothing happens.
const LOOK_EVERY: Duration = Duration::from_millis(50);

/// How often a request that failed is tried again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retries {
    /// How many times after the first try.
    pub times: u32,
    /// How long to wait before each.
    pub delay: Duration,
}

impl Retries {
    /// Fetches what `request` names, and tries again when the failure can pass. A download that was cut off goes on
    /// where it ended, and one whose file changed on the server starts again. A request with a body is sent once, unless
    /// the body says that it may be sent again; its answer always starts anew.
    ///
    /// # Errors
    ///
    /// Returns the last error.
    pub fn fetch(
        self,
        fetcher: &dyn Fetcher,
        mut request: FetchRequest,
        into: &mut TempFile,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Result<FetchDone, FetchError> {
        let mut left = match &request.body {
            Some(body) if !body.is_repeatable() => 0,
            _ => self.times,
        };
        loop {
            let error = match fetcher.fetch(&request, into, progress, cancel) {
                Ok(done) => return Ok(done),
                Err(error) => error,
            };
            let again = error.is_worth_retrying() || matches!(error, FetchError::Changed);
            if !again || left == 0 {
                return Err(error);
            }
            left -= 1;
            request.resume = match error {
                FetchError::Changed => None,
                _ if request.body.is_some() => None,
                _ => into.point(),
            };
            wait(self.delay, cancel)?;
        }
    }
}

fn wait(mut left: Duration, cancel: &CancelToken) -> Result<(), FetchError> {
    loop {
        if cancel.is_cancelled() {
            return Err(FetchError::Stopped);
        }
        if left.is_zero() {
            return Ok(());
        }
        let nap = left.min(LOOK_EVERY);
        thread::sleep(nap);
        left -= nap;
    }
}
