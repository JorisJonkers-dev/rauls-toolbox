// SPDX-License-Identifier: GPL-3.0-only

//! Which failures are tried again, and from where.

use std::io;
use std::time::Duration;

use nvbase_fetch::{
    Body, FetchDone, FetchError, FetchRequest, Fetcher, ResumePoint, Retries, ScriptedFetcher,
    Step, TempFile,
};
use nvbase_jobs::{CancelToken, NoProgress, ProgressSink};

const THREE: Retries = Retries {
    times: 3,
    delay: Duration::ZERO,
};

fn request() -> FetchRequest {
    FetchRequest::new("https://example.test/a".parse().unwrap(), 1000)
}

/// The bytes that came, and from where each request asked.
fn run(script: Vec<Step>) -> (Result<Vec<u8>, FetchError>, Vec<Option<u64>>) {
    ask(request(), script)
}

fn ask(
    request: FetchRequest,
    script: Vec<Step>,
) -> (Result<Vec<u8>, FetchError>, Vec<Option<u64>>) {
    let dir = tempfile::tempdir().unwrap();
    let mut into = TempFile::create(&dir.path().join("a.part")).unwrap();
    let fetcher = ScriptedFetcher::new(script);
    let result = THREE
        .fetch(
            &fetcher,
            request,
            &mut into,
            &mut NoProgress,
            &CancelToken::new(),
        )
        .map(|_| std::fs::read(into.path()).unwrap());
    let from = fetcher
        .asked()
        .iter()
        .map(|r| r.resume.as_ref().map(ResumePoint::bytes))
        .collect();
    (result, from)
}

fn offline() -> Step {
    Step::Fails(FetchError::Offline("x".to_owned()))
}

fn sends(bytes: &[u8], breaks_after: Option<usize>, validator: Option<&str>) -> Step {
    Step::File {
        bytes: bytes.to_vec(),
        validator: validator.map(str::to_owned),
        says_length: true,
        breaks_after,
    }
}

#[test]
fn a_failure_that_can_pass_is_tried_again_and_the_last_one_is_told() {
    let (result, from) = run(vec![offline(), offline(), offline(), Step::file(*b"a")]);
    assert_eq!((result.unwrap(), from.len()), (b"a".to_vec(), 4));
    let last = Step::Fails(FetchError::Refused(503));
    let (result, from) = run(vec![offline(), offline(), offline(), last]);
    assert!(matches!(result, Err(FetchError::Refused(503))));
    assert_eq!(from.len(), 4);
}

#[test]
fn a_body_is_sent_again_only_when_it_may_be_and_its_answer_starts_anew() {
    let body = Body::new("{}").unwrap();
    let mut request = request();
    request.body = Some(body.clone());
    let (result, from) = ask(request.clone(), vec![offline()]);
    assert!(matches!(result, Err(FetchError::Offline(_))));
    assert_eq!(from, [None]);
    request.body = Some(body.repeatable());
    let breaks = sends(b"0123456789", Some(4), Some("\"one\""));
    let (result, from) = ask(request, vec![breaks, Step::file(*b"0123456789")]);
    assert_eq!(
        (result.unwrap(), from),
        (b"0123456789".to_vec(), vec![None, None])
    );
}

#[test]
fn a_failure_that_stays_is_not_tried_again() {
    for error in [
        FetchError::Refused(404),
        FetchError::TooLarge { limit: 1 },
        FetchError::Io(io::Error::other("disk")),
        FetchError::Stopped,
    ] {
        let (result, from) = run(vec![Step::Fails(error)]);
        assert!(result.is_err());
        assert_eq!(from.len(), 1);
    }
}

#[test]
fn a_download_that_was_cut_off_goes_on_where_it_ended() {
    let one = Some("\"1\"");
    let (result, from) = run(vec![
        sends(b"the file", Some(5), one),
        offline(),
        sends(b"the file", None, one),
    ]);
    assert_eq!(result.unwrap(), b"the file");
    assert_eq!(from, [None, Some(5), Some(5)]);
}

#[test]
fn another_file_on_the_server_starts_again() {
    let (result, from) = run(vec![
        sends(b"the file", Some(5), Some("\"1\"")),
        Step::Fails(FetchError::Changed),
        sends(b"new", None, Some("\"2\"")),
    ]);
    assert_eq!(result.unwrap(), b"new");
    assert_eq!(from, [None, Some(5), None]);
    // The server sends it from the start by itself, and says no validator to go on from.
    let (result, from) = run(vec![
        sends(b"the file", Some(5), Some("\"1\"")),
        sends(b"new", Some(2), None),
        Step::file(*b"new"),
    ]);
    assert_eq!(result.unwrap(), b"new");
    assert_eq!(from, [None, Some(5), None]);
}

#[test]
fn another_file_that_breaks_off_at_the_same_place_is_not_gone_on_with() {
    let one = Some("\"1\"");
    let (result, from) = run(vec![
        sends(b"the file", Some(5), one),
        sends(b"other file", Some(5), None),
        sends(b"the file", None, one),
    ]);
    assert_eq!(result.unwrap(), b"the file");
    assert_eq!(from, [None, Some(5), None]);
}

/// Is offline, and cancels the job while it says so.
struct Cancels<'a>(&'a CancelToken);

impl Fetcher for Cancels<'_> {
    fn fetch(
        &self,
        _: &FetchRequest,
        _: &mut TempFile,
        _: &mut dyn ProgressSink,
        _: &CancelToken,
    ) -> Result<FetchDone, FetchError> {
        self.0.cancel();
        Err(FetchError::Offline("x".to_owned()))
    }
}

#[test]
fn a_cancel_ends_the_wait() {
    let dir = tempfile::tempdir().unwrap();
    let mut into = TempFile::create(&dir.path().join("a.part")).unwrap();
    let cancel = CancelToken::new();
    let slow = Retries {
        times: 1,
        delay: Duration::from_secs(3600),
    };
    let result = slow.fetch(
        &Cancels(&cancel),
        request(),
        &mut into,
        &mut NoProgress,
        &cancel,
    );
    assert!(matches!(result, Err(FetchError::Stopped)));
}
