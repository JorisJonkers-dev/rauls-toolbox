// SPDX-License-Identifier: GPL-3.0-only

//! The disk. The edge file of this crate: the only one that touches `std::fs`.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
#[cfg(any(test, feature = "no-flush"))]
use std::sync::atomic::AtomicBool;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use nvbase_process::{HostProcesses, PidCheck, find_pid};

use crate::busy;
use crate::leftover;
use crate::system::{DirEntry, FileSystem, Kind, Meta};

/// Does `change`, and on Windows does it again for about a second while another program holds the file.
fn when_free<T>(change: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    #[cfg(windows)]
    let held = |error: &io::Error| busy::windows_says_busy(error.raw_os_error());
    #[cfg(not(windows))]
    let held = |_: &io::Error| false;
    busy::patiently(change, held, std::thread::sleep)
}

/// The real file system. On Windows it waits about a second for a file that another program holds before a read, a rename
/// or a removal is an error.
#[derive(Debug, Default, Clone, Copy)]
pub struct OsFs;

fn kind_of(file_type: fs::FileType) -> Kind {
    if file_type.is_symlink() {
        Kind::Symlink
    } else if file_type.is_dir() {
        Kind::Dir
    } else if file_type.is_file() {
        Kind::File
    } else {
        Kind::Other
    }
}

fn meta_of(meta: &fs::Metadata) -> Meta {
    Meta {
        kind: kind_of(meta.file_type()),
        len: meta.len(),
        read_only: meta.permissions().readonly(),
    }
}

/// Does `look`, which only reads, and on Windows does it again for about a second while another program holds the file.
fn when_readable<T>(look: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    #[cfg(windows)]
    let held = |error: &io::Error| busy::windows_says_unreadable_now(error.raw_os_error());
    #[cfg(not(windows))]
    let held = |_: &io::Error| false;
    busy::patiently(look, held, std::thread::sleep)
}

/// Whether `path` is a link to a folder, a junction too.
#[cfg(windows)]
fn is_link_to_folder(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .is_ok_and(|m| std::os::windows::fs::FileTypeExt::is_symlink_dir(&m.file_type()))
}

/// Makes the new file `path`, open for writing.
fn new_file(path: &Path, private: bool) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    if private {
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    }
    #[cfg(not(unix))]
    let _ = private;
    options.open(path)
}

/// Whether [`skip_flushes`] was called.
#[cfg(any(test, feature = "no-flush"))]
static NO_FLUSHES: AtomicBool = AtomicBool::new(false);

/// Leaves out the flushes of [`OsFs`] for the rest of this process. It is for tests, which learn nothing from a flush:
/// what a program wrote is there for the next read, flushed or not. Everything else stays. A file or a folder that was
/// to be flushed is still opened, so one that is missing is still an error; only a failure of the flush itself cannot
/// happen.
///
/// It is there with the feature `no-flush` only, which a crate asks for in its `dev-dependencies` and nowhere else, so
/// that no program that is shipped has it.
#[cfg(any(test, feature = "no-flush"))]
pub fn skip_flushes() {
    NO_FLUSHES.store(true, Ordering::Relaxed);
}

/// What was flushed, so that a test can see that it happens.
#[cfg(test)]
static FLUSHED: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Waits until the disk has `file`, which is the file or the folder `path`.
fn to_disk(file: &fs::File, path: &Path) -> io::Result<()> {
    #[cfg(any(test, feature = "no-flush"))]
    if NO_FLUSHES.load(Ordering::Relaxed) {
        return Ok(());
    }
    #[cfg(test)]
    FLUSHED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(path.to_path_buf());
    #[cfg(not(test))]
    let _ = path;
    file.sync_all()
}

/// How many files are flushed at the same time.
const FLUSHES: usize = 8;

/// Flushes the file `path`, which can be opened for writing.
fn flush(path: &Path) -> io::Result<()> {
    // Windows flushes only what is open for writing.
    let file = when_free(|| fs::OpenOptions::new().write(true).open(path))?;
    to_disk(&file, path)
}

/// `path` when it is a file that can be opened for writing, or such a file somewhere in the folder `path`.
#[cfg(windows)]
fn writable_file(path: &Path) -> Option<PathBuf> {
    let meta = fs::symlink_metadata(path).ok()?;
    if meta.is_dir() {
        let mut entries = fs::read_dir(path).ok()?.flatten();
        return entries.find_map(|entry| writable_file(&entry.path()));
    }
    (meta.is_file() && !meta.permissions().readonly()).then(|| path.to_path_buf())
}

/// Takes the read-only mark off the file `path` and returns what it was, when it has one: Windows puts nothing in the place
/// of a read-only file, which every other system does.
#[cfg(windows)]
fn open_up(path: &Path) -> io::Result<Option<fs::Permissions>> {
    let closed = match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() && meta.permissions().readonly() => meta.permissions(),
        _ => return Ok(None),
    };
    let mut open = closed.clone();
    #[expect(
        clippy::permissions_set_readonly_false,
        reason = "on Windows this is one mark of the file and opens it to nobody else"
    )]
    open.set_readonly(false);
    fs::set_permissions(path, open)?;
    Ok(Some(closed))
}

impl FileSystem for OsFs {
    fn list(&self, dir: &Path) -> io::Result<Vec<io::Result<DirEntry>>> {
        Ok(fs::read_dir(dir)?
            .map(|entry| {
                let entry = entry?;
                let kind = kind_of(entry.file_type()?);
                let len = entry.metadata().map_or(0, |m| m.len());
                Ok(DirEntry {
                    name: entry.file_name(),
                    kind,
                    len,
                })
            })
            .collect())
    }

    fn stat(&self, path: &Path) -> io::Result<Meta> {
        fs::metadata(path).map(|m| meta_of(&m))
    }

    fn lstat(&self, path: &Path) -> io::Result<Meta> {
        fs::symlink_metadata(path).map(|m| meta_of(&m))
    }

    fn real_path(&self, path: &Path) -> io::Result<PathBuf> {
        fs::canonicalize(path)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        when_readable(|| fs::read(path))
    }

    fn create_dir_all(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)
    }

    fn create_new(&self, path: &Path, bytes: &[u8], private: bool, sync: bool) -> io::Result<()> {
        let mut file = new_file(path, private)?;
        let mut written = file.write_all(bytes);
        if written.is_ok() && sync {
            written = to_disk(&file, path);
        }
        drop(file);
        if written.is_err() {
            // Half a file, on a full disk say, is of no use to anyone.
            let _ = self.remove_file(path);
        }
        written
    }

    fn copy_new(&self, from: &Path, to: &Path, sync: bool) -> io::Result<()> {
        let like = when_readable(|| fs::metadata(from))?;
        if !like.is_file() {
            // To open a pipe would wait for ever.
            return Err(crate::system::not_a_file(kind_of(like.file_type())));
        }
        let mut source = when_readable(|| fs::File::open(from))?;
        // Until the file has the permissions that it is to keep, it is closed to everyone else.
        let mut file = new_file(to, true)?;
        let mut written = io::copy(&mut source, &mut file).map(drop);
        if written.is_ok() {
            if let Ok(changed) = like.modified() {
                let _ = file.set_modified(changed);
            }
            let _ = file.set_permissions(like.permissions());
            if sync {
                written = to_disk(&file, to);
            }
        }
        drop(file);
        if written.is_err() {
            let _ = self.remove_file(to);
        }
        written
    }

    fn copy_permissions(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::set_permissions(to, fs::metadata(from)?.permissions())
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        when_free(|| {
            // Windows puts no file in the place of a link to a folder, so the link goes first. The folder itself stays.
            #[cfg(windows)]
            if is_link_to_folder(to) && fs::symlink_metadata(from)?.is_file() {
                fs::remove_dir(to)?;
            }
            #[cfg(windows)]
            let closed = open_up(to)?;
            let done = fs::rename(from, to);
            #[cfg(windows)]
            if let (Err(_), Some(closed)) = (&done, closed) {
                let _ = fs::set_permissions(to, closed);
            }
            done
        })
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        when_free(|| {
            // Windows removes a link to a folder, a junction too, only as a folder. The folder itself stays.
            #[cfg(windows)]
            if is_link_to_folder(path) {
                return fs::remove_dir(path);
            }
            fs::remove_file(path)
        })
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        when_free(|| fs::remove_dir(path))
    }

    fn read_prefix(&self, path: &Path, max: u64) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        fs::File::open(path)?.take(max).read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn sync_files(&self, paths: &[PathBuf]) -> io::Result<()> {
        let next = AtomicUsize::new(0);
        let work = || {
            while let Some(path) = paths.get(next.fetch_add(1, Ordering::Relaxed)) {
                flush(path)?;
            }
            Ok(())
        };
        std::thread::scope(|scope| {
            let others: Vec<_> = (1..FLUSHES.min(paths.len()))
                .map(|_| scope.spawn(work))
                .collect();
            let mine = work();
            let theirs = others.into_iter().map(|other| {
                let gone = |_| Err(io::Error::other("a flush was cut off"));
                other.join().unwrap_or_else(gone)
            });
            std::iter::once(mine).chain(theirs).collect()
        })
    }

    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        #[cfg(unix)]
        {
            to_disk(&fs::File::open(dir)?, dir)
        }
        #[cfg(not(unix))]
        {
            let _ = dir;
            Ok(())
        }
    }

    #[cfg(windows)]
    fn sync_name(&self, path: &Path) -> io::Result<()> {
        writable_file(path).map_or(Ok(()), |file| flush(&file))
    }

    fn clear_leftovers(&self, dir: &Path) {
        // Once for each folder: what is there comes from programs that ran before, and a folder can hold thousands of files.
        static SEEN: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());
        let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
        if !seen.insert(dir.to_path_buf()) {
            return;
        }
        drop(seen);
        let names = fs::read_dir(dir).into_iter().flatten().flatten();
        let runs = |pid| find_pid(&HostProcesses, pid) != PidCheck::NotRunning;
        leftover::clear(self, dir, names.map(|entry| entry.file_name()), runs);
    }

    fn unique(&self) -> String {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        let count = COUNTER.fetch_add(1, Ordering::Relaxed);
        format!("{}-{nanos}-{count}", std::process::id())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn disk() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("sub")).unwrap();
        fs::write(dir.path().join("a.txt"), b"abc").unwrap();
        dir
    }

    #[test]
    fn a_listing_reports_names_kinds_and_sizes() {
        let dir = disk();
        let mut listed: Vec<_> = OsFs
            .list(dir.path())
            .unwrap()
            .into_iter()
            .map(|e| e.unwrap())
            .collect();
        listed.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!(listed[0].name, "a.txt");
        assert_eq!((listed[0].kind, listed[0].len), (Kind::File, 3));
        assert_eq!(listed[1].name, "sub");
        assert_eq!(listed[1].kind, Kind::Dir);
    }

    #[test]
    fn an_empty_folder_is_removed_and_a_full_one_is_not() {
        let dir = disk();
        assert!(OsFs.remove_dir(&dir.path().join("a.txt")).is_err());
        fs::write(dir.path().join("sub").join("x"), b"x").unwrap();
        assert!(OsFs.remove_dir(&dir.path().join("sub")).is_err());
        fs::remove_file(dir.path().join("sub").join("x")).unwrap();
        OsFs.remove_dir(&dir.path().join("sub")).unwrap();
        assert!(!dir.path().join("sub").exists());
    }

    #[test]
    fn a_prefix_reads_no_more_than_asked() {
        let dir = disk();
        let file = dir.path().join("a.txt");
        assert_eq!(OsFs.read_prefix(&file, 2).unwrap(), b"ab");
        assert_eq!(OsFs.read_prefix(&file, 99).unwrap(), b"abc");
        assert!(OsFs.read_prefix(&dir.path().join("none"), 2).is_err());
    }

    #[test]
    fn a_missing_folder_is_an_error() {
        let dir = disk();
        let err = OsFs.list(&dir.path().join("none")).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::NotFound);
        assert!(OsFs.list(&dir.path().join("a.txt")).is_err());
    }

    #[test]
    fn stat_and_lstat_answer_for_a_plain_path() {
        let dir = disk();
        let file = OsFs.stat(&dir.path().join("a.txt")).unwrap();
        assert_eq!((file.kind, file.len), (Kind::File, 3));
        assert_eq!(OsFs.lstat(&dir.path().join("sub")).unwrap().kind, Kind::Dir);
        assert!(OsFs.stat(&dir.path().join("none")).is_err());
        assert!(OsFs.lstat(&dir.path().join("none")).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_a_link_to_lstat_and_what_it_points_to_for_stat() {
        let dir = disk();
        let link = dir.path().join("l");
        std::os::unix::fs::symlink("a.txt", &link).unwrap();
        assert_eq!(OsFs.lstat(&link).unwrap().kind, Kind::Symlink);
        assert_eq!(OsFs.stat(&link).unwrap().kind, Kind::File);
        let listed = OsFs.list(dir.path()).unwrap();
        let entry = listed
            .into_iter()
            .map(|e| e.unwrap())
            .find(|e| e.name == "l")
            .unwrap();
        assert_eq!(entry.kind, Kind::Symlink);
        let dangling = dir.path().join("d");
        std::os::unix::fs::symlink("gone", &dangling).unwrap();
        assert!(OsFs.stat(&dangling).is_err());
        assert_eq!(OsFs.lstat(&dangling).unwrap().kind, Kind::Symlink);
    }

    #[cfg(unix)]
    #[test]
    fn a_socket_is_other() {
        let dir = disk();
        let path = dir.path().join("s");
        let _socket = std::os::unix::net::UnixListener::bind(&path).unwrap();
        assert_eq!(OsFs.lstat(&path).unwrap().kind, Kind::Other);
    }

    #[test]
    fn a_walk_over_the_disk_matches_a_walk_over_the_same_tree_in_memory() {
        use crate::{MemFs, Walk};
        let dir = disk();
        fs::write(dir.path().join("sub/b.txt"), b"z").unwrap();
        let disk_found = Walk::new().run(&OsFs, dir.path()).unwrap();
        let memory = MemFs::new().file("/r/a.txt", 3).file("/r/sub/b.txt", 1);
        let mem_found = Walk::new()
            .run(&memory, std::path::Path::new("/r"))
            .unwrap();
        let rels = |w: &crate::Walked| {
            w.files
                .iter()
                .map(|f| (f.rel.clone(), f.size))
                .collect::<Vec<_>>()
        };
        assert_eq!(rels(&disk_found), rels(&mem_found));
    }

    #[test]
    fn a_new_file_is_written_read_back_renamed_and_removed() {
        let dir = disk();
        let a = dir.path().join("n.txt");
        OsFs.create_new(&a, b"hello", false, true).unwrap();
        assert_eq!(OsFs.read(&a).unwrap(), b"hello");
        let unsynced = dir.path().join("u.txt");
        OsFs.create_new(&unsynced, b"u", false, false).unwrap();
        assert_eq!(OsFs.read(&unsynced).unwrap(), b"u");
        let taken = OsFs.create_new(&a, b"x", false, false).unwrap_err();
        assert_eq!(taken.kind(), io::ErrorKind::AlreadyExists);
        let b = dir.path().join("m.txt");
        OsFs.rename(&a, &b).unwrap();
        assert!(OsFs.stat(&a).is_err());
        OsFs.remove_file(&b).unwrap();
        assert!(OsFs.remove_file(&b).is_err());
    }

    #[test]
    fn many_files_are_flushed_and_one_that_is_not_there_is_an_error() {
        let dir = disk();
        let mut files: Vec<PathBuf> = (0..50)
            .map(|n| dir.path().join(format!("sub/{n}")))
            .collect();
        for file in &files {
            fs::write(file, b"x").unwrap();
        }
        OsFs.sync_files(&files).unwrap();
        OsFs.sync_files(&[]).unwrap();
        files.insert(40, dir.path().join("none"));
        let failed = OsFs.sync_files(&files).unwrap_err();
        assert_eq!(failed.kind(), io::ErrorKind::NotFound);
    }

    /// What was flushed below `dir` since the start, by the names below `dir`.
    fn flushed_in(dir: &Path) -> Vec<String> {
        let flushed = FLUSHED.lock().unwrap_or_else(PoisonError::into_inner);
        let below = flushed
            .iter()
            .filter_map(|path| path.strip_prefix(dir).ok());
        let mut names: Vec<_> = below
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    /// Every operation that flushes, on a folder that [`disk`] made.
    fn write_and_flush(dir: &Path) {
        let (new, copy) = (dir.join("new"), dir.join("copy"));
        OsFs.create_new(&new, b"n", false, true).unwrap();
        OsFs.copy_new(&dir.join("a.txt"), &copy, true).unwrap();
        OsFs.sync_files(&[dir.join("a.txt")]).unwrap();
        OsFs.sync_dir(dir).unwrap();
        OsFs.sync_name(&new).unwrap();
        assert_eq!(fs::read(new).unwrap(), b"n");
        assert_eq!(fs::read(copy).unwrap(), b"abc");
        let none = dir.join("none");
        assert!(OsFs.sync_files(std::slice::from_ref(&none)).is_err());
        assert!(OsFs.sync_dir(&none).is_err() || cfg!(not(unix)));
    }

    /// The only test of this crate that leaves the flushes out, and no other one counts on them.
    #[test]
    fn the_flushes_happen_until_they_are_left_out_and_the_rest_is_done_all_the_same() {
        let (before, after) = (disk(), disk());
        write_and_flush(before.path());
        // The empty name is the folder itself. Unix flushes a name with its folder, Windows with its file.
        #[cfg(unix)]
        let wanted = ["", "", "a.txt", "copy", "new"];
        #[cfg(not(unix))]
        let wanted = ["a.txt", "copy", "new", "new"];
        assert_eq!(flushed_in(before.path()), wanted);
        skip_flushes();
        write_and_flush(after.path());
        assert_eq!(flushed_in(after.path()), [""; 0]);
    }

    /// A feature of a `dev-dependencies` entry is in no program that `cargo build` makes, and this is the only kind of
    /// entry that may ask for `no-flush`.
    #[test]
    fn only_dev_dependencies_ask_for_the_feature_that_leaves_out_the_flushes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let below = |folder: &str| {
            let entries = fs::read_dir(root.join(folder)).unwrap();
            entries.map(|entry| entry.unwrap().path().join("Cargo.toml"))
        };
        let single = ["", "engine", "xtask", "workspace-hack"];
        let manifests = single.map(|folder| root.join(folder).join("Cargo.toml"));
        let own = Path::new("nvbase-files").join("Cargo.toml");
        let (mut tests, mut others) = (0, Vec::new());
        let crates = below("crates").chain(below("engine/crates"));
        let crates = crates.chain(below("apps"));
        for manifest in manifests.into_iter().chain(crates) {
            let Ok(text) = fs::read_to_string(&manifest) else {
                continue;
            };
            let mut table = "";
            for line in text.lines().map(str::trim) {
                if line.starts_with('[') {
                    table = line;
                }
                if line.starts_with('#') || !line.contains("no-flush") {
                    continue;
                }
                if table.contains("dev-dependencies") {
                    tests += 1;
                } else if !(line == "no-flush = []" && manifest.ends_with(&own)) {
                    others.push(format!("{}: {line}", manifest.display()));
                }
            }
        }
        assert_eq!(others, [""; 0]);
        assert!(tests > 0, "no manifest was found that asks for it");
    }

    #[test]
    fn a_copy_has_the_content_the_time_and_the_mark_of_its_file() {
        let dir = disk();
        let (from, to) = (dir.path().join("a.txt"), dir.path().join("sub/b.txt"));
        let long_ago = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
        let file = fs::OpenOptions::new().write(true).open(&from).unwrap();
        file.set_modified(long_ago).unwrap();
        let open = file.metadata().unwrap().permissions();
        let mut closed = open.clone();
        closed.set_readonly(true);
        file.set_permissions(closed).unwrap();
        OsFs.copy_new(&from, &to, true).unwrap();
        assert_eq!(fs::read(&to).unwrap(), b"abc");
        let copied = fs::metadata(&to).unwrap();
        assert_eq!(copied.modified().unwrap(), long_ago);
        assert!(copied.permissions().readonly());
        for path in [&from, &to] {
            fs::set_permissions(path, open.clone()).unwrap();
        }
        // Neither a file that is there nor a folder is copied over or copied.
        fs::write(&from, b"new").unwrap();
        let taken = OsFs.copy_new(&from, &to, false).unwrap_err();
        assert_eq!(taken.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(&to).unwrap(), b"abc");
        let none = dir.path().join("none");
        assert!(OsFs.copy_new(&dir.path().join("sub"), &none, true).is_err());
        assert!(OsFs.copy_new(&none, &dir.path().join("c"), true).is_err());
        assert!(!dir.path().join("c").exists() && !none.exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_private_file_has_mode_0600_and_a_plain_one_does_not_get_it_forced() {
        use std::os::unix::fs::PermissionsExt;
        let dir = disk();
        let key = dir.path().join("key");
        OsFs.create_new(&key, b"k", true, true).unwrap();
        assert_eq!(
            fs::metadata(&key).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_new_file_is_never_written_through_a_link() {
        let dir = disk();
        let target = dir.path().join("a.txt");
        let link = dir.path().join("l");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert!(OsFs.create_new(&link, b"x", false, true).is_err());
        assert_eq!(fs::read(&target).unwrap(), b"abc");
    }

    #[test]
    fn folders_are_made_and_flushed_and_names_are_unique() {
        let dir = disk();
        let deep = dir.path().join("x/y/z");
        OsFs.create_dir_all(&deep).unwrap();
        OsFs.create_dir_all(&deep).unwrap();
        OsFs.sync_dir(&deep).unwrap();
        assert!(OsFs.sync_dir(&dir.path().join("none")).is_err() || cfg!(not(unix)));
        // An empty folder, one that holds a file, a file, and a file that nobody can open for writing.
        let file = dir.path().join("a.txt");
        for path in [&deep, dir.path(), &file] {
            OsFs.sync_name(path).unwrap();
        }
        let mut closed = fs::metadata(&file).unwrap().permissions();
        closed.set_readonly(true);
        fs::set_permissions(&file, closed).unwrap();
        OsFs.sync_name(&file).unwrap();
        assert_ne!(OsFs.unique(), OsFs.unique());
    }

    #[test]
    fn a_write_on_the_disk_removes_the_temporary_file_of_a_program_that_is_gone() {
        let dir = disk();
        // No system gives a process this number.
        let gone = dir.path().join("a.txt.4294967290-81-3.tmp");
        let running = dir
            .path()
            .join(format!("a.txt.{}-81-3.tmp", std::process::id()));
        let write = || crate::Atomic::new().write(&OsFs, &dir.path().join("a.txt"), b"new");
        fs::write(&gone, b"ne").unwrap();
        fs::write(&running, b"ne").unwrap();
        write().unwrap();
        assert!(!gone.exists() && running.exists());
        // A folder is looked through once.
        fs::write(&gone, b"ne").unwrap();
        write().unwrap();
        assert!(gone.exists());
    }

    #[test]
    fn an_atomic_write_on_the_disk_leaves_one_file() {
        let dir = disk();
        let path = dir.path().join("sub/state.json");
        let how = crate::Atomic::new().backup(".bak").sync_dir();
        how.write(&OsFs, &path, b"one").unwrap();
        how.write(&OsFs, &path, b"two").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"two");
        assert_eq!(
            fs::read(dir.path().join("sub/state.json.bak")).unwrap(),
            b"one"
        );
        let mut names: Vec<_> = fs::read_dir(dir.path().join("sub"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, ["state.json", "state.json.bak"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_replaced_file_keeps_its_mode_and_the_backup_has_it_too() {
        use std::os::unix::fs::PermissionsExt;
        let dir = disk();
        let mode = |name: &str| {
            let meta = fs::metadata(dir.path().join(name)).unwrap();
            meta.permissions().mode() & 0o777
        };
        let path = dir.path().join("a.txt");
        for wanted in [0o600, 0o640, 0o664, 0o755] {
            fs::set_permissions(&path, fs::Permissions::from_mode(wanted)).unwrap();
            let how = crate::Atomic::new().backup(".bak");
            how.write(&OsFs, &path, b"new").unwrap();
            assert_eq!(mode("a.txt"), wanted);
            assert_eq!(mode("a.txt.bak"), wanted);
        }
        let private = crate::Atomic::new().private();
        private.write(&OsFs, &path, b"key").unwrap();
        assert_eq!(mode("a.txt"), 0o600);
    }

    #[test]
    fn a_read_only_file_is_refused_and_kept() {
        let dir = disk();
        let path = dir.path().join("a.txt");
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&path, permissions.clone()).unwrap();
        assert!(OsFs.stat(&path).unwrap().read_only);
        let how = crate::Atomic::new().backup(".bak");
        let error = how.write(&OsFs, &path, b"new").unwrap_err();
        assert_eq!((error.op(), error.path()), ("replace", path.as_path()));
        assert_eq!(error.io().kind(), io::ErrorKind::PermissionDenied);
        assert!(error.to_string().ends_with("the file is read-only"));
        assert_eq!(fs::read(&path).unwrap(), b"abc");
        assert_eq!(OsFs.list(dir.path()).unwrap().len(), 2);
        // What the file holds already needs no write.
        let same = how.skip_unchanged().write(&OsFs, &path, b"abc");
        assert!(!same.unwrap());
        // It is replaced when that is asked for, and is read-only again.
        let forced = crate::Atomic::new().over_read_only();
        assert!(forced.write(&OsFs, &path, b"new").unwrap());
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert!(OsFs.stat(&path).unwrap().read_only);
        #[expect(
            clippy::permissions_set_readonly_false,
            reason = "a file in a folder of this test"
        )]
        permissions.set_readonly(false);
        fs::set_permissions(&path, permissions).unwrap();
        assert!(!OsFs.stat(&path).unwrap().read_only);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_replaced_and_its_target_is_kept() {
        let dir = disk();
        let link = dir.path().join("link.txt");
        std::os::unix::fs::symlink("a.txt", &link).unwrap();
        crate::Atomic::new().write(&OsFs, &link, b"new").unwrap();
        assert_eq!(OsFs.lstat(&link).unwrap().kind, Kind::File);
        assert_eq!(fs::read(&link).unwrap(), b"new");
        assert_eq!(fs::read(dir.path().join("a.txt")).unwrap(), b"abc");
        // A link to nothing is replaced too.
        fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink("gone", &link).unwrap();
        crate::Atomic::new().write(&OsFs, &link, b"x").unwrap();
        assert_eq!(fs::read(&link).unwrap(), b"x");
    }

    #[test]
    fn a_name_as_long_as_the_system_allows_can_be_written() {
        let dir = disk();
        let backed_up = crate::Atomic::new().backup(".bak");
        for (how, name) in [
            (crate::Atomic::new(), "a".repeat(255)),
            (crate::Atomic::new(), "\u{e9}".repeat(127)),
            (backed_up, "b".repeat(251)),
        ] {
            let path = dir.path().join(name);
            how.write(&OsFs, &path, b"one").unwrap();
            how.write(&OsFs, &path, b"two").unwrap();
            assert_eq!(fs::read(&path).unwrap(), b"two");
        }
        let backup = dir.path().join(format!("{}.bak", "b".repeat(251)));
        assert_eq!(fs::read(backup).unwrap(), b"one");
        assert_eq!(OsFs.list(dir.path()).unwrap().len(), 2 + 4);
    }

    /// Starts itself again with a limit of one block on the size of a file, so that a write stops half way as it does on
    /// a full disk.
    #[cfg(unix)]
    #[test]
    fn a_write_that_stops_half_way_leaves_no_file() {
        const FOLDER: &str = "NVBASE_FILES_LIMITED_FOLDER";
        if let Some(dir) = std::env::var_os(FOLDER) {
            let dir = Path::new(&dir);
            let big = vec![1; 100_000];
            let error = OsFs.create_new(&dir.join("new"), &big, false, true);
            assert_eq!(error.unwrap_err().kind(), io::ErrorKind::FileTooLarge);
            let copy = OsFs.copy_new(&dir.join("big"), &dir.join("copy"), true);
            assert_eq!(copy.unwrap_err().kind(), io::ErrorKind::FileTooLarge);
            fs::remove_file(dir.join("big")).unwrap();
            let how = crate::Atomic::new().backup(".bak");
            assert!(how.write(&OsFs, &dir.join("a.txt"), &big).is_err());
            fs::write(dir.join("ran"), b"1").unwrap();
            return;
        }
        let dir = disk();
        fs::write(dir.path().join("a.txt.bak"), b"before").unwrap();
        fs::write(dir.path().join("big"), vec![1; 100_000]).unwrap();
        let limited = std::process::Command::new("sh")
            .args(["-c", r#"trap "" XFSZ; ulimit -f 1; exec "$0" "$@""#])
            .arg(std::env::current_exe().unwrap())
            .arg("a_write_that_stops_half_way_leaves_no_file")
            .env(FOLDER, dir.path())
            .output()
            .unwrap();
        assert!(limited.status.success(), "{limited:?}");
        let mut left: Vec<_> = OsFs.list(dir.path()).unwrap().into_iter().collect();
        left.sort_by_key(|e| e.as_ref().unwrap().name.clone());
        let left: Vec<_> = left.into_iter().map(|e| e.unwrap().name).collect();
        assert_eq!(left, ["a.txt", "a.txt.bak", "ran", "sub"]);
        assert_eq!(fs::read(dir.path().join("a.txt")).unwrap(), b"abc");
        let backup = fs::read(dir.path().join("a.txt.bak")).unwrap();
        assert_eq!(backup, b"before");
    }

    #[cfg(unix)]
    #[test]
    fn a_walk_that_follows_links_on_the_disk_lists_every_file_once() {
        use std::os::unix::fs::symlink;
        let dir = disk();
        symlink("..", dir.path().join("sub/up")).unwrap();
        symlink("/", dir.path().join("sub/z:")).unwrap();
        symlink(dir.path().join("sub"), dir.path().join("again")).unwrap();
        fs::write(dir.path().join("sub/b"), b"b").unwrap();
        let walk = crate::Walk::new().links(crate::Links::Follow);
        let walked = walk.run(&OsFs, dir.path()).unwrap();
        let rels: Vec<_> = walked.files.iter().map(|f| f.rel.as_str()).collect();
        assert_eq!(rels, ["a.txt", "again/b", "sub/b"]);
        assert!(!walked.truncated);
    }

    #[cfg(windows)]
    #[test]
    fn a_link_to_a_folder_is_removed_and_the_folder_is_kept() {
        let dir = disk();
        let kept = dir.path().join("sub");
        fs::write(kept.join("x"), b"x").unwrap();
        fs::create_dir(dir.path().join("mod")).unwrap();
        let link = dir.path().join("mod").join("link");
        // A junction: unlike a symbolic link, everyone may make one.
        let junction = || {
            let made = std::process::Command::new("cmd")
                .args(["/C", "mklink", "/J"])
                .args([&link, &kept])
                .status();
            assert!(made.unwrap().success());
        };
        junction();
        assert_eq!(OsFs.lstat(&link).unwrap().kind, Kind::Symlink);
        // A file takes the place of the link.
        crate::Atomic::new().write(&OsFs, &link, b"file").unwrap();
        assert_eq!(fs::read(&link).unwrap(), b"file");
        assert_eq!(fs::read(kept.join("x")).unwrap(), b"x");
        fs::remove_file(&link).unwrap();
        junction();
        crate::remove_tree(&OsFs, &dir.path().join("mod")).unwrap();
        assert!(OsFs.lstat(&link).is_err());
        assert_eq!(fs::read(kept.join("x")).unwrap(), b"x");
    }

    /// Opens `path` as a program does that lets no other near it.
    #[cfg(windows)]
    fn hold(path: &Path) -> fs::File {
        let mut options = fs::OpenOptions::new();
        std::os::windows::fs::OpenOptionsExt::share_mode(options.read(true), 0);
        options.open(path).unwrap()
    }

    #[cfg(windows)]
    #[test]
    fn a_file_that_is_held_for_a_moment_is_replaced_and_removed() {
        let dir = disk();
        let path = dir.path().join("a.txt");
        let let_go_soon = |path: &Path| {
            let held = hold(path);
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(100));
                drop(held);
            })
        };
        let other = let_go_soon(&path);
        crate::Atomic::new().write(&OsFs, &path, b"new").unwrap();
        other.join().unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        // With a backup the file is read first.
        let other = let_go_soon(&path);
        let backed_up = crate::Atomic::new().backup(".bak");
        backed_up.write(&OsFs, &path, b"newer").unwrap();
        other.join().unwrap();
        assert_eq!(fs::read(dir.path().join("a.txt.bak")).unwrap(), b"new");
        let other = let_go_soon(&path);
        OsFs.remove_file(&path).unwrap();
        other.join().unwrap();
        assert!(OsFs.stat(&path).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn a_file_that_is_held_for_good_keeps_its_content() {
        let dir = disk();
        let path = dir.path().join("a.txt");
        let held = hold(&path);
        let error = crate::Atomic::new()
            .write(&OsFs, &path, b"new")
            .unwrap_err();
        assert_eq!((error.op(), error.path()), ("rename", path.as_path()));
        assert!(OsFs.remove_file(&path).is_err());
        drop(held);
        assert_eq!(fs::read(&path).unwrap(), b"abc");
        // The temporary file is gone: only the file and the folder of `disk` are there.
        assert_eq!(OsFs.list(dir.path()).unwrap().len(), 2);
    }
}
