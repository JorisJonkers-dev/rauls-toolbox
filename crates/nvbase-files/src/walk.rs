// SPDX-License-Identifier: GPL-3.0-only

//! One recursive walk over a folder, with its rules stated as options.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use crate::leftover;
use crate::system::{FileSystem, Kind};

/// How many folders deep a walk goes unless told otherwise.
pub const DEFAULT_MAX_DEPTH: usize = 64;

/// What a walk does with a symbolic link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Links {
    /// Treat the link as what it points to, as `Path::is_dir` does. A link that does not resolve is
    /// listed as a file of size `0`. A link that leads back is passed over: one to a folder that holds
    /// the link itself, or another link that the walk followed to get there. So the walk ends, and lists
    /// no file again by going round.
    Follow,
    /// Pass over the link, as if it were not there. Folders and files that are not links are walked.
    Skip,
    /// Stop with [`WalkError::Refused`] at a link, and at any entry that is not a file or a folder.
    Refuse,
}

/// What a walk does with a folder or an entry it cannot read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnError {
    /// Pass over it and go on.
    Skip,
    /// Stop with [`WalkError::Io`].
    Fail,
}

/// One file a walk found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The path below the walk's root, with `/` between the parts.
    pub rel: String,
    /// The path, the root joined with [`Found::rel`].
    pub path: PathBuf,
    /// The size in bytes.
    pub size: u64,
}

/// What a walk found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Walked {
    /// The files, in order of name within each folder, a folder's files at the folder's place.
    pub files: Vec<Found>,
    /// Whether a cap cut the walk short: the file count, or a folder below the depth cap.
    pub truncated: bool,
}

/// Why a walk stopped.
#[derive(Debug)]
pub enum WalkError {
    /// A folder or an entry could not be read (only with [`OnError::Fail`]).
    Io {
        /// The folder or entry.
        path: PathBuf,
        /// What the system said.
        source: io::Error,
    },
    /// A link, or an entry that is not a file or a folder, was found (only with [`Links::Refuse`]).
    Refused {
        /// Its path below the root, with `/` between the parts.
        rel: String,
    },
}

impl fmt::Display for WalkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
            Self::Refused { rel } => write!(f, "`{rel}` is a link or a special file"),
        }
    }
}

impl std::error::Error for WalkError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Refused { .. } => None,
        }
    }
}

/// The rules of one walk. The temporary files of [`crate::Atomic`] are never found. The default follows no link, skips what it cannot read, goes
/// [`DEFAULT_MAX_DEPTH`] folders deep, caps nothing and takes every file.
#[derive(Debug, Clone)]
pub struct Walk {
    links: Links,
    errors: OnError,
    max_depth: usize,
    max_files: Option<usize>,
    extensions: Vec<String>,
}

impl Default for Walk {
    fn default() -> Self {
        Self::new()
    }
}

impl Walk {
    /// A walk with the default rules.
    #[must_use]
    pub fn new() -> Self {
        Self {
            links: Links::Skip,
            errors: OnError::Skip,
            max_depth: DEFAULT_MAX_DEPTH,
            max_files: None,
            extensions: Vec::new(),
        }
    }

    /// What to do with a link.
    #[must_use]
    pub fn links(mut self, links: Links) -> Self {
        self.links = links;
        self
    }

    /// What to do with what cannot be read.
    #[must_use]
    pub fn on_error(mut self, errors: OnError) -> Self {
        self.errors = errors;
        self
    }

    /// How many folders below the root a walk enters: `0` lists the root's own files only.
    #[must_use]
    pub fn max_depth(mut self, depth: usize) -> Self {
        self.max_depth = depth;
        self
    }

    /// Stops after `count` files and marks the result truncated.
    #[must_use]
    pub fn max_files(mut self, count: usize) -> Self {
        self.max_files = Some(count);
        self
    }

    /// Takes only files with one of these extensions (without the dot), compared without regard to case.
    /// A file with no extension is not taken.
    #[must_use]
    pub fn extensions(mut self, extensions: &[&str]) -> Self {
        self.extensions = extensions.iter().map(|e| e.to_ascii_lowercase()).collect();
        self
    }

    /// Walks `root` on `fs`.
    ///
    /// # Errors
    /// [`WalkError::Io`] with [`OnError::Fail`], [`WalkError::Refused`] with [`Links::Refuse`].
    pub fn run(&self, fs: &dyn FileSystem, root: &Path) -> Result<Walked, WalkError> {
        let mut walked = Walked::default();
        self.visit(fs, root, "", &mut Vec::new(), 0, &mut walked)?;
        Ok(walked)
    }

    fn fail(&self, path: &Path, source: io::Error) -> Result<(), WalkError> {
        match self.errors {
            OnError::Skip => Ok(()),
            OnError::Fail => Err(WalkError::Io {
                path: path.to_path_buf(),
                source,
            }),
        }
    }

    fn wants(&self, name: &str) -> bool {
        if self.extensions.is_empty() {
            return true;
        }
        Path::new(name)
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| self.extensions.contains(&e.to_ascii_lowercase()))
    }

    /// The place of the folder `dir`, when the link at `path` in it leads to a folder that the walk is not inside of.
    /// `trail` has the places that the walk left through a link.
    fn leaves_to_elsewhere(
        &self,
        fs: &dyn FileSystem,
        dir: &Path,
        path: &Path,
        trail: &[PathBuf],
    ) -> Result<Option<PathBuf>, WalkError> {
        let places = fs
            .real_path(dir)
            .and_then(|here| Ok((here, fs.real_path(path)?)));
        match places {
            Ok((here, to)) => {
                let back =
                    here.starts_with(&to) || trail.iter().any(|place| place.starts_with(&to));
                Ok((!back).then_some(here))
            }
            Err(e) => self.fail(path, e).map(|()| None),
        }
    }

    /// Returns `Ok(true)` while the walk should go on, `Ok(false)` once the file cap ended it.
    fn visit(
        &self,
        fs: &dyn FileSystem,
        dir: &Path,
        prefix: &str,
        trail: &mut Vec<PathBuf>,
        depth: usize,
        out: &mut Walked,
    ) -> Result<bool, WalkError> {
        let listed = match fs.list(dir) {
            Ok(listed) => listed,
            Err(e) => return self.fail(dir, e).map(|()| true),
        };
        let mut entries = Vec::with_capacity(listed.len());
        for entry in listed {
            match entry {
                Ok(entry) => entries.push(entry),
                Err(e) => self.fail(dir, e)?,
            }
        }
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        for entry in entries {
            let rel = format!("{prefix}{}", entry.name.to_string_lossy());
            let path = dir.join(&entry.name);
            let (kind, len) = match entry.kind {
                Kind::Symlink => match self.links {
                    Links::Skip => continue,
                    Links::Refuse => return Err(WalkError::Refused { rel }),
                    Links::Follow => fs
                        .stat(&path)
                        .map_or((Kind::File, 0), |meta| (meta.kind, meta.len)),
                },
                kind => (kind, entry.len),
            };
            match kind {
                Kind::Dir => {
                    let before = trail.len();
                    if entry.kind == Kind::Symlink {
                        match self.leaves_to_elsewhere(fs, dir, &path, trail)? {
                            Some(here) => trail.push(here),
                            None => continue,
                        }
                    }
                    if depth >= self.max_depth {
                        out.truncated = true;
                    } else if !self.visit(fs, &path, &format!("{rel}/"), trail, depth + 1, out)? {
                        return Ok(false);
                    }
                    trail.truncate(before);
                }
                // A file that a program is writing, or was when it was killed, is no file of the folder.
                Kind::File if leftover::maker(&entry.name).is_some() => {}
                Kind::File if self.wants(&rel) => {
                    if self.max_files.is_some_and(|cap| out.files.len() >= cap) {
                        out.truncated = true;
                        return Ok(false);
                    }
                    out.files.push(Found {
                        rel,
                        path,
                        size: len,
                    });
                }
                Kind::File => {}
                Kind::Symlink | Kind::Other => {
                    if self.links == Links::Refuse {
                        return Err(WalkError::Refused { rel });
                    }
                }
            }
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MemFs;
    use std::io::ErrorKind;

    fn rels(walked: &Walked) -> Vec<&str> {
        walked.files.iter().map(|f| f.rel.as_str()).collect()
    }

    fn tree() -> MemFs {
        MemFs::new()
            .file("/r/b.txt", 2)
            .file("/r/a/z.esp", 5)
            .file("/r/a/y.ESM", 6)
            .file("/r/a/deep/x.txt", 1)
            .file("/r/noext", 4)
    }

    #[test]
    fn files_come_in_name_order_with_a_folder_at_its_place() {
        let walked = Walk::new().run(&tree(), Path::new("/r")).unwrap();
        assert_eq!(
            rels(&walked),
            ["a/deep/x.txt", "a/y.ESM", "a/z.esp", "b.txt", "noext"]
        );
        assert!(!walked.truncated);
    }

    #[test]
    fn the_default_walk_is_the_new_walk() {
        let default = Walk::default().run(&tree(), Path::new("/r")).unwrap();
        assert_eq!(default, Walk::new().run(&tree(), Path::new("/r")).unwrap());
    }

    fn follow(fs: &MemFs, root: &str) -> Vec<String> {
        let walk = Walk::new().links(Links::Follow).on_error(OnError::Fail);
        let walked = walk.run(fs, Path::new(root)).unwrap();
        assert!(!walked.truncated);
        walked.files.into_iter().map(|f| f.rel).collect()
    }

    #[test]
    fn a_walk_that_follows_links_passes_over_a_link_to_a_folder_above_it() {
        let fs = MemFs::new()
            .file("/up/r/a/x", 1)
            .file("/up/beside", 1)
            .file("/other/y", 1)
            .link("/up/r/a/back", "/up/r")
            .link("/up/r/a/here", ".")
            .link("/up/r/a/above", "/")
            .link("/up/r/out", "/other");
        assert_eq!(follow(&fs, "/up/r"), ["a/x", "out/y"]);
        // It is the place of the folder that counts, and not the name that the walk came by.
        let fs = fs.link("/by-name", "/up/r");
        assert_eq!(follow(&fs, "/by-name"), ["a/x", "out/y"]);
    }

    #[test]
    fn two_links_that_lead_back_do_not_multiply_the_walk() {
        let fs = MemFs::new()
            .file("/r/x", 1)
            .link("/r/one", ".")
            .link("/r/two", "/r");
        assert_eq!(follow(&fs, "/r"), ["x"]);
    }

    #[test]
    fn links_that_lead_to_each_other_end() {
        let fs = MemFs::new()
            .file("/r/a/x", 1)
            .file("/far/b/y", 1)
            .link("/r/a/to-b", "/far/b")
            .link("/far/b/to-a", "/r/a")
            .link("/far/b/again", "/r/a");
        assert_eq!(follow(&fs, "/r"), ["a/to-b/y", "a/x"]);
    }

    #[test]
    fn a_folder_with_two_links_to_it_is_listed_under_both() {
        let fs = MemFs::new()
            .file("/s/x", 1)
            .link("/r/one", "/s")
            .link("/r/two", "/s");
        assert_eq!(follow(&fs, "/r"), ["one/x", "two/x"]);
    }

    #[test]
    fn a_found_file_has_its_path_and_size() {
        let walked = Walk::new().run(&tree(), Path::new("/r")).unwrap();
        let file = &walked.files[2];
        assert_eq!(file.path, Path::new("/r/a/z.esp"));
        assert_eq!(file.size, 5);
    }

    #[test]
    fn extensions_are_compared_without_case_and_files_without_one_are_left_out() {
        let walked = Walk::new()
            .extensions(&["ESP", "esm"])
            .run(&tree(), Path::new("/r"))
            .unwrap();
        assert_eq!(rels(&walked), ["a/y.ESM", "a/z.esp"]);
    }

    #[test]
    fn the_file_cap_cuts_the_walk_and_says_so() {
        let walked = Walk::new()
            .max_files(2)
            .run(&tree(), Path::new("/r"))
            .unwrap();
        assert_eq!(rels(&walked), ["a/deep/x.txt", "a/y.ESM"]);
        assert!(walked.truncated);
    }

    #[test]
    fn a_cap_that_is_not_exceeded_does_not_mark_the_result() {
        let walked = Walk::new()
            .max_files(5)
            .run(&tree(), Path::new("/r"))
            .unwrap();
        assert_eq!(walked.files.len(), 5);
        assert!(!walked.truncated);
    }

    #[test]
    fn the_cap_counts_only_files_the_filter_takes() {
        let walked = Walk::new()
            .extensions(&["txt"])
            .max_files(2)
            .run(&tree(), Path::new("/r"))
            .unwrap();
        assert_eq!(rels(&walked), ["a/deep/x.txt", "b.txt"]);
        assert!(!walked.truncated);
    }

    #[test]
    fn the_depth_cap_leaves_deeper_folders_out_and_says_so() {
        let walked = Walk::new()
            .max_depth(1)
            .run(&tree(), Path::new("/r"))
            .unwrap();
        assert_eq!(rels(&walked), ["a/y.ESM", "a/z.esp", "b.txt", "noext"]);
        assert!(walked.truncated);
        let flat = Walk::new()
            .max_depth(0)
            .run(&tree(), Path::new("/r"))
            .unwrap();
        assert_eq!(rels(&flat), ["b.txt", "noext"]);
    }

    fn with_links() -> MemFs {
        MemFs::new()
            .file("/r/real/f.txt", 3)
            .file("/r/plain.txt", 1)
            .link("/r/filelink", "plain.txt")
            .link("/r/dirlink", "real")
            .link("/r/dangling", "gone")
            .other("/r/socket")
    }

    #[test]
    fn skip_passes_over_links_and_special_entries() {
        let walked = Walk::new()
            .links(Links::Skip)
            .run(&with_links(), Path::new("/r"))
            .unwrap();
        assert_eq!(rels(&walked), ["plain.txt", "real/f.txt"]);
    }

    #[test]
    fn follow_lists_what_a_link_points_to_and_a_dangling_link_as_an_empty_file() {
        let walked = Walk::new()
            .links(Links::Follow)
            .run(&with_links(), Path::new("/r"))
            .unwrap();
        assert_eq!(
            rels(&walked),
            [
                "dangling",
                "dirlink/f.txt",
                "filelink",
                "plain.txt",
                "real/f.txt"
            ]
        );
        assert_eq!(walked.files[0].size, 0);
        assert_eq!(walked.files[2].size, 1);
    }

    #[test]
    fn a_link_that_is_followed_counts_as_one_folder_deep() {
        let fs = MemFs::new()
            .file("/s/x", 1)
            .file("/s/deep/y", 1)
            .link("/r/loop", "/r")
            .link("/r/out", "/s");
        let to_depth = |depth| {
            let walk = Walk::new().links(Links::Follow).max_depth(depth);
            let walked = walk.run(&fs, Path::new("/r")).unwrap();
            (walked.files.len(), walked.truncated)
        };
        // At depth 0 only `out` is cut off: a link that leads back leaves nothing out.
        assert_eq!(to_depth(0), (0, true));
        assert_eq!(to_depth(1), (1, true));
        assert_eq!(to_depth(2), (2, false));
    }

    #[test]
    fn refuse_stops_at_a_link_and_at_a_special_entry() {
        let err = Walk::new()
            .links(Links::Refuse)
            .run(&with_links(), Path::new("/r"))
            .unwrap_err();
        assert!(
            matches!(err, WalkError::Refused { ref rel } if rel == "dangling"),
            "{err:?}"
        );
        let socket = MemFs::new().file("/r/a", 1).other("/r/s");
        let err = Walk::new()
            .links(Links::Refuse)
            .run(&socket, Path::new("/r"))
            .unwrap_err();
        assert!(
            matches!(err, WalkError::Refused { ref rel } if rel == "s"),
            "{err:?}"
        );
        assert_eq!(err.to_string(), "`s` is a link or a special file");
    }

    #[test]
    fn refuse_lets_plain_files_and_folders_through() {
        let walked = Walk::new()
            .links(Links::Refuse)
            .run(&tree(), Path::new("/r"))
            .unwrap();
        assert_eq!(walked.files.len(), 5);
    }

    #[test]
    fn an_unreadable_folder_is_passed_over_or_stops_the_walk() {
        let fs = MemFs::new()
            .file("/r/ok.txt", 1)
            .file("/r/locked/x.txt", 1)
            .unreadable("/r/locked");
        let walked = Walk::new().run(&fs, Path::new("/r")).unwrap();
        assert_eq!(rels(&walked), ["ok.txt"]);
        let err = Walk::new()
            .on_error(OnError::Fail)
            .run(&fs, Path::new("/r"))
            .unwrap_err();
        assert!(
            matches!(&err, WalkError::Io { path, source }
                if path == Path::new("/r/locked") && source.kind() == ErrorKind::PermissionDenied),
            "{err:?}"
        );
        // The folder is shown as `Path::display` writes it: `\` between parts on Windows.
        let locked = Path::new("/r").join("locked");
        assert!(
            err.to_string()
                .starts_with(&format!("{}: ", locked.display()))
        );
        assert!(std::error::Error::source(&err).is_some());
    }

    #[test]
    fn a_missing_root_is_empty_or_an_error() {
        let fs = MemFs::new();
        let walked = Walk::new().run(&fs, Path::new("/none")).unwrap();
        assert_eq!(walked, Walked::default());
        assert!(
            Walk::new()
                .on_error(OnError::Fail)
                .run(&fs, Path::new("/none"))
                .is_err()
        );
    }

    #[test]
    fn an_entry_that_cannot_be_read_is_passed_over_or_stops_the_walk() {
        let fs = MemFs::new()
            .file("/r/ok", 1)
            .file("/r/bad", 1)
            .bad_entry("/r/bad");
        let walked = Walk::new().run(&fs, Path::new("/r")).unwrap();
        assert_eq!(rels(&walked), ["ok"]);
        let err = Walk::new()
            .on_error(OnError::Fail)
            .run(&fs, Path::new("/r"))
            .unwrap_err();
        assert!(matches!(err, WalkError::Io { .. }));
    }

    #[test]
    fn a_refused_link_has_no_source_error() {
        let err = WalkError::Refused { rel: "x".into() };
        assert!(std::error::Error::source(&err).is_none());
    }

    #[test]
    fn the_file_cap_also_ends_the_walk_inside_a_nested_folder() {
        let fs = MemFs::new()
            .file("/r/a/1", 1)
            .file("/r/a/2", 1)
            .file("/r/b", 1);
        let walked = Walk::new().max_files(1).run(&fs, Path::new("/r")).unwrap();
        assert_eq!(rels(&walked), ["a/1"]);
        assert!(walked.truncated);
    }

    mod properties {
        use super::*;
        use proptest::prelude::*;
        use std::collections::BTreeSet;

        /// Paths of one to three parts: folders `d0..d2`, then a file `f0..f3` with one of two extensions.
        fn paths() -> impl Strategy<Value = Vec<String>> {
            let dir = prop::collection::vec(0_u8..3, 0..3);
            let file = (0_u8..4, prop::bool::ANY);
            prop::collection::vec((dir, file), 0..20).prop_map(|items| {
                items
                    .into_iter()
                    .map(|(dirs, (n, esp))| {
                        let mut path = String::from("/r");
                        for d in dirs {
                            path = format!("{path}/d{d}");
                        }
                        format!("{path}/f{n}.{}", if esp { "esp" } else { "txt" })
                    })
                    .collect()
            })
        }

        fn build(paths: &[String]) -> MemFs {
            paths.iter().fold(MemFs::new(), |fs, p| fs.file(p, 1))
        }

        proptest! {
            #[test]
            fn the_walk_does_not_depend_on_the_order_things_were_added(paths in paths()) {
                let forward = Walk::new().run(&build(&paths), Path::new("/r")).unwrap();
                let mut reversed_paths = paths.clone();
                reversed_paths.reverse();
                let backward = Walk::new().run(&build(&reversed_paths), Path::new("/r")).unwrap();
                prop_assert_eq!(forward, backward);
            }

            #[test]
            fn the_walk_finds_each_file_exactly_once_and_in_order(paths in paths()) {
                let walked = Walk::new().run(&build(&paths), Path::new("/r")).unwrap();
                let expected: BTreeSet<String> =
                    paths.iter().map(|p| p["/r/".len()..].to_owned()).collect();
                let found: Vec<String> = walked.files.iter().map(|f| f.rel.clone()).collect();
                prop_assert_eq!(found.len(), expected.len());
                prop_assert_eq!(found.iter().cloned().collect::<BTreeSet<_>>(), expected);
                // Name order with a folder at its place: comparing part by part, a folder `d0` sorts
                // against a file `f0.txt` by name, and the walk emits d0's files at d0's place.
                let parts = |s: &String| s.split('/').map(str::to_owned).collect::<Vec<_>>();
                let mut sorted = found.clone();
                sorted.sort_by_key(parts);
                prop_assert_eq!(found, sorted);
            }

            #[test]
            fn a_filter_and_a_cap_only_ever_take_a_prefix_of_the_matching_files(
                paths in paths(),
                cap in 0_usize..8,
            ) {
                let fs = build(&paths);
                let all = Walk::new().extensions(&["esp"]).run(&fs, Path::new("/r")).unwrap();
                let capped = Walk::new()
                    .extensions(&["esp"])
                    .max_files(cap)
                    .run(&fs, Path::new("/r"))
                    .unwrap();
                prop_assert!(capped.files.len() <= cap);
                prop_assert!(all.files.iter().all(|f| f.rel.rsplit('.').next() == Some("esp")));
                prop_assert_eq!(&all.files[..capped.files.len()], &capped.files[..]);
                prop_assert_eq!(capped.truncated, all.files.len() > cap);
            }
        }
    }
}
