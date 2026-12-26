// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: lodwright-rs/lodwright-api
//! The staging folder of a [`generate`](crate::generate) run: where a run builds and how it is resumed. How it is
//! swapped into place is in [`crate::swap`]. The contract is in `docs/interrupted-runs.md` and `docs/contracts.md`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use lodwright_contract::{MANIFEST_FILE, Manifest, ManifestBlock, ManifestFile};
use nvbase_files::{Atomic, FileSystem};

use crate::Error;

/// The checkpoint a run keeps in its staging folder; it is never part of the output.
pub(crate) const CHECKPOINT_FILE: &str = "checkpoint.json";

/// `<output>` with `suffix` appended to its last component: a sibling on the same file system.
pub(crate) fn sibling(out: &Path, suffix: &str) -> PathBuf {
    let mut name = out
        .file_name()
        .map_or_default(std::ffi::OsStr::to_os_string);
    name.push(suffix);
    out.with_file_name(name)
}

/// The folder that a run writing to `out` replaces: `out` with every link on it followed. A link that leads nowhere is
/// followed too: a stopped replacement may have set aside the folder it points to, and then this is where to look.
pub(crate) fn target_of(out: &Path) -> PathBuf {
    let mut path = out.to_path_buf();
    // more links than any system follows are a circle
    for _ in 0..64 {
        if let Ok(real) = std::fs::canonicalize(&path) {
            return real;
        }
        let Ok(to) = std::fs::read_link(&path) else {
            break;
        };
        path = path.parent().unwrap_or(Path::new("")).join(to);
    }
    path
}

/// The staging folder of `out`.
pub(crate) fn staging_of(out: &Path) -> PathBuf {
    sibling(out, ".lodwright-staging")
}

fn failed(what: &str, e: &std::io::Error) -> Error {
    Error::new("output_failed", what).with_detail(e.to_string())
}

fn exists(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok()
}

/// The manifest of `dir` named `file`, when it parses and lists only plain relative paths.
pub(crate) fn read_manifest_file(dir: &Path, file: &str) -> Option<Manifest> {
    parse_manifest(&std::fs::read(dir.join(file)).ok()?)
}

/// The manifest that `text` is, when it parses and lists only plain relative paths.
pub(crate) fn parse_manifest(text: &[u8]) -> Option<Manifest> {
    let manifest: Manifest = serde_json::from_slice(text).ok()?;
    let plain = manifest
        .files
        .iter()
        .map(|f| f.path.as_str())
        .chain(
            manifest
                .blocks
                .iter()
                .flat_map(|b| b.files.iter().map(String::as_str)),
        )
        .all(lodwright_gen::is_plain_relative);
    plain.then_some(manifest)
}

/// The checkpoint in `stage` when it was written for this request and these inputs; any other staging folder (no
/// checkpoint, another request) is removed so the run starts clean.
pub(crate) fn resume_or_clear(
    stage: &Path,
    request_digest: &str,
    inputs_digest: &str,
) -> Result<Option<Manifest>, Error> {
    if !exists(stage) {
        return Ok(None);
    }
    // a checkpoint of another generator build is not resumed: its blocks may differ from what this build writes
    let checkpoint = read_manifest_file(stage, CHECKPOINT_FILE).filter(|c| {
        c.request_digest == request_digest
            && c.inputs_digest == inputs_digest
            && c.build.as_deref() == Some(crate::BUILD)
    });
    if checkpoint.is_none() {
        std::fs::remove_dir_all(stage)
            .map_err(|e| failed("cannot remove the staging folder", &e))?;
    }
    Ok(checkpoint)
}

/// Write the checkpoint of a run: every file and block finished so far, with the request's own digest. It is flushed to
/// the disk before it takes the place of the one before. The files that it lists need not be: a resumed run compares each
/// with its digest and builds again what a power cut took.
pub(crate) fn write_checkpoint(
    fs: &dyn FileSystem,
    stage: &Path,
    version: &str,
    request_digest: &str,
    inputs_digest: &str,
    files: &[ManifestFile],
    blocks: &[ManifestBlock],
) -> Result<(), Error> {
    let mut files = files.to_vec();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    files.dedup_by(|a, b| a.path == b.path);
    let mut blocks = blocks.to_vec();
    blocks.sort_by(|a, b| a.key.cmp(&b.key));
    blocks.dedup_by(|a, b| a.key == b.key);
    let manifest = Manifest::new(version, request_digest, inputs_digest, files)
        .with_blocks(blocks)
        .with_build(crate::BUILD);
    let text = serde_json::to_string_pretty(&manifest).map_err(|e| {
        Error::new("output_failed", "cannot write the checkpoint").with_detail(e.to_string())
    })? + "\n";
    Atomic::new()
        .write(fs, &stage.join(CHECKPOINT_FILE), text.as_bytes())
        .map(|_| ())
        .map_err(|e| {
            Error::new("output_failed", "cannot write the checkpoint")
                .with_detail(e.io().to_string())
        })
}

/// Make `rel` of `from` appear in `to`: a hard link, or a copy where links are not possible. `None` when neither works.
pub(crate) fn link_or_copy(from: &Path, to: &Path, rel: &str) -> Option<()> {
    if !lodwright_gen::is_plain_relative(rel) || lodwright_gen::linked_folder(to, rel).is_some() {
        return None;
    }
    let (src, dst) = (from.join(rel), to.join(rel));
    std::fs::create_dir_all(dst.parent()?).ok()?;
    if exists(&dst) {
        std::fs::remove_file(&dst).ok()?;
    }
    std::fs::hard_link(&src, &dst)
        .or_else(|_| copy(&src, &dst))
        .ok()
}

/// Copies the content alone. A copy of a file that the user made read-only can be written, so that it can be flushed to the
/// disk like every file that is new there.
fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    let (mut from, mut to) = (std::fs::File::open(from)?, std::fs::File::create(to)?);
    std::io::copy(&mut from, &mut to).map(|_| ())
}

fn walk(root: &Path, dir: &Path, keep: &BTreeSet<String>, remove_unlisted: bool) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            walk(root, &path, keep, remove_unlisted);
            if remove_unlisted {
                let _ = std::fs::remove_dir(&path); // only when empty
            }
        } else if remove_unlisted {
            let rel = path
                .strip_prefix(root)
                .map_or_default(|p| p.to_string_lossy().replace('\\', "/"));
            if !keep.contains(&rel) {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
}

/// Remove every file of `stage` that `listed` does not name (a file written after the last checkpoint, a file an
/// earlier run left) and the folders that become empty. The checkpoint stays: until the staging folder is in place, a
/// stopped run goes on from it.
pub(crate) fn prune(stage: &Path, listed: &[ManifestFile]) {
    let keep: BTreeSet<String> = listed
        .iter()
        .map(|f| f.path.clone())
        .chain([CHECKPOINT_FILE.to_owned()])
        .collect();
    walk(stage, stage, &keep, true);
}

/// Refuse a run whose staging copy cannot fit: `need` bytes against `free`.
///
/// # Errors
/// `output_no_space` with a plain line.
pub(crate) fn check_room(need: u64, free: u64) -> Result<(), Error> {
    if need <= free {
        return Ok(());
    }
    Err(Error::new(
        "output_no_space",
        format!(
            "the output disk has {} MiB free and the run needs about {} MiB for its staging copy: free space and run again",
            free / (1024 * 1024),
            need.div_ceil(1024 * 1024)
        ),
    ))
}

/// The free bytes of the file system that holds `out`'s parent, `None` where the platform does not tell.
pub(crate) fn free_bytes(out: &Path) -> Option<u64> {
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs4::available_space(parent).ok()
}

/// Write the final manifest into the staging folder.
pub(crate) fn finish_manifest(stage: &Path, manifest: &Manifest) -> Result<(), Error> {
    let text = serde_json::to_string_pretty(manifest).map_err(|e| {
        Error::new("output_failed", "cannot write the manifest").with_detail(e.to_string())
    })? + "\n";
    lodwright_gen::write_output_file(stage, MANIFEST_FILE, text.as_bytes())
        .map(|_| ())
        .map_err(|e| {
            Error::new("output_failed", "cannot write the manifest").with_detail(e.to_string())
        })
}

#[cfg(test)]
mod tests {
    use super::{
        CHECKPOINT_FILE, check_room, copy, prune, resume_or_clear, sibling, write_checkpoint,
    };
    use lodwright_contract::ManifestFile;
    use lodwright_testkit::{covers, ids};
    use nvbase_files::OsFs;
    use std::path::{Path, PathBuf};

    fn temp(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("lodwright-staging-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn file(path: &str) -> ManifestFile {
        ManifestFile {
            path: path.to_owned(),
            bytes: 1,
            digest: String::new(),
        }
    }

    #[test]
    fn a_copy_of_a_read_only_file_can_be_flushed() {
        covers(&[ids::generate::staging::FSYNC_BEFORE_SWAP]);
        let dir = temp("copy");
        let (from, to) = (dir.join("from"), dir.join("to"));
        std::fs::write(&from, "LOD").unwrap();
        let of = |path: &Path| std::fs::metadata(path).unwrap().permissions();
        let before = of(&from);
        let mut read_only = before.clone();
        read_only.set_readonly(true);
        std::fs::set_permissions(&from, read_only).unwrap();
        copy(&from, &to).unwrap();
        assert_eq!(std::fs::read(&to).unwrap(), b"LOD");
        assert!(of(&from).readonly() && !of(&to).readonly());
        std::fs::set_permissions(&from, before).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn staging_of_another_request_or_without_a_checkpoint_is_removed_and_the_same_one_is_kept() {
        covers(&[ids::generate::staging::OTHER_STAGING_DISCARDED]);
        let root = temp("resume");
        let stage = root.join("s");
        std::fs::create_dir_all(&stage).unwrap();
        std::fs::write(stage.join("x.txt"), b"x").unwrap();
        assert!(resume_or_clear(&stage, "r", "i").unwrap().is_none());
        assert!(!stage.exists(), "no checkpoint: removed");
        std::fs::create_dir_all(&stage).unwrap();
        write_checkpoint(&OsFs, &stage, "0", "r", "i", &[file("x.txt")], &[]).unwrap();
        assert!(resume_or_clear(&stage, "r", "other").unwrap().is_none());
        assert!(!stage.exists(), "other inputs: removed");
        std::fs::create_dir_all(&stage).unwrap();
        write_checkpoint(&OsFs, &stage, "0", "r", "i", &[file("x.txt")], &[]).unwrap();
        assert_eq!(
            resume_or_clear(&stage, "r", "i")
                .unwrap()
                .unwrap()
                .files
                .len(),
            1
        );
        assert!(stage.exists());
        // a checkpoint another build of the generator wrote is not resumed (#422)
        let other = super::read_manifest_file(&stage, CHECKPOINT_FILE)
            .unwrap()
            .with_build("0.0.0+other");
        std::fs::write(
            stage.join(CHECKPOINT_FILE),
            serde_json::to_vec(&other).unwrap(),
        )
        .unwrap();
        assert!(resume_or_clear(&stage, "r", "i").unwrap().is_none());
        assert!(!stage.exists(), "another build: removed");
    }

    #[test]
    fn prune_removes_unlisted_files_and_the_folders_they_leave_empty() {
        covers(&[ids::generate::run::STALE_FILES_REMOVED]);
        let root = temp("prune");
        std::fs::create_dir_all(root.join("a/b")).unwrap();
        std::fs::create_dir_all(root.join("keep")).unwrap();
        std::fs::write(root.join("a/b/stray.txt"), b"s").unwrap();
        std::fs::write(root.join("keep/f.txt"), b"f").unwrap();
        std::fs::write(root.join(CHECKPOINT_FILE), b"{}").unwrap();
        prune(&root, &[file("keep/f.txt")]);
        assert!(root.join("keep/f.txt").is_file());
        assert!(root.join(CHECKPOINT_FILE).is_file());
        assert!(!root.join("a").exists());
    }

    #[test]
    fn a_sibling_sits_next_to_the_folder() {
        assert_eq!(
            sibling(Path::new("/mods/lod"), ".lodwright-staging"),
            Path::new("/mods/lod.lodwright-staging")
        );
    }

    #[test]
    fn a_run_that_cannot_fit_is_refused_with_a_plain_line() {
        covers(&[ids::generate::staging::FREE_SPACE_CHECKED]);
        assert!(check_room(10, 10).is_ok());
        let err = check_room(5 * 1024 * 1024, 1024 * 1024).unwrap_err();
        assert_eq!(err.code, "output_no_space");
        assert!(
            err.summary.contains("1 MiB free") && err.summary.contains("5 MiB"),
            "{}",
            err.summary
        );
    }
}
