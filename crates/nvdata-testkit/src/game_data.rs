// SPDX-License-Identifier: GPL-3.0-only
//! The shared start and end of every game-data test (test level T3, `docs/testing.md`, "The game-data lane").
//!
//! A game-data test reads the player's own game files, which never enter the repository. This module holds what
//! every such test needs and nothing about any one format:
//!
//! * the roots: [`ENV_GAME`] (required), [`ENV_FALLOUT3`] and [`ENV_MODS`] (optional), and the skip-or-fail rule
//!   ([`start`]): an ordinary run skips with a message, a run with [`ENV_REQUIRED`] set fails when the required
//!   root is missing;
//! * the walk of a root ([`Roots::found`]), which follows no link, skips folders whose name starts with a dot and
//!   stops at [`MAX_WALK_DEPTH`] and [`MAX_WALK_FILES`];
//! * a bounded parallel map ([`par_map`]);
//! * the collector of failures ([`Findings`]): a file that fails is recorded, not fatal, and the test fails at its
//!   end with the count per error kind ([`Findings::finish`]), after the classes listed in [`EXPECTED`] are taken
//!   out;
//! * what may be printed: counts, verdict classes, error kinds, sizes and times. The name of a file goes nowhere,
//!   not even into the private report, and neither does the text of a panic in a reader, which may quote the file.
//!   Nothing from inside a file is ever passed to this module, and it has no way to print it;
//! * the table of numbers that a player can send ([`Table`]): the words in it are texts of the program by their type;
//! * how far a long test is ([`Progress`]), for whoever waits.
//!
//! The private report goes to the folder [`ENV_REPORT`] names (default: a folder in the system temp directory). It
//! holds a line per failure and per file: the root, the size in bytes, and the offsets or counts of the error.
//! Whoever has the files finds the one that failed by its size.
//! This module is file access and reporting for test binaries; it is not a rule module.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt::{Display, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, Once, PoisonError};
use std::time::Duration;

/// The folder of the game's data files. Required in the game-data lane.
pub const ENV_GAME: &str = "NVENGINE_GAME_DATA";
/// A Fallout 3 data folder, for the Fallout 3 archive and plugin shapes. Optional.
pub const ENV_FALLOUT3: &str = "NVENGINE_GAME_DATA_FO3";
/// The `mods` folder of an Instance of the mod manager: one sub-folder per mod, each searched recursively. Optional.
/// Files directly in it belong to no mod and are not read; unset or without a sub-folder, the mod checks skip.
pub const ENV_MODS: &str = "NVENGINE_GAME_DATA_MODS";
/// Set (to anything but empty) in the game-data lane: a missing required root is a failure.
pub const ENV_REQUIRED: &str = "NVENGINE_GAME_DATA_REQUIRED";
/// The folder of the private report. Default: [`default_report_dir`].
pub const ENV_REPORT: &str = "NVENGINE_GAME_DATA_REPORT";

/// The deepest folder level the walk of a root enters (the root is level 0).
pub const MAX_WALK_DEPTH: usize = 12;
/// The most matching files one walk keeps; more sets [`Found::capped`] and the test fails on it.
pub const MAX_WALK_FILES: usize = 20_000;
/// The most files that [`Roots::parts`] keeps of one folder, for a test that looks at every file.
pub const MAX_WALK_EVERYTHING: usize = 4_000_000;
/// The most threads [`par_map`] uses.
pub const MAX_THREADS: usize = 8;

/// The classes of failure that are expected, one per line: `test`, TAB, `kind`, TAB, `count`, TAB, `reason`.
/// A kind of that test fails the lane only beyond `count`. Classes and counts only, never a file name.
pub const EXPECTED: &str = include_str!("../game-data-expected.tsv");

/// What a test should do with one root, given its variable.
#[derive(Debug, PartialEq, Eq)]
pub enum Plan {
    /// Run on this folder.
    Run(PathBuf),
    /// Do nothing: no folder is configured and none is required.
    Skip,
    /// Fail: a folder is required and none is configured.
    Missing,
}

/// The plan for a root whose variable holds `value`.
#[must_use]
pub fn plan(value: Option<OsString>, required: bool) -> Plan {
    match value.filter(|value| !value.is_empty()) {
        Some(folder) => Plan::Run(PathBuf::from(folder)),
        None if required => Plan::Missing,
        None => Plan::Skip,
    }
}

/// Which root a file came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RootKind {
    /// The game's data folder ([`ENV_GAME`]).
    Game,
    /// The Fallout 3 data folder ([`ENV_FALLOUT3`]).
    Fallout3,
    /// The `mods` folder of an Instance ([`ENV_MODS`]): one sub-folder per mod.
    Mods,
}

impl RootKind {
    /// The short name used in summaries.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Game => "game",
            Self::Fallout3 => "fo3",
            Self::Mods => "mods",
        }
    }
}

/// The roots a run has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Roots {
    /// The game's data folder.
    pub game: PathBuf,
    /// The Fallout 3 data folder, when set.
    pub fallout3: Option<PathBuf>,
    /// The `mods` folder of an Instance, when set and holding at least one mod folder (see [`mod_folders`]).
    pub mods: Option<PathBuf>,
}

/// What [`roots_from`] decides.
#[derive(Debug, PartialEq, Eq)]
pub enum Start {
    /// Run on these roots.
    Run(Roots),
    /// Skip, with this message.
    Skip(String),
    /// Fail, with this message.
    Fail(String),
}

/// Decide from a lookup of variables. `lookup` is `std::env::var_os` in a real run.
#[must_use]
pub fn roots_from(lookup: impl Fn(&str) -> Option<OsString>) -> Start {
    let required = lookup(ENV_REQUIRED).is_some_and(|value| !value.is_empty());
    match plan(lookup(ENV_GAME), required) {
        Plan::Skip => Start::Skip(format!(
            "skipped: {ENV_GAME} is not set, so there are no game files to read"
        )),
        Plan::Missing => Start::Fail(format!(
            "{ENV_REQUIRED} is set, but {ENV_GAME} names no folder"
        )),
        Plan::Run(game) => {
            let optional = |name: &str| match plan(lookup(name), false) {
                Plan::Run(folder) => Some(folder),
                _ => None,
            };
            Start::Run(Roots {
                game,
                fallout3: optional(ENV_FALLOUT3),
                mods: optional(ENV_MODS),
            })
        }
    }
}

/// The roots of this run, or `None` when the test must return at once. In an ordinary run without [`ENV_GAME`] the
/// message says why the test did nothing; with [`ENV_REQUIRED`] set the missing root is a failure (a panic).
///
/// # Panics
/// When [`ENV_REQUIRED`] is set and [`ENV_GAME`] is not, or when the folder of [`ENV_GAME`] is not a folder.
#[must_use]
pub fn start(test: &str) -> Option<Roots> {
    match roots_from(|name| std::env::var_os(name)) {
        Start::Skip(message) => {
            eprintln!("{test}: {message}");
            None
        }
        Start::Fail(message) => panic!("{message}"),
        Start::Run(roots) => {
            assert!(
                roots.game.is_dir(),
                "{ENV_GAME} does not name a folder that can be read"
            );
            let (roots, message) = without_empty_mods(roots);
            if let Some(message) = message {
                eprintln!("{test}: {message}");
            }
            Some(roots)
        }
    }
}

/// The folders of the mods in a `mods` folder: its sub-folders, in name order. Links are not followed and folders whose
/// name starts with a dot (the mod manager's own) are not mods. A file directly in `mods` is no mod.
#[must_use]
pub fn mod_folders(mods: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(mods) else {
        return Vec::new();
    };
    let mut folders: Vec<PathBuf> = entries
        .flatten()
        .filter(|entry| {
            entry.file_type().is_ok_and(|kind| kind.is_dir())
                && !entry.file_name().to_string_lossy().starts_with('.')
        })
        .map(|entry| entry.path())
        .collect();
    folders.sort();
    folders
}

/// `roots` with the mods root dropped when it holds no mod folder, and the message that says so (without a path), so
/// that a set but empty `mods` folder skips the mod checks as an unset variable does.
#[must_use]
pub fn without_empty_mods(mut roots: Roots) -> (Roots, Option<String>) {
    let empty = roots
        .mods
        .as_deref()
        .is_some_and(|mods| mod_folders(mods).is_empty());
    if !empty {
        return (roots, None);
    }
    roots.mods = None;
    let message = format!(
        "mod checks skipped: the folder {ENV_MODS} names holds no mod folder (it is the mods folder of an Instance, with one sub-folder per mod)"
    );
    (roots, Some(message))
}

/// One file found by a walk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    /// The root it was found under.
    pub root: RootKind,
    /// Where it is. Never printed.
    pub path: PathBuf,
}

impl Source {
    /// The base name of the file (lossy), for a check that needs it, such as a load order. Never printed.
    #[must_use]
    pub fn name(&self) -> String {
        self.path
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
    }

    /// The extension in lower case, without the dot (empty when there is none).
    #[must_use]
    pub fn extension(&self) -> String {
        self.path
            .extension()
            .map_or_else(String::new, |ext| ext.to_string_lossy().to_lowercase())
    }

    /// The size of the file in bytes, 0 when it cannot be read.
    #[must_use]
    pub fn len(&self) -> u64 {
        std::fs::metadata(&self.path).map_or(0, |meta| meta.len())
    }

    /// Whether the file is empty or cannot be read.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// The files a walk found, in path order per root.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    /// The matching files.
    pub files: Vec<Source>,
    /// The walk stopped at [`MAX_WALK_FILES`]: there are more files than were kept.
    pub capped: bool,
    /// Folders below [`MAX_WALK_DEPTH`] that were not entered.
    pub too_deep: usize,
    /// Links to a file or a folder, which are not followed.
    pub links: usize,
}

impl Found {
    fn add(&mut self, part: Self) {
        self.files.extend(part.files);
        self.capped |= part.capped;
        self.too_deep += part.too_deep;
        self.links += part.links;
    }

    /// The files of one extension (lower case, no dot).
    pub fn with_extension<'a>(&'a self, extension: &'a str) -> impl Iterator<Item = &'a Source> {
        self.files
            .iter()
            .filter(move |file| file.extension() == extension)
    }

    /// How many files each root holds.
    #[must_use]
    pub fn per_root(&self) -> BTreeMap<RootKind, usize> {
        let mut counts = BTreeMap::new();
        for file in &self.files {
            *counts.entry(file.root).or_insert(0) += 1;
        }
        counts
    }
}

/// Walk `root` for files whose extension (case ignored) is one of `extensions`. Links are not followed and
/// folders whose name starts with a dot are not entered, so a mod manager's own folders and a link back to the
/// game are not counted twice. `skip` is one folder that is not entered either.
#[must_use]
pub fn walk(
    root: &Path,
    kind: RootKind,
    extensions: &[&str],
    skip: Option<&Path>,
    max_depth: usize,
    max_files: usize,
) -> Found {
    let wanted = |path: &Path| {
        path.extension().is_some_and(|ext| {
            extensions
                .iter()
                .any(|wanted| ext.eq_ignore_ascii_case(wanted))
        })
    };
    walk_for(root, kind, wanted, skip, max_depth, max_files)
}

fn walk_for(
    root: &Path,
    kind: RootKind,
    wanted: impl Fn(&Path) -> bool,
    skip: Option<&Path>,
    max_depth: usize,
    max_files: usize,
) -> Found {
    let mut found = Found::default();
    let mut pending = vec![(root.to_path_buf(), 0_usize)];
    while let Some((folder, depth)) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for entry in entries {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if file_type.is_dir() {
                let hidden = entry.file_name().to_string_lossy().starts_with('.');
                if hidden || skip.is_some_and(|skipped| skipped == path) {
                    continue;
                }
                if depth >= max_depth {
                    found.too_deep += 1;
                } else {
                    pending.push((path, depth + 1));
                }
            } else if file_type.is_symlink() {
                found.links += 1;
            } else if file_type.is_file() {
                if !wanted(&path) {
                    continue;
                }
                if found.files.len() >= max_files {
                    found.capped = true;
                    return found;
                }
                found.files.push(Source { root: kind, path });
            }
        }
    }
    found.files.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

impl Roots {
    /// The roots that are set, with their kind, in the order game, Fallout 3, mods.
    #[must_use]
    pub fn all(&self) -> Vec<(RootKind, &Path)> {
        let mut roots = vec![(RootKind::Game, self.game.as_path())];
        if let Some(folder) = &self.fallout3 {
            roots.push((RootKind::Fallout3, folder));
        }
        if let Some(folder) = &self.mods {
            roots.push((RootKind::Mods, folder));
        }
        roots
    }

    /// Which roots this run reads and which it skips, as one line.
    #[must_use]
    pub fn ran(&self) -> String {
        let say = |kind: RootKind, set: bool, variable: &str| {
            if set {
                format!("{} ran", kind.label())
            } else {
                format!(
                    "{} skipped ({variable} not set or without a mod folder)",
                    kind.label()
                )
            }
        };
        [
            say(RootKind::Game, true, ENV_GAME),
            say(RootKind::Fallout3, self.fallout3.is_some(), ENV_FALLOUT3),
            say(RootKind::Mods, self.mods.is_some(), ENV_MODS),
        ]
        .join(", ")
    }

    /// The files of the given extensions under every data root (the whole of each root).
    #[must_use]
    pub fn found(&self, extensions: &[&str]) -> Found {
        let mut all = Found::default();
        for (kind, folder) in self.all() {
            let parts: Vec<PathBuf> = if kind == RootKind::Mods {
                mod_folders(folder)
            } else {
                vec![folder.to_path_buf()]
            };
            for part in parts {
                all.add(walk(
                    &part,
                    kind,
                    extensions,
                    None,
                    MAX_WALK_DEPTH,
                    MAX_WALK_FILES,
                ));
            }
        }
        all
    }

    /// Every file of every root, whatever its extension: one entry for a data folder, and one for each mod folder.
    #[must_use]
    pub fn parts(&self) -> Vec<(RootKind, PathBuf, Found)> {
        let roots = self.all().into_iter();
        let folders = roots.flat_map(|(kind, folder)| match kind {
            RootKind::Mods => mod_folders(folder)
                .into_iter()
                .map(|folder| (kind, folder))
                .collect(),
            _ => vec![(kind, folder.to_path_buf())],
        });
        folders
            .map(|(kind, folder)| {
                let (depth, most) = (MAX_WALK_DEPTH, MAX_WALK_EVERYTHING);
                let found = walk_for(&folder, kind, |_| true, None, depth, most);
                (kind, folder, found)
            })
            .collect()
    }

    /// The files of the given extensions in the folders that hold the programs: the parent of each game data
    /// folder (the data folder itself is not entered), and the whole mods root.
    #[must_use]
    pub fn found_programs(&self, extensions: &[&str]) -> Found {
        let mut all = Found::default();
        for (kind, folder) in self.all() {
            let parts = if kind == RootKind::Mods {
                mod_folders(folder)
                    .iter()
                    .map(|one| walk(one, kind, extensions, None, MAX_WALK_DEPTH, MAX_WALK_FILES))
                    .collect()
            } else {
                let parent = folder.parent().unwrap_or(folder);
                vec![walk(
                    parent,
                    kind,
                    extensions,
                    Some(folder),
                    3,
                    MAX_WALK_FILES,
                )]
            };
            for part in parts {
                all.add(part);
            }
        }
        all
    }
}

/// Run `work` on every item, on at most [`MAX_THREADS`] threads (and not more than the machine has), and return
/// the results in the order of the items.
///
/// # Panics
/// When `work` panics on a thread (the panic is passed on).
pub fn par_map<T, R, F>(items: &[T], work: F) -> Vec<R>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync,
{
    let threads = std::thread::available_parallelism()
        .map_or(1, std::num::NonZero::get)
        .min(MAX_THREADS)
        .min(items.len().max(1));
    let next = AtomicUsize::new(0);
    let mut done: Vec<(usize, R)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let at = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = items.get(at) else { break };
                        mine.push((at, work(item)));
                    }
                    mine
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| {
                worker
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
            .collect()
    });
    done.sort_by_key(|(at, _)| *at);
    done.into_iter().map(|(_, result)| result).collect()
}

/// A failure of one file. It says the size of the file and not its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// The class of error, for example `bsa.directory.corrupt`.
    pub kind: String,
    /// The root of the file.
    pub root: RootKind,
    /// The size of the file in bytes.
    pub bytes: u64,
    /// An offset, a count or a kind, never content and never a name.
    pub detail: String,
}

/// Time, size and memory of the files of one class.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Timing {
    /// Files measured.
    pub files: u64,
    /// Their total time in microseconds.
    pub total_micros: u128,
    /// The slowest file's time in microseconds.
    pub max_micros: u128,
    /// The size in bytes of the largest file.
    pub max_bytes: u64,
    /// The highest resident size of the process in KiB seen after a file (Linux only).
    pub peak_resident_kib: Option<u64>,
}

/// What a test found. A file that fails is recorded here; nothing stops at the first failure.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Findings {
    checked: BTreeMap<RootKind, usize>,
    failures: Vec<Failure>,
    counts: BTreeMap<String, u64>,
    timings: BTreeMap<String, Timing>,
    per_file: Vec<FileTime>,
}

/// The time, size and memory of one file under one class, for the private report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileTime {
    /// The class, for example `directory.lod_reader`.
    pub class: String,
    /// The root of the file.
    pub root: RootKind,
    /// Microseconds.
    pub micros: u128,
    /// The size in bytes.
    pub bytes: u64,
    /// The resident size high-water mark of the process in KiB after the file (Linux only).
    pub peak_resident_kib: Option<u64>,
}

/// The verdict of a test, after the expected classes are taken out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Verdict {
    /// Each kind that failed beyond what is expected, with its count.
    pub failed: BTreeMap<String, usize>,
    /// Kinds that failed but are expected, with their counts.
    pub expected: BTreeMap<String, usize>,
    /// Other problems: a floor not reached, an expected class that is gone.
    pub problems: Vec<String>,
}

impl Verdict {
    /// Whether the test passes.
    #[must_use]
    pub fn passed(&self) -> bool {
        self.failed.is_empty() && self.problems.is_empty()
    }
}

/// The expected classes of one test from a table in the format of [`EXPECTED`], as kind to allowed count.
///
/// # Panics
/// On a line that is not four fields, or whose count is not a number, or whose reason is empty.
#[must_use]
pub fn expected_for(table: &str, test: &str) -> BTreeMap<String, usize> {
    let mut found = BTreeMap::new();
    for line in table.lines() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        assert!(
            fields.len() == 4 && !fields[3].trim().is_empty(),
            "an expected class is `test`, TAB, `kind`, TAB, `count`, TAB, `reason`: {line}"
        );
        if fields[0] == test {
            let count = fields[2]
                .parse()
                .unwrap_or_else(|_| panic!("the count of an expected class is a number: {line}"));
            found.insert(fields[1].to_owned(), count);
        }
    }
    found
}

/// The resident size high-water mark of this process in KiB, where the platform says it in a file (Linux).
#[must_use]
pub fn peak_resident_kib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with("VmHWM:"))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

impl Findings {
    /// An empty collector.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// One file was read, whatever came out.
    pub fn checked(&mut self, root: RootKind) {
        *self.checked.entry(root).or_insert(0) += 1;
    }

    /// One file failed with this kind of error; `detail` is a kind and an offset or count, never content. A detail
    /// that holds the name of the file is left out.
    pub fn fail(&mut self, kind: &str, source: &Source, detail: impl Display) {
        let mut detail = detail.to_string();
        let name = source.name();
        if !name.is_empty() && detail.contains(&name) {
            "left out: it names the file".clone_into(&mut detail);
        }
        self.failures.push(Failure {
            kind: kind.to_owned(),
            root: source.root,
            bytes: source.len(),
            detail,
        });
    }

    /// Add `by` to a named count, for example a disagreement between two readers.
    pub fn count(&mut self, label: &str, by: u64) {
        *self.counts.entry(label.to_owned()).or_insert(0) += by;
    }

    /// Record the time a file of `class` took and its size, with the peak memory where the platform says it.
    pub fn time(&mut self, class: &str, source: &Source, elapsed: Duration, bytes: u64) {
        let timing = self.timings.entry(class.to_owned()).or_default();
        let micros = elapsed.as_micros();
        timing.files += 1;
        timing.total_micros += micros;
        timing.max_bytes = timing.max_bytes.max(bytes);
        timing.max_micros = timing.max_micros.max(micros);
        let peak = peak_resident_kib();
        timing.peak_resident_kib = timing.peak_resident_kib.max(peak);
        self.per_file.push(FileTime {
            class: class.to_owned(),
            root: source.root,
            micros,
            bytes,
            peak_resident_kib: peak,
        });
    }

    /// Fold the findings of another thread into these.
    pub fn merge(&mut self, other: Self) {
        for (root, count) in other.checked {
            *self.checked.entry(root).or_insert(0) += count;
        }
        self.failures.extend(other.failures);
        self.per_file.extend(other.per_file);
        for (label, count) in other.counts {
            *self.counts.entry(label).or_insert(0) += count;
        }
        for (class, theirs) in other.timings {
            let mine = self.timings.entry(class).or_default();
            mine.max_micros = mine.max_micros.max(theirs.max_micros);
            mine.files += theirs.files;
            mine.total_micros += theirs.total_micros;
            mine.max_bytes = mine.max_bytes.max(theirs.max_bytes);
            mine.peak_resident_kib = mine.peak_resident_kib.max(theirs.peak_resident_kib);
        }
    }

    /// How many files of a root were checked.
    #[must_use]
    pub fn checked_in(&self, root: RootKind) -> usize {
        self.checked.get(&root).copied().unwrap_or(0)
    }

    /// The failures, in the order they were recorded.
    #[must_use]
    pub fn failures(&self) -> &[Failure] {
        &self.failures
    }

    /// The value of a named count.
    #[must_use]
    pub fn counted(&self, label: &str) -> u64 {
        self.counts.get(label).copied().unwrap_or(0)
    }

    /// Judge the findings: `floor` is the fewest files of the game root that must have been checked, so that an
    /// empty or wrong folder cannot pass; `expected` maps a kind to the count that is allowed.
    #[must_use]
    pub fn verdict(&self, floor: usize, expected: &BTreeMap<String, usize>) -> Verdict {
        let mut verdict = Verdict::default();
        let mut per_kind: BTreeMap<&str, usize> = BTreeMap::new();
        for failure in &self.failures {
            *per_kind.entry(&failure.kind).or_insert(0) += 1;
        }
        for (kind, count) in per_kind {
            let allowed = expected.get(kind).copied().unwrap_or(0);
            if count > allowed {
                verdict.failed.insert(kind.to_owned(), count);
            }
            if allowed > 0 {
                verdict.expected.insert(kind.to_owned(), count.min(allowed));
            }
        }
        let got = self.checked_in(RootKind::Game);
        if got < floor {
            verdict.problems.push(format!(
                "only {got} files of the game root were checked; the floor is {floor}"
            ));
        }
        verdict
    }

    /// The summary: counts, kinds, sizes and times, and nothing about any one file.
    #[must_use]
    pub fn summary(&self, test: &str, roots: &Roots, verdict: &Verdict) -> String {
        let mut out = format!("game-data lane: {test}\n  roots: {}\n", roots.ran());
        let checked: Vec<String> = self
            .checked
            .iter()
            .map(|(root, count)| format!("{} {count}", root.label()))
            .collect();
        let _ = writeln!(out, "  files checked: {}", checked.join(", "));
        for (kind, count) in &verdict.failed {
            let _ = writeln!(out, "  FAILED {kind}: {count}");
        }
        for (kind, count) in &verdict.expected {
            let _ = writeln!(out, "  expected {kind}: {count}");
        }
        for problem in &verdict.problems {
            let _ = writeln!(out, "  PROBLEM {problem}");
        }
        for (label, count) in &self.counts {
            let _ = writeln!(out, "  count {label}: {count}");
        }
        for (class, timing) in &self.timings {
            let _ = writeln!(
                out,
                "  time {class}: {} files, {} ms total, slowest {} ms, largest {} bytes, peak resident {}",
                timing.files,
                timing.total_micros / 1000,
                timing.max_micros / 1000,
                timing.max_bytes,
                timing
                    .peak_resident_kib
                    .map_or_else(|| "n/a".to_owned(), |kib| format!("{kib} KiB")),
            );
        }
        out
    }

    /// The private report: a line for every failure and for every file that was timed. It names no file.
    #[must_use]
    pub fn private_report(&self, test: &str) -> String {
        let mut out = format!("private report of {test}\n");
        for failure in &self.failures {
            let _ = writeln!(
                out,
                "{}\t{}\t{} bytes\t{}",
                failure.kind,
                failure.root.label(),
                failure.bytes,
                failure.detail
            );
        }
        for file in &self.per_file {
            let _ = writeln!(
                out,
                "time\t{}\t{}\t{} us\t{} bytes\t{}",
                file.class,
                file.root.label(),
                file.micros,
                file.bytes,
                file.peak_resident_kib
                    .map_or_else(|| "n/a".to_owned(), |kib| format!("{kib} KiB")),
            );
        }
        out
    }

    /// The counts the runner adds up, one `key=value` per line, nothing else.
    #[must_use]
    pub fn counts_file(&self, verdict: &Verdict) -> String {
        let mut out = String::new();
        for (root, count) in &self.checked {
            let _ = writeln!(out, "checked.{}={count}", root.label());
        }
        let mut per_kind: BTreeMap<&str, usize> = BTreeMap::new();
        for failure in &self.failures {
            *per_kind.entry(&failure.kind).or_insert(0) += 1;
        }
        for (kind, count) in per_kind {
            let _ = writeln!(out, "failure.{kind}={count}");
        }
        for (kind, count) in &verdict.expected {
            let _ = writeln!(out, "expected.{kind}={count}");
        }
        for (label, count) in &self.counts {
            let _ = writeln!(out, "count.{label}={count}");
        }
        for (class, timing) in &self.timings {
            let _ = writeln!(out, "time.{class}.files={}", timing.files);
            let _ = writeln!(out, "time.{class}.total_ms={}", timing.total_micros / 1000);
            let _ = writeln!(out, "time.{class}.max_ms={}", timing.max_micros / 1000);
            let _ = writeln!(out, "time.{class}.max_bytes={}", timing.max_bytes);
            if let Some(kib) = timing.peak_resident_kib {
                let _ = writeln!(out, "time.{class}.peak_resident_kib={kib}");
            }
        }
        out
    }

    /// End a test: print the summary, write the report files, and fail when the verdict is not a pass.
    ///
    /// # Panics
    /// When any file failed beyond the expected classes, or the floor of checked files was not reached.
    pub fn finish(&self, test: &str, roots: &Roots, floor: usize) {
        let expected = expected_for(EXPECTED, test);
        let verdict = self.verdict(floor, &expected);
        let summary = self.summary(test, roots, &verdict);
        eprint!("{summary}");
        let dir = report_dir();
        if std::fs::create_dir_all(&dir).is_ok() {
            let _ = std::fs::write(dir.join(format!("{test}.txt")), self.private_report(test));
            let _ = std::fs::write(
                dir.join(format!("{test}.counts")),
                self.counts_file(&verdict),
            );
        }
        assert!(
            verdict.passed(),
            "{test} failed: {} kinds of failure beyond the expected classes, {} other problems (see the summary above)",
            verdict.failed.len(),
            verdict.problems.len()
        );
    }
}

/// The words of a row: which section it is in, and three words that name it there. Each is a text of the program, so
/// nothing that was read from a file can be one.
pub type Row = [&'static str; 4];

/// The numbers of a test that a player can send to somebody: rows for each root, each with named numbers.
///
/// `cargo xtask game-data` makes the report from it. A name that comes from a file, such as the extension of a file or
/// the type of a block, has to be looked up in a list of the program first, and what is not there counts as another one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Table {
    rows: BTreeMap<(RootKind, Row), BTreeMap<&'static str, u64>>,
}

impl Table {
    /// Adds to a number of a row.
    pub fn add(&mut self, root: RootKind, row: Row, column: &'static str, by: u64) {
        let numbers = self.rows.entry((root, row)).or_default();
        *numbers.entry(column).or_insert(0) += by;
    }

    /// Adds the numbers of another table to these.
    pub fn merge(&mut self, other: Self) {
        for ((root, row), numbers) in other.rows {
            for (column, by) in numbers {
                self.add(root, row, column, by);
            }
        }
    }

    /// A number of a row, 0 when nobody added anything to it.
    #[must_use]
    pub fn number(&self, root: RootKind, row: Row, column: &str) -> u64 {
        let numbers = self.rows.get(&(root, row));
        numbers
            .and_then(|all| all.get(column))
            .copied()
            .unwrap_or(0)
    }

    /// The rows of a section of a root.
    pub fn rows(&self, root: RootKind, section: &str) -> impl Iterator<Item = Row> {
        let all = self.rows.keys();
        all.filter(move |(of, row)| *of == root && row[0] == section)
            .map(|(_, row)| *row)
    }

    /// One line for each number: the root, the four words, the name of the number and the number, with tabs between.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = String::new();
        for ((root, row), numbers) in &self.rows {
            for (column, number) in numbers {
                let _ = writeln!(
                    out,
                    "{}\t{}\t{column}\t{number}",
                    root.label(),
                    row.join("\t")
                );
            }
        }
        out
    }

    /// Writes the numbers next to the private report, where `cargo xtask game-data` finds them. They take the place of
    /// those that the test wrote before, which are there until the new ones are whole.
    ///
    /// # Panics
    ///
    /// Panics when the folder does not take them, because the report would be sent without them.
    pub fn write(&self, test: &str) {
        let dir = report_dir();
        let new = dir.join(format!("{test}.table.new"));
        let written = std::fs::create_dir_all(&dir)
            .and_then(|()| std::fs::write(&new, self.text()))
            .and_then(|()| std::fs::rename(&new, dir.join(format!("{test}.table"))));
        if let Err(error) = written {
            panic!(
                "the numbers cannot be written to the report folder: {}",
                error.kind()
            );
        }
    }
}

/// How far a long test is. The runner holds back what a test prints, so this goes to a file next to the private report,
/// and `cargo xtask game-data` says it to whoever waits.
#[derive(Debug)]
pub struct Progress {
    file: PathBuf,
    total: u64,
    /// What is done, and what the file says of it.
    done: Mutex<(u64, u64)>,
}

impl Progress {
    /// Nothing is done yet of `total` bytes.
    #[must_use]
    pub fn new(test: &str, total: u64) -> Self {
        let dir = report_dir();
        let _ = std::fs::create_dir_all(&dir);
        let progress = Self {
            file: dir.join(format!("{test}.progress")),
            total: total.max(1),
            done: Mutex::default(),
        };
        progress.say(0);
        progress
    }

    /// So many bytes more are done.
    pub fn add(&self, bytes: u64) {
        let mut counted = self.done.lock().unwrap_or_else(PoisonError::into_inner);
        let (done, said) = &mut *counted;
        *done = done.saturating_add(bytes);
        let percent = |bytes: u64| u128::from(bytes) * 100 / u128::from(self.total);
        if percent(*said) != percent(*done) {
            self.say(*done);
            *said = *done;
        }
    }

    fn say(&self, done: u64) {
        let _ = std::fs::write(&self.file, format!("{done} {}\n", self.total));
    }
}

/// The folder of the private report when [`ENV_REPORT`] is not set.
#[must_use]
pub fn default_report_dir() -> PathBuf {
    std::env::temp_dir().join("nvengine-game-data-report")
}

/// The folder of the private report: [`ENV_REPORT`], or [`default_report_dir`].
#[must_use]
pub fn report_dir() -> PathBuf {
    std::env::var_os(ENV_REPORT)
        .filter(|value| !value.is_empty())
        .map_or_else(default_report_dir, PathBuf::from)
}

type PanicHook = Box<dyn Fn(&std::panic::PanicHookInfo<'_>) + Sync + Send>;

/// The number of readers that run inside [`guarded`] now. It counts for the whole process and not for one thread,
/// because a reader may start threads of its own.
static READERS: AtomicUsize = AtomicUsize::new(0);

/// Makes a panic while a reader runs inside [`guarded`] print the line of code it came from and not its text: the text
/// of a panic may quote what was read, for example a string that was cut in the middle of a character. Other panics
/// print as usual.
fn print_no_panic_text() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let usual = std::panic::take_hook();
        std::panic::set_hook(line_only_in_a_reader(usual));
    });
}

fn line_only_in_a_reader(usual: PanicHook) -> PanicHook {
    Box::new(move |panic| {
        if READERS.load(Ordering::SeqCst) == 0 {
            usual(panic);
        } else if let Some(at) = panic.location() {
            eprintln!("a reader panicked at {}:{}", at.file(), at.line());
        }
    })
}

/// Run `work` on one file; a panic in it is recorded as the failure `<class>.panic` and the others go on. The text of
/// the panic is not printed.
pub fn guarded(
    findings: &mut Findings,
    class: &str,
    source: &Source,
    work: impl FnOnce(&mut Findings),
) {
    print_no_panic_text();
    READERS.fetch_add(1, Ordering::SeqCst);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(findings)));
    READERS.fetch_sub(1, Ordering::SeqCst);
    if result.is_err() {
        findings.fail(&format!("{class}.panic"), source, "a reader panicked");
    }
}

/// Whether the file has no bytes (or cannot be read): then the failure `<class>.empty_file` is recorded once and the
/// caller reads nothing more from it, instead of every reader repeating the same complaint.
pub fn is_empty_file(findings: &mut Findings, class: &str, source: &Source) -> bool {
    let empty = source.is_empty();
    if empty {
        findings.fail(&format!("{class}.empty_file"), source, "0 bytes");
    }
    empty
}

/// A walk that hit a cap is a finding of its own: files were left out.
pub fn note_caps(findings: &mut Findings, found: &Found, any: &Source) {
    if found.capped {
        findings.fail("walk.capped", any, "more files than MAX_WALK_FILES");
    }
    if found.too_deep > 0 {
        findings.count("walk.folders_below_depth_cap", found.too_deep as u64);
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::tempdir::{TempDir, write_file};

    #[allow(clippy::unnecessary_wraps)] // the shape `plan` takes
    fn os(text: &str) -> Option<OsString> {
        Some(OsString::from(text))
    }

    fn lookup<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<OsString> + 'a {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| OsString::from(*value))
        }
    }

    fn source(root: RootKind, name: &str) -> Source {
        Source {
            root,
            path: PathBuf::from(format!("/made/up/{name}")),
        }
    }

    #[test]
    fn no_folder_is_a_skip_and_a_required_folder_that_is_missing_is_not() {
        assert_eq!(plan(None, false), Plan::Skip);
        assert_eq!(plan(os(""), false), Plan::Skip);
        assert_eq!(plan(None, true), Plan::Missing);
        assert_eq!(plan(os(""), true), Plan::Missing);
        assert_eq!(plan(os("/made/up"), false), Plan::Run("/made/up".into()));
        assert_eq!(plan(os("/made/up"), true), Plan::Run("/made/up".into()));
    }

    #[test]
    fn an_unset_game_root_skips_with_a_message_naming_the_variable() {
        let Start::Skip(message) = roots_from(lookup(&[])) else {
            panic!("expected a skip");
        };
        assert!(message.contains(ENV_GAME));
    }

    #[test]
    fn an_unset_game_root_fails_when_the_lane_requires_it() {
        let start = roots_from(lookup(&[(ENV_REQUIRED, "1")]));
        assert!(matches!(start, Start::Fail(_)));
    }

    #[test]
    fn optional_roots_that_are_not_set_are_left_out_and_say_so() {
        let Start::Run(roots) = roots_from(lookup(&[(ENV_GAME, "/g")])) else {
            panic!("expected a run");
        };
        assert_eq!(roots.fallout3, None);
        assert_eq!(roots.mods, None);
        let line = roots.ran();
        assert!(line.contains("game ran"), "{line}");
        assert!(line.contains("fo3 skipped"), "{line}");
        assert!(line.contains("mods skipped"), "{line}");
    }

    #[test]
    fn optional_roots_that_are_set_run() {
        let pairs = [(ENV_GAME, "/g"), (ENV_FALLOUT3, "/f"), (ENV_MODS, "/m")];
        let Start::Run(roots) = roots_from(lookup(&pairs)) else {
            panic!("expected a run");
        };
        assert_eq!(roots.ran(), "game ran, fo3 ran, mods ran");
        assert_eq!(roots.all().len(), 3);
    }

    fn sample_tree() -> TempDir {
        let dir = TempDir::new("game-data-walk");
        write_file(dir.path(), "a.BSA", b"x");
        write_file(dir.path(), "b.esm", b"x");
        write_file(dir.path(), "notes.txt", b"x");
        write_file(dir.path(), "sub/c.bsa", b"x");
        write_file(dir.path(), ".hidden/d.bsa", b"x");
        write_file(dir.path(), "sub/deeper/e.bsa", b"x");
        dir
    }

    #[test]
    fn a_walk_finds_files_by_extension_ignoring_case() {
        let dir = sample_tree();
        let found = walk(dir.path(), RootKind::Game, &["bsa"], None, 12, 100);
        let names: Vec<String> = found.files.iter().map(Source::name).collect();
        assert_eq!(names, ["a.BSA", "c.bsa", "e.bsa"]);
        assert_eq!(found.files[0].extension(), "bsa");
        assert!(!found.capped);
    }

    #[test]
    fn a_walk_does_not_enter_folders_whose_name_starts_with_a_dot() {
        let dir = sample_tree();
        let found = walk(dir.path(), RootKind::Game, &["bsa"], None, 12, 100);
        assert!(found.files.iter().all(|file| file.name() != "d.bsa"));
    }

    #[test]
    fn a_walk_stops_at_the_depth_cap_and_counts_what_it_left_out() {
        let dir = sample_tree();
        let found = walk(dir.path(), RootKind::Game, &["bsa"], None, 1, 100);
        assert_eq!(found.files.len(), 2);
        assert_eq!(found.too_deep, 1);
    }

    #[test]
    fn a_walk_stops_at_the_file_cap_and_says_so() {
        let dir = sample_tree();
        let found = walk(dir.path(), RootKind::Game, &["bsa"], None, 12, 2);
        assert_eq!(found.files.len(), 2);
        assert!(found.capped);
    }

    #[test]
    fn a_walk_leaves_out_the_folder_it_is_told_to_skip() {
        let dir = sample_tree();
        let skip = dir.path().join("sub");
        let found = walk(dir.path(), RootKind::Game, &["bsa"], Some(&skip), 12, 100);
        assert_eq!(found.files.len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn a_walk_follows_no_link_and_counts_it() {
        let dir = sample_tree();
        std::os::unix::fs::symlink(dir.path().join("sub"), dir.path().join("link")).unwrap();
        std::os::unix::fs::symlink(dir.path().join("b.esm"), dir.path().join("link.esm")).unwrap();
        let found = walk(dir.path(), RootKind::Game, &["bsa", "esm"], None, 12, 100);
        assert_eq!((found.files.len(), found.links), (4, 2));
    }

    #[test]
    fn the_program_walk_skips_the_data_folder_and_reads_the_folder_above_it() {
        let dir = TempDir::new("game-data-programs");
        write_file(dir.path(), "Game/Data/inside.dll", b"x");
        write_file(dir.path(), "Game/game.exe", b"x");
        write_file(dir.path(), "Game/Redist/tool.exe", b"x");
        let roots = Roots {
            game: dir.path().join("Game/Data"),
            fallout3: None,
            mods: None,
        };
        let found = roots.found_programs(&["exe", "dll"]);
        let names: Vec<String> = found.files.iter().map(Source::name).collect();
        assert_eq!(names, ["tool.exe", "game.exe"]);
    }

    #[test]
    fn every_file_of_every_root_is_found_and_each_mod_is_a_part_of_its_own() {
        let dir = TempDir::new("every-part");
        let files = [
            "Data/a.esm",
            "Data/Sub/noext",
            "mods/One/x.NIF",
            "mods/Two/y.made",
        ];
        for file in files {
            write_file(dir.path(), file, b"x");
        }
        let roots = Roots {
            game: dir.path().join("Data"),
            fallout3: None,
            mods: Some(dir.path().join("mods")),
        };
        let parts = roots.parts();
        let counts: Vec<_> = parts
            .iter()
            .map(|(root, _, found)| (*root, found.files.len()))
            .collect();
        let expected = [
            (RootKind::Game, 2),
            (RootKind::Mods, 1),
            (RootKind::Mods, 1),
        ];
        assert_eq!(counts, expected);
    }

    #[test]
    fn the_numbers_of_two_tables_add_up_and_become_lines_with_tabs() {
        let row = ["kinds", "nif", "made up", ""];
        let mut table = Table::default();
        table.add(RootKind::Game, row, "files", 2);
        let mut other = Table::default();
        other.add(RootKind::Game, row, "files", 3);
        other.add(RootKind::Mods, row, "bytes", 7);
        table.merge(other);
        assert_eq!(table.number(RootKind::Game, row, "files"), 5);
        assert_eq!(table.rows(RootKind::Mods, "kinds").count(), 1);
        assert_eq!(
            table.text(),
            "game\tkinds\tnif\tmade up\t\tfiles\t5\nmods\tkinds\tnif\tmade up\t\tbytes\t7\n"
        );
    }

    #[test]
    fn a_parallel_map_keeps_the_order_of_its_items() {
        let items: Vec<u32> = (0..200).collect();
        let doubled = par_map(&items, |n| n * 2);
        assert_eq!(doubled, (0..200).map(|n| n * 2).collect::<Vec<u32>>());
        assert_eq!(par_map(&Vec::<u32>::new(), |n| *n), Vec::<u32>::new());
    }

    #[test]
    fn a_failure_does_not_stop_the_others_and_fails_the_verdict_at_the_end() {
        let mut findings = Findings::new();
        for _ in 0..3 {
            findings.checked(RootKind::Game);
        }
        findings.fail("x.bad", &source(RootKind::Game, "one.bsa"), "at 4");
        findings.fail("x.bad", &source(RootKind::Game, "two.bsa"), "at 9");
        let verdict = findings.verdict(1, &BTreeMap::new());
        assert_eq!(verdict.failed.get("x.bad"), Some(&2));
        assert!(!verdict.passed());
    }

    #[test]
    fn an_expected_class_passes_up_to_its_count_and_fails_beyond_it() {
        let mut findings = Findings::new();
        findings.checked(RootKind::Game);
        findings.fail("x.bad", &source(RootKind::Mods, "one.bsa"), "");
        let allowed = BTreeMap::from([("x.bad".to_owned(), 1)]);
        assert!(findings.verdict(1, &allowed).passed());
        findings.fail("x.bad", &source(RootKind::Mods, "two.bsa"), "");
        assert!(!findings.verdict(1, &allowed).passed());
    }

    #[test]
    fn a_run_that_checked_fewer_files_than_the_floor_does_not_pass() {
        let mut findings = Findings::new();
        findings.checked(RootKind::Fallout3);
        let verdict = findings.verdict(1, &BTreeMap::new());
        assert!(!verdict.passed());
        assert_eq!(verdict.problems.len(), 1);
    }

    #[test]
    fn no_file_is_named_in_the_summary_the_private_report_or_the_counts() {
        let dir = TempDir::new("game-data-names");
        write_file(dir.path(), "Secret.bsa", b"12345");
        let roots = Roots {
            game: "/g".into(),
            fallout3: Some("/f".into()),
            mods: Some("/m".into()),
        };
        let mut findings = Findings::new();
        for root in [RootKind::Game, RootKind::Fallout3, RootKind::Mods] {
            let file = Source {
                root,
                path: dir.path().join("Secret.bsa"),
            };
            findings.checked(root);
            findings.fail("x.bad", &file, "at 4");
            findings.fail(
                "x.io",
                &file,
                format!("cannot open {}", file.path.display()),
            );
            findings.time("dir", &file, Duration::from_micros(7), 5);
        }
        let verdict = findings.verdict(1, &BTreeMap::new());
        let summary = findings.summary("a_test", &roots, &verdict);
        let private = findings.private_report("a_test");
        for text in [&summary, &private, &findings.counts_file(&verdict)] {
            assert!(!text.contains("Secret"), "{text}");
        }
        assert!(summary.contains("FAILED x.bad: 3"), "{summary}");
        assert!(!summary.contains("at 4"), "{summary}");
        // The size and the offset are what the owner of the file finds it by.
        assert!(private.contains("x.bad\tmods\t5 bytes\tat 4"), "{private}");
        assert!(
            private.contains("time\tdir\tmods\t7 us\t5 bytes"),
            "{private}"
        );
    }

    #[test]
    fn findings_of_two_threads_add_up() {
        let mut one = Findings::new();
        one.checked(RootKind::Game);
        one.count("agree", 2);
        one.time(
            "dir",
            &source(RootKind::Game, "a.bsa"),
            Duration::from_millis(5),
            10,
        );
        let mut two = Findings::new();
        two.checked(RootKind::Game);
        two.count("agree", 3);
        two.fail("x.bad", &source(RootKind::Game, "b.bsa"), "");
        two.time(
            "dir",
            &source(RootKind::Game, "b.bsa"),
            Duration::from_millis(9),
            30,
        );
        one.merge(two);
        assert_eq!(one.checked_in(RootKind::Game), 2);
        assert_eq!(one.counted("agree"), 5);
        assert_eq!(one.failures().len(), 1);
        let counts = one.counts_file(&one.verdict(0, &BTreeMap::new()));
        assert!(counts.contains("time.dir.files=2"), "{counts}");
        assert!(counts.contains("time.dir.max_bytes=30"), "{counts}");
        assert!(counts.contains("time.dir.max_ms=9"), "{counts}");
    }

    #[test]
    fn the_counts_file_holds_numbers_and_kinds_and_no_file_name() {
        let mut findings = Findings::new();
        findings.checked(RootKind::Game);
        findings.fail("x.bad", &source(RootKind::Game, "Base.bsa"), "at 4");
        let counts = findings.counts_file(&findings.verdict(0, &BTreeMap::new()));
        assert!(counts.contains("failure.x.bad=1"), "{counts}");
        assert!(!counts.contains("Base"), "{counts}");
    }

    #[test]
    fn the_table_of_expected_classes_is_read_per_test() {
        let table = "# comment\n\na_test\tx.bad\t3\tthe reason\nb_test\ty.bad\t1\tanother\n";
        let found = expected_for(table, "a_test");
        assert_eq!(found, BTreeMap::from([("x.bad".to_owned(), 3)]));
        assert!(expected_for(table, "none").is_empty());
    }

    #[test]
    #[should_panic(expected = "an expected class is")]
    fn an_expected_class_without_a_reason_is_refused() {
        let _ = expected_for("a_test\tx.bad\t3\t\n", "a_test");
    }

    #[test]
    fn the_table_that_ships_parses() {
        // A line of the real table must parse for every test name.
        let _ = expected_for(EXPECTED, "no_such_test");
    }

    #[test]
    fn a_panic_in_one_file_is_a_failure_and_not_the_end_of_the_run() {
        let mut findings = Findings::new();
        let file = source(RootKind::Game, "a.bsa");
        guarded(&mut findings, "x", &file, |_| panic!("reader bug"));
        guarded(&mut findings, "x", &file, |found| found.count("fine", 1));
        assert_eq!(findings.failures()[0].kind, "x.panic");
        assert_eq!(findings.counted("fine"), 1);
    }

    #[test]
    fn the_text_of_a_panic_in_a_reader_or_in_a_thread_of_it_is_not_printed() {
        static PRINTED: Mutex<String> = Mutex::new(String::new());
        let usual: PanicHook = Box::new(|panic| {
            let _ = writeln!(PRINTED.lock().unwrap(), "{panic}");
        });
        std::panic::set_hook(line_only_in_a_reader(usual));
        let (mut findings, file) = (Findings::new(), source(RootKind::Game, "a.bsa"));
        guarded(&mut findings, "x", &file, |_| panic!("Secret text"));
        guarded(&mut findings, "x", &file, |_| {
            let own_thread = std::thread::spawn(|| panic!("Secret text"));
            assert!(own_thread.join().is_err());
        });
        assert_eq!(findings.failures.len(), 1);
        let _ = std::panic::catch_unwind(|| panic!("text of a test"));
        let printed = PRINTED.lock().unwrap();
        assert!(!printed.contains("Secret text"), "{printed}");
        assert!(printed.contains("text of a test"), "{printed}");
    }

    #[test]
    fn a_file_of_no_bytes_is_one_failure_of_its_own_and_a_file_with_bytes_is_not() {
        let dir = TempDir::new("game-data-empty");
        write_file(dir.path(), "empty.bsa", b"");
        write_file(dir.path(), "full.bsa", b"x");
        let mut findings = Findings::new();
        let file = |name: &str| Source {
            root: RootKind::Game,
            path: dir.path().join(name),
        };
        assert!(is_empty_file(&mut findings, "bsa", &file("empty.bsa")));
        assert!(!is_empty_file(&mut findings, "bsa", &file("full.bsa")));
        assert!(is_empty_file(&mut findings, "bsa", &file("missing.bsa")));
        let kinds: Vec<&str> = findings
            .failures()
            .iter()
            .map(|f| f.kind.as_str())
            .collect();
        assert_eq!(kinds, ["bsa.empty_file", "bsa.empty_file"]);
    }

    #[test]
    fn a_walk_that_hit_a_cap_is_a_failure_of_its_own() {
        let mut findings = Findings::new();
        let found = Found {
            files: vec![],
            capped: true,
            too_deep: 2,
            links: 0,
        };
        note_caps(&mut findings, &found, &source(RootKind::Mods, "x"));
        assert_eq!(findings.failures().len(), 1);
        assert_eq!(findings.counted("walk.folders_below_depth_cap"), 2);
    }

    fn roots_with_mods(mods: &Path) -> Roots {
        Roots {
            game: PathBuf::from("/g"),
            fallout3: None,
            mods: Some(mods.to_path_buf()),
        }
    }

    #[test]
    fn the_mods_folder_is_walked_one_mod_folder_at_a_time_and_loose_files_in_it_are_no_mod() {
        let dir = TempDir::new("game-data-mods");
        write_file(dir.path(), "loose.bsa", b"x");
        write_file(dir.path(), "one/a.bsa", b"x");
        write_file(dir.path(), "two/data/b.bsa", b"x");
        write_file(dir.path(), ".hidden/c.bsa", b"x");
        let roots = roots_with_mods(dir.path());
        assert_eq!(mod_folders(dir.path()).len(), 2);
        let found = roots.found(&["bsa"]);
        let names: Vec<String> = found
            .files
            .iter()
            .filter(|s| s.root == RootKind::Mods)
            .map(Source::name)
            .collect();
        assert_eq!(names, ["a.bsa", "b.bsa"]);
    }

    #[test]
    fn a_mods_folder_without_a_mod_folder_skips_the_mod_checks_with_a_message_and_no_path() {
        let dir = TempDir::new("game-data-no-mods");
        write_file(dir.path(), "loose.bsa", b"x");
        write_file(dir.path(), ".hidden/c.bsa", b"x");
        let (roots, message) = without_empty_mods(roots_with_mods(dir.path()));
        assert_eq!(roots.mods, None);
        assert!(roots.ran().contains("mods skipped"));
        let message = message.unwrap();
        assert!(message.contains(ENV_MODS), "{message}");
        assert!(!message.contains(&dir.path().to_string_lossy().into_owned()));
        // a folder that does not exist counts as empty too
        let (gone, _) = without_empty_mods(roots_with_mods(&dir.path().join("none")));
        assert_eq!(gone.mods, None);
    }

    #[test]
    fn a_mods_folder_with_a_mod_keeps_the_mods_root_and_says_nothing() {
        let dir = TempDir::new("game-data-some-mods");
        write_file(dir.path(), "one/a.bsa", b"x");
        let (roots, message) = without_empty_mods(roots_with_mods(dir.path()));
        assert!(roots.mods.is_some());
        assert_eq!(message, None);
    }

    #[test]
    fn the_program_walk_of_the_mods_root_also_goes_by_mod_folder() {
        let dir = TempDir::new("game-data-mod-programs");
        write_file(dir.path(), "loose.dll", b"x");
        write_file(dir.path(), "one/p.dll", b"x");
        let game = TempDir::new("game-data-mod-programs-game");
        let mut roots = roots_with_mods(dir.path());
        roots.game = game.path().join("Data");
        let found = roots.found_programs(&["dll"]);
        let names: Vec<String> = found
            .files
            .iter()
            .filter(|s| s.root == RootKind::Mods)
            .map(Source::name)
            .collect();
        assert_eq!(names, ["p.dll"]);
    }
}
