// SPDX-License-Identifier: GPL-3.0-only

//! Removing a folder with everything in it.

use std::io;
use std::path::Path;

use crate::system::{FileSystem, Kind};

/// Removes `path` and everything below it. A link is removed itself and never followed; a file or any other
/// entry is removed as a file. A path that is not there is an error.
///
/// Stops at the first entry that cannot be removed; what was removed before stays removed.
///
/// # Errors
/// The first failure, from a listing or a removal.
pub fn remove_tree(fs: &dyn FileSystem, path: &Path) -> io::Result<()> {
    if fs.lstat(path)?.kind != Kind::Dir {
        return fs.remove_file(path);
    }
    for entry in fs.list(path)? {
        remove_tree(fs, &path.join(entry?.name))?;
    }
    fs.remove_dir(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MemFs, Op};
    use std::path::PathBuf;

    #[test]
    fn a_folder_goes_with_all_its_files_and_subfolders() {
        let fs = MemFs::new()
            .file("/r/d/a", 1)
            .file("/r/d/s/b", 1)
            .dir("/r/d/empty")
            .file("/r/keep", 1);
        remove_tree(&fs, Path::new("/r/d")).unwrap();
        assert_eq!(fs.paths(), [PathBuf::from("/r/keep")]);
    }

    #[test]
    fn a_file_is_removed_as_a_file() {
        let fs = MemFs::new().file("/r/a", 1);
        remove_tree(&fs, Path::new("/r/a")).unwrap();
        assert!(fs.stat(Path::new("/r/a")).is_err());
    }

    #[test]
    fn a_link_is_removed_and_what_it_points_to_is_kept() {
        let fs = MemFs::new()
            .file("/r/target/a", 1)
            .link("/r/d/l", "/r/target");
        remove_tree(&fs, Path::new("/r/d")).unwrap();
        assert!(fs.stat(Path::new("/r/target/a")).is_ok());
        assert!(fs.lstat(Path::new("/r/d")).is_err());
    }

    #[test]
    fn a_missing_path_is_an_error() {
        let fs = MemFs::new();
        assert_eq!(
            remove_tree(&fs, Path::new("/r/none")).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
    }

    #[test]
    fn a_folder_that_cannot_be_listed_stops_the_removal() {
        let fs = MemFs::new().file("/r/d/a", 1).unreadable("/r/d");
        assert!(remove_tree(&fs, Path::new("/r/d")).is_err());
        assert!(fs.stat(Path::new("/r/d/a")).is_ok());
    }

    #[test]
    fn an_entry_that_cannot_be_read_stops_the_removal() {
        let fs = MemFs::new().file("/r/d/a", 1).bad_entry("/r/d/a");
        assert!(remove_tree(&fs, Path::new("/r/d")).is_err());
    }

    #[test]
    fn a_file_that_cannot_be_removed_stops_the_removal_and_keeps_the_folder() {
        let fs = MemFs::new()
            .file("/r/d/a", 1)
            .file("/r/d/b", 1)
            .fail(Op::RemoveFile, "/r/d/b");
        assert!(remove_tree(&fs, Path::new("/r/d")).is_err());
        assert!(fs.stat(Path::new("/r/d/b")).is_ok());
        assert!(fs.stat(Path::new("/r/d")).is_ok());
    }

    #[test]
    fn a_folder_that_cannot_be_removed_is_an_error() {
        let fs = MemFs::new()
            .file("/r/d/s/a", 1)
            .fail(Op::RemoveDir, "/r/d/s");
        assert!(remove_tree(&fs, Path::new("/r/d")).is_err());
        assert!(fs.stat(Path::new("/r/d")).is_ok());
    }
}
