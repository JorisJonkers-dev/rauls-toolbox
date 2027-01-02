// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Fetching the files of a release through the [`Fetcher`] that the program hands in. Nothing is sent that identifies
//! the person (ADR-0005, ADR-0020), and it runs only when the caller asks for a download.

use std::path::Path;
use std::time::Duration;

use nvbase_fetch::{
    BadHeader, BadUrl, Expected, FetchError, FetchRequest, Fetcher, Header, Retries, TempFile,
};
use nvbase_jobs::{CancelToken, NoProgress};

use super::verify::{Error, REPO, Release};

/// How often a download is tried again when the network fails.
const RETRIES: Retries = Retries {
    times: 3,
    delay: Duration::from_secs(1),
};

/// The address of the release page's description of the release tagged `tag`.
#[must_use]
pub fn release_url(tag: &str) -> String {
    format!("https://api.github.com/repos/{REPO}/releases/tags/{tag}")
}

/// Downloads `url` to the file `to`, which gets at most `limit` bytes and is only there when the download is whole. What
/// it must be is for the caller to check.
///
/// # Errors
/// [`Error::TooBig`] past the limit, [`Error::Fetch`] otherwise.
pub fn get(fetcher: &dyn Fetcher, url: &str, to: &Path, limit: u64) -> Result<(), Error> {
    let name = to.file_name().unwrap_or_default().to_string_lossy();
    let folder = to.parent().unwrap_or(Path::new("."));
    fetched(fetcher, url, folder, &name, limit)?
        .accept(Expected::NotPinned, to)
        .map_err(|e| Error::Fetch(format!("{}: {e}", to.display())))
}

/// The text at `url`, of at most `limit` bytes.
///
/// # Errors
/// As [`get`], and [`Error::Fetch`] when it is not text.
pub fn text(fetcher: &dyn Fetcher, url: &str, limit: u64) -> Result<String, Error> {
    let file = fetched(fetcher, url, &std::env::temp_dir(), "raul", limit)?;
    std::fs::read_to_string(file.path())
        .map_err(|e| Error::Fetch(format!("The answer of {url} cannot be read: {e}")))
}

/// The words of a fetch that failed, for a caller that has no error of its own for it.
pub(crate) fn words(error: Error) -> String {
    match error {
        Error::Fetch(why) => why,
        other => other.to_string(),
    }
}

/// Downloads `url` into a file in `folder` that goes when it is not accepted.
fn fetched(
    fetcher: &dyn Fetcher,
    url: &str,
    folder: &Path,
    name: &str,
    limit: u64,
) -> Result<TempFile, Error> {
    let address = url
        .parse()
        .map_err(|e: BadUrl| Error::Fetch(e.to_string()))?;
    let mut request = FetchRequest::new(address, limit);
    request.headers = vec![
        Header::new(
            "Accept",
            "application/octet-stream, application/vnd.github+json",
        )
        .map_err(|e: BadHeader| Error::Fetch(e.to_string()))?,
    ];
    let mut into = TempFile::create_in(folder, &format!(".fetching-{name}"), "").map_err(|e| {
        Error::Fetch(format!(
            "The answer of {url} cannot be kept in {}: {e}",
            folder.display()
        ))
    })?;
    RETRIES
        .fetch(
            fetcher,
            request,
            &mut into,
            &mut NoProgress,
            &CancelToken::current(),
        )
        .map_err(|e| match e {
            FetchError::TooLarge { .. } => Error::TooBig(url.to_owned()),
            other => Error::Fetch(crate::netfail::explain_fetch(url, &other)),
        })?;
    Ok(into)
}

/// How many releases one page of a release list holds.
pub const PER_PAGE: usize = 50;

/// The most pages of a release list that are read: 500 releases.
pub const MAX_PAGES: usize = 10;

/// The release list at `url` (an address that ends in `?per_page=<PER_PAGE>`), read page by page until `found` says
/// that a page holds what is looked for, the list ends, or [`MAX_PAGES`] pages are read. Gives every release read, as
/// one list. The releases of all products share a list, so the newest page may hold none of the product asked for.
///
/// # Errors
/// As [`text`], for every page. A later page that is no list is an error; a first one is given as it is.
pub fn release_pages(
    fetcher: &dyn Fetcher,
    url: &str,
    limit: u64,
    found: &dyn Fn(&str) -> bool,
) -> Result<String, Error> {
    let mut all: Vec<serde_json::Value> = Vec::new();
    for page in 1..=MAX_PAGES {
        let address = if page == 1 {
            url.to_owned()
        } else {
            format!("{url}&page={page}")
        };
        let body = text(fetcher, &address, limit)?;
        let Ok(releases) = serde_json::from_str::<Vec<serde_json::Value>>(&body) else {
            if page == 1 {
                return Ok(body);
            }
            return Err(Error::Fetch(
                "the release page gave an answer that could not be read".to_owned(),
            ));
        };
        let last = releases.len() < PER_PAGE;
        all.extend(releases);
        if last || found(&body) {
            break;
        }
    }
    serde_json::to_string(&all).map_err(|e| Error::Fetch(e.to_string()))
}

/// The description of the release tagged `tag`, fetched into `work`.
///
/// # Errors
/// [`Error::Fetch`] when it cannot be fetched or read.
pub fn release(fetcher: &dyn Fetcher, tag: &str, work: &Path) -> Result<Release, Error> {
    std::fs::create_dir_all(work).map_err(|e| Error::Fetch(format!("{}: {e}", work.display())))?;
    let file = work.join("release.json");
    get(fetcher, &release_url(tag), &file, 4 * 1024 * 1024)?;
    let text = std::fs::read_to_string(&file).map_err(|e| Error::Fetch(e.to_string()));
    let _ = std::fs::remove_file(&file);
    serde_json::from_str(&text?).map_err(|_| {
        Error::Fetch("the release page gave an answer that could not be read".to_owned())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_fetch::{FetchDone, ScriptedFetcher, Step};
    use nvbase_jobs::ProgressSink;

    #[test]
    fn a_failed_download_leaves_no_file_and_a_good_one_only_the_whole_file() {
        let t = nvdata_testkit::TempDir::new("fetch-partial");
        let out = t.path().join("asset");
        let files = || std::fs::read_dir(t.path()).unwrap().count();
        let url = "https://github.com/x";
        let refused = ScriptedFetcher::new([Step::Fails(FetchError::Refused(404))]);
        let Err(Error::Fetch(why)) = get(&refused, url, &out, 1024) else {
            panic!("a refusal is a failed download");
        };
        assert!(why.contains(url) && why.contains("404"), "{why}");
        assert_eq!(files(), 0);
        let large = ScriptedFetcher::new([Step::file("too large")]);
        assert_eq!(
            get(&large, url, &out, 5),
            Err(Error::TooBig(url.to_owned()))
        );
        assert_eq!(files(), 0);
        let good = ScriptedFetcher::new([Step::file("fine")]);
        get(&good, url, &out, 1024).unwrap();
        assert_eq!(std::fs::read(&out).unwrap(), b"fine");
        assert_eq!(files(), 1);
    }

    #[test]
    fn nothing_that_identifies_the_person_is_sent() {
        let t = nvdata_testkit::TempDir::new("fetch-headers");
        let fetcher = ScriptedFetcher::new([Step::file("x")]);
        get(&fetcher, "https://github.com/x", &t.path().join("a"), 9).unwrap();
        let asked = fetcher.asked();
        let names: Vec<_> = asked[0].headers.iter().map(Header::name).collect();
        assert_eq!(names, ["Accept"]);
    }

    #[test]
    fn the_release_address_is_the_repositorys_tag_page() {
        assert_eq!(
            release_url("raul-v1.2.3"),
            "https://api.github.com/repos/JorisJonkers-dev/rauls-toolbox/releases/tags/raul-v1.2.3"
        );
    }

    #[test]
    fn a_release_page_answer_is_read_and_a_bad_one_is_refused() {
        struct Say(&'static str);
        impl Fetcher for Say {
            fn fetch(
                &self,
                request: &FetchRequest,
                into: &mut TempFile,
                progress: &mut dyn ProgressSink,
                cancel: &CancelToken,
            ) -> Result<FetchDone, FetchError> {
                ScriptedFetcher::new([Step::file(self.0)]).fetch(request, into, progress, cancel)
            }
        }
        let t = nvdata_testkit::TempDir::new("fetch-release");
        let ok = release(&Say(r#"{"id":5,"tag_name":"v1.0.0","assets":[{"name":"a","browser_download_url":"u"}]}"#), "v1.0.0", t.path()).unwrap();
        assert_eq!(
            (ok.id, ok.tag_name.as_str(), ok.assets.len()),
            (5, "v1.0.0", 1)
        );
        assert!(release(&Say("not json"), "v1.0.0", t.path()).is_err());
    }
}
