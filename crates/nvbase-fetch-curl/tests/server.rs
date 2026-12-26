// SPDX-License-Identifier: GPL-3.0-only

//! The real curl against a small server on this machine.

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use nvbase_digest::Sha256;
use nvbase_fetch::{
    Asker as _, Body, FetchDone, FetchError, FetchRequest, Fetcher, Header, Question,
    Reply as Said, ResumePoint, TempFile, form,
};
use nvbase_fetch_curl::CurlFetcher;
use nvbase_jobs::{CancelToken, NoProgress};

/// What the server does with one request.
enum Reply {
    /// Sends this and closes the connection.
    Sends(String),
    /// Sends this and then nothing more, with the connection open.
    Hangs(&'static str),
}

/// Answers one request after another, and gives each request as text.
fn serve(replies: Vec<Reply>) -> (String, Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let host = listener.local_addr().unwrap().to_string();
    let (asked, requests) = channel();
    thread::spawn(move || {
        let mut open: Vec<TcpStream> = Vec::new();
        for reply in replies {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = String::new();
            let mut length = 0;
            let mut input = BufReader::new(&stream);
            for line in input.by_ref().lines() {
                let line = line.unwrap();
                if line.is_empty() {
                    break;
                }
                if let Some(said) = line.strip_prefix("Content-Length: ") {
                    length = said.parse().unwrap();
                }
                request.push_str(&line);
                request.push('\n');
            }
            let mut body = vec![0; length];
            input.read_exact(&mut body).unwrap();
            request.push_str(&String::from_utf8(body).unwrap());
            let _ = asked.send(request);
            match reply {
                Reply::Sends(text) => {
                    let _ = stream.write_all(text.as_bytes());
                }
                Reply::Hangs(text) => {
                    let _ = stream.write_all(text.as_bytes());
                    open.push(stream);
                }
            }
        }
        // The connections stay open until the test is over.
        thread::sleep(Duration::from_secs(20));
    });
    (host, requests)
}

fn sends(head: &str, body: &str) -> Reply {
    Reply::Sends(format!(
        "HTTP/1.1 {head}\r\nConnection: close\r\n\r\n{body}"
    ))
}

fn request(host: &str, path: &str) -> FetchRequest {
    FetchRequest::new(format!("http://{host}{path}").parse().unwrap(), 1000)
}

fn temp() -> (tempfile::TempDir, TempFile) {
    let dir = tempfile::tempdir().unwrap();
    let file = TempFile::create(&dir.path().join("file.part")).unwrap();
    (dir, file)
}

fn fetch(request: &FetchRequest, into: &mut TempFile) -> Result<FetchDone, FetchError> {
    CurlFetcher::default().fetch(request, into, &mut NoProgress, &CancelToken::new())
}

#[test]
fn a_file_comes_with_its_headers_sent_and_its_digest() {
    let (host, requests) = serve(vec![sends("200 OK\r\nContent-Length: 10", "0123456789")]);
    let (_dir, mut into) = temp();
    let mut request = request(&host, "/a b[1].zip");
    request.headers = vec![Header::new("apikey", r#"k"e\y"#).unwrap()];
    let done = fetch(&request, &mut into).unwrap();
    assert_eq!((done.bytes, done.sha256), (10, Sha256::of(b"0123456789")));
    assert!(done.length_known);
    let asked = requests.recv().unwrap();
    assert!(asked.starts_with("GET /a%20b[1].zip HTTP/1.1\n"), "{asked}");
    assert!(asked.contains("\napikey: k\"e\\y\n"), "{asked}");
}

#[test]
fn a_download_that_breaks_off_goes_on() {
    let (host, requests) = serve(vec![
        sends("200 OK\r\nContent-Length: 10\r\nETag: \"one\"", "0123"),
        sends(
            "206 Partial Content\r\nContent-Length: 6\r\nContent-Range: bytes 4-9/10\r\nETag: \"one\"",
            "456789",
        ),
    ]);
    let (_dir, mut into) = temp();
    let mut request = request(&host, "/a");
    let error = fetch(&request, &mut into).unwrap_err();
    let FetchError::CutOff(point) = error else {
        panic!("{error}");
    };
    request.resume = Some(point);
    let done = fetch(&request, &mut into).unwrap();
    assert_eq!((done.bytes, done.sha256), (10, Sha256::of(b"0123456789")));
    requests.recv().unwrap();
    let asked = requests.recv().unwrap();
    assert!(asked.contains("\nRange: bytes=4-\n"), "{asked}");
    assert!(asked.contains("\nIf-Range: \"one\"\n"), "{asked}");
}

#[test]
fn a_server_that_says_no_is_told_apart_from_one_that_is_not_there() {
    let (host, _requests) = serve(vec![sends("404 Not Found\r\nContent-Length: 4", "gone")]);
    let (_dir, mut into) = temp();
    let error = fetch(&request(&host, "/a"), &mut into).unwrap_err();
    assert!(matches!(error, FetchError::Refused(404)), "{error}");
    assert_eq!(into.bytes(), 0);

    // A port that was free a moment ago and has no server.
    let free = TcpListener::bind("127.0.0.1:0").unwrap();
    let host = free.local_addr().unwrap().to_string();
    drop(free);
    let error = fetch(&request(&host, "/a?key=s3cret"), &mut into).unwrap_err();
    assert!(matches!(error, FetchError::Offline(_)), "{error}");
    assert!(!format!("{error} {error:?}").contains("s3cret"));
}

#[test]
fn a_redirect_is_followed_and_headers_stay_with_the_first_server() {
    let (cdn, at_cdn) = serve(vec![sends("200 OK\r\nContent-Length: 2", "ok")]);
    let (host, at_host) = serve(vec![
        sends("302 Found\r\nLocation: /b\r\nContent-Length: 5", "moved"),
        sends(&format!("302 Found\r\nLocation: http://{cdn}/c"), "moved"),
    ]);
    let (_dir, mut into) = temp();
    let mut request = request(&host, "/a");
    request.headers = vec![Header::new("apikey", "s3cret").unwrap()];
    assert_eq!(
        fetch(&request, &mut into).unwrap().sha256,
        Sha256::of(b"ok")
    );
    for path in ["/a", "/b"] {
        let asked = at_host.recv().unwrap();
        assert!(asked.starts_with(&format!("GET {path} ")) && asked.contains("s3cret"));
    }
    let asked = at_cdn.recv().unwrap();
    assert!(
        asked.starts_with("GET /c ") && !asked.contains("s3cret"),
        "{asked}"
    );
}

#[test]
fn a_body_goes_to_the_server_as_it_is_and_to_no_other_one() {
    let (host, requests) = serve(vec![
        sends("200 OK\r\nContent-Length: 2\r\nETag: \"one\"", "o"),
        sends("200 OK\r\nContent-Length: 2\r\nETag: \"one\"", "ok"),
        sends("307 Temporary Redirect\r\nLocation: /b", ""),
        sends("503 Service Unavailable", ""),
    ]);
    let text = "@{\"key\": \"s3cret\",\r\n\t\"é\": \"a\\b\"}";
    let mut request = request(&host, "/a");
    request.headers = vec![Header::new("Content-Type", "application/json").unwrap()];
    request.body = Some(Body::new(text).unwrap().repeatable());
    let (_dir, mut into) = temp();
    let error = fetch(&request, &mut into).unwrap_err();
    let FetchError::CutOff(point) = error else {
        panic!("{error}");
    };
    requests.recv().unwrap();
    // There is no rest of an answer: the whole question is asked again.
    request.resume = Some(point);
    let done = fetch(&request, &mut into).unwrap();
    assert_eq!(done.sha256, Sha256::of(b"ok"));
    let asked = requests.recv().unwrap();
    assert!(asked.starts_with("POST /a HTTP/1.1\n"), "{asked}");
    assert!(
        asked.contains("\nContent-Type: application/json\n"),
        "{asked}"
    );
    assert!(!asked.contains("Range"), "{asked}");
    request.resume = None;
    assert!(asked.ends_with(&format!("\n{text}")), "{asked}");

    // The next answer sends it on, and the one after it is never asked for.
    let error = fetch(&request, &mut into).unwrap_err();
    assert!(matches!(error, FetchError::Io(_)), "{error}");
    assert!(!format!("{error} {error:?} {request:?}").contains("s3cret"));
    assert!(requests.recv().unwrap().starts_with("POST /a "));
    assert!(requests.try_recv().is_err());
}

#[test]
fn a_redirect_in_circles_ends() {
    let circle = || sends("302 Found\r\nLocation: /a", "");
    let (host, _requests) = serve((0..6).map(|_| circle()).collect());
    let (_dir, mut into) = temp();
    let error = fetch(&request(&host, "/a"), &mut into).unwrap_err();
    assert!(matches!(error, FetchError::Io(_)), "{error}");
}

#[test]
fn a_cancel_ends_a_connection_that_gives_nothing() {
    for hangs in ["", "HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\n0123"] {
        let (host, requests) = serve(vec![Reply::Hangs(hangs)]);
        let (_dir, mut into) = temp();
        let cancel = CancelToken::new();
        let begun = Instant::now();
        let error = thread::scope(|scope| {
            let canceller = cancel.clone();
            scope.spawn(move || {
                requests.recv().unwrap();
                canceller.cancel();
            });
            CurlFetcher::default().fetch(&request(&host, "/a"), &mut into, &mut NoProgress, &cancel)
        })
        .unwrap_err();
        assert!(matches!(error, FetchError::Stopped), "{error}");
        assert!(begun.elapsed() < Duration::from_secs(15));
    }
}

#[test]
fn a_file_over_the_limit_ends_the_transfer() {
    let (host, _requests) = serve(vec![Reply::Hangs("HTTP/1.1 200 OK\r\n\r\n0123456789")]);
    let (_dir, mut into) = temp();
    let mut request = request(&host, "/a");
    request.max_bytes = 9;
    let error = fetch(&request, &mut into).unwrap_err();
    assert!(
        matches!(error, FetchError::TooLarge { limit: 9 }),
        "{error}"
    );
}

#[test]
fn an_answer_that_is_not_http_is_no_reason_to_try_again() {
    let (host, _requests) = serve(vec![Reply::Sends("what is this\r\n\r\n".to_owned())]);
    let (_dir, mut into) = temp();
    let error = fetch(&request(&host, "/a"), &mut into).unwrap_err();
    assert!(!error.is_worth_retrying(), "{error}");
}

/// A server can send lines after the file, and curl writes them into the same output.
#[test]
fn lines_after_the_file_never_become_part_of_it() {
    let chunks = |head: &str, after: &str| {
        let head = format!("200 OK\r\nTransfer-Encoding: chunked{head}");
        sends(&head, &format!("5\r\nhello\r\n0\r\n{after}\r\n"))
    };
    let (host, _requests) = serve(vec![
        chunks("\r\nContent-Length: 3", ""),
        chunks("", "X-After: 1\r\n"),
    ]);
    let (_dir, mut into) = temp();
    let done = fetch(&request(&host, "/a"), &mut into).unwrap();
    assert_eq!((done.bytes, done.length_known), (5, false));
    let error = fetch(&request(&host, "/a"), &mut into).unwrap_err();
    assert!(matches!(error, FetchError::Io(_)), "{error}");
}

#[test]
fn a_program_that_is_missing_is_named() {
    let (_dir, mut into) = temp();
    let mut request = request("127.0.0.1:1", "/a");
    request.resume = ResumePoint::new(4, "\"one\"");
    let missing = CurlFetcher::new("no-such-curl");
    let mut fetch = |request: &FetchRequest| {
        missing.fetch(request, &mut into, &mut NoProgress, &CancelToken::new())
    };
    assert!(matches!(fetch(&request), Err(FetchError::Changed)));
    request.resume = None;
    let error = fetch(&request).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("`no-such-curl` cannot be started"),
        "{error}"
    );
}

fn ask(question: &Question) -> Result<Said, FetchError> {
    CurlFetcher::default().ask(question, &CancelToken::new())
}

fn question(host: &str, path: &str) -> Question {
    Question::new(format!("http://{host}{path}").parse().unwrap())
}

#[test]
fn a_question_gets_the_status_the_headers_and_the_text_also_of_a_no() {
    let (host, requests) = serve(vec![
        sends("200 OK\r\nX-Result: 88\r\nContent-Length: 2", "{}"),
        sends("400 Bad\r\nContent-Length: 11", "{\"no\":true}"),
        sends("302 Found\r\nLocation: /b\r\nContent-Length: 0", ""),
    ]);
    let asked = Question {
        headers: vec![Header::new("Authorization", "Bearer made-up").unwrap()],
        body: Some(Body::new(form([("a b", "c&d")])).unwrap()),
        ..question(&host, "/ask")
    };
    let said = ask(&asked).unwrap();
    assert_eq!((said.status(), said.text()), (200, "{}"));
    assert_eq!(said.header("X-Result"), Some("88"));
    let sent = requests.recv().unwrap();
    assert!(sent.starts_with("POST /ask"), "{sent}");
    assert!(sent.contains("Authorization: Bearer made-up"), "{sent}");
    assert!(sent.ends_with("a%20b=c%26d"), "{sent}");
    let said = ask(&question(&host, "/ask?x=1")).unwrap();
    assert_eq!((said.status(), said.text()), (400, "{\"no\":true}"));
    assert!(requests.recv().unwrap().starts_with("GET /ask?x=1"));
    let said = ask(&question(&host, "/ask")).unwrap();
    assert_eq!(said.status(), 302, "nobody goes on to another address");
}

#[test]
fn an_answer_that_is_too_large_cut_off_or_no_text_is_an_error_that_does_not_repeat_it() {
    let chunks = "200 OK\r\nTransfer-Encoding: chunked";
    let (host, _requests) = serve(vec![
        sends("200 OK\r\nContent-Length: 9", "s3cret-90"),
        sends("200 OK\r\nContent-Length: 90", "s3cret"),
        sends(chunks, "2\r\nab\r\n0\r\nX-Late: s3cret\r\n\r\n"),
    ]);
    let small = Question {
        max_bytes: 8,
        ..question(&host, "/a")
    };
    let large = ask(&small).unwrap_err();
    assert!(
        matches!(large, FetchError::TooLarge { limit: 8 }),
        "{large}"
    );
    let cut = ask(&question(&host, "/a")).unwrap_err();
    assert!(matches!(cut, FetchError::Offline(_)), "{cut}");
    assert!(!format!("{large} {cut} {cut:?}").contains("s3cret"));
    let said = ask(&question(&host, "/a")).unwrap();
    assert_eq!(said.text(), "ab", "a late header is no text");
}

#[test]
fn a_question_that_is_cancelled_stops_waiting() {
    let (host, _requests) = serve(vec![Reply::Hangs("HTTP/1.1 200 OK\r\n")]);
    let cancel = CancelToken::new();
    let stop = cancel.clone();
    let stopper = thread::spawn(move || {
        thread::sleep(Duration::from_millis(50));
        stop.cancel();
    });
    let ended = CurlFetcher::default().ask(&question(&host, "/a"), &cancel);
    assert!(matches!(ended, Err(FetchError::Stopped)), "{ended:?}");
    stopper.join().unwrap();
}
