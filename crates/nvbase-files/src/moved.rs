// SPDX-License-Identifier: GPL-3.0-only

//! Moving a file or a folder, also to another drive.

use std::io;
use std::path::{Path, PathBuf};

use crate::system::{FileSystem, Kind, not_a_file};
use crate::tree::remove_tree;
use crate::write::{WriteError, fail, temporary};

/// Moves the file or folder `from` to `to`. The folder of `to` is there, and nothing is at `to` itself.
///
/// On one drive this is a rename. To another drive it is a copy: next to `to` under a temporary name, compared in size and
/// flushed to the disk; then it gets its name, and only after that does the original go. So half a copy never has the name
/// of a whole one, and a full disk or a power cut costs nothing.
///
/// A folder is moved to another drive only when it holds nothing but files and folders. Its files are flushed together
/// after the last one is copied, which is several times faster than one by one.
///
/// # Errors
/// [`WriteError`], naming the step and the path. The original is where it was, and no copy is left. One case is
/// different: when a folder was copied and its original cannot be removed as a whole, `to` is complete, and the path of
/// the error (`"remove"`) is where the rest of the original is.
pub fn move_to(fs: &dyn FileSystem, from: &Path, to: &Path) -> Result<(), WriteError> {
    match fs.rename(from, to) {
        Err(e) if e.kind() == io::ErrorKind::CrossesDevices => {}
        done => return done.map_err(|e| fail("rename", to, e)),
    }
    if fs.lstat(to).is_ok() {
        return Err(fail("rename", to, io::ErrorKind::AlreadyExists.into()));
    }
    if let Some(parent) = to.parent() {
        fs.clear_leftovers(parent);
    }
    let temp = temporary(to, &fs.unique());
    let copied = copy(fs, from, &temp)
        .and_then(|()| fs.rename(&temp, to).map_err(|e| fail("rename", to, e)));
    if let Err(e) = copied {
        let _ = remove_tree(fs, &temp);
        return Err(e);
    }
    // The two drives write on their own: without this a power cut could keep the removal of the original and lose the name
    // of the copy.
    fs.sync_name(to)
        .map_err(|e| fail("sync folder", to.parent().unwrap_or(to), e))
        .and_then(|()| remove_original(fs, from))
        .inspect_err(|e| {
            // The original is whole as long as it has its own name.
            if e.path() == from || e.op() == "sync folder" {
                let _ = remove_tree(fs, to);
            }
        })
}

/// Copies `from` to `to`, where nothing is, and flushes the copy.
fn copy(fs: &dyn FileSystem, from: &Path, to: &Path) -> Result<(), WriteError> {
    let mut made = Made::default();
    made.copy(fs, from, to)?;
    fs.sync_files(&made.files)
        .map_err(|e| fail("copy", to, e))?;
    for dir in &made.dirs {
        fs.sync_dir(dir).map_err(|e| fail("sync folder", dir, e))?;
    }
    Ok(())
}

/// What a copy made and what still has to be flushed.
#[derive(Default)]
struct Made {
    files: Vec<PathBuf>,
    dirs: Vec<PathBuf>,
}

impl Made {
    fn copy(&mut self, fs: &dyn FileSystem, from: &Path, to: &Path) -> Result<(), WriteError> {
        let failed = |e: io::Error| fail("copy", from, e);
        let meta = fs.lstat(from).map_err(failed)?;
        match meta.kind {
            Kind::Dir => {
                fs.create_dir_all(to)
                    .map_err(|e| fail("create folder", to, e))?;
                for entry in fs.list(from).map_err(failed)? {
                    let name = entry.map_err(failed)?.name;
                    self.copy(fs, &from.join(&name), &to.join(&name))?;
                }
                self.dirs.push(to.to_path_buf());
            }
            Kind::File => {
                // Windows opens a read-only file for nothing that could flush it, so its copy is flushed as it is made.
                fs.copy_new(from, to, meta.read_only).map_err(failed)?;
                let (old, new) = (fs.lstat(from), fs.lstat(to));
                if old.map_err(failed)?.len != new.map_err(|e| fail("copy", to, e))?.len {
                    return Err(failed(io::Error::other(
                        "it was changed while it was copied",
                    )));
                }
                if !meta.read_only {
                    self.files.push(to.to_path_buf());
                }
            }
            kind => return Err(failed(not_a_file(kind))),
        }
        Ok(())
    }
}

/// Removes the original of a copy that is complete. A folder gets another name first, so that one that is in use stays
/// whole, and so that the rest of one that goes in part only does not look like the whole.
fn remove_original(fs: &dyn FileSystem, from: &Path) -> Result<(), WriteError> {
    let is_folder = fs.lstat(from).is_ok_and(|m| m.kind == Kind::Dir);
    if !is_folder {
        return fs.remove_file(from).map_err(|e| fail("remove", from, e));
    }
    let aside = temporary(from, &fs.unique());
    fs.rename(from, &aside)
        .map_err(|e| fail("remove", from, e))?;
    remove_tree(fs, &aside).map_err(|e| fail("remove", &aside, e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MemFs, Op};
    use std::io::ErrorKind;

    /// Two drives, with a file and a folder on the first one.
    fn drives() -> MemFs {
        MemFs::new()
            .drive("/other")
            .dir("/other/trash")
            .file_bytes("/r/a.7z", "0123456789")
            .file_bytes("/r/mod/b", "bb")
            .file_bytes("/r/mod/sub/c", "ccc")
            .dir("/r/mod/empty")
    }

    fn at(path: &str) -> &Path {
        Path::new(path)
    }

    fn below(fs: &MemFs, dir: &str) -> Vec<PathBuf> {
        let mut paths = fs.paths();
        paths.retain(|p| p.starts_with(dir));
        paths
    }

    #[test]
    fn a_move_on_one_drive_is_a_rename() {
        let fs = drives().dir("/r/t");
        move_to(&fs, at("/r/a.7z"), at("/r/t/a.7z")).unwrap();
        move_to(&fs, at("/r/mod"), at("/r/t/mod")).unwrap();
        let ops: Vec<Op> = fs.log().into_iter().map(|(op, _)| op).collect();
        assert_eq!(ops, [Op::Rename, Op::Rename]);
        assert_eq!(fs.content("/r/t/mod/sub/c").unwrap(), b"ccc");
    }

    #[test]
    fn a_file_moves_to_another_drive_and_is_flushed_before_the_original_goes() {
        let fs = drives().mode("/r/a.7z", 0o640);
        move_to(&fs, at("/r/a.7z"), at("/other/trash/a.7z")).unwrap();
        assert_eq!(
            fs.power_cut().content("/other/trash/a.7z").unwrap(),
            b"0123456789"
        );
        assert_eq!(fs.mode_of("/other/trash/a.7z"), Some(0o640));
        assert!(fs.lstat(at("/r/a.7z")).is_err());
        assert_eq!(below(&fs, "/other"), [at("/other/trash/a.7z")]);
        let log: Vec<_> = fs.log();
        let place = |op, path: &str| log.iter().position(|l| *l == (op, path.into())).unwrap();
        assert!(place(Op::SyncDir, "/other/trash") < place(Op::RemoveFile, "/r/a.7z"));
    }

    #[test]
    fn a_folder_moves_to_another_drive_with_all_it_holds() {
        let fs = drives().mode("/r/mod/b", 0o444);
        move_to(&fs, at("/r/mod"), at("/other/trash/mod")).unwrap();
        let after = fs.power_cut();
        assert_eq!(after.content("/other/trash/mod/b").unwrap(), b"bb");
        assert_eq!(after.content("/other/trash/mod/sub/c").unwrap(), b"ccc");
        assert!(after.lstat(at("/other/trash/mod/empty")).is_ok());
        assert_eq!(below(&fs, "/r"), [at("/r/a.7z")]);
        assert_eq!(below(&fs, "/other").len(), 2);
    }

    #[test]
    fn a_full_second_drive_leaves_the_original_whole_and_no_copy() {
        // The first file of the folder fits, the second does not.
        for (path, room) in [("a.7z", 9), ("mod", 2), ("mod", 4)] {
            let fs = drives().sized(15 + room);
            let (from, to) = (at("/r").join(path), at("/other/trash").join(path));
            let before = fs.paths();
            let failed = move_to(&fs, &from, &to).unwrap_err();
            assert_eq!(failed.io().kind(), ErrorKind::StorageFull, "{path} {room}");
            assert_eq!(fs.paths(), before);
            assert_eq!(fs.list(at("/other/trash")).unwrap().len(), 0);
        }
    }

    #[test]
    fn a_failure_after_the_copy_takes_the_copy_back() {
        for (op, on) in [
            (Op::Rename, "/other/trash/a.7z"),
            (Op::SyncFile, "/other/trash/a.7z.1.tmp"),
            (Op::SyncDir, "/other/trash"),
            (Op::RemoveFile, "/r/a.7z"),
        ] {
            let fs = drives().fail(op, on);
            let before = fs.paths();
            assert!(move_to(&fs, at("/r/a.7z"), at("/other/trash/a.7z")).is_err());
            assert_eq!(fs.paths(), before, "{op:?}");
        }
    }

    #[test]
    fn a_folder_that_is_in_use_stays_and_one_that_goes_in_part_has_another_name() {
        let fs = drives().fail(Op::Rename, "/r/mod.2.tmp");
        let before = fs.paths();
        let failed = move_to(&fs, at("/r/mod"), at("/other/trash/mod")).unwrap_err();
        assert_eq!((failed.op(), failed.path()), ("remove", at("/r/mod")));
        assert_eq!(fs.paths(), before);

        let fs = drives().fail(Op::RemoveFile, "/r/mod.2.tmp/sub/c");
        let failed = move_to(&fs, at("/r/mod"), at("/other/trash/mod")).unwrap_err();
        assert_eq!((failed.op(), failed.path()), ("remove", at("/r/mod.2.tmp")));
        assert!(fs.lstat(at("/r/mod")).is_err());
        assert_eq!(fs.content("/other/trash/mod/b").unwrap(), b"bb");
        assert_eq!(fs.content("/other/trash/mod/sub/c").unwrap(), b"ccc");
    }

    #[test]
    fn a_link_in_a_folder_and_a_name_that_is_taken_stop_a_move_to_another_drive() {
        let fs = drives().link("/r/mod/l", "/r/a.7z");
        let failed = move_to(&fs, at("/r/mod"), at("/other/trash/mod")).unwrap_err();
        assert_eq!(failed.path(), at("/r/mod/l"));
        assert_eq!(below(&fs, "/other").len(), 0);
        let fs = drives().file_bytes("/other/trash/a.7z", "theirs");
        let failed = move_to(&fs, at("/r/a.7z"), at("/other/trash/a.7z")).unwrap_err();
        assert_eq!(failed.io().kind(), ErrorKind::AlreadyExists);
        assert_eq!(fs.content("/other/trash/a.7z").unwrap(), b"theirs");
        assert!(fs.content("/r/a.7z").is_some());
    }

    #[test]
    fn a_missing_original_is_an_error() {
        let failed = move_to(&drives(), at("/r/none"), at("/r/x")).unwrap_err();
        assert_eq!(failed.io().kind(), ErrorKind::NotFound);
    }
}
