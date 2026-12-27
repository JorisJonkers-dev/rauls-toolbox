// SPDX-License-Identifier: GPL-3.0-only

//! Where the shape of a human comes from: files of `MakeHuman` under CC0 1.0, by an address and a digest each, in a folder
//! that git ignores. `source.toml` lists them. Without them the kit takes [stand-ins](super::stand_in).

use std::path::{Path, PathBuf};
use std::{fs, io};

use nvbase_digest::Sha256;
use nvbase_fetch::{Expected, FetchRequest, Fetcher, TempFile, Url};
use nvbase_jobs::{CancelToken, NoProgress};

use super::mesh::Source;

/// The list of the files.
const LIST: &str = include_str!("source.toml");
/// Where they are below the folder of this repository.
const FOLDER: &str = ".synth/sources/makehuman";
/// The model among them.
const MODEL: &str = "3dobjs/base.obj";
/// What each of them says of itself in its first lines.
const FREE: &str = "This asset was explicitly released as CC0";

/// A file of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    /// Its path below the folder.
    pub path: &'static str,
    /// Its digest.
    pub digest: Sha256,
    /// How many bytes it has.
    pub bytes: u64,
}

/// The value behind `name = "` in the list.
fn value(name: &str) -> &'static str {
    let mut lines = LIST
        .lines()
        .filter_map(|line| line.strip_prefix(name)?.strip_prefix(" = "));
    lines.next().unwrap_or_default().trim_matches('"')
}

/// The files of the list.
#[must_use]
pub fn files() -> Vec<Listed> {
    let lines = LIST.lines().filter(|line| line.starts_with('"'));
    lines
        .filter_map(|line| {
            let (path, rest) = line.split_once(" = ")?;
            let (digest, bytes) = rest.trim_matches('"').split_once(' ')?;
            Some(Listed {
                path: path.trim_matches('"'),
                digest: digest.parse().ok()?,
                bytes: bytes.parse().ok()?,
            })
        })
        .collect()
}

/// The folder in which the files are looked for.
#[must_use]
pub fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join(FOLDER)
}

/// Fetches every file of the list that is not there yet or is another one, and says how many came. It is called only when
/// somebody asks for it.
///
/// # Errors
/// When a file does not come, or is not the one of the list. What came before stays.
pub fn fetch(into: &Path, with: &dyn Fetcher, cancel: &CancelToken) -> Result<usize, String> {
    let from = format!("{}{}/{}", value("address"), value("commit"), value("below"));
    let mut came = 0;
    for file in files() {
        let place = into.join(file.path);
        let wrong = |problem: String| format!("{}: {problem}", file.path);
        let there = fs::read(&place).is_ok_and(|bytes| Sha256::of(&bytes) == file.digest);
        if there {
            continue;
        }
        let above = place.parent().unwrap_or(into);
        fs::create_dir_all(above).map_err(|error| wrong(error.to_string()))?;
        let url: Url = format!("{from}{}", file.path)
            .parse()
            .map_err(|_| wrong("its address is none".to_owned()))?;
        let mut held = TempFile::create_in(above, "coming", ".part")
            .map_err(|error| wrong(error.to_string()))?;
        let request = FetchRequest::new(url, file.bytes);
        with.fetch(&request, &mut held, &mut NoProgress, cancel)
            .map_err(|error| wrong(error.to_string()))?;
        held.accept(Expected::Sha256(file.digest), &place)
            .map_err(|error| wrong(error.to_string()))?;
        came += 1;
    }
    Ok(came)
}

/// Reads the model with its targets.
///
/// # Errors
/// [`io::ErrorKind::NotFound`] when nobody fetched the files. Another one when a file is not the one of the list, or does
/// not say that it is free.
pub fn read(folder: &Path) -> io::Result<Source> {
    let mut all = files();
    // The model first: a target counts its points.
    all.sort_by_key(|file| file.path != MODEL);
    let mut source = Source::default();
    for file in all {
        let bytes = fs::read(folder.join(file.path))?;
        let wrong = |problem: &str| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{}: {problem}", file.path),
            )
        };
        if Sha256::of(&bytes) != file.digest {
            return Err(wrong("this is another file than the one of the list"));
        }
        let text = std::str::from_utf8(&bytes).map_err(|_| wrong("this is no text"))?;
        if !text.lines().take(8).any(|line| line.contains(FREE)) {
            return Err(wrong("it does not say that it is free"));
        }
        if file.path == MODEL {
            source = Source::read(text).map_err(|problem| wrong(&problem))?;
        } else {
            let name = file
                .path
                .trim_start_matches("targets/")
                .trim_end_matches(".target");
            source
                .add_target(name, text)
                .map_err(|problem| wrong(&problem))?;
        }
    }
    Ok(source)
}
