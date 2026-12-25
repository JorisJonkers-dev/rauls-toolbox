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

use crate::leftover;
use crate::system::{DirEntry, FileSystem, Kind, Meta, not_a_file};

const MAX_HOPS: usize = 40;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Node {
    File {
        data: Vec<u8>,
        mode: u32,
        /// Whether the content is on the disk, and not only in what the system still has to write.
        flushed: bool,
    },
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
    /// [`FileSystem::copy_new`], failing on the new file.
    CopyNew,
    /// [`FileSystem::copy_permissions`], failing on the file that gets them.
    CopyPermissions,
    /// [`FileSystem::rename`], failing on its destination.
    Rename,
    /// [`FileSystem::remove_file`].
    RemoveFile,
    /// [`FileSystem::remove_dir`].
    RemoveDir,
    /// [`FileSystem::sync_files`], once for every file.
    SyncFile,
    /// [`FileSystem::sync_dir`].
    SyncDir,
}

#[derive(Debug, Clone, Default)]
struct State {
    nodes: BTreeMap<PathBuf, Node>,
    log: Vec<(Op, PathBuf)>,
    counter: u64,
}

/// An in-memory file system that can also fail on demand. It answers as a disk does on Linux; a test does the same
/// calls on both and compares. It keeps no permissions of a folder.
#[derive(Debug, Default)]
pub struct MemFs {
    state: Mutex<State>,
    unreadable: BTreeSet<PathBuf>,
    bad_entries: BTreeSet<PathBuf>,
    failing: BTreeSet<(Op, PathBuf)>,
    drives: BTreeSet<PathBuf>,
    programs: BTreeSet<u32>,
    size: Option<u64>,
}

impl Clone for MemFs {
    fn clone(&self) -> Self {
        Self {
            state: Mutex::new(self.lock().clone()),
            unreadable: self.unreadable.clone(),
            bad_entries: self.bad_entries.clone(),
            failing: self.failing.clone(),
            drives: self.drives.clone(),
            programs: self.programs.clone(),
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

    /// The path with every link on it replaced by its target; the last part too when `follow_last`. The last part need not
    /// be there; every part before it must be a folder.
    fn resolve(&self, path: &Path, follow_last: bool, hops: usize) -> io::Result<PathBuf> {
        if hops > MAX_HOPS {
            return Err(io::Error::other("too many levels of symbolic links"));
        }
        if path.as_os_str().is_empty() {
            return Err(io::Error::from(io::ErrorKind::NotFound));
        }
        let mut current = PathBuf::new();
        let mut parts = path.components().peekable();
        while let Some(part) = parts.next() {
            match part {
                Component::Prefix(_) | Component::RootDir => current.push(part),
                Component::CurDir => {}
                // The folder above the root is the root. Above the start of a relative path there is nothing here.
                Component::ParentDir => {
                    if !current.pop() && !current.has_root() {
                        return Err(io::Error::from(io::ErrorKind::NotFound));
                    }
                }
                Component::Normal(name) => {
                    let last = parts.peek().is_none();
                    let link = current.join(name);
                    current = match self.nodes.get(&link) {
                        Some(Node::Link(target)) if follow_last || !last => {
                            self.resolve(&current.join(target), true, hops + 1)?
                        }
                        _ => link,
                    };
                    if !last && self.at(&current)? != &Node::Dir {
                        return Err(io::Error::from(io::ErrorKind::NotADirectory));
                    }
                }
            }
        }
        // The same path keeps the separators it was written with, so that a test reads its own names on Windows.
        Ok(if current == path {
            path.to_path_buf()
        } else {
            current
        })
    }

    /// What is at `real`, a path without links. The root is always there, and so is the folder that relative paths
    /// start in.
    fn at(&self, real: &Path) -> io::Result<&Node> {
        match self.nodes.get(real) {
            Some(node) => Ok(node),
            None if real.parent().is_none() => Ok(&Node::Dir),
            None => Err(io::Error::from(io::ErrorKind::NotFound)),
        }
    }

    /// The place for a new entry at `path`: its folder is there, and nothing is at the path itself.
    fn free(&self, path: &Path) -> io::Result<PathBuf> {
        let real = self.resolve(path, false, 0)?;
        match self.at(&real) {
            Ok(_) => Err(io::Error::from(io::ErrorKind::AlreadyExists)),
            Err(_) => Ok(real),
        }
    }

    /// Makes the new file `path`, when a disk of `size` bytes has room for it.
    fn add(&mut self, path: &Path, node: Node, size: Option<u64>) -> io::Result<()> {
        let real = self.free(path)?;
        let used: u64 = self.nodes.values().map(|node| meta_of(node).len).sum();
        if size.is_some_and(|size| used + meta_of(&node).len > size) {
            return Err(io::Error::from(io::ErrorKind::StorageFull));
        }
        self.nodes.insert(real, node);
        Ok(())
    }

    fn has_entries(&self, real: &Path) -> bool {
        self.nodes.keys().any(|path| path.parent() == Some(real))
    }

    fn create_dir_all(&mut self, dir: &Path) -> io::Result<()> {
        let mut free = self.free(dir);
        if let (Err(e), Some(parent)) = (&free, dir.parent())
            && e.kind() == io::ErrorKind::NotFound
        {
            self.create_dir_all(parent)?;
            free = self.free(dir);
        }
        match free {
            Ok(real) => {
                self.nodes.insert(real, Node::Dir);
                Ok(())
            }
            Err(_) if matches!(self.node(dir, true), Ok((_, Node::Dir))) => Ok(()),
            Err(e) => Err(e),
        }
    }

    fn rename(&mut self, from: &Path, to: &Path) -> io::Result<()> {
        let from = self.resolve(from, false, 0)?;
        let to = self.resolve(to, false, 0)?;
        let node = self.at(&from)?.clone();
        if from == to {
            return Ok(());
        }
        let is_dir = node == Node::Dir;
        if is_dir && to.starts_with(&from) {
            return Err(io::Error::from(io::ErrorKind::InvalidInput));
        }
        if from.starts_with(&to) {
            return Err(io::Error::from(io::ErrorKind::DirectoryNotEmpty));
        }
        match self.at(&to) {
            Ok(Node::Dir) if !is_dir => return Err(io::Error::from(io::ErrorKind::IsADirectory)),
            Ok(Node::Dir) if self.has_entries(&to) => {
                return Err(io::Error::from(io::ErrorKind::DirectoryNotEmpty));
            }
            Ok(Node::Dir) | Err(_) => {}
            Ok(_) if is_dir => return Err(io::Error::from(io::ErrorKind::NotADirectory)),
            Ok(_) => {}
        }
        self.nodes.remove(&from);
        let below: Vec<PathBuf> = self
            .nodes
            .keys()
            .filter(|path| path.starts_with(&from))
            .cloned()
            .collect();
        for path in below {
            if let (Some(moved), Ok(rest)) = (self.nodes.remove(&path), path.strip_prefix(&from)) {
                self.nodes.insert(to.join(rest), moved);
            }
        }
        self.nodes.insert(to, node);
        Ok(())
    }

    fn node(&self, path: &Path, follow_last: bool) -> io::Result<(PathBuf, Node)> {
        let real = self.resolve(path, follow_last, 0)?;
        let node = self.at(&real)?.clone();
        Ok((real, node))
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
            flushed: true,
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

    /// Says that the process `pid` runs, so that its temporary files are no leftovers. No other process does.
    #[must_use]
    pub fn program(mut self, pid: u32) -> Self {
        self.programs.insert(pid);
        self
    }

    /// Makes the folder `dir` another drive: nothing is renamed between it and the rest.
    #[must_use]
    pub fn drive(mut self, dir: impl AsRef<Path>) -> Self {
        self.drives.insert(dir.as_ref().to_path_buf());
        self.dir(dir)
    }

    /// The drive that `path` is on.
    fn drive_of(&self, path: &Path) -> Option<&PathBuf> {
        let on = |drive: &&PathBuf| path.starts_with(drive);
        self.drives
            .iter()
            .filter(on)
            .max_by_key(|d| d.as_os_str().len())
    }

    /// Makes a disk that holds `bytes` bytes of content in all, the files that are there already too. A new file that
    /// does not fit fails with [`io::ErrorKind::StorageFull`] and is not made.
    #[must_use]
    pub fn sized(mut self, bytes: u64) -> Self {
        self.size = Some(bytes);
        self
    }

    /// What a power cut now can leave: every name as it is, and nothing in a file that was not flushed. A rename that
    /// was not flushed may be lost too; whether its folder was flushed is in the [`MemFs::log`].
    #[must_use]
    pub fn power_cut(&self) -> Self {
        self.clone().with(|s| {
            for node in s.nodes.values_mut() {
                if let Node::File { data, flushed, .. } = node
                    && !*flushed
                {
                    data.clear();
                }
            }
        })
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
            return Err(io::Error::from(io::ErrorKind::NotADirectory));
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
            (_, node) => Err(not_a_file(meta_of(&node).kind)),
        }
    }

    fn create_dir_all(&self, dir: &Path) -> io::Result<()> {
        self.check(Op::CreateDirAll, dir)?;
        self.lock().create_dir_all(dir)
    }

    fn create_new(&self, path: &Path, bytes: &[u8], private: bool, sync: bool) -> io::Result<()> {
        self.check(Op::CreateNew, path)?;
        let node = Node::File {
            data: bytes.to_vec(),
            mode: if private { PRIVATE } else { PLAIN },
            flushed: sync,
        };
        self.lock().add(path, node, self.size)
    }

    fn copy_new(&self, from: &Path, to: &Path, sync: bool) -> io::Result<()> {
        self.check(Op::CopyNew, to)?;
        let mut state = self.lock();
        let mut node = state.node(from, true)?.1;
        let Node::File { flushed, .. } = &mut node else {
            return Err(not_a_file(meta_of(&node).kind));
        };
        *flushed = sync;
        state.add(to, node, self.size)
    }

    fn copy_permissions(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.check(Op::CopyPermissions, to)?;
        let mut state = self.lock();
        let like = state.node(from, true)?.1;
        let real = state.node(to, true)?.0;
        if let (Node::File { mode, .. }, Some(Node::File { mode: old, .. })) =
            (like, state.nodes.get_mut(&real))
        {
            *old = mode;
        }
        Ok(())
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.check(Op::Rename, to)?;
        let mut state = self.lock();
        let places = (state.resolve(from, false, 0)?, state.resolve(to, false, 0)?);
        if self.drive_of(&places.0) != self.drive_of(&places.1) {
            return Err(io::Error::from(io::ErrorKind::CrossesDevices));
        }
        state.rename(from, to)
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        self.check(Op::RemoveDir, path)?;
        let mut state = self.lock();
        let (real, node) = state.node(path, false)?;
        if node != Node::Dir {
            return Err(io::Error::from(io::ErrorKind::NotADirectory));
        }
        if state.has_entries(&real) {
            return Err(io::Error::from(io::ErrorKind::DirectoryNotEmpty));
        }
        state.nodes.remove(&real);
        Ok(())
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        self.check(Op::RemoveFile, path)?;
        let mut state = self.lock();
        let (real, node) = state.node(path, false)?;
        if node == Node::Dir {
            return Err(io::Error::from(io::ErrorKind::IsADirectory));
        }
        state.nodes.remove(&real);
        Ok(())
    }

    fn sync_files(&self, paths: &[PathBuf]) -> io::Result<()> {
        for path in paths {
            self.check(Op::SyncFile, path)?;
            let mut state = self.lock();
            let real = state.node(path, true)?.0;
            if let Some(Node::File { flushed, .. }) = state.nodes.get_mut(&real) {
                *flushed = true;
            }
        }
        Ok(())
    }

    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        self.check(Op::SyncDir, dir)
    }

    fn clear_leftovers(&self, dir: &Path) {
        let entries = self.list(dir).unwrap_or_default().into_iter().flatten();
        let runs = |pid| self.programs.contains(&pid);
        leftover::clear(self, dir, entries.map(|entry| entry.name), runs);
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

    /// One call on a file system, with paths below the root of the test.
    #[cfg(target_os = "linux")]
    #[derive(Debug, Clone)]
    enum Call {
        CreateDirAll(String),
        CreateNew(String),
        CopyNew(String, String),
        Rename(String, String),
        RemoveFile(String),
        RemoveDir(String),
        Read(String),
        List(String),
        Stat(String),
        Lstat(String),
        RealPath(String),
        CopyPermissions(String, String),
    }

    #[cfg(target_os = "linux")]
    impl Call {
        /// Does the call below `root`. The answer is text without the root: what was found, or the kind of the error
        /// where a caller may act on it.
        fn on(&self, fs: &dyn FileSystem, root: &Path) -> Result<String, String> {
            let at = |path: &str| root.join(path);
            let meta = |m: Meta| format!("{:?} {} {}", m.kind, m.len, m.read_only);
            let done = match self {
                Self::CreateDirAll(p) => fs.create_dir_all(&at(p)).map(|()| String::new()),
                Self::CreateNew(p) => fs
                    .create_new(&at(p), p.as_bytes(), false, false)
                    .map(|()| String::new()),
                Self::CopyNew(from, to) => fs
                    .copy_new(&at(from), &at(to), false)
                    .map(|()| String::new()),
                Self::Rename(from, to) => fs.rename(&at(from), &at(to)).map(|()| String::new()),
                Self::RemoveFile(p) => fs.remove_file(&at(p)).map(|()| String::new()),
                Self::RemoveDir(p) => fs.remove_dir(&at(p)).map(|()| String::new()),
                Self::Read(p) => fs.read(&at(p)).map(|bytes| format!("{bytes:?}")),
                Self::List(p) => fs.list(&at(p)).map(|entries| {
                    let mut names: Vec<_> = entries
                        .into_iter()
                        .map(|e| e.map(|e| (e.name, e.kind)).unwrap())
                        .collect();
                    names.sort();
                    format!("{names:?}")
                }),
                // The size of a folder and of a link is the system's own affair.
                Self::Stat(p) | Self::Lstat(p) => {
                    let found = if matches!(self, Self::Stat(_)) {
                        fs.stat(&at(p))
                    } else {
                        fs.lstat(&at(p))
                    };
                    found.map(|m| match m.kind {
                        Kind::File => meta(m),
                        kind => format!("{kind:?}"),
                    })
                }
                Self::RealPath(p) => fs
                    .real_path(&at(p))
                    .map(|real| format!("{:?}", real.strip_prefix(root))),
                // The call is for files: a folder with the permissions of a file cannot be entered.
                Self::CopyPermissions(_, to)
                    if fs.stat(&at(to)).is_ok_and(|m| m.kind == Kind::Dir) =>
                {
                    Ok(String::new())
                }
                Self::CopyPermissions(from, to) => fs
                    .copy_permissions(&at(from), &at(to))
                    .map(|()| String::new()),
            };
            // `ErrorKind` has no stable name for a loop of links, so the memory says `Other`.
            done.map_err(|e| format!("{:?}", e.kind()).replace("FilesystemLoop", "Other"))
        }
    }

    /// Every entry below `dir` with its kind and, for a file, its content.
    #[cfg(target_os = "linux")]
    fn tree(fs: &dyn FileSystem, dir: &Path, prefix: &str, out: &mut Vec<String>) {
        for entry in fs.list(dir).unwrap() {
            let entry = entry.unwrap();
            let name = format!("{prefix}{}", entry.name.to_string_lossy());
            let path = dir.join(&entry.name);
            match entry.kind {
                Kind::File => out.push(format!("{name} = {:?}", fs.read(&path).unwrap())),
                Kind::Dir => tree(fs, &path, &format!("{name}/"), out),
                _ => {}
            }
            out.push(format!("{name}: {:?}", entry.kind));
        }
        out.sort();
    }

    #[cfg(target_os = "linux")]
    fn calls() -> impl proptest::strategy::Strategy<Value = Vec<Call>> {
        use proptest::prelude::*;
        // Few names, so that the calls meet: `l` and `m` are links, `f` is a file and `d` a folder at the start.
        // A `..` that would be the last part, or lead above the root of the test, is left out: on the disk that is a real
        // folder.
        let below = |parts: Vec<&'static str>, last: &str| {
            let mut depth = 0;
            let mut path = String::new();
            for part in parts {
                depth += if part == ".." { -1 } else { 1 };
                if depth < 0 {
                    depth = 0;
                } else {
                    path = path + part + "/";
                }
            }
            path + last
        };
        let names = prop::sample::select(&["d", "e", "f", "l", "m"][..]);
        let before = prop::sample::select(&["d", "e", "f", "l", "m", ".."][..]);
        let path = (proptest::collection::vec(before, 0..4), names)
            .prop_map(move |(parts, last)| below(parts, last))
            .boxed();
        let two = (path.clone(), path.clone()).boxed();
        let one = prop_oneof![
            path.clone().prop_map(Call::CreateDirAll),
            path.clone().prop_map(Call::CreateNew),
            two.clone().prop_map(|(a, b)| Call::CopyNew(a, b)),
            two.clone().prop_map(|(a, b)| Call::Rename(a, b)),
            path.clone().prop_map(Call::RemoveFile),
            path.clone().prop_map(Call::RemoveDir),
            path.clone().prop_map(Call::Read),
            path.clone().prop_map(Call::List),
            path.clone().prop_map(Call::Stat),
            path.clone().prop_map(Call::Lstat),
            path.prop_map(Call::RealPath),
            two.prop_map(|(a, b)| Call::CopyPermissions(a, b)),
        ];
        proptest::collection::vec(one, 1..12)
    }

    #[cfg(target_os = "linux")]
    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(512))]
        #[test]
        fn the_memory_answers_as_the_disk_does(calls in calls()) {
            use crate::OsFs;
            let dir = tempfile::tempdir().unwrap();
            let root = std::fs::canonicalize(dir.path()).unwrap();
            std::fs::create_dir(root.join("d")).unwrap();
            std::fs::write(root.join("f"), b"f").unwrap();
            std::os::unix::fs::symlink("d", root.join("l")).unwrap();
            std::os::unix::fs::symlink("f", root.join("d/m")).unwrap();
            let memory = MemFs::new()
                .dir(root.join("d"))
                .file_bytes(root.join("f"), "f")
                .link(root.join("l"), "d")
                .link(root.join("d/m"), "f");
            for call in &calls {
                let (disk, fake) = (call.on(&OsFs, &root), call.on(&memory, &root));
                proptest::prop_assert_eq!(disk, fake, "{:?} of {:?}", call, &calls);
            }
            let (mut disk, mut fake) = (Vec::new(), Vec::new());
            tree(&OsFs, &root, "", &mut disk);
            tree(&memory, &root, "", &mut fake);
            proptest::prop_assert_eq!(disk, fake, "after {:?}", &calls);
        }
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
    fn a_power_cut_empties_a_file_that_was_not_flushed() {
        let fs = MemFs::new().file_bytes("/d/there", "old");
        let new = |name, sync| {
            fs.create_new(Path::new(name), b"new", false, sync).unwrap();
        };
        new("/d/flushed", true);
        new("/d/not", false);
        let copy = |name, sync| {
            let there = Path::new("/d/there");
            fs.copy_new(there, Path::new(name), sync).unwrap();
        };
        copy("/d/flushed copy", true);
        copy("/d/not copied", false);
        fs.rename(Path::new("/d/not"), Path::new("/d/moved"))
            .unwrap();
        let after = fs.power_cut();
        for (name, content) in [
            ("/d/there", "old"),
            ("/d/flushed", "new"),
            ("/d/moved", ""),
            ("/d/flushed copy", "old"),
            ("/d/not copied", ""),
        ] {
            assert_eq!(after.content(name).unwrap(), content.as_bytes(), "{name}");
        }
        assert_eq!(fs.content("/d/moved").unwrap(), b"new");
    }

    #[test]
    fn a_copy_needs_a_file_a_free_name_and_room() {
        let fs = MemFs::new()
            .file("/d/a", 6)
            .mode("/d/a", 0o600)
            .link("/d/l", "a")
            .sized(13);
        let copy = |from, to| fs.copy_new(Path::new(from), Path::new(to), true);
        copy("/d/l", "/d/b").unwrap();
        assert_eq!(fs.mode_of("/d/b"), Some(0o600));
        assert_eq!(
            copy("/d/a", "/d/b").unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(
            copy("/d/a", "/d/c").unwrap_err().kind(),
            io::ErrorKind::StorageFull
        );
        assert!(copy("/d", "/d/c").is_err() && copy("/d/none", "/d/c").is_err());
        assert_eq!(names(&fs, "/d"), ["a", "b", "l"]);
    }

    #[test]
    fn a_step_up_ends_at_the_root_and_leads_nowhere_from_a_relative_path() {
        let fs = MemFs::new().file("/a", 1).file("x", 1).file("d/y", 1);
        assert!(fs.stat(Path::new("/../a")).is_ok());
        assert!(fs.stat(Path::new("d/../x")).is_ok());
        for path in ["../x", "d/../../x", "/../x"] {
            let error = fs.stat(Path::new(path)).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::NotFound, "{path}");
        }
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
