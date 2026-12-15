// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The pictures an install's options carry: a FOMOD names an image for an option as a path inside the archive. The
//! archive is read into a scratch folder with nvmod's own extraction (and its limits), the named files are read, and
//! the folder is removed. A picture that is not there, or too big to be one, is left out.

use nvmod_install::extract::{Limits, extract};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The biggest picture read, in bytes.
const MAX_PICTURE: u64 = 8 * 1024 * 1024;

/// The files `wanted` (paths inside the archive, as the FOMOD spells them) of `archive`, by the path asked for.
#[must_use]
pub fn read(archive: &Path, wanted: &[String]) -> BTreeMap<String, Vec<u8>> {
    let mut found = BTreeMap::new();
    if wanted.is_empty() {
        return found;
    }
    let scratch = std::env::temp_dir().join(format!(
        "raul-fomod-images-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    ));
    if std::fs::create_dir_all(&scratch).is_err() {
        return found;
    }
    if extract(archive, &scratch, Limits::default()).is_ok() {
        let roots = roots(&scratch);
        for path in wanted {
            if let Some(bytes) = roots.iter().find_map(|root| file_in(root, path)) {
                found.insert(path.clone(), bytes);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&scratch);
    found
}

/// Where the FOMOD's paths start: the extracted folder, or the one folder an archive wraps everything in.
fn roots(dir: &Path) -> Vec<PathBuf> {
    let mut roots = vec![dir.to_path_buf()];
    if let Ok(entries) = std::fs::read_dir(dir) {
        let folders: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        if folders.len() == 1 {
            roots.insert(0, folders[0].clone());
        }
    }
    roots
}

/// The file `path` (`/` or `\` between names, any case) under `root`, when it is there and small enough.
fn file_in(root: &Path, path: &str) -> Option<Vec<u8>> {
    let mut at = root.to_path_buf();
    for part in path
        .split(['/', '\\'])
        .filter(|p| !p.is_empty() && *p != ".")
    {
        if part == ".." {
            return None;
        }
        at = nvmod_instance::find_ci(&at, part)?;
    }
    let meta = std::fs::metadata(&at).ok()?;
    (meta.is_file() && meta.len() <= MAX_PICTURE)
        .then(|| std::fs::read(&at).ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn zip_with(path: &Path, files: &[(&str, &[u8])]) {
        let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        for (name, bytes) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
    }

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("raul-images-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_named_pictures_are_read_from_the_archive_whatever_the_slashes_and_case() {
        let dir = scratch("read");
        zip_with(
            &dir.join("a.zip"),
            &[
                ("Wrap/img/Red.PNG", b"red"),
                ("Wrap/fomod/ModuleConfig.xml", b"<x/>"),
            ],
        );
        let found = read(
            &dir.join("a.zip"),
            &[
                "img\\red.png".to_owned(),
                "img/missing.png".to_owned(),
                "../x".to_owned(),
            ],
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found["img\\red.png"], b"red");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn nothing_asked_or_an_archive_that_cannot_be_read_gives_nothing() {
        let dir = scratch("none");
        assert!(read(&dir.join("a.zip"), &[]).is_empty());
        std::fs::write(dir.join("broken.zip"), b"PK\x03\x04 cut").unwrap();
        assert!(read(&dir.join("broken.zip"), &["a.png".into()]).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
