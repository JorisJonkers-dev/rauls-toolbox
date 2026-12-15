// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Downloads the files of a mod list from Nexus for a Premium account (docs/adr/0024, docs/adr/0027).
//!
//! A [`Fetcher`] moves the bytes of a signed address to a file; [`CurlFetcher`] does it through `curl` (never the
//! API transport, which keeps answers in memory). [`run`] goes through the wanted files one at a time: it asks for a
//! link, fetches, checks the size and md5 Nexus gave, retries a damaged file with a fresh link, and stops with a plain
//! reason when the account is refused (Premium ended) or Nexus asks to slow down. A file already in place and correct
//! is not fetched again, so a stopped run resumes by running again.

use std::fmt::{self, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use raul_runner::{Call, NETWORK_ENV, Runner};

use super::client::{DownloadLink, NexusApi, NexusError, TransportError};
use super::redact::redact;

/// How many fetches of one file are tried before it is reported as failed (each with a fresh link).
pub const ATTEMPTS: u32 = 3;

/// Moves the bytes of a signed address into a file.
pub trait Fetcher {
    /// Downloads `url` into `into`, replacing it.
    ///
    /// # Errors
    /// When the bytes could not be fetched. The text never carries the address.
    fn fetch(&self, url: &str, into: &Path) -> Result<(), TransportError>;
}

/// `url` with each character an address cannot hold percent-encoded: Nexus gives CDN addresses with the file name
/// as it is, spaces included, and curl refuses those (exit code 3). `%` and the reserved characters stay, so an
/// address that is already encoded does not change.
#[must_use]
pub fn url_safe(url: &str) -> String {
    let mut out = String::with_capacity(url.len());
    for byte in url.bytes() {
        if byte.is_ascii_graphic()
            && !matches!(
                byte,
                b'"' | b'<' | b'>' | b'\\' | b'^' | b'`' | b'{' | b'|' | b'}'
            )
        {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
    }
    out
}

/// `curl` as a [`Fetcher`]: the address and the output path go to `curl` on standard input, as the API transport does.
#[derive(Debug, Clone)]
pub struct CurlFetcher {
    /// The `curl` program.
    pub curl: PathBuf,
}

impl Fetcher for CurlFetcher {
    fn fetch(&self, url: &str, into: &Path) -> Result<(), TransportError> {
        let out = into.to_string_lossy();
        if url.chars().any(char::is_control) || out.chars().any(char::is_control) {
            return Err(TransportError(
                "a download value holds a control character".into(),
            ));
        }
        let url = url_safe(url);
        let config = format!(
            "url = \"{}\"\noutput = \"{}\"\n",
            url.replace('\\', "\\\\").replace('"', "\\\""),
            out.replace('\\', "\\\\").replace('"', "\\\"")
        );
        let runner = Runner {
            timeout: Duration::from_hours(1),
            max_output: 64 * 1024,
            ..Runner::default()
        }
        .inherit(NETWORK_ENV);
        let args: Vec<std::ffi::OsString> = [
            "--disable",
            "--silent",
            "--show-error",
            "--fail",
            "--proto",
            "=https",
            "--config",
            "-",
        ]
        .map(std::ffi::OsString::from)
        .to_vec();
        let mut call = Call::new("curl", &self.curl, &args);
        call.stdin = Some(config.as_bytes());
        let done = runner
            .run_any(&call)
            .map_err(|e| TransportError(redact(&e.to_string(), None)))?;
        if done.exit_code != 0 {
            return Err(TransportError(format!(
                "curl exited with {}: {}",
                done.exit_code,
                redact(done.stderr.trim(), None)
            )));
        }
        Ok(())
    }
}

/// One file of a mod list that is wanted from Nexus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    /// The game's Nexus name (`newvegas`).
    pub game: String,
    /// The mod's id.
    pub mod_id: u64,
    /// The file's id.
    pub file_id: u64,
    /// The file name it is saved under.
    pub name: String,
    /// The size Nexus gives, in bytes.
    pub size: u64,
    /// The size is only known to the kilobyte (Nexus's file list gives no more), so a file within a kilobyte of it is
    /// right; `0` with this set means no size is known and any file with content passes.
    pub size_approx: bool,
    /// The md5 Nexus gives, lowercase hex; `None` when the list does not name one (the size is then the check).
    pub md5: Option<String>,
}

/// What the queue reports while it goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A file is being fetched (index into the wanted list).
    Started(usize),
    /// A file was fetched and checked against its size (and md5, when the list has one).
    Verified(usize),
    /// An attempt at a file failed and another one follows: the attempt that failed (from 1) and why.
    Retry(usize, u32, String),
    /// A file is in place and checked.
    Done(usize),
    /// A file is not on this account's API link: it has to be downloaded by hand from `page`.
    ByHand(usize, String),
    /// A file failed every attempt; the reason is plain text.
    Failed(usize, String),
}

/// Why the run stopped before the end of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    /// The person asked to stop.
    Cancelled,
    /// Nexus no longer gives links to this account (Premium ended, or the key was refused).
    PremiumEnded,
    /// Nexus asked to slow down; run again later, the finished files stay.
    RateLimited(String),
}

/// The result of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    /// Indexes of files that are in place and checked.
    pub done: Vec<usize>,
    /// Indexes of files that need a hand download, with their pages.
    pub by_hand: Vec<(usize, String)>,
    /// Indexes of files that failed, with the reason.
    pub failed: Vec<(usize, String)>,
    /// Set when the run did not reach the end of the list.
    pub stopped: Option<Stop>,
}

/// Where a file of `wanted` is saved in `dest`.
#[must_use]
pub fn place(dest: &Path, wanted: &Wanted) -> PathBuf {
    dest.join(&wanted.name)
}

/// Whether the file at `path` has the size and md5 Nexus gave.
///
/// # Errors
/// When the file cannot be read; a file that is wrong is `Ok(false)`.
pub fn is_intact(path: &Path, wanted: &Wanted) -> std::io::Result<bool> {
    let size = std::fs::metadata(path)?.len();
    let right = if !wanted.size_approx {
        size == wanted.size
    } else if wanted.size == 0 {
        size > 0
    } else {
        size.abs_diff(wanted.size) <= 1024
    };
    if !right {
        return Ok(false);
    }
    match &wanted.md5 {
        Some(md5) => Ok(raul_modlist::watch::md5_file(path)?.eq_ignore_ascii_case(md5)),
        None => Ok(true),
    }
}

/// Runs the queue. Files already in place and intact are skipped. `stop` is checked between files and between attempts.
pub fn run(
    api: &dyn NexusApi,
    fetcher: &dyn Fetcher,
    wanted: &[Wanted],
    dest: &Path,
    stop: &AtomicBool,
    mut on: impl FnMut(Event),
) -> Summary {
    let mut summary = Summary {
        done: Vec::new(),
        by_hand: Vec::new(),
        failed: Vec::new(),
        stopped: None,
    };
    if let Err(e) = std::fs::create_dir_all(dest) {
        let why = format!("the download folder: {e}");
        for index in 0..wanted.len() {
            on(Event::Failed(index, why.clone()));
            summary.failed.push((index, why.clone()));
        }
        return summary;
    }
    for (index, file) in wanted.iter().enumerate() {
        if stop.load(Ordering::SeqCst) {
            summary.stopped = Some(Stop::Cancelled);
            break;
        }
        let path = place(dest, file);
        if is_intact(&path, file).unwrap_or(false) {
            summary.done.push(index);
            on(Event::Verified(index));
            on(Event::Done(index));
            continue;
        }
        on(Event::Started(index));
        match fetch_one(api, fetcher, (index, file), &path, stop, &mut on) {
            Ok(()) => {
                summary.done.push(index);
                on(Event::Done(index));
            }
            Err(Halt::ByHand(page)) => {
                on(Event::ByHand(index, page.clone()));
                summary.by_hand.push((index, page));
            }
            Err(Halt::Stop(stop_reason)) => {
                summary.stopped = Some(stop_reason);
                break;
            }
            Err(Halt::Failed(why)) => {
                on(Event::Failed(index, why.clone()));
                summary.failed.push((index, why));
            }
        }
    }
    summary
}

enum Halt {
    ByHand(String),
    Stop(Stop),
    Failed(String),
}

fn fetch_one(
    api: &dyn NexusApi,
    fetcher: &dyn Fetcher,
    (index, file): (usize, &Wanted),
    path: &Path,
    stop: &AtomicBool,
    on: &mut impl FnMut(Event),
) -> Result<(), Halt> {
    let mut last = String::new();
    for attempt in 1..=ATTEMPTS {
        if attempt > 1 {
            on(Event::Retry(index, attempt - 1, last.clone()));
        }
        if stop.load(Ordering::SeqCst) {
            return Err(Halt::Stop(Stop::Cancelled));
        }
        let link = match api.download_link(&file.game, file.mod_id, file.file_id, None) {
            Ok(DownloadLink::Links(links)) => links,
            Ok(DownloadLink::NeedsPremiumOrManual { page }) => return Err(Halt::ByHand(page)),
            Err(NexusError::RateLimited(limit)) => {
                return Err(Halt::Stop(Stop::RateLimited(limit.describe())));
            }
            Err(NexusError::Unauthorized) => return Err(Halt::Stop(Stop::PremiumEnded)),
            Err(e) => {
                last = e.to_string();
                continue;
            }
        };
        let Some(first) = link.first() else {
            last = "Nexus gave no download address".into();
            continue;
        };
        if let Err(e) = fetcher.fetch(&first.uri, path) {
            last = e.0;
            let _ = std::fs::remove_file(path);
            continue;
        }
        match is_intact(path, file) {
            Ok(true) => {
                on(Event::Verified(index));
                return Ok(());
            }
            Ok(false) => {
                last = "the file is damaged (its size or checksum differs from Nexus)".into();
                let _ = std::fs::remove_file(path);
            }
            Err(e) => {
                last = format!("the file could not be checked: {e}");
                let _ = std::fs::remove_file(path);
            }
        }
    }
    Err(Halt::Failed(last))
}

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Stop::Cancelled => f.write_str("cancelled"),
            Stop::PremiumEnded => f.write_str("Nexus no longer gives downloads to this account"),
            Stop::RateLimited(limit) => write!(f, "Nexus asked to slow down ({limit})"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nexus::client::{
        DownloadUri, FileEntry, Md5Match, ModInfo, NxmGrant, RateLimit, Validated,
    };
    use std::cell::RefCell;

    /// `abc` as bytes: size 3, md5 900150983cd24fb0d6963f7d28e17f72 (the published md5 of "abc").
    const GOOD: &str = "abc";
    const GOOD_MD5: &str = "900150983cd24fb0d6963f7d28e17f72";

    #[test]
    fn an_address_with_spaces_in_its_file_name_is_percent_encoded_for_curl() {
        assert_eq!(
            url_safe("https://cdn.example/1/Lucky 38 Exterior Remastered.zip?md5=ab&expires=1"),
            "https://cdn.example/1/Lucky%2038%20Exterior%20Remastered.zip?md5=ab&expires=1"
        );
        assert_eq!(
            url_safe("https://x/a\"b{c}é"),
            "https://x/a%22b%7Bc%7D%C3%A9"
        );
        // Already encoded, or nothing to encode: unchanged.
        let done = "https://cdn.example/1/A%20B.7z?user_id=5&md5=x#top";
        assert_eq!(url_safe(done), done);
    }

    fn file(name: &str, id: u64) -> Wanted {
        Wanted {
            game: "newvegas".into(),
            mod_id: 42,
            file_id: id,
            name: name.into(),
            size: 3,
            size_approx: false,
            md5: Some(GOOD_MD5.into()),
        }
    }

    enum Answer {
        Link,
        ByHand,
        Limit,
        Refused,
    }

    struct Api {
        answers: RefCell<Vec<Answer>>,
    }

    impl NexusApi for Api {
        fn validate(&self) -> Result<Validated, NexusError> {
            unreachable!()
        }
        fn mod_info(&self, _: &str, _: u64) -> Result<ModInfo, NexusError> {
            unreachable!()
        }
        fn file_list(&self, _: &str, _: u64) -> Result<Vec<FileEntry>, NexusError> {
            unreachable!()
        }
        fn md5_lookup(&self, _: &str, _: &str) -> Result<Vec<Md5Match>, NexusError> {
            unreachable!()
        }
        fn download_link(
            &self,
            _: &str,
            _: u64,
            file_id: u64,
            _: Option<&NxmGrant>,
        ) -> Result<DownloadLink, NexusError> {
            let answer = self.answers.borrow_mut().remove(0);
            match answer {
                Answer::Link => Ok(DownloadLink::Links(vec![DownloadUri {
                    name: "cdn".into(),
                    short_name: "cdn".into(),
                    uri: format!("https://cdn.example/{file_id}.7z?expires=1"),
                }])),
                Answer::ByHand => Ok(DownloadLink::NeedsPremiumOrManual {
                    page: format!(
                        "https://www.nexusmods.com/newvegas/mods/42?tab=files&file_id={file_id}"
                    ),
                }),
                Answer::Limit => Err(NexusError::RateLimited(RateLimit {
                    hourly_remaining: Some(0),
                    daily_remaining: Some(5),
                })),
                Answer::Refused => Err(NexusError::Unauthorized),
            }
        }
        fn rate_limit(&self) -> Option<RateLimit> {
            None
        }
    }

    /// Writes `content` for every fetch, or fails when `fail` is set.
    struct Cdn {
        content: &'static str,
        fail: bool,
        fetched: RefCell<Vec<String>>,
    }

    impl Fetcher for Cdn {
        fn fetch(&self, url: &str, into: &Path) -> Result<(), TransportError> {
            self.fetched.borrow_mut().push(url.to_owned());
            if self.fail {
                return Err(TransportError("connection reset".into()));
            }
            std::fs::write(into, self.content).map_err(|e| TransportError(e.to_string()))
        }
    }

    fn api(answers: Vec<Answer>) -> Api {
        Api {
            answers: RefCell::new(answers),
        }
    }

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("raul-nexus-dl-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn a_premium_account_gets_each_file_checked_and_a_present_one_is_not_fetched_again() {
        let d = dir("premium");
        let wanted = vec![file("one.7z", 1), file("two.7z", 2)];
        let cdn = Cdn {
            content: GOOD,
            fail: false,
            fetched: RefCell::default(),
        };
        let stop = AtomicBool::new(false);
        let mut events = Vec::new();
        let first = run(
            &api(vec![Answer::Link, Answer::Link]),
            &cdn,
            &wanted,
            &d,
            &stop,
            |e| events.push(e),
        );
        assert_eq!(first.done, vec![0, 1]);
        assert_eq!(first.stopped, None);
        assert_eq!(cdn.fetched.borrow().len(), 2);
        assert!(events.contains(&Event::Done(1)));

        // A second run finds both files intact and asks Nexus for nothing.
        let second = run(&api(vec![]), &cdn, &wanted, &d, &stop, |_| {});
        assert_eq!(second.done, vec![0, 1]);
        assert_eq!(cdn.fetched.borrow().len(), 2);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_damaged_file_is_fetched_again_with_a_fresh_link_then_reported() {
        let d = dir("damaged");
        let wanted = vec![file("bad.7z", 3)];
        let cdn = Cdn {
            content: "xyz",
            fail: false,
            fetched: RefCell::default(),
        };
        let stop = AtomicBool::new(false);
        let s = run(
            &api(vec![Answer::Link, Answer::Link, Answer::Link]),
            &cdn,
            &wanted,
            &d,
            &stop,
            |_| {},
        );
        assert_eq!(cdn.fetched.borrow().len(), ATTEMPTS as usize);
        assert_eq!(s.failed.len(), 1);
        assert!(s.failed[0].1.contains("damaged"), "{:?}", s.failed);
        assert!(!d.join("bad.7z").exists());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_free_account_gets_the_page_of_each_file_and_no_fetch() {
        let d = dir("free");
        let wanted = vec![file("one.7z", 1)];
        let cdn = Cdn {
            content: GOOD,
            fail: false,
            fetched: RefCell::default(),
        };
        let stop = AtomicBool::new(false);
        let mut events = Vec::new();
        let s = run(&api(vec![Answer::ByHand]), &cdn, &wanted, &d, &stop, |e| {
            events.push(e);
        });
        assert!(cdn.fetched.borrow().is_empty());
        assert_eq!(s.by_hand.len(), 1);
        assert!(matches!(events[1], Event::ByHand(0, _)));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_refused_account_stops_the_run_as_premium_ended_and_keeps_what_is_done() {
        let d = dir("ended");
        let wanted = vec![file("one.7z", 1), file("two.7z", 2)];
        let cdn = Cdn {
            content: GOOD,
            fail: false,
            fetched: RefCell::default(),
        };
        let stop = AtomicBool::new(false);
        let s = run(
            &api(vec![Answer::Link, Answer::Refused]),
            &cdn,
            &wanted,
            &d,
            &stop,
            |_| {},
        );
        assert_eq!(s.done, vec![0]);
        assert_eq!(s.stopped, Some(Stop::PremiumEnded));
        assert!(d.join("one.7z").exists());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_rate_limit_stops_the_run_for_a_later_one() {
        let d = dir("limit");
        let wanted = vec![file("one.7z", 1)];
        let cdn = Cdn {
            content: GOOD,
            fail: false,
            fetched: RefCell::default(),
        };
        let stop = AtomicBool::new(false);
        let s = run(&api(vec![Answer::Limit]), &cdn, &wanted, &d, &stop, |_| {});
        assert!(matches!(s.stopped, Some(Stop::RateLimited(ref t)) if t.contains("0 this hour")));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn cancelling_stops_before_the_next_file_and_a_transport_failure_is_retried_and_reported() {
        let d = dir("cancel");
        let wanted = vec![file("one.7z", 1), file("two.7z", 2)];
        let cdn = Cdn {
            content: GOOD,
            fail: true,
            fetched: RefCell::default(),
        };
        let stop = AtomicBool::new(false);
        let s = run(
            &api(vec![
                Answer::Link,
                Answer::Link,
                Answer::Link,
                Answer::Link,
                Answer::Link,
                Answer::Link,
            ]),
            &cdn,
            &wanted,
            &d,
            &stop,
            |_| {},
        );
        assert_eq!(s.failed.len(), 2);
        assert!(s.failed[0].1.contains("connection reset"));

        stop.store(true, Ordering::SeqCst);
        let s = run(&api(vec![]), &cdn, &wanted, &d, &stop, |_| {});
        assert_eq!(s.stopped, Some(Stop::Cancelled));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn the_address_never_appears_in_an_event_or_a_reason() {
        let d = dir("address");
        let wanted = vec![file("one.7z", 1)];
        let cdn = Cdn {
            content: "xyz",
            fail: false,
            fetched: RefCell::default(),
        };
        let stop = AtomicBool::new(false);
        let mut seen = String::new();
        let s = run(
            &api(vec![Answer::Link, Answer::Link, Answer::Link]),
            &cdn,
            &wanted,
            &d,
            &stop,
            |e| {
                let _ = write!(seen, "{e:?}");
            },
        );
        assert!(!format!("{s:?}{seen}").contains("cdn.example"));
        let _ = std::fs::remove_dir_all(d);
    }

    /// Answers with a link that names no address, or with a transport failure.
    struct Odd(RefCell<usize>);

    impl NexusApi for Odd {
        fn validate(&self) -> Result<Validated, NexusError> {
            unreachable!()
        }
        fn mod_info(&self, _: &str, _: u64) -> Result<ModInfo, NexusError> {
            unreachable!()
        }
        fn file_list(&self, _: &str, _: u64) -> Result<Vec<FileEntry>, NexusError> {
            unreachable!()
        }
        fn md5_lookup(&self, _: &str, _: &str) -> Result<Vec<Md5Match>, NexusError> {
            unreachable!()
        }
        fn download_link(
            &self,
            _: &str,
            _: u64,
            _: u64,
            _: Option<&NxmGrant>,
        ) -> Result<DownloadLink, NexusError> {
            let mut n = self.0.borrow_mut();
            *n += 1;
            if *n == 1 {
                Ok(DownloadLink::Links(Vec::new()))
            } else {
                Err(NexusError::Transport("connection reset".into()))
            }
        }
        fn rate_limit(&self) -> Option<RateLimit> {
            None
        }
    }

    /// Writes nothing, so the file cannot be checked afterwards.
    struct Silent;

    impl Fetcher for Silent {
        fn fetch(&self, _: &str, _: &Path) -> Result<(), TransportError> {
            Ok(())
        }
    }

    /// Stops the run from inside a fetch, then fails it.
    struct StopHere<'a>(&'a AtomicBool);

    impl Fetcher for StopHere<'_> {
        fn fetch(&self, _: &str, _: &Path) -> Result<(), TransportError> {
            self.0.store(true, Ordering::SeqCst);
            Err(TransportError("interrupted".into()))
        }
    }

    #[test]
    fn a_link_without_an_address_and_a_transport_failure_are_retried_then_reported() {
        let d = dir("odd");
        let wanted = vec![file("odd.7z", 9)];
        let stop = AtomicBool::new(false);
        let s = run(&Odd(RefCell::new(0)), &Silent, &wanted, &d, &stop, |_| {});
        assert_eq!(s.failed.len(), 1);
        assert!(s.failed[0].1.contains("connection reset"), "{:?}", s.failed);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_file_that_cannot_be_checked_after_its_fetch_is_reported_as_such() {
        let d = dir("unchecked");
        let wanted = vec![file("gone.7z", 8)];
        let stop = AtomicBool::new(false);
        let answers = api(vec![Answer::Link, Answer::Link, Answer::Link]);
        let s = run(&answers, &Silent, &wanted, &d, &stop, |_| {});
        assert!(
            s.failed[0].1.contains("could not be checked"),
            "{:?}",
            s.failed
        );
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_stop_during_a_fetch_ends_the_run_before_the_next_attempt() {
        let d = dir("stop-inside");
        let wanted = vec![file("one.7z", 1), file("two.7z", 2)];
        let stop = AtomicBool::new(false);
        let s = run(
            &api(vec![Answer::Link]),
            &StopHere(&stop),
            &wanted,
            &d,
            &stop,
            |_| {},
        );
        assert_eq!(s.stopped, Some(Stop::Cancelled));
        assert_eq!(s.done, Vec::<usize>::new());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_download_folder_that_cannot_be_made_fails_every_file() {
        let d = dir("blocked");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("blocker"), "x").unwrap();
        let wanted = vec![file("one.7z", 1), file("two.7z", 2)];
        let stop = AtomicBool::new(false);
        let mut events = Vec::new();
        let s = run(
            &api(vec![]),
            &Silent,
            &wanted,
            &d.join("blocker").join("sub"),
            &stop,
            |e| events.push(e),
        );
        assert_eq!(s.failed.len(), 2);
        assert!(
            s.failed[1].1.contains("the download folder"),
            "{:?}",
            s.failed
        );
        assert!(matches!(events[0], Event::Failed(0, _)));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_value_with_a_control_character_is_refused_before_curl_runs() {
        let fetcher = CurlFetcher {
            curl: PathBuf::from("/nonexistent/raul-curl"),
        };
        let err = fetcher
            .fetch(
                "https://cdn.example/a\n.7z",
                &std::env::temp_dir().join("x"),
            )
            .unwrap_err();
        assert!(err.0.contains("control character"), "{}", err.0);
    }

    #[test]
    fn a_curl_program_that_is_missing_is_a_transport_failure() {
        let fetcher = CurlFetcher {
            curl: PathBuf::from("/nonexistent/raul-curl"),
        };
        assert!(
            fetcher
                .fetch("https://cdn.example/a.7z", &std::env::temp_dir().join("x"))
                .is_err()
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_curl_that_exits_with_an_error_is_reported_with_its_code() {
        let fetcher = CurlFetcher {
            curl: PathBuf::from("/usr/bin/false"),
        };
        let err = fetcher
            .fetch("https://cdn.example/a.7z", &std::env::temp_dir().join("x"))
            .unwrap_err();
        assert!(err.0.starts_with("curl exited with 1"), "{}", err.0);
    }

    #[cfg(unix)]
    #[test]
    fn a_curl_that_exits_cleanly_is_a_fetch() {
        let fetcher = CurlFetcher {
            curl: PathBuf::from("/usr/bin/true"),
        };
        assert!(
            fetcher
                .fetch("https://cdn.example/a.7z", &std::env::temp_dir().join("x"))
                .is_ok()
        );
    }

    #[test]
    fn a_file_known_to_the_kilobyte_is_intact_within_a_kilobyte_and_one_without_a_size_when_it_has_content()
     {
        let d = dir("approx");
        std::fs::create_dir_all(&d).unwrap();
        let path = d.join("f.7z");
        std::fs::write(&path, "abc").unwrap();
        let mut w = file("f.7z", 1);
        w.md5 = None;
        w.size_approx = true;
        w.size = 1024;
        assert!(
            is_intact(&path, &w).unwrap(),
            "3 bytes is within a kilobyte of 1 KB"
        );
        w.size = 4096;
        assert!(!is_intact(&path, &w).unwrap());
        w.size = 0;
        assert!(is_intact(&path, &w).unwrap());
        std::fs::write(&path, "").unwrap();
        assert!(
            !is_intact(&path, &w).unwrap(),
            "an empty file is not a download"
        );
        let _ = std::fs::remove_dir_all(d);
    }
}
