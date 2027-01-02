// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-tools
//! Fetching what the lock pins, through the fetcher that the caller hands in, and again when the network fails.

use crate::verify::VerifyError;
use nvbase_fetch::{FetchDone, FetchError, FetchRequest, Fetcher, Retries, TempFile};
use nvbase_jobs::{CancelToken, NoProgress};
use std::io::ErrorKind;
use std::time::Duration;

/// How often a failed request is tried again after the first try.
pub const RETRIES: u32 = 3;
/// The largest file accepted.
const MAX_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// Fetch `url` into the temporary file `into`. A failure that can pass is tried again up to [`RETRIES`] times, `delay`
/// apart.
///
/// # Errors
/// `Verification` when the server's answer makes no sense, `Failed` for everything else. No file is left behind.
pub fn fetch_file(
    fetcher: &dyn Fetcher,
    url: &str,
    mut into: TempFile,
    delay: Duration,
) -> Result<(TempFile, FetchDone), VerifyError> {
    let failed = |why: String| VerifyError::Failed(format!("download failed: {url}: {why}"));
    let address = url.parse().map_err(|e| failed(format!("{e}")))?;
    let retries = Retries {
        times: RETRIES,
        delay,
    };
    let done = retries.fetch(
        fetcher,
        FetchRequest::new(address, MAX_BYTES),
        &mut into,
        &mut NoProgress,
        &CancelToken::current(),
    );
    match done {
        Ok(done) => Ok((into, done)),
        Err(FetchError::Io(e)) if e.kind() == ErrorKind::InvalidData => Err(
            VerifyError::Verification(format!("malformed response: {url}: {e}")),
        ),
        Err(other) => Err(failed(other.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_fetch::{ScriptedFetcher, Step};
    use nvdata_testkit::TempDir;
    use std::io;

    const URL: &str = "https://example.test/tool";

    /// What came of the script, how many requests there were, and whether a file is left.
    fn run(url: &str, script: Vec<Step>) -> (Result<Vec<u8>, VerifyError>, usize, bool) {
        let dir = TempDir::new("fetch");
        let temp = dir.path().join("tool.part");
        let fetcher = ScriptedFetcher::new(script);
        let into = TempFile::create(&temp).unwrap();
        let bytes = fetch_file(&fetcher, url, into, Duration::ZERO)
            .map(|(file, _)| std::fs::read(file.path()).unwrap());
        (bytes, fetcher.asked().len(), temp.exists())
    }

    fn offline() -> Step {
        Step::Fails(FetchError::Offline("x".to_owned()))
    }

    #[test]
    fn a_failure_of_the_network_is_tried_again_three_times() {
        let (result, asked, left) = run(URL, (0..4).map(|_| offline()).collect());
        assert!(matches!(result, Err(VerifyError::Failed(_))), "{result:?}");
        assert_eq!((asked, left), (4, false));
        let (result, ..) = run(URL, vec![offline(), offline(), Step::file(*b"tool")]);
        assert_eq!(result, Ok(b"tool".to_vec()));
    }

    #[test]
    fn an_answer_without_sense_is_a_failed_check_and_a_refusal_a_failed_download() {
        let junk = io::Error::new(ErrorKind::InvalidData, "junk");
        let (result, asked, left) = run(URL, vec![Step::Fails(FetchError::Io(junk))]);
        assert!(
            matches!(result, Err(VerifyError::Verification(_))),
            "{result:?}"
        );
        assert_eq!((asked, left), (1, false));
        let (result, asked, _) = run(URL, vec![Step::Fails(FetchError::Refused(404))]);
        assert!(matches!(result, Err(VerifyError::Failed(_))), "{result:?}");
        assert_eq!(asked, 1);
    }

    #[test]
    fn an_address_that_is_not_secure_is_never_asked() {
        let (result, asked, left) = run("http://example.test/a", Vec::new());
        assert!(matches!(result, Err(VerifyError::Failed(_))));
        assert_eq!((asked, left), (0, false));
    }
}
