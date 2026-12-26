// SPDX-License-Identifier: GPL-3.0-only

//! Fetches files and asks questions with the `curl` program.
//!
//! The address, the headers and the body go to curl on its standard input, never on its command line, which other users
//! of the machine can read. Redirects are followed here and not by curl, because curl sends headers on to the next server.
//! A request with a body follows none, so what it says stays with the server it was meant for, and neither does a question.

#![forbid(unsafe_code)]

mod head;
mod run;

use std::cell::Cell;
use std::ffi::OsString;
use std::io::{self, Read};

use nvbase_fetch::{
    Asker, FetchDone, FetchError, FetchRequest, Fetcher, Header, Question, Receiver, Reply,
    TempFile, Url,
};
use nvbase_jobs::{CancelToken, ProgressSink};

use crate::head::{Head, next_url};

/// The most redirects that are followed.
const MAX_REDIRECTS: usize = 5;
/// How many bytes are read at a time.
const BLOCK: usize = 64 * 1024;

/// The `curl` program as a [`Fetcher`] and an [`Asker`].
#[derive(Debug, Clone)]
pub struct CurlFetcher {
    program: OsString,
}

impl Default for CurlFetcher {
    /// The `curl` that is found on the search path.
    fn default() -> Self {
        Self::new("curl")
    }
}

/// What one request to one server came to.
pub(crate) enum Step {
    /// The bytes ended.
    Ended {
        /// How many came.
        bytes: u64,
        /// Whether curl ended well.
        clean: bool,
    },
    Redirect(Url),
}

impl CurlFetcher {
    /// Fetches with this program.
    #[must_use]
    pub fn new(program: impl Into<OsString>) -> Self {
        Self {
            program: program.into(),
        }
    }

    fn step(
        &self,
        url: &Url,
        headers: &[Header],
        request: &FetchRequest,
        receiver: &mut Receiver<'_>,
        cancel: &CancelToken,
    ) -> Result<Step, FetchError> {
        let body = request.body.as_ref();
        let resume = request.resume.as_ref().filter(|_| body.is_none());
        let config = run::config(url, headers, resume, body);
        let length_known = Cell::new(false);
        let is_whole = |step: &Step| matches!(step, Step::Ended { .. });
        let (began, ended) = run::curl(&self.program, &config, cancel, is_whole, |output| {
            let Some(head) = Head::read(output)? else {
                return Ok(None);
            };
            if let Some(next) = head.redirect() {
                if body.is_some() {
                    return Err(FetchError::Io(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "the server names another address, and a request with a body is not sent on",
                    )));
                }
                return next_url(url, next).map(|url| Some(Step::Redirect(url)));
            }
            let answer = head.answer()?;
            let mut left = answer.total.map(|total| total.saturating_sub(answer.from));
            length_known.set(left.is_some());
            receiver.answered(answer)?;
            let mut bytes = 0;
            let mut block = vec![0; BLOCK];
            loop {
                match output.read(&mut block) {
                    Ok(0) => return Ok(Some(Step::Ended { bytes, clean: true })),
                    Ok(read) => {
                        // What comes after the announced length is lines of the server and not the file.
                        let most = left.map_or(read, |left| {
                            usize::try_from(left).map_or(read, |left| left.min(read))
                        });
                        receiver.bytes(&block[..most])?;
                        bytes += most as u64;
                        left = left.map(|left| left - most as u64);
                    }
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    Err(error) => return Err(error.into()),
                }
            }
        })?;
        match began {
            Some(Step::Ended { bytes, .. }) => {
                let clean = ended.code == Some(0);
                if clean && !length_known.get() && ended.bytes != Some(bytes) {
                    return Err(FetchError::Io(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "the server sent lines after the file that cannot be told from it",
                    )));
                }
                Ok(Step::Ended { bytes, clean })
            }
            Some(redirect) => Ok(redirect),
            None if cancel.is_cancelled() => Err(FetchError::Stopped),
            None => Err(run::no_answer(ended.code)),
        }
    }
}

/// Whether both addresses lead to the same program: the same scheme, name and port.
fn same_server(a: &Url, b: &Url) -> bool {
    let scheme = |url: &Url| url.as_str().starts_with("https://");
    scheme(a) == scheme(b) && a.host().eq_ignore_ascii_case(b.host())
}

impl Fetcher for CurlFetcher {
    fn fetch(
        &self,
        request: &FetchRequest,
        into: &mut TempFile,
        progress: &mut dyn ProgressSink,
        cancel: &CancelToken,
    ) -> Result<FetchDone, FetchError> {
        let mut receiver = Receiver::new(request, into, progress, cancel)?;
        let mut url = request.url.clone();
        let mut headers = &request.headers[..];
        for _ in 0..=MAX_REDIRECTS {
            match self.step(&url, headers, request, &mut receiver, cancel)? {
                Step::Ended { clean, .. } => return receiver.ended(clean),
                Step::Redirect(next) => {
                    if !same_server(&next, &url) {
                        headers = &[];
                    }
                    url = next;
                }
            }
        }
        Err(FetchError::Io(io::Error::other(
            "the server sent the request in circles",
        )))
    }
}

impl Asker for CurlFetcher {
    fn ask(&self, question: &Question, cancel: &CancelToken) -> Result<Reply, FetchError> {
        let limit = question.max_bytes;
        let config = run::config(
            &question.url,
            &question.headers,
            None,
            question.body.as_ref(),
        );
        let (answer, ended) = run::curl(
            &self.program,
            &config,
            cancel,
            |_| true,
            |output| {
                let Some(head) = Head::read(output)? else {
                    return Ok(None);
                };
                let mut bytes = Vec::new();
                output
                    .take(limit.saturating_add(1))
                    .read_to_end(&mut bytes)?;
                if bytes.len() as u64 > limit {
                    return Err(FetchError::TooLarge { limit });
                }
                Ok(Some((head, bytes)))
            },
        )?;
        if cancel.is_cancelled() {
            return Err(FetchError::Stopped);
        }
        let Some((head, mut bytes)) = answer else {
            return Err(run::no_answer(ended.code));
        };
        if ended.code != Some(0) {
            return Err(FetchError::Offline(
                "the connection ended in the middle of the answer".to_owned(),
            ));
        }
        // What comes after the text is lines of the server.
        if let Some(sent) = ended.bytes.and_then(|sent| usize::try_from(sent).ok()) {
            bytes.truncate(sent);
        }
        let text = String::from_utf8(bytes).map_err(|_| {
            // The text itself is not repeated, because it can hold a key.
            io::Error::new(io::ErrorKind::InvalidData, "the answer is not a text")
        })?;
        Ok(head.into_reply(text))
    }
}
