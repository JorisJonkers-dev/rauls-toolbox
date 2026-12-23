// SPDX-License-Identifier: GPL-3.0-only

//! The rules of a download, played with the scripted fetcher.

use nvbase_digest::Sha256;
use nvbase_fetch::{
    Answer, FetchDone, FetchError, FetchRequest, Fetcher, Receiver, ResumePoint, ScriptedFetcher,
    Step, TempFile,
};
use nvbase_jobs::{CancelToken, Event, NoProgress};

const FILE: &[u8] = b"0123456789";
const TAG: &str = "\"one\"";

fn request(max_bytes: u64) -> FetchRequest {
    FetchRequest::new("https://example.test/file".parse().unwrap(), max_bytes)
}

fn temp() -> (tempfile::TempDir, TempFile) {
    let dir = tempfile::tempdir().unwrap();
    let file = TempFile::create(&dir.path().join("file.part")).unwrap();
    (dir, file)
}

fn step(says_length: bool, breaks_after: Option<usize>, validator: Option<&str>) -> Step {
    Step::File {
        bytes: FILE.to_vec(),
        validator: validator.map(str::to_owned),
        says_length,
        breaks_after,
    }
}

fn fetch(
    fetcher: &ScriptedFetcher,
    request: &FetchRequest,
    into: &mut TempFile,
) -> Result<FetchDone, FetchError> {
    fetcher.fetch(request, into, &mut NoProgress, &CancelToken::new())
}

fn whole(length_known: bool) -> FetchDone {
    FetchDone {
        bytes: 10,
        sha256: Sha256::of(FILE),
        length_known,
    }
}

#[test]
fn a_file_comes_whole_with_its_digest_and_its_progress() {
    let (_dir, mut into) = temp();
    let mut seen = Vec::new();
    let done = ScriptedFetcher::new([Step::file(FILE)])
        .fetch(
            &request(10),
            &mut into,
            &mut |event: &Event| seen.push((event.done, event.total)),
            &CancelToken::new(),
        )
        .unwrap();
    assert_eq!(done, whole(true));
    assert_eq!(seen, [(0, 10), (3, 10), (6, 10), (9, 10), (10, 10)]);
    assert_eq!(std::fs::read(into.path()).unwrap(), FILE);
}

#[test]
fn a_file_over_the_limit_is_refused_whether_the_server_says_its_length_or_not() {
    for says_length in [true, false] {
        let (_dir, mut into) = temp();
        let fetcher = ScriptedFetcher::new([step(says_length, None, None)]);
        let error = fetch(&fetcher, &request(9), &mut into).unwrap_err();
        assert!(
            matches!(error, FetchError::TooLarge { limit: 9 }),
            "{error}"
        );
        assert!(into.bytes() <= 9);
    }
}

#[test]
fn a_download_that_was_cut_off_goes_on_where_it_ended() {
    let (_dir, mut into) = temp();
    let fetcher =
        ScriptedFetcher::new([step(true, Some(4), Some(TAG)), step(true, None, Some(TAG))]);
    let error = fetch(&fetcher, &request(10), &mut into).unwrap_err();
    let FetchError::CutOff(point) = error else {
        panic!("{error}");
    };
    assert_eq!((point.bytes(), point.validator()), (4, TAG));
    // The rest also comes after the program was started again.
    let path = into.keep().unwrap();
    let mut into = TempFile::reopen(&path).unwrap();
    let again = FetchRequest {
        resume: Some(point),
        ..request(10)
    };
    assert_eq!(fetch(&fetcher, &again, &mut into).unwrap(), whole(true));
    assert_eq!(std::fs::read(into.path()).unwrap(), FILE);
    assert_eq!(fetcher.asked()[1].resume.as_ref().unwrap().bytes(), 4);
}

#[test]
fn a_download_starts_again_when_the_server_has_another_file_or_sends_no_rest() {
    for validator in [Some("\"two\""), None] {
        let (_dir, mut into) = temp();
        let fetcher =
            ScriptedFetcher::new([step(true, Some(4), Some(TAG)), step(true, None, validator)]);
        fetch(&fetcher, &request(10), &mut into).unwrap_err();
        let again = FetchRequest {
            resume: ResumePoint::new(4, TAG),
            ..request(10)
        };
        assert_eq!(fetch(&fetcher, &again, &mut into).unwrap(), whole(true));
        assert_eq!(std::fs::read(into.path()).unwrap(), FILE);
    }
}

#[test]
fn without_a_validator_or_a_length_a_break_cannot_be_mended() {
    for (says_length, validator) in [(true, None), (true, Some("W/\"weak\"")), (false, None)] {
        let (_dir, mut into) = temp();
        let fetcher = ScriptedFetcher::new([step(says_length, Some(4), validator)]);
        let error = fetch(&fetcher, &request(10), &mut into).unwrap_err();
        assert!(matches!(error, FetchError::Offline(_)), "{error}");
        assert!(error.is_worth_retrying());
    }
}

#[test]
fn a_file_without_a_length_says_so() {
    let (_dir, mut into) = temp();
    let fetcher = ScriptedFetcher::new([step(false, None, None)]);
    assert_eq!(
        fetch(&fetcher, &request(10), &mut into).unwrap(),
        whole(false)
    );
}

#[test]
fn a_cancel_ends_the_download_between_two_pieces() {
    let (_dir, mut into) = temp();
    let cancel = CancelToken::new();
    let error = ScriptedFetcher::new([Step::file(FILE)])
        .fetch(
            &request(10),
            &mut into,
            &mut |event: &Event| {
                if event.done >= 3 {
                    cancel.cancel();
                }
            },
            &cancel,
        )
        .unwrap_err();
    assert!(matches!(error, FetchError::Stopped));
    assert_eq!(into.bytes(), 3);
}

#[test]
fn a_new_download_throws_away_what_was_there() {
    let (_dir, mut into) = temp();
    let fetcher = ScriptedFetcher::new([step(true, Some(4), None), Step::file("new")]);
    fetch(&fetcher, &request(10), &mut into).unwrap_err();
    let done = fetch(&fetcher, &request(10), &mut into).unwrap();
    assert_eq!((done.bytes, done.sha256), (3, Sha256::of(b"new")));
}

/// What a server can say that no script plays.
#[test]
fn a_rest_that_does_not_fit_is_refused() {
    let going_on = FetchRequest {
        resume: ResumePoint::new(4, TAG),
        ..request(10)
    };
    let cancel = CancelToken::new();
    // The file holds nothing, so there is nothing to go on from.
    let (_dir, mut empty) = temp();
    let mut sink = NoProgress;
    let refused = Receiver::new(&going_on, &mut empty, &mut sink, &cancel);
    assert!(matches!(refused, Err(FetchError::Changed)));

    let (_dir, mut into) = temp();
    fetch(
        &ScriptedFetcher::new([step(true, Some(4), None)]),
        &request(10),
        &mut into,
    )
    .unwrap_err();
    for (from, validator) in [(5, Some(TAG)), (4, Some("\"two\"")), (4, None)] {
        let answer = Answer {
            from,
            total: Some(10),
            validator: validator.map(str::to_owned),
        };
        let mut sink = NoProgress;
        let mut receiver = Receiver::new(&going_on, &mut into, &mut sink, &cancel).unwrap();
        assert!(matches!(
            receiver.answered(answer),
            Err(FetchError::Changed)
        ));
    }
    // The part is larger than the file may be now.
    let small = FetchRequest {
        max_bytes: 3,
        ..going_on.clone()
    };
    let mut sink = NoProgress;
    let refused = Receiver::new(&small, &mut into, &mut sink, &cancel);
    assert!(matches!(refused, Err(FetchError::TooLarge { limit: 3 })));
    // More bytes than announced are not part of the file.
    let mut sink = NoProgress;
    let mut receiver = Receiver::new(&going_on, &mut into, &mut sink, &cancel).unwrap();
    let answer = Answer {
        from: 4,
        total: Some(6),
        validator: Some(TAG.to_owned()),
    };
    receiver.answered(answer).unwrap();
    receiver.bytes(b"45").unwrap();
    assert!(matches!(receiver.bytes(b"6"), Err(FetchError::Io(_))));
}
