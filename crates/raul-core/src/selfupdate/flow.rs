// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The steps the person takes (ADR-0020): download and verify and stage an update, install what was staged, go back.
//! Each step is a function over an install folder and an injected [`Fetcher`] or check, so the command line and the
//! window call the same code and the tests need no network and no second program.

use std::path::{Path, PathBuf};

use nvbase_fetch::Fetcher;
use serde::{Deserialize, Serialize};

use super::extract::{self, Limits};
use super::fetch;
use super::install;
use super::layout::{Layout, Os};
use super::selfcheck;
use super::swap;
use super::verify;

const STAGED: &str = "staged.json";
const DOWNLOAD: &str = "download";

/// What a download left ready to install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Staged {
    /// The version that is installed now.
    pub from: String,
    /// The version staged.
    pub to: String,
    /// The files of the unit, relative to the install folder.
    pub files: Vec<String>,
}

/// Why a step did not happen. Each message is plain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// This install cannot be updated from inside raul; the reason.
    NotHere(&'static str),
    /// The release was refused or a download did not check out.
    Verify(verify::Error),
    /// The archive was refused.
    Unpack(extract::Error),
    /// The swap or the new version's check failed.
    Install(install::Error),
    /// Going back failed.
    Swap(swap::Error),
    /// Nothing has been downloaded yet.
    NothingStaged,
    /// A file could not be read or written.
    Io(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotHere(why) => f.write_str(why),
            Self::Verify(e) => write!(f, "{e}"),
            Self::Unpack(e) => write!(f, "{e}"),
            Self::Install(e) => write!(f, "{e}"),
            Self::Swap(e) => write!(f, "{e}"),
            Self::NothingStaged => f.write_str("There is no update downloaded yet."),
            Self::Io(_) => f.write_str("The update could not be prepared."),
        }
    }
}

impl std::error::Error for Error {}

impl Error {
    /// The technical text, with paths, for the details a person can copy. [`std::fmt::Display`] holds none.
    #[must_use]
    pub fn detail(&self) -> String {
        match self {
            Self::Io(why) => why.clone(),
            Self::Unpack(e) => e.detail(),
            other => other.to_string(),
        }
    }
}

fn io(path: &Path, e: &std::io::Error) -> Error {
    Error::Io(format!("{}: {e}", path.display()))
}

fn work(root: &Path) -> PathBuf {
    root.join(swap::WORK)
}

fn staged_file(root: &Path) -> PathBuf {
    work(root).join(STAGED)
}

/// The version installed on disk: the journal's `to` for a finished swap, its `from` for a rolled-back
/// one, or `running` when there is no journal (the first install). A window left open from before an
/// update runs an older version than the one installed; what is on disk is what an update replaces.
///
/// # Errors
/// [`Error::Swap`] when the journal cannot be read or an earlier swap is still running.
fn installed_version(root: &Path, running: &str) -> Result<String, Error> {
    match swap::journal(root).map_err(Error::Swap)? {
        Some(j) => match j.state {
            swap::State::Swapped | swap::State::Confirmed => Ok(j.to),
            swap::State::RolledBack => Ok(j.from),
            swap::State::Swapping => Err(Error::Swap(swap::Error::Unsettled)),
        },
        None => Ok(running.to_owned()),
    }
}

fn updatable(layout: &Layout) -> Result<&Path, Error> {
    match layout {
        Layout::NotHere(reason) => Err(Error::NotHere(reason.plain())),
        Layout::Folder { root, .. } => Ok(root),
    }
}

/// What a download left, if anything.
///
/// # Errors
/// [`Error::Io`] when the record exists and cannot be read.
pub fn staged(root: &Path) -> Result<Option<Staged>, Error> {
    let file = staged_file(root);
    match std::fs::read_to_string(&file) {
        Ok(text) => serde_json::from_str(&text)
            .map(Some)
            .map_err(|e| Error::Io(format!("{}: {e}", file.display()))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io(&file, &e)),
    }
}

/// The names of the two programs every raul package holds: `raul` and `raul-desktop` (with `.exe` on Windows).
fn program_names(os: Os) -> [String; 2] {
    let suffix = if os == Os::Windows { ".exe" } else { "" };
    [format!("raul{suffix}"), format!("raul-desktop{suffix}")]
}

/// Download the release tagged `tag`, check it, unpack it into the staging folder and record it. Asks the release page
/// and the release's files, and nothing else. Both programs (`raul` and `raul-desktop`) must be in the package; an
/// archive with only one of them is refused.
///
/// # Errors
/// [`Error::NotHere`] for an install that cannot be updated, [`Error::Verify`] when the release is refused or a file does
/// not check out, [`Error::Unpack`] when the archive is refused, [`Error::Io`] otherwise. The staging folder is emptied
/// when anything fails.
pub fn download(
    fetch_with: &dyn Fetcher,
    layout: &Layout,
    tag: &str,
    running: &str,
    allow_older: bool,
) -> Result<Staged, Error> {
    let root = updatable(layout)?;
    let dir = work(root).join(DOWNLOAD);
    let _ = std::fs::remove_dir_all(&dir);
    // Only what this attempt wrote is cleaned up when it fails: a download that fails before it
    // touched the staging folder leaves an update downloaded and checked before in place.
    let mut touched_staging = false;
    let result = (|| {
        let release = fetch::release(fetch_with, tag, &dir).map_err(Error::Verify)?;
        let version = verify::accept(&release, running, allow_older).map_err(Error::Verify)?;
        // What is installed on disk, not what is running: a window left open from before an update
        // must not write the running version as the one to go back to.
        let installed = installed_version(root, running)?;
        if installed != running {
            let inst = semver::Version::parse(&installed).map_err(|_| {
                Error::Verify(verify::Error::NotThatRelease(
                    "the installed version is not a version".to_owned(),
                ))
            })?;
            if inst >= version {
                return Err(Error::NotHere(
                    "The version running is not the one installed. Start Raul again.",
                ));
            }
        }
        let asset = layout.asset(&version.to_string()).ok_or(Error::NotHere(
            "This copy of raul cannot be updated from here.",
        ))?;
        let Layout::Folder { os, .. } = layout else {
            return Err(Error::NotHere(
                "This copy of raul cannot be updated from here.",
            ));
        };
        let got = verify::download(
            fetch_with,
            &release,
            running,
            allow_older,
            &asset,
            os.marker(),
            &dir,
        )
        .map_err(Error::Verify)?;
        let new = swap::staging_dir(root);
        let _ = std::fs::remove_dir_all(&new);
        touched_staging = true;
        let limits = Limits::default();
        if *os == Os::Windows {
            extract::extract_zip(&got.file, &new, 1, limits)
        } else {
            extract::extract_tar_gz(&got.file, &new, 1, limits)
        }
        .map_err(Error::Unpack)?;
        let files = extract::check_unit(&new).map_err(Error::Unpack)?;
        // Both programs travel together: an archive with only one of them is not a raul release.
        for name in program_names(*os) {
            if !files.iter().any(|f| f == &name) {
                return Err(Error::Unpack(extract::Error::Missing(name)));
            }
        }
        let staged = Staged {
            from: installed,
            to: version.to_string(),
            files,
        };
        let text = serde_json::to_string_pretty(&staged).map_err(|e| Error::Io(e.to_string()))?;
        let record = staged_file(root);
        std::fs::write(&record, text).map_err(|e| io(&record, &e))?;
        Ok(staged)
    })();
    let _ = std::fs::remove_dir_all(&dir);
    if result.is_err() && touched_staging {
        let _ = std::fs::remove_dir_all(swap::staging_dir(root));
        let _ = std::fs::remove_file(staged_file(root));
    }
    result
}

/// Install what [`download`] staged: swap it in and ask `check` (given the new program and the version) whether it works;
/// a version that does not is taken out again at once. The record of the download is removed once it is installed.
///
/// # Errors
/// [`Error::NothingStaged`], [`Error::NotHere`], or [`Error::Install`] with the reason the update did not stay.
pub fn install(
    layout: &Layout,
    check: &dyn Fn(&Path, &str) -> Result<(), String>,
) -> Result<Staged, Error> {
    let root = updatable(layout)?;
    let staged = staged(root)?.ok_or(Error::NothingStaged)?;
    // The record is only a note of what was staged: what is there now must still be what was checked, whatever the
    // record says (it may be stale or edited).
    if let Err(e) = recheck(layout, root, &staged) {
        forget(root);
        return Err(e);
    }
    let program = layout.program().ok_or(Error::NotHere(
        "This copy of raul cannot be updated from here.",
    ))?;
    let done =
        install::install_retiring(root, &staged.files, &[], &staged.from, &staged.to, &|| {
            check(&program, &staged.to)?;
            layout
                .window_program()
                .map_or(Ok(()), |window| selfcheck::starts(&window))
        });
    // Whatever happened, the staged update is spent: installed, or taken out again.
    forget(root);
    done.map_err(Error::Install)?;
    Ok(staged)
}

/// Go back to the version before the last update. A download that was waiting is dropped with it: it was an update
/// to the version that is now being left.
///
/// # Errors
/// [`Error::NotHere`] or [`Error::Swap`] (including "there is no earlier version to roll back to").
pub fn rollback(layout: &Layout) -> Result<swap::Journal, Error> {
    let root = updatable(layout)?;
    let journal = swap::rollback(root).map_err(Error::Swap)?;
    forget(root);
    Ok(journal)
}

/// Drop the record of a download and what it staged.
fn forget(root: &Path) {
    let _ = std::fs::remove_file(staged_file(root));
    let _ = std::fs::remove_dir_all(swap::staging_dir(root));
}

/// Check that what is staged is what the record says and what was verified: the folder's files against the inventory
/// they came with (and the record's list must be exactly that list).
fn recheck(layout: &Layout, root: &Path, staged: &Staged) -> Result<(), Error> {
    let new = swap::staging_dir(root);
    match layout {
        Layout::Folder { .. } => {
            let mut recorded = staged.files.clone();
            recorded.sort();
            let actual = extract::check_unit(&new).map_err(Error::Unpack)?;
            if actual == recorded {
                Ok(())
            } else {
                Err(Error::Unpack(extract::Error::Unlisted(String::new())))
            }
        }
        Layout::NotHere(_) => Err(Error::NotHere(
            "This copy of raul cannot be updated from here.",
        )),
    }
}

/// What the person may be told about the update state of this install.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Status {
    /// Whether this install can be updated from inside raul.
    pub updatable: bool,
    /// When it cannot: why, in plain words.
    pub reason: Option<String>,
    /// The version downloaded and waiting to be installed.
    pub staged: Option<String>,
    /// The version an earlier update replaced, which going back restores.
    pub previous: Option<String>,
    /// Whether the version now installed has been confirmed by starting it.
    pub confirmed: bool,
}

/// The update state of the install.
///
/// # Errors
/// [`Error::Io`] or [`Error::Swap`] when a record cannot be read.
pub fn status(layout: &Layout) -> Result<Status, Error> {
    let Some(root) = layout.root() else {
        let reason = match layout {
            Layout::NotHere(r) => Some(r.plain().to_owned()),
            Layout::Folder { .. } => None,
        };
        return Ok(Status {
            updatable: false,
            reason,
            staged: None,
            previous: None,
            confirmed: false,
        });
    };
    let journal = swap::journal(root).map_err(Error::Swap)?;
    let finished = journal
        .as_ref()
        .filter(|j| matches!(j.state, swap::State::Swapped | swap::State::Confirmed));
    Ok(Status {
        updatable: true,
        reason: None,
        staged: staged(root)?.map(|s| s.to),
        previous: finished.map(|j| j.from.clone()),
        confirmed: finished.is_some_and(|j| j.state == swap::State::Confirmed),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::selfupdate::extract::INVENTORY;
    use crate::selfupdate::layout::Reason;
    use crate::selfupdate::verify::{Asset, REPO, Release, sums_name};
    use nvbase_fetch::{FetchDone, FetchError, FetchRequest, ScriptedFetcher, Step, TempFile};
    use nvbase_jobs::{CancelToken, ProgressSink};
    use nvdata_testkit::{TempDir, write_file};
    use nvmod_testkit::TarBuilder;
    use raul_testkit::{covers, ids};
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::io::Write;

    struct Fake(RefCell<HashMap<String, Vec<u8>>>);

    impl Fetcher for Fake {
        fn fetch(
            &self,
            request: &FetchRequest,
            into: &mut TempFile,
            progress: &mut dyn ProgressSink,
            cancel: &CancelToken,
        ) -> Result<FetchDone, FetchError> {
            let bytes = self.0.borrow().get(request.url.as_str()).cloned();
            let bytes = bytes.ok_or(FetchError::Refused(404))?;
            ScriptedFetcher::new([Step::file(bytes)]).fetch(request, into, progress, cancel)
        }
    }

    fn hash(b: &[u8]) -> String {
        raul_runner::sha256_hex(b)
    }

    fn gz(tar: &[u8]) -> Vec<u8> {
        let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        e.write_all(tar).unwrap();
        e.finish().unwrap()
    }

    const SYSTEM: &str = "linux";
    const ASSET: &str = "raul-2.0.0-linux-x86_64.tar.gz";
    const TAG: &str = "raul-v2.0.0";

    /// A release 2.0.0 whose tarball holds `raul`, `raul-desktop` and their list.
    fn server(asset: &str, body: &[u8]) -> Fake {
        let sums = sums_name(SYSTEM);
        let release = Release {
            id: 9,
            tag_name: TAG.to_owned(),
            draft: false,
            prerelease: false,
            assets: [sums.as_str(), asset]
                .iter()
                .map(|n| Asset {
                    name: (*n).to_owned(),
                    browser_download_url: format!(
                        "https://github.com/{REPO}/releases/download/{TAG}/{n}"
                    ),
                })
                .collect(),
        };
        let json = serde_json::json!({
            "id": release.id, "tag_name": release.tag_name,
            "assets": release.assets.iter().map(|a| serde_json::json!({"name": a.name, "browser_download_url": a.browser_download_url})).collect::<Vec<_>>(),
        });
        let mut files = HashMap::new();
        files.insert(fetch::release_url(TAG), json.to_string().into_bytes());
        files.insert(release.address_of(asset), body.to_vec());
        files.insert(
            release.address_of(&sums),
            format!("{}  {asset}\n", hash(body)).into_bytes(),
        );
        Fake(RefCell::new(files))
    }

    /// A tarball with both programs and their list; `desktop` is None to make an archive with only `raul`.
    fn tarball(raul: &[u8], desktop: Option<&[u8]>) -> Vec<u8> {
        tarball_for("2.0.0", raul, desktop)
    }

    /// A tarball of the release `version` with both programs and their list.
    fn tarball_for(version: &str, raul: &[u8], desktop: Option<&[u8]>) -> Vec<u8> {
        use std::fmt::Write as _;
        let top = format!("raul-{version}-linux-x86_64");
        let mut inv = format!("{}  raul\n", hash(raul));
        let mut builder = TarBuilder::new().dir(&format!("{top}/"));
        builder = builder.file(&format!("{top}/raul"), raul);
        if let Some(desktop) = desktop {
            let _ = writeln!(inv, "{}  raul-desktop", hash(desktop));
            builder = builder.file(&format!("{top}/raul-desktop"), desktop);
        }
        let tar = builder
            .file(&format!("{top}/{INVENTORY}"), inv.as_bytes())
            .bytes();
        gz(&tar)
    }

    fn folder() -> (TempDir, Layout) {
        let t = TempDir::new("flow");
        write_file(t.path(), "raul", b"raul 1");
        write_file(t.path(), "raul-desktop", b"desktop 1");
        write_file(
            t.path(),
            INVENTORY,
            format!(
                "{}  raul\n{}  raul-desktop\n",
                hash(b"raul 1"),
                hash(b"desktop 1")
            )
            .as_bytes(),
        );
        let l = Layout::Folder {
            root: t.path().to_path_buf(),
            exe: "raul".to_owned(),
            os: Os::Linux,
        };
        (t, l)
    }

    fn read(t: &TempDir, n: &str) -> String {
        std::fs::read_to_string(t.path().join(n)).unwrap()
    }

    #[test]
    fn download_then_install_replaces_the_files_and_keeps_the_previous_version() {
        covers(&[ids::update::install::KEEPS_PREVIOUS]);
        let (t, l) = folder();
        let s = server(ASSET, &tarball(b"raul 2", Some(b"desktop 2")));
        let staged = download(&s, &l, TAG, "1.0.0", false).unwrap();
        assert_eq!(
            (staged.from.as_str(), staged.to.as_str()),
            ("1.0.0", "2.0.0")
        );
        assert_eq!(status(&l).unwrap().staged.as_deref(), Some("2.0.0"));
        assert_eq!(
            read(&t, "raul"),
            "raul 1",
            "downloading changes nothing installed"
        );
        let asked = RefCell::new(Vec::new());
        install(&l, &|program, version| {
            asked
                .borrow_mut()
                .push((program.to_path_buf(), version.to_owned()));
            Ok(())
        })
        .unwrap();
        assert_eq!(read(&t, "raul"), "raul 2");
        assert_eq!(read(&t, "raul-desktop"), "desktop 2");
        assert_eq!(
            asked.into_inner(),
            vec![(t.path().join("raul"), "2.0.0".to_owned())]
        );
        let st = status(&l).unwrap();
        assert_eq!(
            (st.previous.as_deref(), st.staged, st.confirmed),
            (Some("1.0.0"), None, false)
        );
        rollback(&l).unwrap();
        assert_eq!(read(&t, "raul"), "raul 1");
        assert_eq!(read(&t, "raul-desktop"), "desktop 1");
    }

    #[test]
    fn an_archive_with_only_one_of_the_two_programs_is_refused() {
        let (t, l) = folder();
        let s = server(ASSET, &tarball(b"raul 2", None));
        let e = download(&s, &l, TAG, "1.0.0", false).unwrap_err();
        assert!(matches!(e, Error::Unpack(_)), "{e:?}");
        assert_eq!(status(&l).unwrap().staged, None);
        assert!(!swap::staging_dir(t.path()).exists());
        assert_eq!(read(&t, "raul"), "raul 1", "nothing was put in place");
    }

    #[test]
    fn a_new_version_that_fails_its_check_is_taken_out_again() {
        covers(&[ids::update::install::FAILED_CHECK_ROLLS_BACK]);
        let (t, l) = folder();
        let s = server(ASSET, &tarball(b"raul 2", Some(b"desktop 2")));
        download(&s, &l, TAG, "1.0.0", false).unwrap();
        let e = install(&l, &|_, _| Err("The new version did not start.".to_owned())).unwrap_err();
        assert!(
            e.to_string().contains("rolled back to the old version"),
            "{e}"
        );
        assert_eq!(read(&t, "raul"), "raul 1");
        assert_eq!(read(&t, "raul-desktop"), "desktop 1");
    }

    #[cfg(unix)]
    #[test]
    fn an_update_from_the_window_checks_raul_and_starts_the_new_window() {
        for (script, stays) in [
            ("#!/bin/sh\nexit 0\n", true),
            ("#!/bin/sh\nexit 4\n", false),
        ] {
            let (t, _) = folder();
            let window = Layout::Folder {
                root: t.path().to_path_buf(),
                exe: "raul-desktop".to_owned(),
                os: Os::Linux,
            };
            let s = server(ASSET, &tarball(b"raul 2", Some(script.as_bytes())));
            download(&s, &window, TAG, "1.0.0", false).unwrap();
            let asked = RefCell::new(Vec::new());
            let done = install(&window, &|program, _| {
                asked.borrow_mut().push(program.to_path_buf());
                // The archive of the test builder marks nothing as a program.
                make_program(&t.path().join("raul-desktop"));
                Ok(())
            });
            assert_eq!(asked.into_inner(), [t.path().join("raul")]);
            assert_eq!(done.is_ok(), stays, "{done:?}");
            let expected = if stays { script } else { "desktop 1" };
            assert_eq!(read(&t, "raul-desktop"), expected);
        }
    }

    #[cfg(unix)]
    fn make_program(path: &Path) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[test]
    fn a_damaged_archive_a_list_that_disagrees_and_an_older_version_stage_nothing() {
        let (t, l) = folder();
        // The list was made for other bytes than the file holds.
        let bad_list = {
            let inv = format!("{}  raul\n", hash(b"something else"));
            gz(&TarBuilder::new()
                .dir("raul-2.0.0-linux-x86_64/")
                .file("raul-2.0.0-linux-x86_64/raul", b"raul 2")
                .file("raul-2.0.0-linux-x86_64/raul-desktop", b"desktop 2")
                .file(
                    &format!("raul-2.0.0-linux-x86_64/{INVENTORY}"),
                    inv.as_bytes(),
                )
                .bytes())
        };
        let s = server(ASSET, &bad_list);
        let e = download(&s, &l, TAG, "1.0.0", false).unwrap_err();
        assert!(matches!(e, Error::Unpack(_)), "{e:?}");
        assert_eq!(status(&l).unwrap().staged, None);
        assert!(!swap::staging_dir(t.path()).exists());
        // Not newer.
        let s = server(ASSET, &tarball(b"raul 2", Some(b"desktop 2")));
        assert!(matches!(
            download(&s, &l, TAG, "2.0.0", false),
            Err(Error::Verify(_))
        ));
        assert!(
            download(&s, &l, TAG, "2.0.0", true).is_ok(),
            "an older version only when asked for"
        );
        // Nothing staged: install says so.
        let (_t2, l2) = folder();
        assert_eq!(
            install(&l2, &|_, _| Ok(())).unwrap_err(),
            Error::NothingStaged
        );
    }

    #[test]
    fn an_install_that_cannot_be_updated_says_why_in_plain_words_and_asks_for_nothing() {
        covers(&[ids::update::install::PLAIN_REFUSAL]);
        let l = Layout::NotHere(Reason::Nix);
        let s = server(ASSET, b"x");
        let e = download(&s, &l, TAG, "1.0.0", false).unwrap_err();
        assert_eq!(e, Error::NotHere(Reason::Nix.plain()));
        assert!(matches!(
            install(&l, &|_, _| Ok(())),
            Err(Error::NotHere(_))
        ));
        assert!(matches!(rollback(&l), Err(Error::NotHere(_))));
        let st = status(&l).unwrap();
        assert!(!st.updatable && st.reason.as_deref() == Some(Reason::Nix.plain()));
    }

    #[test]
    fn a_failed_download_leaves_no_staged_record_and_no_scratch_files() {
        let (t, l) = folder();
        let s = Fake(RefCell::new(HashMap::new()));
        assert!(download(&s, &l, TAG, "1.0.0", false).is_err());
        let work = t.path().join(swap::WORK);
        assert!(!work.join(STAGED).exists() && !work.join(DOWNLOAD).exists());
    }

    #[test]
    fn a_failed_download_keeps_an_update_staged_before() {
        let (t, l) = folder();
        let s = server(ASSET, &tarball(b"raul 2", Some(b"desktop 2")));
        download(&s, &l, TAG, "1.0.0", false).unwrap();
        assert_eq!(status(&l).unwrap().staged.as_deref(), Some("2.0.0"));
        // A second download that fails before it touches anything (no network) leaves the first.
        let empty = Fake(RefCell::new(HashMap::new()));
        assert!(download(&empty, &l, TAG, "1.0.0", false).is_err());
        assert_eq!(
            status(&l).unwrap().staged.as_deref(),
            Some("2.0.0"),
            "the update staged before is still there"
        );
        assert!(
            swap::staging_dir(t.path()).exists(),
            "its files are still staged"
        );
    }

    #[test]
    fn a_failed_install_and_a_rollback_leave_no_record_of_a_download() {
        let (t, l) = folder();
        let s = server(ASSET, &tarball(b"raul 2", Some(b"desktop 2")));
        download(&s, &l, TAG, "1.0.0", false).unwrap();
        install(&l, &|_, _| Err("The new version did not start.".to_owned())).unwrap_err();
        assert_eq!(
            status(&l).unwrap().staged,
            None,
            "a rolled back install is not advertised as staged"
        );
        assert!(!swap::staging_dir(t.path()).exists());
        assert_eq!(
            install(&l, &|_, _| Ok(())).unwrap_err(),
            Error::NothingStaged
        );
        // A download waiting when the person goes back is dropped with it.
        download(&s, &l, TAG, "1.0.0", false).unwrap();
        install(&l, &|_, _| Ok(())).unwrap();
        // The running version is the one installed now; a window still running the old one is
        // refused elsewhere.
        download(&s, &l, TAG, "2.0.0", true).unwrap();
        rollback(&l).unwrap();
        assert_eq!(status(&l).unwrap().staged, None);
    }

    #[test]
    fn what_is_staged_is_checked_again_before_it_is_swapped_in() {
        let (t, l) = folder();
        let s = server(ASSET, &tarball(b"raul 2", Some(b"desktop 2")));
        download(&s, &l, TAG, "1.0.0", false).unwrap();
        // A staged file changed after the download.
        write_file(&swap::staging_dir(t.path()), "raul", b"tampered");
        let e = install(&l, &|_, _| Ok(())).unwrap_err();
        assert!(matches!(e, Error::Unpack(_)), "{e:?}");
        assert_eq!(read(&t, "raul"), "raul 1", "nothing was swapped");
        assert_eq!(
            status(&l).unwrap().staged,
            None,
            "the spoiled download is dropped"
        );
        // A record that names files the staging does not hold, or fewer than it holds.
        download(&s, &l, TAG, "1.0.0", false).unwrap();
        let mut record = staged(t.path()).unwrap().unwrap();
        record.files = vec!["raul".to_owned()];
        std::fs::write(
            staged_file(t.path()),
            serde_json::to_string(&record).unwrap(),
        )
        .unwrap();
        assert!(
            install(&l, &|_, _| Ok(())).is_err(),
            "an edited list is not trusted"
        );
        assert_eq!(read(&t, "raul"), "raul 1");
    }

    /// A server for the release tagged `tag`, whose asset holds `body`.
    fn server_tagged(tag: &str, asset: &str, body: &[u8]) -> Fake {
        let sums = sums_name(SYSTEM);
        let release = Release {
            id: 9,
            tag_name: tag.to_owned(),
            draft: false,
            prerelease: false,
            assets: [sums.as_str(), asset]
                .iter()
                .map(|n| Asset {
                    name: (*n).to_owned(),
                    browser_download_url: format!(
                        "https://github.com/{REPO}/releases/download/{tag}/{n}"
                    ),
                })
                .collect(),
        };
        let json = serde_json::json!({
            "id": release.id, "tag_name": release.tag_name,
            "assets": release.assets.iter().map(|a| serde_json::json!({"name": a.name, "browser_download_url": a.browser_download_url})).collect::<Vec<_>>(),
        });
        let mut files = HashMap::new();
        files.insert(fetch::release_url(tag), json.to_string().into_bytes());
        files.insert(release.address_of(asset), body.to_vec());
        files.insert(
            release.address_of(&sums),
            format!("{}  {asset}\n", hash(body)).into_bytes(),
        );
        Fake(RefCell::new(files))
    }

    #[test]
    fn the_staged_from_is_the_installed_version_not_the_running_one() {
        const TAG3: &str = "raul-v3.0.0";
        const ASSET3: &str = "raul-3.0.0-linux-x86_64.tar.gz";
        let (_t, l) = folder();
        let s2 = server(ASSET, &tarball(b"raul 2", Some(b"desktop 2")));
        // Install 2.0.0 over 1.0.0, so the journal says 2.0.0 is installed.
        download(&s2, &l, TAG, "1.0.0", false).unwrap();
        install(&l, &|_, _| Ok(())).unwrap();
        // A window still running 1.0.0 downloads 3.0.0: `from` must be 2.0.0 (installed).
        let s3 = server_tagged(
            TAG3,
            ASSET3,
            &tarball_for("3.0.0", b"raul 3", Some(b"desktop 3")),
        );
        let staged = download(&s3, &l, TAG3, "1.0.0", false).unwrap();
        assert_eq!(
            staged.from, "2.0.0",
            "from is what is installed, not what runs"
        );
        assert_eq!(staged.to, "3.0.0");
    }

    #[test]
    fn a_window_behind_the_installed_version_is_told_to_start_raul_again() {
        let (_t, l) = folder();
        let s = server(ASSET, &tarball(b"raul 2", Some(b"desktop 2")));
        download(&s, &l, TAG, "1.0.0", false).unwrap();
        install(&l, &|_, _| Ok(())).unwrap();
        // The installed version is 2.0.0; a window running 1.0.0 asks for 2.0.0 again.
        let e = download(&s, &l, TAG, "1.0.0", true).unwrap_err();
        assert!(e.to_string().contains("Start Raul again"), "{e}");
    }
}
