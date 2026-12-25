// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Downloads the files of a mod list from Nexus for a Premium account (docs/adr/0024, docs/adr/0027).
//!
//! The [`Fetcher`] that the caller hands in moves the bytes. [`run`] goes through the wanted files one at a time: it
//! asks for a link, fetches into a file beside the real place, checks the size and md5 Nexus gave, goes on with a file
//! that was cut off and starts again with a damaged one, each time with a fresh link, and stops with a plain
//! reason when the account is refused (Premium ended) or Nexus asks to slow down. A file already in place and correct
//! is not fetched again, so a stopped run resumes by running again.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use nvbase_fetch::{Expected, FetchError, FetchRequest, Fetcher, TempFile};
use nvbase_jobs::{CancelToken, NoProgress};

use super::client::{DownloadLink, NexusApi, NexusError};

/// How many fetches of one file are tried before it is reported as failed (each with a fresh link).
pub const ATTEMPTS: u32 = 3;

/// The largest file that is taken when nobody says how large it is.
pub const LARGEST: u64 = 64 * 1024 * 1024 * 1024;

/// An empty file for the download that goes to `place`. Its name says to everything that looks into the folder that it
/// is not whole.
///
/// # Errors
/// The error of the file system.
pub fn part_of(place: &Path) -> std::io::Result<TempFile> {
    let name = place.file_name().unwrap_or_default().to_string_lossy();
    let folder = place.parent().unwrap_or(Path::new("."));
    TempFile::create_in(folder, &name, ".raul-part")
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

/// Where a file of `wanted` is saved in `dest`; `None` when its name could lead out of it, as `.. ` does on Windows.
#[must_use]
pub fn place(dest: &Path, wanted: &Wanted) -> Option<PathBuf> {
    let name = wanted.name.as_str();
    let plain = !name.is_empty() && !name.ends_with(['.', ' ']) && !name.contains(['/', '\\', ':']);
    plain.then(|| dest.join(name))
}

/// The most bytes that the file can have.
const fn largest(wanted: &Wanted) -> u64 {
    match (wanted.size_approx, wanted.size) {
        (true, 0) => LARGEST,
        (true, size) => size.saturating_add(1024),
        (false, size) => size,
    }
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
        let Some(path) = place(dest, file) else {
            let why = format!("`{}` is not a plain file name", file.name);
            on(Event::Failed(index, why.clone()));
            summary.failed.push((index, why));
            continue;
        };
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
    const DAMAGED: &str = "the file is damaged (its size or checksum differs from Nexus)";
    let mut last = String::new();
    let mut into = part_of(path).map_err(|e| Halt::Failed(format!("the download folder: {e}")))?;
    let mut resume = None;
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
        let address = match first.uri.parse() {
            Ok(address) => address,
            Err(e) => {
                last = format!("Nexus gave a download address that cannot be used: {e}");
                continue;
            }
        };
        let mut request = FetchRequest::new(address, largest(file));
        request.resume = resume.take();
        let cancel = CancelToken::current();
        match fetcher.fetch(&request, &mut into, &mut NoProgress, &cancel) {
            Ok(done) if !done.length_known && file.md5.is_none() && file.size == 0 => {
                last = "nothing says how long the file is, so it may be cut off".into();
                continue;
            }
            Ok(_) => {}
            // A stop can also end a fetch in another way, such as a program that hears it too.
            Err(_) if cancel.is_cancelled() || stop.load(Ordering::SeqCst) => {
                return Err(Halt::Stop(Stop::Cancelled));
            }
            Err(e) => {
                last = match e {
                    FetchError::TooLarge { .. } => DAMAGED.to_owned(),
                    _ => e.to_string(),
                };
                if !matches!(e, FetchError::Changed | FetchError::TooLarge { .. }) {
                    // The next link leads to the same file, so the part that is there still counts.
                    resume = into.point();
                }
                continue;
            }
        }
        match is_intact(into.path(), file) {
            Ok(true) => {
                into.accept(Expected::NotPinned, path)
                    .map_err(|e| Halt::Failed(e.to_string()))?;
                on(Event::Verified(index));
                return Ok(());
            }
            Ok(false) => DAMAGED.clone_into(&mut last),
            Err(e) => last = format!("the file could not be checked: {e}"),
        }
    }
    // An install takes a file by its name, so one that is known to be another file goes.
    if matches!(is_intact(path, file), Ok(false)) {
        let _ = std::fs::remove_file(path);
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
    use nvbase_fetch::{FetchDone, ScriptedFetcher, Step};
    use nvbase_jobs::ProgressSink;
    use std::cell::RefCell;
    use std::fmt::Write as _;

    /// `abc` as bytes: size 3, md5 900150983cd24fb0d6963f7d28e17f72 (the published md5 of "abc").
    const GOOD: &str = "abc";
    const GOOD_MD5: &str = "900150983cd24fb0d6963f7d28e17f72";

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

    /// Sends `content` for every fetch, or fails when `fail` is set.
    struct Cdn {
        content: &'static str,
        fail: bool,
        fetched: RefCell<Vec<String>>,
    }

    impl Fetcher for Cdn {
        fn fetch(
            &self,
            request: &FetchRequest,
            into: &mut TempFile,
            progress: &mut dyn ProgressSink,
            cancel: &CancelToken,
        ) -> Result<FetchDone, FetchError> {
            self.fetched
                .borrow_mut()
                .push(request.url.as_str().to_owned());
            let step = if self.fail {
                Step::Fails(FetchError::Offline("connection reset".into()))
            } else {
                Step::file(self.content)
            };
            ScriptedFetcher::new([step]).fetch(request, into, progress, cancel)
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
    fn a_name_that_leads_to_another_folder_is_never_downloaded() {
        let names = ["../a.7z", "/a.7z", "b\\a.7z", "C:a.7z", "..", ".. ", ""];
        let (wanted, api) = (names.map(|name| file(name, 1)), api(vec![]));
        let (d, stop) = (dir("plain"), AtomicBool::new(false));
        let s = run(&api, &ScriptedFetcher::new([]), &wanted, &d, &stop, |_| {});
        assert_eq!(s.failed.len(), names.len(), "{s:?}");
        std::fs::remove_dir_all(d).unwrap();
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

    /// Says that the file came, but it is gone, so it cannot be checked afterwards.
    struct Silent;

    impl Fetcher for Silent {
        fn fetch(
            &self,
            _: &FetchRequest,
            into: &mut TempFile,
            _: &mut dyn ProgressSink,
            _: &CancelToken,
        ) -> Result<FetchDone, FetchError> {
            let _ = std::fs::remove_file(into.path());
            Ok(FetchDone {
                bytes: 0,
                sha256: into.sha256(),
                length_known: false,
            })
        }
    }

    /// Asks for a stop from inside a fetch, as Ctrl+C does, then goes on with it.
    struct StopHere;

    impl Fetcher for StopHere {
        fn fetch(
            &self,
            request: &FetchRequest,
            into: &mut TempFile,
            progress: &mut dyn ProgressSink,
            cancel: &CancelToken,
        ) -> Result<FetchDone, FetchError> {
            cancel.cancel();
            ScriptedFetcher::new([Step::file(GOOD)]).fetch(request, into, progress, cancel)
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
    fn a_stop_during_a_fetch_ends_it_and_leaves_no_file() {
        // This thread's own stop, so that the other tests do not hear it.
        let _scope = CancelToken::new().scope();
        let d = dir("stop-inside");
        let wanted = vec![file("one.7z", 1), file("two.7z", 2)];
        let stop = AtomicBool::new(false);
        let s = run(
            &api(vec![Answer::Link]),
            &StopHere,
            &wanted,
            &d,
            &stop,
            |_| {},
        );
        assert_eq!(s.stopped, Some(Stop::Cancelled));
        assert_eq!(s.done, Vec::<usize>::new());
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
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

    /// The file "abc", which breaks off after `breaks_after` bytes.
    fn abc(breaks_after: Option<usize>, validator: &str) -> Step {
        Step::File {
            bytes: GOOD.into(),
            validator: Some(validator.to_owned()),
            says_length: true,
            breaks_after,
        }
    }

    #[test]
    fn a_file_that_was_cut_off_goes_on_where_it_ended_with_a_fresh_link() {
        let d = dir("resume");
        let cdn = ScriptedFetcher::new([
            abc(Some(2), "\"1\""),
            Step::Fails(FetchError::Refused(403)),
            abc(None, "\"1\""),
        ]);
        let s = run(
            &api(vec![Answer::Link, Answer::Link, Answer::Link]),
            &cdn,
            &[file("one.7z", 1)],
            &d,
            &AtomicBool::new(false),
            |_| {},
        );
        assert_eq!(s.done, vec![0], "{s:?}");
        assert_eq!(std::fs::read(d.join("one.7z")).unwrap(), GOOD.as_bytes());
        let from: Vec<_> = cdn
            .asked()
            .iter()
            .map(|r| r.resume.as_ref().map(nvbase_fetch::ResumePoint::bytes))
            .collect();
        assert_eq!(from, [None, Some(2), Some(2)]);
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1, "no part is left");
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_file_of_which_nobody_knows_the_length_is_not_taken() {
        let d = dir("no-length");
        let mut unknown = file("one.7z", 1);
        (unknown.size, unknown.size_approx, unknown.md5) = (0, true, None);
        let silent = || Step::File {
            bytes: GOOD.into(),
            validator: None,
            says_length: false,
            breaks_after: None,
        };
        let s = run(
            &api((0..3).map(|_| Answer::Link).collect()),
            &ScriptedFetcher::new([silent(), silent(), silent()]),
            std::slice::from_ref(&unknown),
            &d,
            &AtomicBool::new(false),
            |_| {},
        );
        assert!(s.failed[0].1.contains("cut off"), "{s:?}");
        let s = run(
            &api(vec![Answer::Link]),
            &ScriptedFetcher::new([Step::file(GOOD)]),
            &[unknown],
            &d,
            &AtomicBool::new(false),
            |_| {},
        );
        assert_eq!(s.done, vec![0]);
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn a_damaged_or_another_file_starts_again_from_nothing() {
        let d = dir("anew");
        let cdn = ScriptedFetcher::new([
            abc(Some(2), "\"1\""),
            Step::Fails(FetchError::Changed),
            abc(None, "\"2\""),
            Step::file("xyz"),
            Step::file("abcd"),
            Step::file(GOOD),
        ]);
        let s = run(
            &api((0..6).map(|_| Answer::Link).collect()),
            &cdn,
            &[file("one.7z", 1), file("two.7z", 2)],
            &d,
            &AtomicBool::new(false),
            |_| {},
        );
        assert_eq!(s.done, vec![0, 1], "{s:?}");
        let resumed = cdn.asked().iter().filter(|r| r.resume.is_some()).count();
        assert_eq!(resumed, 1);
        let _ = std::fs::remove_dir_all(d);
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
