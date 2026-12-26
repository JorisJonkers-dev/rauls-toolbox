// SPDX-License-Identifier: GPL-3.0-only
//! A replacement that is stopped after each of its steps, and what the next run makes of it. The program dies through the
//! seam of the file system: from some step on nothing is done any more, as when a process is gone.

mod whole_runs;

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use lodwright_contract::{MANIFEST_FILE, Manifest, ManifestFile, WARNINGS_FILE, sha256_digest};
use lodwright_testkit::{covers, ids};
use nvbase_files::{DirEntry, FileSystem, MemFs, Meta, Op};

use super::{repair, replace};
use crate::staging::CHECKPOINT_FILE;

/// When a program dies.
enum Death {
    /// After so many steps that change something.
    Steps(usize),
    /// Right after this step on something of this name.
    After(&'static str, String),
}

/// The disk of a program that dies: after that every call fails and nothing changes.
struct Dies<'a> {
    disk: &'a dyn FileSystem,
    when: Death,
    dead: Cell<bool>,
    /// What was done, each as the kind of step and the path.
    done: RefCell<Vec<(&'static str, PathBuf)>>,
}

impl<'a> Dies<'a> {
    fn new(disk: &'a dyn FileSystem, when: Death) -> Self {
        Self {
            disk,
            when,
            dead: Cell::new(false),
            done: RefCell::new(Vec::new()),
        }
    }

    fn look<T>(&self, call: impl FnOnce(&dyn FileSystem) -> io::Result<T>) -> io::Result<T> {
        if self.dead.get() {
            return Err(io::Error::other("the program is gone"));
        }
        call(self.disk)
    }

    fn step<T>(
        &self,
        kind: &'static str,
        path: &Path,
        call: impl FnOnce(&dyn FileSystem) -> io::Result<T>,
    ) -> io::Result<T> {
        if matches!(self.when, Death::Steps(n) if n == self.done.borrow().len()) {
            self.dead.set(true);
        }
        let done = self.look(call)?;
        self.done.borrow_mut().push((kind, path.to_path_buf()));
        if let Death::After(last, name) = &self.when
            && *last == kind
            && path.file_name().is_some_and(|n| *n == **name)
        {
            self.dead.set(true);
        }
        Ok(done)
    }
}

impl FileSystem for Dies<'_> {
    fn list(&self, dir: &Path) -> io::Result<Vec<io::Result<DirEntry>>> {
        self.look(|fs| fs.list(dir))
    }
    fn stat(&self, path: &Path) -> io::Result<Meta> {
        self.look(|fs| fs.stat(path))
    }
    fn lstat(&self, path: &Path) -> io::Result<Meta> {
        self.look(|fs| fs.lstat(path))
    }
    fn real_path(&self, path: &Path) -> io::Result<PathBuf> {
        self.look(|fs| fs.real_path(path))
    }
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        self.look(|fs| fs.read(path))
    }
    fn create_dir_all(&self, dir: &Path) -> io::Result<()> {
        self.step("make folder", dir, |fs| fs.create_dir_all(dir))
    }
    fn create_new(&self, path: &Path, bytes: &[u8], private: bool, sync: bool) -> io::Result<()> {
        self.step("write", path, |fs| {
            fs.create_new(path, bytes, private, sync)
        })
    }
    fn copy_new(&self, from: &Path, to: &Path, sync: bool) -> io::Result<()> {
        self.step("copy", to, |fs| fs.copy_new(from, to, sync))
    }
    fn copy_permissions(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.step("permissions", to, |fs| fs.copy_permissions(from, to))
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        self.step("rename", to, |fs| fs.rename(from, to))
    }
    fn remove_file(&self, path: &Path) -> io::Result<()> {
        self.step("remove", path, |fs| fs.remove_file(path))
    }
    fn sync_files(&self, paths: &[PathBuf]) -> io::Result<()> {
        for path in paths {
            self.step("flush", path, |fs| {
                fs.sync_files(std::slice::from_ref(path))
            })?;
        }
        Ok(())
    }
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        self.step("flush folder", dir, |fs| fs.sync_dir(dir))
    }
    fn sync_name(&self, path: &Path) -> io::Result<()> {
        self.step("flush name", path, |fs| fs.sync_name(path))
    }
    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        self.step("remove folder", path, |fs| fs.remove_dir(path))
    }
    fn clear_leftovers(&self, dir: &Path) {
        if !self.dead.get() {
            self.disk.clear_leftovers(dir);
        }
    }
    fn unique(&self) -> String {
        // on the disk in memory the program has the number 4242, so that its temporary files are known as its own
        let name = self.disk.unique();
        if name.contains('-') {
            name
        } else {
            format!("4242-1-{name}")
        }
    }
}

/// The files of a LOD or of a person: the path below the output folder and the content.
type Files = BTreeMap<&'static str, &'static str>;

/// A person's own files at the top of the output folder.
const MINE: [(&str, &str); 2] = [("notes.txt", "mine"), ("photos/one.txt", "mine too")];

/// One made-up case: what is there before the replacement, and what it brings.
struct Case {
    name: &'static str,
    /// The LOD before, `None` before a first run.
    old: Option<Files>,
    new: Files,
}

fn cases() -> Vec<Case> {
    let loose = Files::from([
        ("meshes/lod/a.nif", "old a"),
        ("meshes/lod/deep/b.nif", "old b"),
        ("lodsettings/w.dlodsettings", "old w"),
    ]);
    let other = Files::from([
        ("meshes/lod/a.nif", "new a"),
        ("textures/lod/t.dds", "new t"),
        ("lodsettings/w.dlodsettings", "new w"),
    ]);
    let packed = Files::from([("LOD.bsa", "new archive"), ("LOD.esp", "new plugin")]);
    let case = |name, old: Option<&Files>, new: &Files| Case {
        name,
        old: old.cloned(),
        new: new.clone(),
    };
    vec![
        case("loose for loose", Some(&loose), &other),
        case("packed for loose", Some(&loose), &packed),
        case("loose for packed", Some(&packed), &other),
        case("the first", None, &loose),
    ]
}

fn at(path: &str) -> PathBuf {
    path.split('/')
        .fold(PathBuf::from("/mods/lod"), |p, part| p.join(part))
}

fn manifest_of(files: &Files) -> Vec<u8> {
    let listed = files.iter().map(|(path, text)| ManifestFile {
        path: (*path).to_owned(),
        bytes: text.len() as u64,
        digest: sha256_digest(text.as_bytes()),
    });
    serde_json::to_vec(&Manifest::new("1", "r", "i", listed.collect())).unwrap()
}

/// A disk on which the run of `case` has finished its staging folder, of which nothing is flushed yet.
fn disk(case: &Case) -> MemFs {
    let mut fs = MemFs::new().dir("/mods");
    if let Some(old) = &case.old {
        for (path, text) in old.iter().chain(&Files::from(MINE)) {
            fs = fs.file_bytes(at(path), *text);
        }
        fs = fs
            .file_bytes(at(MANIFEST_FILE), manifest_of(old))
            .file_bytes(at(WARNINGS_FILE), "old warnings");
    }
    let stage = |path: &str| {
        path.split('/')
            .fold(PathBuf::from("/mods/lod.lodwright-staging"), |p, part| {
                p.join(part)
            })
    };
    let written = |path: &str, text: &[u8]| {
        let path = stage(path);
        fs.create_dir_all(path.parent().unwrap()).unwrap();
        fs.create_new(&path, text, false, false).unwrap();
    };
    for (path, text) in &case.new {
        written(path, text.as_bytes());
    }
    written(MANIFEST_FILE, &manifest_of(&case.new));
    written(CHECKPOINT_FILE, b"{}");
    fs
}

/// Everything on the disk but the staging folder.
fn seen(fs: &MemFs) -> BTreeMap<PathBuf, Vec<u8>> {
    let stage = Path::new("/mods/lod.lodwright-staging");
    fs.paths()
        .into_iter()
        .filter(|path| !path.starts_with(stage))
        .map(|path| (path.clone(), fs.content(&path).unwrap()))
        .collect()
}

/// What [`seen`] has to be with one whole LOD and nothing else: the old one of `case`, or the new one.
fn whole(case: &Case, new: bool) -> BTreeMap<PathBuf, Vec<u8>> {
    let lod = if new {
        Some(&case.new)
    } else {
        case.old.as_ref()
    };
    let mut files = BTreeMap::new();
    let mut put = |path: &str, text: &[u8]| files.insert(at(path), text.to_vec());
    if let Some(lod) = lod {
        for (path, text) in lod {
            put(path, text.as_bytes());
        }
        put(MANIFEST_FILE, &manifest_of(lod));
    }
    if case.old.is_some() {
        for (path, text) in MINE {
            put(path, text.as_bytes());
        }
        if !new {
            put(WARNINGS_FILE, b"old warnings");
        }
    }
    files
}

/// Fails unless the disk has one whole LOD, and the staging folder only while it is the old one. Returns whether it is
/// the new one.
fn one_whole_lod(case: &Case, fs: &MemFs, when: &str) -> bool {
    let (seen, name) = (seen(fs), case.name);
    let new = seen == whole(case, true);
    assert!(
        new || seen == whole(case, false),
        "{name}, {when}: {:?}",
        seen.keys()
    );
    let staged = fs.content("/mods/lod.lodwright-staging/manifest.json");
    assert_eq!(staged.is_some(), !new, "{name}, {when}");
    new
}

/// Does `work` on a copy of `fs` by a program that dies after `n` steps. Returns the disk, and whether it died.
fn killed(fs: &MemFs, n: usize, work: impl Fn(&dyn FileSystem)) -> (MemFs, Option<String>) {
    let after = fs.clone();
    let dies = Dies::new(&after, Death::Steps(n));
    work(&dies);
    let when = dies.dead.get().then(|| {
        let last = dies.done.borrow().last().cloned();
        last.map_or("at the start".to_owned(), |(kind, path)| {
            format!("after `{kind} {}`", path.display())
        })
    });
    (after, when)
}

const OUT: &str = "/mods/lod";

/// What the next run does first: it takes the lock, which removes the temporary files of dead programs, and repairs.
fn next_run(fs: &dyn FileSystem) {
    fs.clear_leftovers(Path::new("/mods"));
    repair(fs, Path::new(OUT)).unwrap();
}

#[test]
fn a_replacement_leaves_one_whole_lod_and_the_files_of_the_player() {
    covers(&[
        ids::generate::staging::STAGING_AND_SWAP,
        ids::generate::staging::USERS_FILES_KEPT,
    ]);
    for case in cases() {
        let fs = disk(&case);
        replace(&fs, Path::new(OUT)).unwrap();
        assert!(one_whole_lod(&case, &fs, "done"));
        // nothing is left to repair
        let before = seen(&fs);
        next_run(&fs);
        assert_eq!(seen(&fs), before);
    }
}

#[test]
fn a_replacement_that_is_stopped_after_any_step_is_repaired_by_the_next_run() {
    covers(&[
        ids::generate::staging::SWAP_MARKER,
        ids::generate::staging::KILLED_SWAP_RECOVERED,
    ]);
    for case in cases() {
        let start = disk(&case);
        let (mut n, mut ends) = (0, Vec::new());
        while let (fs, Some(when)) = killed(&start, n, |fs| drop(replace(fs, Path::new(OUT)))) {
            // before the repair the output folder is one of the two or, for a moment, not there; never a mix
            if let Some(text) = fs.content(at(MANIFEST_FILE)) {
                let now = crate::staging::parse_manifest(&text).unwrap();
                assert!(
                    super::holds(&fs, Path::new(OUT), &now),
                    "{} {when}",
                    case.name
                );
            }
            next_run(&fs);
            ends.push(one_whole_lod(&case, &fs, &when));
            n += 1;
        }
        // the old one up to the marker, the new one from there on
        let first_new = ends.iter().position(|new| *new).unwrap();
        assert!(ends[first_new..].iter().all(|new| *new), "{ends:?}");
        assert!(first_new > 0 && ends.len() - first_new >= 3, "{ends:?}");
    }
}

#[test]
fn a_power_cut_after_any_step_leaves_a_disk_that_the_next_run_repairs() {
    covers(&[ids::generate::staging::FSYNC_BEFORE_SWAP]);
    for case in cases() {
        let start = disk(&case);
        let mut n = 0;
        while let (fs, Some(when)) = killed(&start, n, |fs| drop(replace(fs, Path::new(OUT)))) {
            // what was not flushed is empty now
            let fs = fs.power_cut();
            next_run(&fs);
            one_whole_lod(&case, &fs, &format!("a power cut {when}"));
            n += 1;
        }
        let fs = disk(&case);
        replace(&fs, Path::new(OUT)).unwrap();
        assert!(one_whole_lod(
            &case,
            &fs.power_cut(),
            "a power cut at the end"
        ));
    }
}

#[test]
fn everything_is_on_the_disk_before_the_marker_and_every_rename_before_the_next_step() {
    covers(&[ids::generate::staging::FSYNC_BEFORE_SWAP]);
    for case in cases() {
        let fs = disk(&case);
        let all = Dies::new(&fs, Death::Steps(usize::MAX));
        replace(&all, Path::new(OUT)).unwrap();
        flushed_in_time(&all.done.borrow(), Path::new(OUT), &fs, case.name);
    }
}

/// Fails unless `done`, the steps of a finished replacement of `out` on `fs`, flush every file and folder of the new LOD
/// before the marker has its name, and each of the renames before the next step.
fn flushed_in_time(done: &[(&str, PathBuf)], out: &Path, fs: &dyn FileSystem, name: &str) {
    let (stage, marker) = (
        crate::staging::staging_of(out),
        crate::staging::sibling(out, ".lodwright-swap"),
    );
    let step = |kind: &str, path: &Path| done.iter().position(|(k, p)| *k == kind && p == path);
    let deadline = step("rename", &marker).unwrap();
    // what the manifest lists, the manifest itself, and the folders they are in
    let text = fs.read(&out.join(MANIFEST_FILE)).unwrap();
    let mut files: Vec<PathBuf> = vec![PathBuf::from(MANIFEST_FILE)];
    let listed = crate::staging::parse_manifest(&text).unwrap().files;
    files.extend(listed.iter().map(|f| f.path.split('/').collect()));
    for file in &files {
        let flushed = step("flush", &stage.join(file)).unwrap_or(usize::MAX);
        assert!(flushed < deadline, "{name}: {}", file.display());
        for dir in file.ancestors().skip(1) {
            // the folder itself is `` here, and joining that would change how its path is written
            let dir = if dir.as_os_str().is_empty() {
                stage.clone()
            } else {
                stage.join(dir)
            };
            let flushed = step("flush folder", &dir).unwrap_or(usize::MAX);
            assert!(flushed < deadline, "{name}: {}", dir.display());
        }
    }
    assert!(step("flush name", &stage).unwrap() < deadline, "{name}");
    let old = crate::staging::sibling(out, ".lodwright-old");
    for to in [&marker, &old, &out.to_path_buf()] {
        if let Some(at) = step("rename", to) {
            assert_eq!(done[at + 1], ("flush name", to.clone()), "{name}");
        }
    }
    // a person's files are on the disk in their new place before the old one goes
    if let Some(gone) = step("remove folder", &old) {
        assert!(step("flush folder", out).unwrap() < gone, "{name}");
    }
}

#[test]
fn a_file_system_that_cannot_flush_a_folder_is_no_error_and_a_disk_that_fails_is() {
    use std::io::ErrorKind;
    assert!(super::can_or_need_not(Err(ErrorKind::InvalidInput.into())).is_ok());
    assert!(super::can_or_need_not(Err(ErrorKind::Unsupported.into())).is_ok());
    assert!(super::can_or_need_not(Err(io::Error::other("the disk is broken"))).is_err());
    // and then the old LOD is in place, and nothing was renamed
    let case = &cases()[0];
    let broken = "/mods/lod.lodwright-staging/meshes/lod/a.nif";
    let fs = disk(case).fail(Op::SyncFile, broken);
    let refused = replace(&fs, Path::new(OUT)).unwrap_err();
    assert!(refused.summary.contains("to the disk"), "{refused}");
    assert!(!one_whole_lod(case, &fs, "a broken disk"));
    // a rename that cannot be flushed is taken back
    let fs = disk(case).fail(Op::SyncDir, "/mods");
    assert!(replace(&fs, Path::new(OUT)).is_err());
    assert!(fs.content(at("notes.txt")).is_some());
}

#[test]
fn a_kept_block_that_the_player_made_read_only_does_not_stop_the_replacement() {
    let case = &cases()[0];
    let fs = disk(case).mode("/mods/lod.lodwright-staging/meshes/lod/a.nif", 0o444);
    replace(&fs, Path::new(OUT)).unwrap();
    assert!(one_whole_lod(case, &fs, "read-only"));
}

#[test]
fn a_repair_that_is_stopped_after_any_step_is_repaired_by_the_run_after_it() {
    covers(&[ids::generate::staging::SWAP_MARKER]);
    let mut stops = 0;
    for case in cases() {
        let start = disk(&case);
        let mut n = 0;
        while let (first, Some(when)) = killed(&start, n, |fs| drop(replace(fs, Path::new(OUT)))) {
            let mut m = 0;
            while let (second, Some(then)) =
                killed(&first, m, |fs| drop(repair(fs, Path::new(OUT))))
            {
                next_run(&second);
                one_whole_lod(&case, &second, &format!("{when}, then {then}"));
                m += 1;
                stops += 1;
            }
            n += 1;
        }
    }
    assert!(stops > 100, "{stops}");
}

/// A stopped replacement of the first case: the new LOD waits, the old one is set aside, and the marker says so.
fn in_the_gap(case: &Case) -> MemFs {
    let fs = disk(case);
    let dies = Dies::new(&fs, Death::After("rename", "lod.lodwright-old".to_owned()));
    assert!(replace(&dies, Path::new(OUT)).is_err());
    assert!(fs.lstat(Path::new(OUT)).is_err());
    fs
}

#[test]
fn an_empty_folder_that_somebody_made_in_the_gap_goes_and_another_one_is_left_alone() {
    covers(&[ids::generate::staging::SWAP_MARKER]);
    let case = &cases()[0];
    let fs = in_the_gap(case).dir(OUT);
    next_run(&fs);
    assert!(one_whole_lod(case, &fs, "an empty folder"));

    let fs = in_the_gap(case).file_bytes("/mods/lod/theirs.txt", "theirs");
    let before = (fs.paths(), seen(&fs));
    let refused = repair(&fs, Path::new(OUT)).unwrap_err();
    assert_eq!(refused.code, "output_failed");
    assert!(
        refused.summary.contains("move that folder away"),
        "{refused}"
    );
    assert_eq!((fs.paths(), seen(&fs)), before);
    // and when it is away, the next run goes on
    fs.rename(Path::new(OUT), Path::new("/elsewhere")).unwrap();
    next_run(&fs);
    assert!(fs.content(at("textures/lod/t.dds")).is_some());
}

#[test]
fn a_staging_folder_that_is_not_whole_is_never_put_in_place() {
    covers(&[ids::generate::staging::SWAP_MARKER]);
    let case = &cases()[0];
    let nif = Path::new("/mods/lod.lodwright-staging/meshes/lod/a.nif");
    let fs = in_the_gap(case);
    fs.remove_file(nif).unwrap();
    fs.create_new(nif, b"new", false, false).unwrap();
    next_run(&fs);
    // the old LOD is back, and what is good in the staging folder stays for the run to go on from
    assert!(!one_whole_lod(case, &fs, "a file that is cut off"));

    // nor does the old LOD go while a folder of somebody else stands in its place
    let fs = in_the_gap(case).file_bytes("/mods/lod/theirs.txt", "theirs");
    fs.remove_file(nif).unwrap();
    let before = (fs.paths(), seen(&fs));
    let refused = repair(&fs, Path::new(OUT)).unwrap_err();
    assert!(
        refused.summary.contains("move that folder away"),
        "{refused}"
    );
    assert_eq!((fs.paths(), seen(&fs)), before);

    let fs = in_the_gap(case);
    nvbase_files::remove_tree(&fs, Path::new("/mods/lod.lodwright-staging")).unwrap();
    next_run(&fs);
    assert_eq!(seen(&fs), whole(case, false), "the new LOD was taken away");
}

#[test]
fn what_a_version_without_a_marker_left_is_repaired() {
    covers(&[ids::generate::staging::KILLED_SWAP_RECOVERED]);
    let case = &cases()[0];
    // between its renames: the old one comes back and the run goes on from the staging folder
    let fs = in_the_gap(case);
    fs.remove_file(Path::new("/mods/lod.lodwright-swap"))
        .unwrap();
    next_run(&fs);
    assert!(!one_whole_lod(case, &fs, "between the renames"));
    // after them: a person's file in the old folder is not lost
    let fs = in_the_gap(case);
    fs.remove_file(Path::new("/mods/lod.lodwright-swap"))
        .unwrap();
    fs.rename(Path::new("/mods/lod.lodwright-staging"), Path::new(OUT))
        .unwrap();
    next_run(&fs);
    assert!(one_whole_lod(case, &fs, "after the renames"));
}

#[test]
fn a_rename_that_fails_leaves_the_old_lod_and_the_next_run_brings_the_new_one() {
    covers(&[ids::generate::staging::STAGING_AND_SWAP]);
    let case = &cases()[0];
    for to in ["/mods/lod.lodwright-old", OUT] {
        // a program that uses the folder; it ends before the next run
        let fs = disk(case).fail(Op::Rename, to);
        let failed = replace(&fs, Path::new(OUT)).unwrap_err();
        assert!(failed.summary.contains("the next run"), "{failed}");
        if to != OUT {
            assert!(super::there(&fs, Path::new(OUT)));
        }
        let free = MemFs::new();
        for path in fs.paths() {
            free.create_dir_all(path.parent().unwrap()).unwrap();
            let bytes = fs.content(&path).unwrap();
            free.create_new(&path, &bytes, false, true).unwrap();
        }
        next_run(&free);
        assert!(one_whole_lod(case, &free, to));
    }
}

#[test]
fn a_file_of_the_player_that_cannot_be_moved_is_never_removed() {
    covers(&[ids::generate::staging::USERS_FILES_KEPT]);
    let case = &cases()[0];
    let fs = disk(case).fail(Op::Rename, at("notes.txt"));
    replace(&fs, Path::new(OUT)).unwrap();
    let kept = fs.content("/mods/lod.lodwright-old/notes.txt").unwrap();
    assert_eq!(kept, b"mine");
    // the next run says so instead of building over it
    let refused = repair(&fs, Path::new(OUT)).unwrap_err();
    assert!(refused.summary.contains("your own files"), "{refused}");
}

#[test]
fn what_the_player_keeps_under_a_name_of_the_new_lod_gets_another_name() {
    covers(&[ids::generate::staging::USERS_FILES_KEPT]);
    // the old LOD is packed, so the folder `textures` in it is the player's; the new one brings its own
    let case = &cases()[2];
    let fs = disk(case)
        .file_bytes(at("textures/mine.dds"), "mine")
        .file_bytes(at("textures.kept"), "mine as well");
    replace(&fs, Path::new(OUT)).unwrap();
    let content = |path: &str| fs.content(at(path)).unwrap();
    assert_eq!(content("textures/lod/t.dds"), b"new t");
    assert_eq!(content("textures.kept"), b"mine as well");
    assert_eq!(content("textures.kept.kept/mine.dds"), b"mine");
    assert!(!super::there(&fs, Path::new("/mods/lod.lodwright-old")));
}
