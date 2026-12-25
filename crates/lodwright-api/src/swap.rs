// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-api
//! The replacement of the output folder by the staging folder, and the repair of one that was stopped.
//!
//! A folder cannot be renamed over another, so the replacement is two renames and some tidying. Before the first of them a
//! marker is written, `<output>.lodwright-swap`: the staging folder is a finished LOD now. A run that finds the marker
//! finishes the replacement, from whichever step it stopped at. Which one that was shows in the folders that are there:
//!
//! | `<output>` | `-old` | staging | stopped | then |
//! | --- | --- | --- | --- | --- |
//! | yes | no | yes | before the first rename | both renames, tidy |
//! | no | yes | yes | between the renames | the second rename, tidy |
//! | no | no | yes | before the only rename of a first run | the rename, tidy |
//! | yes | yes | no | while tidying | tidy |
//! | yes | no | no | before the marker was removed | tidy |
//! | no | yes | no | somebody took the new LOD away | the old one is put back |
//! | yes | yes | yes | somebody made a new folder in the gap | an empty one goes, anything else is refused |
//!
//! Every step goes through [`FileSystem`], so a test can stop after each of them.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

use lodwright_contract::{MANIFEST_FILE, Manifest, WARNINGS_FILE, sha256_digest};
use nvbase_files::{Atomic, FileSystem, Kind, remove_tree};

use crate::Error;
use crate::staging::{CHECKPOINT_FILE, parse_manifest, sibling, staging_of};

/// The folders and the marker of one output folder.
struct Places {
    out: PathBuf,
    stage: PathBuf,
    /// Where the previous output is while the new one takes its place.
    old: PathBuf,
    marker: PathBuf,
}

impl Places {
    fn of(out: &Path) -> Places {
        Places {
            out: out.to_path_buf(),
            stage: staging_of(out),
            old: sibling(out, ".lodwright-old"),
            marker: sibling(out, ".lodwright-swap"),
        }
    }
}

fn failed(what: &str, e: &io::Error) -> Error {
    Error::new("output_failed", what).with_detail(e.to_string())
}

fn there(fs: &dyn FileSystem, path: &Path) -> bool {
    fs.lstat(path).is_ok()
}

/// Whether every file that `manifest` lists is in `dir` with the size and the content it was written with.
pub(crate) fn holds(fs: &dyn FileSystem, dir: &Path, manifest: &Manifest) -> bool {
    manifest.files.iter().all(|f| {
        fs.read(&dir.join(&f.path))
            .is_ok_and(|bytes| bytes.len() as u64 == f.bytes && sha256_digest(&bytes) == f.digest)
    })
}

/// Replaces the output folder `out` by its staging folder, which holds a finished LOD with its manifest. What a person
/// keeps at the top of the previous output is carried over.
///
/// # Errors
/// `output_failed`. The previous output is in place then, or the next run puts it there or finishes this.
pub(crate) fn replace(fs: &dyn FileSystem, out: &Path) -> Result<(), Error> {
    let places = Places::of(out);
    if there(fs, &places.old) {
        remove_previous(fs, &places.old)
            .map_err(|e| failed("cannot remove the previous output folder", &e))?;
    }
    let text = "The LOD in the folder .lodwright-staging beside this file is finished. It is taking the place of the \
                output folder, and the next run ends that if this one was stopped.\n";
    Atomic::new()
        .write(fs, &places.marker, text.as_bytes())
        .map_err(|e| failed("cannot write the marker of the replacement", e.io()))?;
    put_in_place(fs, &places)?;
    // The LOD is in place. What cannot be tidied now is tidied by the next run, which finds the marker.
    let _ = tidy(fs, &places);
    Ok(())
}

/// Finishes a replacement that was stopped, so that `out` is one whole LOD, the old one or the new. After it there is no
/// marker, so nothing takes a staging folder for a finished one while a run builds in it.
///
/// # Errors
/// `output_failed`. Nothing is lost then, and the next run tries again.
pub(crate) fn repair(fs: &dyn FileSystem, out: &Path) -> Result<(), Error> {
    let places = Places::of(out);
    if !there(fs, &places.marker) {
        // A version that wrote no marker was stopped, or there is nothing to repair.
        return match (there(fs, &places.old), there(fs, out)) {
            (false, _) => Ok(()),
            (true, true) => tidy(fs, &places),
            (true, false) => put_back(fs, &places),
        };
    }
    // The disk may have lost what it was told to keep, so the staging folder is read before it is trusted.
    let finished = fs
        .read(&places.stage.join(MANIFEST_FILE))
        .ok()
        .and_then(|text| parse_manifest(&text))
        .is_some_and(|manifest| holds(fs, &places.stage, &manifest));
    if finished {
        put_in_place(fs, &places)?;
    } else if !there(fs, out) && there(fs, &places.old) {
        put_back(fs, &places)?;
    }
    tidy(fs, &places)
}

/// The renames: the previous output goes aside and the staging folder takes its name.
fn put_in_place(fs: &dyn FileSystem, places: &Places) -> Result<(), Error> {
    let Places {
        out, stage, old, ..
    } = places;
    if there(fs, out) {
        if there(fs, old) {
            // The previous output is aside already, so this folder is not from here. An empty one is nobody's.
            fs.remove_dir(out).map_err(|e| {
                Error::new(
                    "output_failed",
                    "a run was stopped while it replaced the LOD, and there is another folder in its place now: move that folder away and run again",
                )
                .with_detail(format!("{}: {e}", out.display()))
            })?;
        } else {
            fs.rename(out, old)
                .map_err(|e| failed("cannot set the previous output folder aside; the new LOD is finished, and the next run puts it in place", &e))?;
        }
    }
    fs.rename(stage, out).map_err(|e| {
        if there(fs, old) {
            let _ = fs.rename(old, out);
        }
        failed(
            "cannot move the staging folder into place; the new LOD is finished, and the next run tries again",
            &e,
        )
    })
}

/// The previous output takes its place again.
fn put_back(fs: &dyn FileSystem, places: &Places) -> Result<(), Error> {
    fs.rename(&places.old, &places.out)
        .map_err(|e| failed("cannot restore the previous output folder", &e))
}

/// What is left when the output folder is in place: a person's own files are carried over, the previous output and the
/// checkpoint go, and the marker goes last. Every step can be done twice.
fn tidy(fs: &dyn FileSystem, places: &Places) -> Result<(), Error> {
    let Places { out, old, .. } = places;
    if there(fs, old) {
        carry_over(fs, old, out).map_err(|e| {
            failed(
                "cannot carry your own files over from the previous output folder; they are still in it",
                &e,
            )
        })?;
    }
    let checkpoint = out.join(CHECKPOINT_FILE);
    if there(fs, &checkpoint) {
        fs.remove_file(&checkpoint)
            .map_err(|e| failed("cannot remove the checkpoint", &e))?;
    }
    if there(fs, old) {
        remove_previous(fs, old)
            .map_err(|e| failed("cannot remove the previous output folder", &e))?;
    }
    if there(fs, &places.marker) {
        fs.remove_file(&places.marker)
            .map_err(|e| failed("cannot remove the marker of the replacement", &e))?;
    }
    Ok(())
}

/// Moves the top-level entries of `old` that `new` does not have (a file the user keeps in the output folder) into `new`.
/// What a run wrote is not the user's: its top-level folders and files are left behind, so a loose output replaced by a
/// packed one (or the other way round) does not keep the old form.
fn carry_over(fs: &dyn FileSystem, old: &Path, new: &Path) -> io::Result<()> {
    if fs.lstat(old)?.kind != Kind::Dir {
        return Ok(());
    }
    let mut generated: BTreeSet<String> = [MANIFEST_FILE, WARNINGS_FILE, CHECKPOINT_FILE]
        .map(str::to_owned)
        .into();
    if let Some(manifest) = fs
        .read(&old.join(MANIFEST_FILE))
        .ok()
        .and_then(|text| parse_manifest(&text))
    {
        let tops = manifest
            .files
            .iter()
            .filter_map(|f| f.path.split('/').next());
        generated.extend(tops.map(str::to_owned));
    }
    for entry in fs.list(old)? {
        let name = entry?.name;
        let target = new.join(&name);
        if !generated.contains(name.to_string_lossy().as_ref()) && !there(fs, &target) {
            fs.rename(&old.join(&name), &target)?;
        }
    }
    Ok(())
}

/// Removes the previous output. Its manifest goes last: it says what in the folder is not the user's, and a run that goes
/// on with a removal that was stopped has to know that.
fn remove_previous(fs: &dyn FileSystem, old: &Path) -> io::Result<()> {
    if fs.lstat(old)?.kind == Kind::Dir {
        for entry in fs.list(old)? {
            let name = entry?.name;
            if name != MANIFEST_FILE {
                remove_tree(fs, &old.join(name))?;
            }
        }
    }
    remove_tree(fs, old)
}

#[cfg(test)]
mod tests;
