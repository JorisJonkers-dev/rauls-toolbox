// SPDX-License-Identifier: GPL-3.0-only

//! The temporary files of programs that were killed before they gave them their name.

use std::ffi::OsString;
use std::path::Path;

use crate::system::FileSystem;
use crate::tree::remove_tree;

/// The process that made the temporary file `name`, when it is the name of one: `state.json.4242-81-3.tmp`, with the
/// number of the process, a part of the time and a count, as `OsFs::unique` gives them.
pub(crate) fn maker(name: &OsString) -> Option<u32> {
    let name = name.to_string_lossy();
    let (_, unique) = name.strip_suffix(".tmp")?.rsplit_once('.')?;
    let mut parts = unique.split('-').map(str::parse::<u32>);
    match (parts.next(), parts.next(), parts.next(), parts.next()) {
        (Some(Ok(pid)), Some(Ok(_)), Some(Ok(_)), None) => Some(pid),
        _ => None,
    }
}

/// Removes those of `names` in the folder `dir` that are temporary files or folders of a process that does not run any
/// more. One that cannot be removed stays: it is only a leftover.
pub(crate) fn clear(
    fs: &dyn FileSystem,
    dir: &Path,
    names: impl Iterator<Item = OsString>,
    runs: impl Fn(u32) -> bool,
) {
    for name in names {
        if maker(&name).is_some_and(|pid| !runs(pid)) {
            let _ = remove_tree(fs, &dir.join(name));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Atomic, MemFs, OsFs, Walk};

    #[test]
    fn only_a_name_with_all_three_numbers_is_a_temporary_file() {
        for (name, pid) in [
            ("a.json.4242-81-3.tmp", Some(4242)),
            ("a.4242-81-3.tmp", Some(4242)),
            ("a.json.4242-81.tmp", None),
            ("a.json.4242-81-3-4.tmp", None),
            ("a.json.4242--3.tmp", None),
            ("a.json.x-81-3.tmp", None),
            ("a.json.4242-81-3", None),
            ("4242-81-3.tmp", None),
            ("a.tmp", None),
            ("", None),
        ] {
            assert_eq!(maker(&name.into()), pid, "{name}");
        }
        let made = format!("a.{}.tmp", OsFs.unique());
        assert_eq!(maker(&made.into()), Some(std::process::id()));
    }

    fn folder() -> MemFs {
        MemFs::new()
            .program(7)
            .file("/d/state.json", 1)
            .file("/d/state.json.4242-81-3.tmp", 5)
            .file("/d/other.7-81-3.tmp", 5)
            .file("/d/mod.4242-81-4.tmp/a.esp", 5)
            .file("/d/mine.tmp", 1)
            .file("/d/sub/state.json.4242-81-3.tmp", 5)
    }

    #[test]
    fn a_write_removes_what_a_program_that_is_gone_left_in_the_folder() {
        let fs = folder();
        Atomic::new()
            .write(&fs, Path::new("/d/state.json"), b"{}")
            .unwrap();
        let left: Vec<_> = fs.paths();
        let left: Vec<_> = left.iter().map(|p| p.to_string_lossy()).collect();
        assert_eq!(
            left,
            [
                "/d/mine.tmp",
                "/d/other.7-81-3.tmp",
                "/d/state.json",
                "/d/sub/state.json.4242-81-3.tmp"
            ]
        );
    }

    #[test]
    fn a_leftover_makes_room_on_a_full_disk_and_one_that_stays_is_no_error() {
        let fs = MemFs::new()
            .file("/d/a.4242-81-3.tmp", 10)
            .file("/d/a", 2)
            .sized(12);
        let write = |fs: &MemFs| Atomic::new().write(fs, Path::new("/d/a"), b"12345");
        write(&fs).unwrap();
        let fs = folder().fail(crate::Op::RemoveFile, "/d/state.json.4242-81-3.tmp");
        write(&fs).unwrap();
    }

    #[test]
    fn a_walk_leaves_temporary_files_out() {
        let found = Walk::new().run(&folder(), Path::new("/d")).unwrap();
        let found: Vec<_> = found.files.iter().map(|f| f.rel.as_str()).collect();
        assert_eq!(found, ["mine.tmp", "mod.4242-81-4.tmp/a.esp", "state.json"]);
    }
}
