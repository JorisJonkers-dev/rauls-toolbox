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
//! For a power cut, the finished LOD is flushed to the disk before the marker is written, and every rename before the next
//! step. `docs/components/lodwright/interrupted-runs.md` says what a system does not promise.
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
fn holds(fs: &dyn FileSystem, dir: &Path, manifest: &Manifest) -> bool {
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
    // The marker says that the new LOD is whole, so all of that is on the disk before it, whatever the power does.
    on_the_disk(fs, &places.stage)
        .map_err(|e| failed("cannot flush the finished LOD to the disk", &e))?;
    Atomic::new()
        .write(fs, &places.marker, text.as_bytes())
        .map_err(|e| failed("cannot write the marker of the replacement", e.io()))?;
    name_on_the_disk(fs, &places.marker)
        .map_err(|e| failed("cannot flush the marker of the replacement to the disk", &e))?;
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
    } else if there(fs, &places.old) && (there(fs, &places.stage) || !there(fs, out)) {
        // The new LOD never came to its place, so what is there now is not from here.
        not_ours(fs, out)?;
        put_back(fs, &places)?;
    }
    tidy(fs, &places)
}

/// Flushes everything in the folder `dir` to the disk, the folders and its own name too.
fn on_the_disk(fs: &dyn FileSystem, dir: &Path) -> io::Result<()> {
    let (mut files, mut dirs) = (Vec::new(), vec![dir.to_path_buf()]);
    let mut next = 0;
    while let Some(dir) = dirs.get(next).cloned() {
        next += 1;
        for entry in fs.list(&dir)? {
            let entry = entry?;
            let path = dir.join(entry.name);
            match entry.kind {
                Kind::Dir => dirs.push(path),
                // A block that is kept from the previous output is the same file as there. One that the user made
                // read-only since then cannot be opened to flush it, and it has long been on the disk.
                Kind::File if !fs.lstat(&path)?.read_only => files.push(path),
                _ => {}
            }
        }
    }
    fs.sync_files(&files)?;
    for dir in dirs.iter().rev() {
        can_or_need_not(fs.sync_dir(dir))?;
    }
    name_on_the_disk(fs, dir)
}

/// Flushes the name of `path`, which it was given a moment ago, so that no later step is on the disk without this one.
fn name_on_the_disk(fs: &dyn FileSystem, path: &Path) -> io::Result<()> {
    can_or_need_not(fs.sync_name(path))
}

/// The result of flushing a folder, without the answer of a file system that has no such thing.
fn can_or_need_not(flushed: io::Result<()>) -> io::Result<()> {
    match flushed {
        Err(e)
            if matches!(
                e.kind(),
                io::ErrorKind::InvalidInput | io::ErrorKind::Unsupported
            ) =>
        {
            Ok(())
        }
        other => other,
    }
}

/// The renames: the previous output goes aside and the staging folder takes its name. When one of them fails, the previous
/// output is in place again, as long as that can be done.
fn put_in_place(fs: &dyn FileSystem, places: &Places) -> Result<(), Error> {
    let Places {
        out, stage, old, ..
    } = places;
    if there(fs, old) {
        // The previous output is aside already.
        not_ours(fs, out)?;
    }
    let renamed = |from: &Path, to: &Path| {
        fs.rename(from, to)?;
        name_on_the_disk(fs, to)
    };
    let aside = if there(fs, out) {
        renamed(out, old)
    } else {
        Ok(())
    };
    aside.and_then(|()| renamed(stage, out)).map_err(|e| {
        if there(fs, old) && !there(fs, out) {
            let _ = fs.rename(old, out);
        }
        failed(
            "cannot move the finished LOD into the place of the previous one; it is kept, and the next run tries again",
            &e,
        )
    })
}

/// Makes room at `out` for a LOD while the previous one is aside: a folder there is not from here. An empty one is
/// nobody's.
fn not_ours(fs: &dyn FileSystem, out: &Path) -> Result<(), Error> {
    if !there(fs, out) {
        return Ok(());
    }
    fs.remove_dir(out).map_err(|e| {
        Error::new(
            "output_failed",
            "a run was stopped while it replaced the LOD, and there is another folder in its place now: move that folder away and run again",
        )
        .with_detail(format!("{}: {e}", out.display()))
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
        let carried = carry_over(fs, old, out).and_then(|()| can_or_need_not(fs.sync_dir(out)));
        carried.map_err(|e| {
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

/// Moves what a person keeps at the top of `old` into `new`. When the new LOD has something of that name, theirs gets
/// `.kept` behind its name, because it would go with the old folder otherwise.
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
        if generated.contains(name.to_string_lossy().as_ref()) {
            continue;
        }
        let mut target = new.join(&name);
        let mut free = name.clone();
        while there(fs, &target) || (free != name && there(fs, &old.join(&free))) {
            free.push(".kept");
            target = new.join(&free);
        }
        fs.rename(&old.join(&name), &target)?;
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
