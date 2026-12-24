// SPDX-License-Identifier: GPL-3.0-only

//! A file system in memory, for the unit tests of every crate that uses [`FileSystem`].
//!
//! Paths are plain keys: `/root/Data/a.esp`. Parent folders are made on the way. A link is a
//! node that holds the path it points to, and is followed the way the disk follows it. Writes
//! land in memory, and any operation can be made to fail on demand.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::system::{DirEntry, FileSystem, Kind, Meta};

const MAX_HOPS: usize = 40;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    File { data: Vec<u8>, mode: u32 },
    Dir,
    Link(PathBuf),
    Other,
}

/// The mode of a file that nobody chose a mode for, and of a private one.
const PLAIN: u32 = 0o644;
const PRIVATE: u32 = 0o600;

/// One of the operations of [`FileSystem`] that changes or reads content, for [`MemFs::fail`] and [`MemFs::log`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Op {
    /// [`FileSystem::read`].
    Read,
    /// [`FileSystem::create_dir_all`].
    CreateDirAll,
    /// [`FileSystem::create_new`].
    CreateNew,
    /// [`FileSystem::copy_permissions`], failing on the file that gets them.
    CopyPermissions,
    /// [`FileSystem::rename`], failing on its destination.
    Rename,
    /// [`FileSystem::remove_file`].
    RemoveFile,
    /// [`FileSystem::remove_dir`].
    RemoveDir,
    /// [`FileSystem::sync_dir`].
    SyncDir,
}

#[derive(Debug, Clone, Default)]
struct State {
    nodes: BTreeMap<PathBuf, Node>,
    log: Vec<(Op, PathBuf)>,
    counter: u64,
}

/// An in-memory file system that can also fail on demand.
#[derive(Debug, Default)]
pub struct MemFs {
    state: Mutex<State>,
    unreadable: BTreeSet<PathBuf>,
    bad_entries: BTreeSet<PathBuf>,
    failing: BTreeSet<(Op, PathBuf)>,
    size: Option<u64>,
}

impl Clone for MemFs {
    fn clone(&self) -> Self {
        Self {
            state: Mutex::new(self.lock().clone()),
            unreadable: self.unreadable.clone(),
            bad_entries: self.bad_entries.clone(),
            failing: self.failing.clone(),
            size: self.size,
        }
    }
}

impl State {
    fn put(&mut self, path: &Path, node: Node) {
        let mut parent = path.parent();
        while let Some(dir) = parent {
            if dir.as_os_str().is_empty() || dir.parent().is_none() {
                break;
            }
            self.nodes.entry(dir.to_path_buf()).or_insert(Node::Dir);
            parent = dir.parent();
        }
        self.nodes.insert(path.to_path_buf(), node);
    }

    /// The path with every link on it replaced by its target; the last part too when `follow_last`.
    fn resolve(&self, path: &Path, follow_last: bool, hops: usize) -> io::Result<PathBuf> {
        if hops > MAX_HOPS {
            return Err(io::Error::other("too many levels of symbolic links"));
        }
        let parts: Vec<Component<'_>> = path.components().collect();
        let mut current = PathBuf::new();
        for (index, part) in parts.iter().enumerate() {
            current.push(part);
            let last = index + 1 == parts.len();
            if let Some(Node::Link(target)) = self.nodes.get(&current)
                && (follow_last || !last)
            {
                let base = current
                    .parent()
                    .map_or_else(PathBuf::new, Path::to_path_buf);
                let joined = if target.is_absolute() {
                    target.clone()
                } else {
                    base.join(target)
                };
                current = self.resolve(&joined, true, hops + 1)?;
            }
        }
        Ok(current)
    }

    fn node(&self, path: &Path, follow_last: bool) -> io::Result<(PathBuf, Node)> {
        let real = self.resolve(path, follow_last, 0)?;
        match self.nodes.get(&real) {
            Some(node) => Ok((real, node.clone())),
            None if real.has_root() && real.parent().is_none() => Ok((real, Node::Dir)),
            None => Err(io::Error::from(io::ErrorKind::NotFound)),
        }
    }
}

impl MemFs {
    /// An empty file system.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn with(self, f: impl FnOnce(&mut State)) -> Self {
        f(&mut self.lock());
        self
    }

    /// Adds a file of `len` zero bytes.
    #[must_use]
    pub fn file(self, path: impl AsRef<Path>, len: u64) -> Self {
        let data = vec![0; usize::try_from(len).unwrap_or(0)];
        self.file_bytes(path, data)
    }

    /// Adds a file holding `bytes`.
    #[must_use]
    pub fn file_bytes(self, path: impl AsRef<Path>, bytes: impl Into<Vec<u8>>) -> Self {
        let node = Node::File {
            data: bytes.into(),
            mode: PLAIN,
        };
        self.with(|s| s.put(path.as_ref(), node))
    }

    /// Gives the file at `path`, which is there already, the permissions `to` as on Unix: `0o600` is private, `0o444`
    /// is read-only.
    #[must_use]
    pub fn mode(self, path: impl AsRef<Path>, to: u32) -> Self {
        self.with(|s| {
            if let Some(Node::File { mode, .. }) = s.nodes.get_mut(path.as_ref()) {
                *mode = to;
            }
        })
    }

    /// Adds an empty folder.
    #[must_use]
    pub fn dir(self, path: impl AsRef<Path>) -> Self {
        self.with(|s| s.put(path.as_ref(), Node::Dir))
    }

    /// Adds a symbolic link at `path` that points to `target` (absolute, or relative to the link's folder).
    #[must_use]
    pub fn link(self, path: impl AsRef<Path>, target: impl Into<PathBuf>) -> Self {
        let target = target.into();
        self.with(|s| s.put(path.as_ref(), Node::Link(target)))
    }

    /// Adds an entry that is neither a file, a folder nor a link (a socket, say).
    #[must_use]
    pub fn other(self, path: impl AsRef<Path>) -> Self {
        self.with(|s| s.put(path.as_ref(), Node::Other))
    }

    /// Makes listing the folder `dir` fail with a permission error.
    #[must_use]
    pub fn unreadable(mut self, dir: impl Into<PathBuf>) -> Self {
        self.unreadable.insert(dir.into());
        self
    }

    /// Makes the entry at `path` show up in its folder's listing as an error, not as an entry.
    #[must_use]
    pub fn bad_entry(mut self, path: impl Into<PathBuf>) -> Self {
        self.bad_entries.insert(path.into());
        self
    }

    /// Makes `op` on `path` fail (a rename fails on its destination).
    #[must_use]
    pub fn fail(mut self, op: Op, path: impl Into<PathBuf>) -> Self {
        self.failing.insert((op, path.into()));
        self
    }

    /// Makes a disk that holds `bytes` bytes of content in all, the files that are there already too. A new file that
    /// does not fit fails with [`io::ErrorKind::StorageFull`] and is not made.
    #[must_use]
    pub fn sized(mut self, bytes: u64) -> Self {
        self.size = Some(bytes);
        self
    }

    /// Every [`Op`] done so far with the path it was done on, in order (a rename is logged by its destination).
    #[must_use]
    pub fn log(&self) -> Vec<(Op, PathBuf)> {
        self.lock().log.clone()
    }

    /// The content of the file at `path`, as it is now; `None` when it is not a file.
    #[must_use]
    pub fn content(&self, path: impl AsRef<Path>) -> Option<Vec<u8>> {
        match self.lock().node(path.as_ref(), true) {
            Ok((_, Node::File { data, .. })) => Some(data),
            _ => None,
        }
    }

    /// The permissions of the file at `path` as on Unix; `None` when it is not a file.
    #[must_use]
    pub fn mode_of(&self, path: impl AsRef<Path>) -> Option<u32> {
        match self.lock().node(path.as_ref(), true) {
            Ok((_, Node::File { mode, .. })) => Some(mode),
            _ => None,
        }
    }

    /// Whether the file at `path` is private (nothing for anyone but its owner).
    #[must_use]
    pub fn is_private(&self, path: impl AsRef<Path>) -> bool {
        self.mode_of(path).is_some_and(|mode| mode & !0o700 == 0)
    }

    /// The paths of every file, link and other entry, sorted.
    #[must_use]
    pub fn paths(&self) -> Vec<PathBuf> {
        self.lock()
            .nodes
            .iter()
            .filter(|(_, node)| **node != Node::Dir)
            .map(|(path, _)| path.clone())
            .collect()
    }

    fn check(&self, op: Op, path: &Path) -> io::Result<()> {
        self.lock().log.push((op, path.to_path_buf()));
        if self.failing.contains(&(op, path.to_path_buf())) {
            return Err(io::Error::other(format!("{op:?} is made to fail")));
        }
        Ok(())
    }
}

fn meta_of(node: &Node) -> Meta {
    let (kind, len) = match node {
        Node::File { data, .. } => (Kind::File, data.len() as u64),
        Node::Dir => (Kind::Dir, 0),
        Node::Link(target) => (Kind::Symlink, target.as_os_str().len() as u64),
        Node::Other => (Kind::Other, 0),
    };
    Meta {
        kind,
        len,
        read_only: matches!(node, Node::File { mode, .. } if mode & 0o222 == 0),
    }
}

impl FileSystem for MemFs {
    fn list(&self, dir: &Path) -> io::Result<Vec<io::Result<DirEntry>>> {
        if self.unreadable.contains(dir) {
            return Err(io::Error::from(io::ErrorKind::PermissionDenied));
        }
        let state = self.lock();
        let (real, node) = state.node(dir, true)?;
        if node != Node::Dir {
            return Err(io::Error::other("not a directory"));
        }
        Ok(state
            .nodes
            .iter()
            .filter(|(path, _)| path.parent() == Some(real.as_path()))
            .filter_map(|(path, node)| {
                let name = path.file_name()?.to_os_string();
                if self.bad_entries.contains(&dir.join(&name)) || self.bad_entries.contains(path) {
                    return Some(Err(io::Error::other("entry cannot be read")));
                }
                let meta = meta_of(node);
                Some(Ok(DirEntry {
                    name,
                    kind: meta.kind,
                    len: meta.len,
                }))
            })
            .collect())
    }

    fn stat(&self, path: &Path) -> io::Result<Meta> {
        self.lock().node(path, true).map(|(_, node)| meta_of(&node))
    }

    fn lstat(&self, path: &Path) -> io::Result<Meta> {
        self.lock()
            .node(path, false)
            .map(|(_, node)| meta_of(&node))
    }

    fn real_path(&self, path: &Path) -> io::Result<PathBuf> {
        self.lock().node(path, true).map(|(real, _)| real)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.check(Op::Read, path)?;
        match self.lock().node(path, true)? {
            (_, Node::File { data, .. }) => Ok(data),
            _ => Err(io::Error::other("not a file")),
        }
    }

    fn create_dir_all(&self, dir: &Path) -> io::Result<()> {
        self.check(Op::CreateDirAll, dir)?;
        let mut state = self.lock();
        match state.nodes.get(dir) {
            Some(Node::Dir) => Ok(()),
            Some(_) => Err(io::Error::other("not a directory")),
            None => {
                state.put(dir, Node::Dir);
                Ok(())
            }
        }
    }

    fn create_new(&self, path: &Path, bytes: &[u8], private: bool, _sync: bool) -> io::Result<()> {
        self.check(Op::CreateNew, path)?;
        let mut state = self.lock();
        if state.nodes.contains_key(path) {
            return Err(io::Error::from(io::ErrorKind::AlreadyExists));
        }
        let parent = path.parent().unwrap_or_else(|| Path::new(""));
        if !parent.as_os_str().is_empty() && state.node(parent, true).is_err() {
            return Err(io::Error::from(io::ErrorKind::NotFound));
        }
        let used: u64 = state.nodes.values().map(|node| meta_of(node).len).sum();
        if self
            .size
            .is_some_and(|size| used + bytes.len() as u64 > size)
        {
            return Err(io::Error::from(io::ErrorKind::StorageFull));
        }
        state.put(
            path,
            Node::File {
                data: bytes.to_vec(),
                mode: if private { PRIVATE } else { PLAIN },
            },
        );
        Ok(())
    }

    fn copy_permissions(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.check(Op::CopyPermissions, to)?;
        let mut state = self.lock();
        let Node::File { mode, .. } = state.node(from, true)?.1 else {
            return Err(io::Error::other("not a file"));
        };
        let real = state.node(to, true)?.0;
        if let Some(Node::File { mode: old, .. }) = state.nodes.get_mut(&real) {
            *old = mode;
        }
        Ok(())
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.check(Op::Rename, to)?;
        let mut state = self.lock();
        let Some(node) = state.nodes.remove(from) else {
            return Err(io::Error::from(io::ErrorKind::NotFound));
        };
        if node == Node::Dir {
            let below: Vec<PathBuf> = state
                .nodes
                .keys()
                .filter(|path| path.starts_with(from))
                .cloned()
                .collect();
            for path in below {
                if let (Some(moved), Ok(rest)) =
                    (state.nodes.remove(&path), path.strip_prefix(from))
                {
                    state.put(&to.join(rest), moved);
                }
            }
        }
        state.put(to, node);
        Ok(())
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        self.check(Op::RemoveDir, path)?;
        let mut state = self.lock();
        match state.nodes.get(path) {
            None => return Err(io::Error::from(io::ErrorKind::NotFound)),
            Some(Node::Dir) => {}
            Some(_) => return Err(io::Error::other("not a directory")),
        }
        if state.nodes.keys().any(|p| p.parent() == Some(path)) {
            return Err(io::Error::other("the folder is not empty"));
        }
        state.nodes.remove(path);
        Ok(())
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        self.check(Op::RemoveFile, path)?;
        match self.lock().nodes.remove(path) {
            Some(_) => Ok(()),
            None => Err(io::Error::from(io::ErrorKind::NotFound)),
        }
    }

    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        self.check(Op::SyncDir, dir)
    }

    fn unique(&self) -> String {
        let mut state = self.lock();
        state.counter += 1;
        format!("{}", state.counter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(fs: &MemFs, dir: &str) -> Vec<String> {
        let mut names: Vec<String> = fs
            .list(Path::new(dir))
            .unwrap()
            .into_iter()
            .map(|e| e.unwrap().name.to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn parents_are_made_on_the_way() {
        let fs = MemFs::new().file("/r/a/b/c.txt", 3);
        assert_eq!(names(&fs, "/r"), ["a"]);
        assert_eq!(names(&fs, "/r/a/b"), ["c.txt"]);
        assert_eq!(fs.stat(Path::new("/r/a")).unwrap().kind, Kind::Dir);
    }

    #[test]
    fn a_disk_of_a_size_is_full_when_it_is_reached() {
        let fs = MemFs::new().file("/d/a", 6).sized(10);
        let write = |name, len| fs.create_new(Path::new(name), &vec![1; len], false, false);
        let full = write("/d/b", 5).unwrap_err();
        assert_eq!(full.kind(), io::ErrorKind::StorageFull);
        assert_eq!(names(&fs, "/d"), ["a"]);
        write("/d/b", 4).unwrap();
        assert!(write("/d/c", 1).is_err());
        write("/d/empty", 0).unwrap();
        // What is removed makes room.
        fs.remove_file(Path::new("/d/a")).unwrap();
        write("/d/c", 6).unwrap();
        assert!(
            fs.clone()
                .create_new(Path::new("/d/e"), b"x", false, false)
                .is_err()
        );
    }

    #[test]
    fn a_listing_reports_kind_and_size() {
        let fs = MemFs::new()
            .file("/r/f", 7)
            .dir("/r/d")
            .link("/r/l", "f")
            .other("/r/o");
        let mut all: Vec<_> = fs
            .list(Path::new("/r"))
            .unwrap()
            .into_iter()
            .map(|e| {
                let e = e.unwrap();
                (e.name.to_string_lossy().into_owned(), e.kind, e.len)
            })
            .collect();
        all.sort();
        assert_eq!(
            all,
            [
                ("d".into(), Kind::Dir, 0),
                ("f".into(), Kind::File, 7),
                ("l".into(), Kind::Symlink, 1),
                ("o".into(), Kind::Other, 0),
            ]
        );
    }

    #[test]
    fn stat_follows_a_link_and_lstat_does_not() {
        let fs = MemFs::new().file("/r/f", 7).link("/r/l", "f");
        assert_eq!(fs.stat(Path::new("/r/l")).unwrap().kind, Kind::File);
        assert_eq!(fs.lstat(Path::new("/r/l")).unwrap().kind, Kind::Symlink);
        assert_eq!(fs.stat(Path::new("/r/l")).unwrap().len, 7);
    }

    #[test]
    fn an_absolute_link_and_a_link_to_a_folder_are_followed() {
        let fs = MemFs::new()
            .file("/r/real/x", 1)
            .link("/r/dirlink", "/r/real");
        assert_eq!(fs.stat(Path::new("/r/dirlink")).unwrap().kind, Kind::Dir);
        assert_eq!(names(&fs, "/r/dirlink"), ["x"]);
        assert_eq!(fs.stat(Path::new("/r/dirlink/x")).unwrap().len, 1);
    }

    #[test]
    fn a_dangling_link_does_not_resolve_but_can_be_looked_at() {
        let fs = MemFs::new().link("/r/l", "gone");
        assert_eq!(
            fs.stat(Path::new("/r/l")).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert_eq!(fs.lstat(Path::new("/r/l")).unwrap().kind, Kind::Symlink);
    }

    #[test]
    fn a_link_loop_is_an_error_not_a_hang() {
        let fs = MemFs::new().link("/r/a", "b").link("/r/b", "a");
        assert!(fs.stat(Path::new("/r/a")).is_err());
    }

    #[test]
    fn a_missing_path_is_not_found_and_a_file_is_not_a_folder() {
        let fs = MemFs::new().file("/r/f", 1);
        assert_eq!(
            fs.stat(Path::new("/r/none")).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert!(fs.list(Path::new("/r/f")).is_err());
        assert!(fs.list(Path::new("/r/none")).is_err());
    }

    #[test]
    fn the_root_exists_even_when_empty() {
        let fs = MemFs::new();
        assert_eq!(fs.stat(Path::new("/")).unwrap().kind, Kind::Dir);
        assert!(fs.list(Path::new("/")).unwrap().is_empty());
    }

    #[test]
    fn an_unreadable_folder_fails_to_list_and_a_bad_entry_shows_as_an_error() {
        let fs = MemFs::new()
            .file("/r/ok", 1)
            .file("/r/bad", 1)
            .file("/p/x", 1)
            .unreadable("/p")
            .bad_entry("/r/bad");
        assert_eq!(
            fs.list(Path::new("/p")).unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
        let listed = fs.list(Path::new("/r")).unwrap();
        assert_eq!(listed.iter().filter(|e| e.is_err()).count(), 1);
        assert_eq!(listed.iter().filter(|e| e.is_ok()).count(), 1);
    }

    #[test]
    fn content_can_be_read_and_replaced_through_the_trait() {
        let fs = MemFs::new().file_bytes("/r/a", "abc");
        assert_eq!(fs.read(Path::new("/r/a")).unwrap(), b"abc");
        assert_eq!(fs.content("/r/a").unwrap(), b"abc");
        assert_eq!(fs.content("/r/none"), None);
        assert!(fs.read(Path::new("/r")).is_err());
        assert!(fs.read(Path::new("/r/none")).is_err());
    }

    #[test]
    fn a_new_file_refuses_a_taken_name_and_a_missing_folder() {
        let fs = MemFs::new().file("/r/a", 1);
        let taken = fs
            .create_new(Path::new("/r/a"), b"x", false, true)
            .unwrap_err();
        assert_eq!(taken.kind(), io::ErrorKind::AlreadyExists);
        let missing = fs
            .create_new(Path::new("/q/a"), b"x", false, true)
            .unwrap_err();
        assert_eq!(missing.kind(), io::ErrorKind::NotFound);
        fs.create_new(Path::new("/r/b"), b"x", true, false).unwrap();
        assert!(fs.is_private("/r/b"));
        assert!(!fs.is_private("/r/a"));
        fs.create_new(Path::new("rel"), b"x", false, true).unwrap();
    }

    #[test]
    fn folders_are_made_once_and_not_over_a_file() {
        let fs = MemFs::new().file("/r/a", 1);
        fs.create_dir_all(Path::new("/r/new/deep")).unwrap();
        fs.create_dir_all(Path::new("/r/new/deep")).unwrap();
        assert_eq!(fs.stat(Path::new("/r/new/deep")).unwrap().kind, Kind::Dir);
        assert!(fs.create_dir_all(Path::new("/r/a")).is_err());
    }

    #[test]
    fn rename_moves_and_replaces_and_remove_removes() {
        let fs = MemFs::new().file_bytes("/r/a", "a").file_bytes("/r/b", "b");
        fs.rename(Path::new("/r/a"), Path::new("/r/b")).unwrap();
        assert_eq!(fs.content("/r/b").unwrap(), b"a");
        assert!(fs.rename(Path::new("/r/a"), Path::new("/r/c")).is_err());
        fs.remove_file(Path::new("/r/b")).unwrap();
        assert!(fs.remove_file(Path::new("/r/b")).is_err());
    }

    #[test]
    fn a_folder_moves_with_everything_below_it() {
        let fs = MemFs::new()
            .file_bytes("/r/p/f/a", "a")
            .file_bytes("/r/p/b", "b")
            .file_bytes("/r/pp/keep", "k");
        fs.rename(Path::new("/r/p"), Path::new("/r/q")).unwrap();
        assert_eq!(fs.content("/r/q/f/a").unwrap(), b"a");
        assert_eq!(fs.content("/r/q/b").unwrap(), b"b");
        assert!(fs.stat(Path::new("/r/p")).is_err());
        assert!(fs.stat(Path::new("/r/p/b")).is_err());
        assert_eq!(fs.content("/r/pp/keep").unwrap(), b"k");
        assert_eq!(fs.stat(Path::new("/r/q/f")).unwrap().kind, Kind::Dir);
    }

    #[test]
    fn only_an_empty_folder_is_removed() {
        let fs = MemFs::new().file("/r/d/a", 1).dir("/r/e").file("/r/f", 1);
        assert!(fs.remove_dir(Path::new("/r/d")).is_err());
        assert!(fs.stat(Path::new("/r/d/a")).is_ok());
        fs.remove_dir(Path::new("/r/e")).unwrap();
        assert!(fs.stat(Path::new("/r/e")).is_err());
        assert_eq!(
            fs.remove_dir(Path::new("/r/e")).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert!(fs.remove_dir(Path::new("/r/f")).is_err());
    }

    #[test]
    fn a_folder_removal_made_to_fail_fails_and_is_logged() {
        let fs = MemFs::new().dir("/r/e").fail(Op::RemoveDir, "/r/e");
        assert!(fs.remove_dir(Path::new("/r/e")).is_err());
        assert!(fs.stat(Path::new("/r/e")).is_ok());
        assert_eq!(fs.log(), [(Op::RemoveDir, PathBuf::from("/r/e"))]);
    }

    #[test]
    fn a_prefix_is_the_start_of_the_file_and_never_more_than_the_file() {
        let fs = MemFs::new().file_bytes("/r/a", "abcdef");
        assert_eq!(fs.read_prefix(Path::new("/r/a"), 3).unwrap(), b"abc");
        assert_eq!(fs.read_prefix(Path::new("/r/a"), 99).unwrap(), b"abcdef");
        assert_eq!(fs.read_prefix(Path::new("/r/a"), 0).unwrap(), b"");
        assert!(fs.read_prefix(Path::new("/r/none"), 3).is_err());
    }

    #[test]
    fn unique_names_differ_and_a_clone_keeps_its_own_state() {
        let fs = MemFs::new().file("/r/a", 1).fail(Op::Read, "/r/a");
        assert_ne!(fs.unique(), fs.unique());
        let copy = fs.clone();
        fs.remove_file(Path::new("/r/a")).unwrap();
        assert!(copy.stat(Path::new("/r/a")).is_ok());
        assert!(copy.read(Path::new("/r/a")).is_err());
        copy.sync_dir(Path::new("/r")).unwrap();
        assert_eq!(copy.log().len(), 2);
        assert_eq!(copy.paths(), [PathBuf::from("/r/a")]);
    }

    #[test]
    fn an_operation_made_to_fail_fails_and_is_logged() {
        let fs = MemFs::new().fail(Op::RemoveFile, "/r/a").file("/r/a", 1);
        assert!(fs.remove_file(Path::new("/r/a")).is_err());
        assert_eq!(fs.log(), [(Op::RemoveFile, PathBuf::from("/r/a"))]);
    }
}
