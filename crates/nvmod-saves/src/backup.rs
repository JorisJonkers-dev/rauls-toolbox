// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-saves
//! `saves backup` and `saves restore`: real copies of the active save folder under
//! `.nvmod/saves-backup/<UTC time>/files/` with `manifest.json` (size and SHA-256 of every file). A restore
//! verifies the backup first, takes a backup of the current folder, and never deletes a file the backup lacks.

use crate::{Env, Error, Location, copy_atomic, hash_file, io, is_missing, is_save};
use nvbase_files::{Atomic, FileSystem, Kind, remove_tree};
use nvbase_paths::RelPath;
use nvmod_backup::clock;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const SCHEMA: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct FileEntry {
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Manifest {
    pub schema_version: u32,
    pub id: String,
    pub profile: String,
    pub source: String,
    pub created: String,
    pub created_unix: i64,
    pub files: Vec<FileEntry>,
}

/// What `backup` made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BackupReport {
    /// The backup id (its folder name).
    pub id: String,
    /// The folder of the backup.
    pub dir: String,
    /// Files copied.
    pub files: usize,
    /// Bytes copied.
    pub bytes: u64,
    /// Symbolic links that were not followed or copied.
    pub skipped_links: usize,
}

/// One backup of the saves, as its manifest says it. Its files are not compared with that here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeptBackup {
    /// The backup id (its folder name), which `restore` takes.
    pub id: String,
    /// When it was made, Unix seconds. `None` when the manifest cannot be read.
    pub created_unix: Option<i64>,
    /// The saves in it, without their co-saves.
    pub saves: usize,
    /// All files in it.
    pub files: usize,
    /// Their size in bytes.
    pub bytes: u64,
    /// Why it cannot be restored: its manifest cannot be read.
    pub problem: Option<String>,
}

/// What `restore` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RestoreReport {
    /// The backup restored.
    pub restored: String,
    /// The backup of the folder as it was before (restore it to undo); `None` when the folder was empty.
    pub pre_restore: Option<String>,
    /// Files written.
    pub files: usize,
    /// Files in the folder that the backup does not have; they were left alone.
    pub kept_extra: Vec<String>,
}

/// A name that is a leftover of an interrupted copy, not a save: a backup never takes it.
fn is_temporary(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("tmp") || e.eq_ignore_ascii_case("nvmod-tmp"))
}

/// The files below `dir` as `(path with /, source)`, sorted, and how many links were passed over. A folder that is
/// not there has none.
///
/// # Errors
/// The folder, or one below it, cannot be read whole: what it holds is then not known.
fn walk(fs: &dyn FileSystem, dir: &Path) -> Result<(Vec<(String, PathBuf)>, usize), String> {
    fn visit(
        fs: &dyn FileSystem,
        dir: &Path,
        prefix: &str,
        out: &mut Vec<(String, PathBuf)>,
        links: &mut usize,
    ) -> Result<(), String> {
        for entry in fs.list(dir).map_err(|e| io(dir, &e))? {
            let entry = entry.map_err(|e| io(dir, &e))?;
            let name = format!("{prefix}{}", entry.name.to_string_lossy());
            match entry.kind {
                Kind::Symlink => *links += 1,
                Kind::Dir => {
                    visit(fs, &dir.join(&entry.name), &format!("{name}/"), out, links)?;
                }
                Kind::File if !is_temporary(&name) => out.push((name, dir.join(&entry.name))),
                Kind::File | Kind::Other => {}
            }
        }
        Ok(())
    }
    let (mut out, mut links) = (Vec::new(), 0);
    if !is_missing(fs, dir) {
        visit(fs, dir, "", &mut out, &mut links)?;
    }
    out.sort();
    Ok((out, links))
}

/// The id for a backup made at a time whose text is `base`: `base`, or `base-02`, `base-03`... when `taken`.
fn next_id(base: &str, taken: impl Fn(&str) -> bool) -> String {
    let mut id = base.to_owned();
    let mut n = 1;
    while taken(&id) {
        n += 1;
        id = format!("{base}-{n:02}");
    }
    id
}

/// The newest of the backup ids: the last by name (the ids start with the time), hidden names not counted.
fn newest(mut ids: Vec<String>) -> Option<String> {
    ids.retain(|n| !n.starts_with('.'));
    ids.sort();
    ids.pop()
}

/// The id to restore: `latest` is the newest there is.
fn resolve_id(
    wanted: &str,
    newest: impl FnOnce() -> Result<Option<String>, Error>,
) -> Result<String, Error> {
    let id = if wanted == "latest" {
        newest()?.ok_or_else(|| Error::Refused("there is no save backup yet".to_owned()))?
    } else {
        wanted.to_owned()
    };
    if id.is_empty() || id.contains(['/', '\\']) || id.starts_with('.') {
        return Err(Error::Refused(format!("`{id}` is not a backup id")));
    }
    Ok(id)
}

/// The manifest of a backup must be of this nvmod's schema and of the profile that restores it.
fn check_manifest(manifest: &Manifest, id: &str, profile: &str) -> Result<(), Error> {
    if manifest.profile != profile {
        return Err(Error::Refused(format!(
            "the backup `{id}` is of profile `{}`, not `{profile}`",
            manifest.profile
        )));
    }
    Ok(())
}

/// A manifest entry must name a file below the backup folder, in clean form.
fn check_entry_path(entry: &FileEntry) -> Result<(), Error> {
    if RelPath::is_clean(&entry.path) {
        Ok(())
    } else {
        Err(Error::Corrupt(format!(
            "`{}` leaves the backup folder",
            entry.path
        )))
    }
}

/// The file found for a manifest entry must be as large as it says and hash as it says.
fn check_entry_content(
    entry: &FileEntry,
    found: Result<(u64, String), String>,
) -> Result<(), Error> {
    let (size, sha) = found.map_err(|why| Error::Corrupt(format!("{}: {why}", entry.path)))?;
    if size != entry.size || sha != entry.sha256 {
        return Err(Error::Corrupt(format!(
            "{} does not match its hash",
            entry.path
        )));
    }
    Ok(())
}

/// The names in `current` that the manifest has no entry for, in the order of `current`.
fn kept_extra(current: &[(String, PathBuf)], manifest: &Manifest) -> Vec<String> {
    let known: BTreeSet<&str> = manifest.files.iter().map(|f| f.path.as_str()).collect();
    current
        .iter()
        .map(|(name, _)| name.clone())
        .filter(|name| !known.contains(name.as_str()))
        .collect()
}

fn read_manifest(fs: &dyn FileSystem, dir: &Path) -> Result<Manifest, Error> {
    let path = dir.join("manifest.json");
    let bytes = fs.read(&path).map_err(|e| Error::Corrupt(io(&path, &e)))?;
    let manifest: Manifest = serde_json::from_slice(&bytes)
        .map_err(|e| Error::Corrupt(format!("{}: {e}", path.display())))?;
    if manifest.schema_version != SCHEMA {
        return Err(Error::Refused(format!(
            "{} is schema {}, this nvmod reads {SCHEMA}",
            path.display(),
            manifest.schema_version
        )));
    }
    Ok(manifest)
}

/// The ids of the backups under `root`: the folders that hold a manifest (none when `root` is not there).
fn backup_ids(fs: &dyn FileSystem, root: &Path) -> Result<Vec<String>, Error> {
    if is_missing(fs, root) {
        return Ok(Vec::new());
    }
    let unreadable = |e: std::io::Error| Error::Refused(io(root, &e));
    let mut ids = Vec::new();
    for entry in fs.list(root).map_err(unreadable)? {
        let name = entry.map_err(unreadable)?.name;
        let manifest = root.join(&name).join("manifest.json");
        match fs.stat(&manifest) {
            Ok(m) if m.kind == Kind::File => ids.push(name.to_string_lossy().into_owned()),
            Ok(_) => {}
            // A folder without a manifest, or a file that lies between the backups.
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {}
            // A backup that may be the newest one must not be passed over.
            Err(e) => return Err(Error::Refused(io(&manifest, &e))),
        }
    }
    Ok(ids)
}

/// The backups under `root` that are of `profile`, the newest first. One whose manifest cannot be read is listed with
/// the reason, because nobody can say whose it is.
///
/// # Errors
/// `Refused` when `root` is there and cannot be read whole.
pub(crate) fn kept_on(
    fs: &dyn FileSystem,
    root: &Path,
    profile: &str,
) -> Result<Vec<KeptBackup>, Error> {
    let mut ids = backup_ids(fs, root)?;
    ids.retain(|id| !id.starts_with('.'));
    ids.sort_unstable_by(|a, b| b.cmp(a));
    let kept = ids.into_iter().filter_map(|id| {
        let manifest = match read_manifest(fs, &root.join(&id)) {
            Ok(manifest) if manifest.profile == profile => manifest,
            Ok(_) => return None,
            Err(Error::Refused(why) | Error::Corrupt(why) | Error::Failed(why)) => {
                return Some(KeptBackup {
                    id,
                    created_unix: None,
                    saves: 0,
                    files: 0,
                    bytes: 0,
                    problem: Some(why),
                });
            }
        };
        Some(KeptBackup {
            id,
            created_unix: Some(manifest.created_unix),
            saves: manifest
                .files
                .iter()
                .filter(|f| is_save(Path::new(&f.path)))
                .count(),
            files: manifest.files.len(),
            bytes: manifest.files.iter().map(|f| f.size).sum(),
            problem: None,
        })
    });
    Ok(kept.collect())
}

/// Copy the save folder of `location` into a new backup under `root`.
///
/// # Errors
/// `Refused` when the save folder is not there or cannot be read whole; `Failed` when a copy fails (the partial
/// backup is removed).
pub(crate) fn backup_on(
    env: &Env<'_>,
    root: &Path,
    profile: &str,
    location: &Location,
    now: i64,
) -> Result<BackupReport, Error> {
    let _alone = env.alone_if_there(&location.dir)?;
    backup_held(env, root, profile, location, now)
}

/// [`backup_on`] for a caller that has the save folder for itself.
fn backup_held(
    env: &Env<'_>,
    root: &Path,
    profile: &str,
    location: &Location,
    now: i64,
) -> Result<BackupReport, Error> {
    let fs = env.fs;
    if !fs.stat(&location.dir).is_ok_and(|m| m.kind == Kind::Dir) {
        return Err(Error::Refused(format!(
            "there is no save folder at {}",
            location.dir.display()
        )));
    }
    let (found, links) = walk(fs, &location.dir).map_err(|why| {
        Error::Refused(format!(
            "{why}; the save folder cannot be read whole, so no backup was made"
        ))
    })?;
    if let Some((bad, _)) = found.iter().find(|(name, _)| !RelPath::is_clean(name)) {
        return Err(Error::Refused(format!(
            "the file `{bad}` has a name a backup cannot hold (a `:`, a `\\`, a control character or a Windows device name); rename it first"
        )));
    }
    fs.create_dir_all(root)
        .map_err(|e| Error::Failed(io(root, &e)))?;
    let id = next_id(&clock::format_utc(now), |id| {
        fs.lstat(&root.join(id)).is_ok()
    });
    let partial = root.join(format!(".{id}.partial"));
    let _ = remove_tree(fs, &partial);
    let built = (|| -> Result<(Manifest, u64), String> {
        let mut entries = Vec::new();
        let mut bytes = 0;
        for (relative, source) in &found {
            (env.step)("saves-backup")?;
            let (size, sha256) = copy_atomic(fs, source, &partial.join("files").join(relative))?;
            bytes += size;
            entries.push(FileEntry {
                path: relative.clone(),
                size,
                sha256,
            });
        }
        let manifest = Manifest {
            schema_version: SCHEMA,
            id: id.clone(),
            profile: profile.to_owned(),
            source: location.dir.display().to_string(),
            created: clock::format_utc(now),
            created_unix: now,
            files: entries,
        };
        fs.create_dir_all(&partial).map_err(|e| io(&partial, &e))?;
        let text = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
        Atomic::new()
            .write(fs, &partial.join("manifest.json"), text.as_bytes())
            .map_err(|e| io(e.path(), e.io()))?;
        fs.rename(&partial, &root.join(&id))
            .map_err(|e| io(&partial, &e))?;
        Ok((manifest, bytes))
    })();
    match built {
        Ok((manifest, bytes)) => Ok(BackupReport {
            dir: root.join(&id).display().to_string(),
            id,
            files: manifest.files.len(),
            bytes,
            skipped_links: links,
        }),
        Err(why) => {
            let _ = remove_tree(fs, &partial);
            let _ = fs.remove_dir(root);
            Err(Error::Failed(why))
        }
    }
}

/// Finds the backup `id` (or `latest`) of `root` for `profile`: its id, its folder and its manifest. It writes nothing,
/// and it does not compare the files with the manifest.
///
/// # Errors
/// `Refused` for an unknown id or another profile's backup; `Corrupt` for a manifest that cannot be read.
pub(crate) fn find_on(
    fs: &dyn FileSystem,
    root: &Path,
    profile: &str,
    id: &str,
) -> Result<(String, PathBuf, Manifest), Error> {
    let id = resolve_id(id, || backup_ids(fs, root).map(newest))?;
    let dir = root.join(&id);
    if !fs.stat(&dir).is_ok_and(|m| m.kind == Kind::Dir) {
        return Err(Error::Refused(format!("there is no save backup `{id}`")));
    }
    let manifest = read_manifest(fs, &dir)?;
    check_manifest(&manifest, &id, profile)?;
    Ok((id, dir, manifest))
}

/// Put the backup `id` (or `latest`) of `root` back into the save folder of `location`.
///
/// The order: find and verify the backup (`Corrupt` on any mismatch, nothing changes), refuse while the game
/// runs, back up the folder as it is, write each file (a temporary file and a rename). A file the backup lacks is
/// kept.
///
/// # Errors
/// `Refused` for an unknown id, another profile's backup, a running game or a save folder that cannot be read whole
/// (it could not be backed up first); `Corrupt` for a damaged backup; `Failed` when a write fails (the earlier backup
/// of the folder is the way back).
pub(crate) fn restore_on(
    env: &Env<'_>,
    root: &Path,
    profile: &str,
    location: &Location,
    id: &str,
    now: i64,
) -> Result<RestoreReport, Error> {
    let fs = env.fs;
    let (id, dir, manifest) = find_on(fs, root, profile, id)?;
    for f in &manifest.files {
        check_entry_path(f)?;
        check_entry_content(f, hash_file(fs, &dir.join("files").join(&f.path)))?;
    }
    if let Some(name) = (env.running)() {
        return Err(Error::Refused(format!(
            "the game is running (`{name}`); close it first"
        )));
    }
    let _alone = (env.alone)(&location.dir)?;
    let (current, _) = walk(fs, &location.dir).map_err(|why| {
        Error::Refused(format!(
            "{why}; the save folder cannot be read whole, so it cannot be backed up first and nothing was restored"
        ))
    })?;
    let pre_restore = if current.is_empty() {
        None
    } else {
        Some(backup_held(env, root, profile, location, now)?.id)
    };
    for f in &manifest.files {
        (env.step)("saves-restore").map_err(Error::Failed)?;
        let (_, sha) = copy_atomic(
            fs,
            &dir.join("files").join(&f.path),
            &location.dir.join(&f.path),
        )
        .map_err(Error::Failed)?;
        if sha != f.sha256 {
            return Err(Error::Failed(format!("{} was written wrongly", f.path)));
        }
    }
    Ok(RestoreReport {
        restored: id,
        pre_restore,
        files: manifest.files.len(),
        kept_extra: kept_extra(&current, &manifest),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{at, env, no_game, ok_step, same};
    use nvbase_files::{MemFs, Op};

    const NOW: i64 = 1_794_657_600;
    const ROOT: &str = "/i/.nvmod/saves-backup";

    fn id_now() -> String {
        clock::format_utc(NOW)
    }

    fn entry(path: &str, bytes: &[u8]) -> FileEntry {
        FileEntry {
            path: path.to_owned(),
            size: bytes.len() as u64,
            sha256: nvbase_digest::Sha256::of(bytes).to_hex(),
        }
    }

    fn manifest(profile: &str, files: Vec<FileEntry>) -> Manifest {
        Manifest {
            schema_version: SCHEMA,
            id: "x".to_owned(),
            profile: profile.to_owned(),
            source: "/s".to_owned(),
            created: "c".to_owned(),
            created_unix: 1,
            files,
        }
    }

    /// A backup `id` of `profile` holding `files`, as `backup` lays it out.
    fn with_backup(fs: MemFs, id: &str, profile: &str, files: &[(&str, &[u8])]) -> MemFs {
        let mut fs = fs;
        for (name, bytes) in files {
            fs = fs.file_bytes(format!("{ROOT}/{id}/files/{name}"), *bytes);
        }
        let m = manifest(profile, files.iter().map(|(n, b)| entry(n, b)).collect());
        fs.file_bytes(
            format!("{ROOT}/{id}/manifest.json"),
            serde_json::to_vec(&m).unwrap(),
        )
    }

    fn run_backup(fs: &MemFs) -> Result<BackupReport, Error> {
        backup_on(&env(fs), Path::new(ROOT), "A", &at("/s"), NOW)
    }

    fn run_restore(fs: &MemFs, id: &str) -> Result<RestoreReport, Error> {
        restore_on(&env(fs), Path::new(ROOT), "A", &at("/s"), id, NOW)
    }

    fn refused(r: Result<impl std::fmt::Debug, Error>) -> String {
        match r {
            Err(Error::Refused(why)) => why,
            other => panic!("not refused: {other:?}"),
        }
    }

    fn corrupt(r: Result<impl std::fmt::Debug, Error>) -> String {
        match r {
            Err(Error::Corrupt(why)) => why,
            other => panic!("not corrupt: {other:?}"),
        }
    }

    #[test]
    fn leftovers_of_an_interrupted_copy_are_not_saves() {
        for name in ["a.fos.nvmod-tmp", "a.fos.7-1.tmp", "x.TMP", "d/x.tmp"] {
            assert!(is_temporary(name), "{name}");
        }
        for name in ["a.fos", "a.nvse", "tmp", "a.tmpx", "tmp/a.fos"] {
            assert!(!is_temporary(name), "{name}");
        }
    }

    #[test]
    fn the_walk_lists_files_below_the_folder_sorted_with_slashes_and_counts_links() {
        let fs = MemFs::new()
            .file("/s/b.fos", 1)
            .file("/s/a/c.fos", 1)
            .file("/s/a/d/e.nvse", 1)
            .file("/s/gone.fos.tmp", 1)
            .file("/s/old.nvmod-tmp", 1)
            .link("/s/l.fos", "/s/b.fos")
            .link("/s/a/l2", "/s/a")
            .other("/s/sock");
        let (found, links) = walk(&fs, Path::new("/s")).unwrap();
        let names: Vec<&str> = found.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["a/c.fos", "a/d/e.nvse", "b.fos"]);
        assert_eq!(found[0].1, Path::new("/s/a/c.fos"));
        assert_eq!(links, 2);
    }

    #[test]
    fn the_walk_of_a_missing_folder_finds_nothing() {
        assert_eq!(
            walk(&MemFs::new(), Path::new("/none")).unwrap(),
            (Vec::new(), 0)
        );
    }

    #[test]
    fn the_first_backup_of_a_second_has_the_plain_id_and_the_next_ones_a_number() {
        assert_eq!(next_id("T", |_| false), "T");
        assert_eq!(next_id("T", |id| id == "T"), "T-02");
        assert_eq!(next_id("T", |id| id == "T" || id == "T-02"), "T-03");
        assert_eq!(next_id("T", |id| id != "T-10"), "T-10");
    }

    #[test]
    fn the_newest_backup_is_the_last_by_name_and_hidden_names_do_not_count() {
        let ids = [
            "20260101T000000Z",
            ".20270101T000000Z.partial",
            "20260101T000000Z-02",
            "20250101T000000Z",
        ];
        assert_eq!(
            newest(ids.iter().map(ToString::to_string).collect()).as_deref(),
            Some("20260101T000000Z-02")
        );
        assert_eq!(newest(vec![".x".to_owned()]), None);
        assert_eq!(newest(Vec::new()), None);
    }

    #[test]
    fn the_backups_of_a_profile_are_listed_the_newest_first_with_what_they_hold() {
        let older = [("Save 1.fos", &b"one"[..])];
        let newer = [
            ("Save 1.fos", &b"one"[..]),
            ("Save 1.nvse", b"with it"),
            ("SAVE 2.FOS", b"two"),
        ];
        let fs = with_backup(MemFs::new(), "20240101T000000Z", "Default", &older);
        let fs = with_backup(fs, "20240102T000000Z", "Default", &newer);
        let fs = with_backup(fs, "20240103T000000Z", "Other", &older)
            .file(format!("{ROOT}/20240101T120000Z/manifest.json"), 1)
            .file(format!("{ROOT}/.20240104T000000Z.partial/manifest.json"), 1)
            .file(format!("{ROOT}/notes.txt"), 1);
        let kept = kept_on(&fs, Path::new(ROOT), "Default").unwrap();
        let ids: Vec<&str> = kept.iter().map(|one| one.id.as_str()).collect();
        assert_eq!(
            ids,
            ["20240102T000000Z", "20240101T120000Z", "20240101T000000Z"]
        );
        assert_eq!((kept[0].saves, kept[0].files, kept[0].bytes), (2, 3, 13));
        assert_eq!(kept[0].problem, None);
        assert!(kept[0].created_unix.is_some());
        // Nobody can say whose this one is, and it stands in the way of `latest`, so it is shown.
        assert!(
            kept[1]
                .problem
                .as_ref()
                .is_some_and(|why| why.contains("manifest.json"))
        );
        assert_eq!(kept[1].created_unix, None);
        assert_eq!(
            kept_on(&MemFs::new(), Path::new(ROOT), "Default").unwrap(),
            []
        );
    }

    #[test]
    fn latest_is_the_newest_and_says_so_when_there_is_none() {
        assert_eq!(
            resolve_id("latest", || Ok(Some("N".to_owned()))).unwrap(),
            "N"
        );
        assert_eq!(
            refused(resolve_id("latest", || Ok(None))),
            "there is no save backup yet"
        );
    }

    #[test]
    fn a_named_id_is_taken_as_it_is_and_the_newest_is_not_asked_for() {
        assert_eq!(resolve_id("X", || panic!("asked")).unwrap(), "X");
    }

    #[test]
    fn an_id_that_is_a_path_or_hidden_or_empty_is_not_a_backup_id() {
        for id in ["", "../x", "a/b", "a\\b", ".hidden", ".."] {
            let why = refused(resolve_id(id, || Ok(None)));
            assert!(why.contains("is not a backup id"), "{id}: {why}");
        }
    }

    #[test]
    fn the_newest_backup_is_checked_for_a_good_id_too() {
        assert!(resolve_id("latest", || Ok(Some(".bad".to_owned()))).is_err());
    }

    #[test]
    fn a_backup_of_another_profile_is_refused_naming_both() {
        let why = refused(check_manifest(&manifest("B", vec![]), "ID", "A"));
        assert!(
            why.contains("`ID`") && why.contains("`B`") && why.contains("`A`"),
            "{why}"
        );
        assert!(check_manifest(&manifest("A", vec![]), "ID", "A").is_ok());
    }

    #[test]
    fn a_manifest_path_that_is_not_clean_is_corrupt() {
        for path in [
            "", "/a", "../a", "a/../b", "a\\b", "c:/a", "a//b", "./a", "con",
        ] {
            let why = corrupt(check_entry_path(&entry(path, b"")));
            assert!(why.contains("leaves the backup folder"), "{path}: {why}");
        }
        assert!(check_entry_path(&entry("a/b c.fos", b"")).is_ok());
    }

    #[test]
    fn a_file_with_the_size_and_hash_the_manifest_says_is_good() {
        let e = entry("a", b"abc");
        assert!(check_entry_content(&e, Ok((3, e.sha256.clone()))).is_ok());
    }

    #[test]
    fn a_file_with_another_size_or_another_hash_does_not_match() {
        let e = entry("a", b"abc");
        for found in [
            (4, e.sha256.clone()),
            (3, "0".repeat(64)),
            (0, String::new()),
        ] {
            let why = corrupt(check_entry_content(&e, Ok(found)));
            assert_eq!(why, "a does not match its hash");
        }
    }

    #[test]
    fn a_file_that_cannot_be_read_is_corrupt_and_the_reason_is_kept() {
        let why = corrupt(check_entry_content(
            &entry("a", b""),
            Err("boom".to_owned()),
        ));
        assert_eq!(why, "a: boom");
    }

    #[test]
    fn what_the_folder_has_and_the_backup_lacks_is_kept_extra_in_the_folders_order() {
        let current: Vec<(String, PathBuf)> = ["z", "a", "m"]
            .iter()
            .map(|n| ((*n).to_owned(), PathBuf::from(n)))
            .collect();
        let m = manifest("A", vec![entry("a", b""), entry("q", b"")]);
        assert_eq!(kept_extra(&current, &m), ["z", "m"]);
        assert_eq!(kept_extra(&[], &m), Vec::<String>::new());
    }

    #[test]
    fn a_manifest_that_is_missing_or_not_json_is_corrupt() {
        let fs = MemFs::new().file_bytes("/b/manifest.json", "{ nope");
        // The manifest path is shown with `Path::display`, so it is built with `join`, not written with `/`.
        let manifest_of = |dir: &str| Path::new(dir).join("manifest.json").display().to_string();
        assert!(
            corrupt(read_manifest(&fs, Path::new("/none")))
                .starts_with(&format!("{}: ", manifest_of("/none")))
        );
        assert!(corrupt(read_manifest(&fs, Path::new("/b"))).contains(&manifest_of("/b")));
    }

    #[test]
    fn a_manifest_of_another_schema_is_refused_with_both_numbers() {
        let mut m = manifest("A", vec![]);
        m.schema_version = 9;
        let fs = MemFs::new().file_bytes("/b/manifest.json", serde_json::to_vec(&m).unwrap());
        let why = refused(read_manifest(&fs, Path::new("/b")));
        assert!(why.contains("schema 9") && why.contains("reads 1"), "{why}");
    }

    #[test]
    fn a_manifest_reads_back_what_was_written() {
        let m = manifest("A", vec![entry("a", b"x")]);
        let fs = MemFs::new().file_bytes("/b/manifest.json", serde_json::to_vec(&m).unwrap());
        assert_eq!(read_manifest(&fs, Path::new("/b")).unwrap(), m);
    }

    #[test]
    fn only_folders_with_a_manifest_file_are_backups() {
        let fs = MemFs::new()
            .file("/r/ok/manifest.json", 1)
            .file("/r/nomanifest/files/a", 1)
            .dir("/r/dirmanifest/manifest.json")
            .file("/r/loose", 1);
        assert_eq!(backup_ids(&fs, Path::new("/r")).unwrap(), ["ok"]);
        assert_eq!(
            backup_ids(&fs, Path::new("/none")).unwrap(),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_backup_of_a_folder_that_is_not_there_is_refused_and_makes_nothing() {
        let fs = MemFs::new();
        let why = refused(run_backup(&fs));
        assert_eq!(why, "there is no save folder at /s");
        assert_eq!(fs.paths(), Vec::<PathBuf>::new());
    }

    #[test]
    fn a_save_folder_that_is_a_file_is_refused() {
        let fs = MemFs::new().file("/s", 1);
        assert!(refused(run_backup(&fs)).contains("no save folder"));
    }

    #[test]
    fn a_save_with_a_name_a_restore_would_refuse_stops_the_backup_before_anything_is_made() {
        let mut bad = vec!["nul.fos", "a/CON.fos", "a:b.fos", "bell\u{7}.fos"];
        // On Windows a `\` is a separator, so `back\slash.fos` there is a folder `back` holding `slash.fos`, a
        // good name that is backed up. A file name cannot hold a `\` there, so this case exists on Unix only.
        if cfg!(unix) {
            bad.push("back\\slash.fos");
        }
        for bad in bad {
            let fs = MemFs::new()
                .file_bytes("/s/fine.fos", "1")
                .file_bytes(format!("/s/{bad}"), "2");
            let why = refused(run_backup(&fs));
            assert!(
                why.contains(bad) && why.contains("rename it first"),
                "{bad}: {why}"
            );
            assert_eq!(fs.paths().len(), 2, "{bad}");
        }
    }

    #[test]
    fn a_backup_copies_every_file_with_a_manifest_and_leaves_no_partial_folder() {
        let fs = MemFs::new()
            .file_bytes("/s/b.fos", "bb")
            .file_bytes("/s/a/c.nvse", "c")
            .link("/s/l", "/s/b.fos");
        let report = run_backup(&fs).unwrap();
        let id = id_now();
        assert_eq!(
            report,
            BackupReport {
                id: id.clone(),
                dir: Path::new(ROOT).join(&id).display().to_string(),
                files: 2,
                bytes: 3,
                skipped_links: 1
            }
        );
        assert_eq!(
            fs.content(format!("{ROOT}/{id}/files/a/c.nvse")).unwrap(),
            b"c"
        );
        let m = read_manifest(&fs, &Path::new(ROOT).join(&id)).unwrap();
        assert_eq!(m.profile, "A");
        assert_eq!(m.source, "/s");
        assert_eq!(m.created_unix, NOW);
        assert_eq!(m.created, id);
        assert_eq!(m.files, [entry("a/c.nvse", b"c"), entry("b.fos", b"bb")]);
        assert!(
            fs.paths()
                .iter()
                .all(|p| !p.to_string_lossy().contains("partial"))
        );
    }

    #[test]
    fn a_backup_of_an_empty_folder_is_a_backup_with_no_files() {
        let fs = MemFs::new().dir("/s");
        let report = run_backup(&fs).unwrap();
        assert_eq!((report.files, report.bytes), (0, 0));
        assert_eq!(
            read_manifest(&fs, &Path::new(ROOT).join(&report.id))
                .unwrap()
                .files,
            []
        );
    }

    #[test]
    fn two_backups_in_the_same_second_get_different_ids() {
        let fs = MemFs::new().file_bytes("/s/a.fos", "a");
        let first = run_backup(&fs).unwrap().id;
        let second = run_backup(&fs).unwrap().id;
        assert_eq!(second, format!("{first}-02"));
        assert_eq!(backup_ids(&fs, Path::new(ROOT)).unwrap().len(), 2);
    }

    #[test]
    fn a_stale_partial_folder_of_the_same_id_is_cleared_first() {
        let id = id_now();
        let fs = MemFs::new()
            .file_bytes("/s/a.fos", "a")
            .file_bytes(format!("{ROOT}/.{id}.partial/files/stale"), "x");
        run_backup(&fs).unwrap();
        assert!(fs.content(format!("{ROOT}/{id}/files/stale")).is_none());
        assert!(fs.content(format!("{ROOT}/{id}/files/a.fos")).is_some());
    }

    #[test]
    fn a_copy_that_fails_removes_the_partial_backup_and_the_empty_backup_folder() {
        let id = id_now();
        let fs = MemFs::new()
            .file_bytes("/s/a.fos", "a")
            .file_bytes("/s/b.fos", "b")
            .fail(Op::Rename, format!("{ROOT}/.{id}.partial/files/b.fos"));
        let Err(Error::Failed(why)) = run_backup(&fs) else {
            panic!("not failed");
        };
        assert!(why.contains("b.fos"), "{why}");
        assert_eq!(
            fs.paths()
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect::<Vec<_>>(),
            ["/s/a.fos", "/s/b.fos"]
        );
    }

    #[test]
    fn a_failed_backup_keeps_the_earlier_backups() {
        let id = id_now();
        let fs = with_backup(MemFs::new(), "old", "A", &[("a", b"a")])
            .file_bytes("/s/a.fos", "a")
            .fail(Op::Rename, format!("{ROOT}/.{id}.partial/files/a.fos"));
        assert!(run_backup(&fs).is_err());
        assert_eq!(backup_ids(&fs, Path::new(ROOT)).unwrap(), ["old"]);
    }

    /// A save folder with one save and one more in a folder below it.
    fn two_levels() -> MemFs {
        MemFs::new()
            .file_bytes("/s/a.fos", "new")
            .file_bytes("/s/old/b.fos", "b")
    }

    #[test]
    fn a_save_folder_that_cannot_be_read_whole_gives_no_backup_that_looks_whole() {
        let old = Path::new("/s").join("old");
        for (fs, named) in [
            (two_levels().unreadable("/s"), Path::new("/s")),
            (two_levels().unreadable("/s/old"), old.as_path()),
            (two_levels().bad_entry("/s/old/b.fos"), old.as_path()),
        ] {
            let why = refused(run_backup(&fs));
            assert!(why.starts_with(&format!("{}: ", named.display())), "{why}");
            assert_eq!(
                backup_ids(&fs, Path::new(ROOT)).unwrap(),
                Vec::<String>::new()
            );
        }
        assert_eq!(run_backup(&two_levels()).unwrap().files, 2);
    }

    #[test]
    fn a_restore_does_not_write_over_saves_that_it_cannot_back_up() {
        for fs in [
            two_levels().unreadable("/s"),
            two_levels().bad_entry("/s/a.fos"),
        ] {
            let fs = with_backup(fs, "B1", "A", &[("a.fos", b"old")]);
            let why = refused(run_restore(&fs, "B1"));
            assert!(why.contains("nothing was restored"), "{why}");
            assert_eq!(fs.content("/s/a.fos").unwrap(), b"new");
        }
    }

    #[test]
    fn the_newest_backup_is_not_guessed_when_the_backups_cannot_be_listed() {
        for spoil in [
            |fs: MemFs| fs.unreadable(ROOT),
            |fs: MemFs| fs.bad_entry(format!("{ROOT}/B2")),
        ] {
            let fs = with_backup(two_levels(), "B1", "A", &[("a.fos", b"1")]);
            let fs = spoil(with_backup(fs, "B2", "A", &[("a.fos", b"2")]));
            let why = refused(run_restore(&fs, "latest"));
            assert!(why.starts_with(ROOT), "{why}");
            assert_eq!(fs.content("/s/a.fos").unwrap(), b"new");
        }
    }

    #[test]
    fn a_newer_backup_whose_manifest_cannot_be_looked_at_is_not_passed_over() {
        let fs = with_backup(two_levels(), "B1", "A", &[("a.fos", b"1")]);
        // A link that leads to itself: something is there and the system cannot say what.
        let fs = fs.link(format!("{ROOT}/B2/manifest.json"), "manifest.json");
        let why = refused(run_restore(&fs, "latest"));
        let looked_at = Path::new(ROOT).join("B2").join("manifest.json");
        assert!(why.starts_with(&looked_at.display().to_string()), "{why}");
        assert_eq!(fs.content("/s/a.fos").unwrap(), b"new");
        // The one that is named is still restored.
        run_restore(&fs, "B1").unwrap();
        assert_eq!(fs.content("/s/a.fos").unwrap(), b"1");
    }

    #[test]
    fn a_stop_between_files_fails_the_backup_with_the_reason_and_cleans_up() {
        let fs = MemFs::new().file_bytes("/s/a.fos", "a");
        let stop = |step: &str| -> Result<(), String> { Err(format!("stopped at {step}")) };
        let e = Env {
            fs: &fs,
            step: &stop,
            running: &no_game,
            canonical: &same,
            alone: &crate::testing::nobody_else,
        };
        let got = backup_on(&e, Path::new(ROOT), "A", &at("/s"), NOW);
        assert_eq!(
            got,
            Err(Error::Failed("stopped at saves-backup".to_owned()))
        );
        assert_eq!(fs.paths().len(), 1);
    }

    #[test]
    fn a_manifest_that_cannot_be_written_fails_the_backup_and_cleans_up() {
        let id = id_now();
        let fs = MemFs::new()
            .file_bytes("/s/a.fos", "a")
            .fail(Op::Rename, format!("{ROOT}/.{id}.partial/manifest.json"));
        assert!(matches!(run_backup(&fs), Err(Error::Failed(_))));
        assert_eq!(fs.paths().len(), 1);
    }

    #[test]
    fn a_final_rename_that_fails_fails_the_backup_and_cleans_up() {
        let id = id_now();
        let fs = MemFs::new()
            .file_bytes("/s/a.fos", "a")
            .fail(Op::Rename, format!("{ROOT}/{id}"));
        assert!(matches!(run_backup(&fs), Err(Error::Failed(_))));
        assert_eq!(fs.paths().len(), 1);
    }

    #[test]
    fn a_backup_folder_that_cannot_be_made_is_a_failure_naming_it() {
        let fs = MemFs::new().dir("/s").fail(Op::CreateDirAll, ROOT);
        let Err(Error::Failed(why)) = run_backup(&fs) else {
            panic!("not failed");
        };
        assert!(why.starts_with(ROOT), "{why}");
    }

    #[test]
    fn a_restore_puts_the_files_back_and_backs_up_what_was_there() {
        let fs = MemFs::new()
            .file_bytes("/s/a.fos", "one")
            .file_bytes("/s/n/b.nvse", "two");
        let made = run_backup(&fs).unwrap().id;
        fs.remove_file(Path::new("/s/a.fos")).unwrap();
        let fs2 = fs
            .clone()
            .file_bytes("/s/extra.fos", "e")
            .file_bytes("/s/n/b.nvse", "changed");
        let report = restore_on(
            &env(&fs2),
            Path::new(ROOT),
            "A",
            &at("/s"),
            "latest",
            NOW + 5,
        )
        .unwrap();
        assert_eq!(report.restored, made);
        assert_eq!(report.files, 2);
        assert_eq!(report.kept_extra, ["extra.fos"]);
        assert_eq!(fs2.content("/s/a.fos").unwrap(), b"one");
        assert_eq!(fs2.content("/s/n/b.nvse").unwrap(), b"two");
        assert_eq!(fs2.content("/s/extra.fos").unwrap(), b"e");
        let before = report.pre_restore.unwrap();
        assert_ne!(before, made);
        assert_eq!(
            fs2.content(format!("{ROOT}/{before}/files/n/b.nvse"))
                .unwrap(),
            b"changed"
        );
    }

    #[test]
    fn restoring_into_an_empty_folder_makes_no_backup_of_it() {
        let fs = with_backup(MemFs::new(), "B1", "A", &[("a.fos", b"a")]);
        let report = run_restore(&fs, "B1").unwrap();
        assert_eq!(report.pre_restore, None);
        assert_eq!(fs.content("/s/a.fos").unwrap(), b"a");
        assert_eq!(backup_ids(&fs, Path::new(ROOT)).unwrap(), ["B1"]);
    }

    #[test]
    fn restore_names_the_backup_it_found_when_asked_for_the_latest() {
        let fs = with_backup(
            with_backup(MemFs::new(), "B1", "A", &[("a", b"1")]),
            "B2",
            "A",
            &[("a", b"2")],
        );
        let found = |id: &str| find_on(&fs, Path::new(ROOT), "A", id).map(|(id, _, _)| id);
        assert_eq!(found("latest").unwrap(), "B2");
        assert_eq!(found("B1").unwrap(), "B1");
        assert_eq!(
            found("B3").unwrap_err(),
            Error::Refused("there is no save backup `B3`".to_owned())
        );
        assert!(fs.content("/s/a").is_none(), "nothing is written");
        assert_eq!(run_restore(&fs, "latest").unwrap().restored, "B2");
        assert_eq!(fs.content("/s/a").unwrap(), b"2");
    }

    #[test]
    fn restore_refuses_a_backup_that_is_not_there_and_a_bad_id() {
        let fs = MemFs::new();
        assert_eq!(
            refused(run_restore(&fs, "nope")),
            "there is no save backup `nope`"
        );
        assert!(refused(run_restore(&fs, "../x")).contains("not a backup id"));
        assert!(refused(run_restore(&fs, "latest")).contains("no save backup yet"));
    }

    #[test]
    fn restore_refuses_the_backup_of_another_profile() {
        let fs = with_backup(MemFs::new(), "B1", "B", &[("a", b"1")]);
        assert!(refused(run_restore(&fs, "B1")).contains("is of profile `B`"));
        assert!(fs.content("/s/a").is_none());
    }

    #[test]
    fn restore_refuses_a_backup_with_a_foreign_schema() {
        let mut m = manifest("A", vec![]);
        m.schema_version = 2;
        let fs = MemFs::new().file_bytes(
            format!("{ROOT}/B1/manifest.json"),
            serde_json::to_vec(&m).unwrap(),
        );
        assert!(refused(run_restore(&fs, "B1")).contains("schema 2"));
    }

    #[test]
    fn a_backup_whose_file_changed_is_corrupt_and_nothing_is_written() {
        let fs = with_backup(MemFs::new(), "B1", "A", &[("a", b"1"), ("b", b"2")])
            .file_bytes(format!("{ROOT}/B1/files/b"), "X")
            .file_bytes("/s/keep", "k");
        assert_eq!(corrupt(run_restore(&fs, "B1")), "b does not match its hash");
        assert_eq!(fs.content("/s/keep").unwrap(), b"k");
        assert!(fs.content("/s/a").is_none());
        assert_eq!(backup_ids(&fs, Path::new(ROOT)).unwrap(), ["B1"]);
    }

    #[test]
    fn a_backup_with_a_missing_file_is_corrupt() {
        let fs = with_backup(MemFs::new(), "B1", "A", &[("a", b"1")]);
        fs.remove_file(Path::new(&format!("{ROOT}/B1/files/a")))
            .unwrap();
        assert!(corrupt(run_restore(&fs, "B1")).starts_with("a: "));
    }

    #[test]
    fn a_manifest_path_that_leaves_the_folder_is_corrupt_before_anything_is_read() {
        let m = manifest("A", vec![entry("../evil", b"x")]);
        let fs = MemFs::new().file_bytes(
            format!("{ROOT}/B1/manifest.json"),
            serde_json::to_vec(&m).unwrap(),
        );
        assert!(corrupt(run_restore(&fs, "B1")).contains("leaves the backup folder"));
    }

    #[test]
    fn a_running_game_stops_the_restore_before_anything_changes() {
        let fs = with_backup(MemFs::new(), "B1", "A", &[("a", b"1")]).file_bytes("/s/a", "old");
        let running = || Some("game.exe, pid 7".to_owned());
        let e = Env {
            fs: &fs,
            step: &ok_step,
            running: &running,
            canonical: &same,
            alone: &crate::testing::nobody_else,
        };
        let why = refused(restore_on(&e, Path::new(ROOT), "A", &at("/s"), "B1", NOW));
        assert!(
            why.contains("game.exe, pid 7") && why.contains("close it first"),
            "{why}"
        );
        assert_eq!(fs.content("/s/a").unwrap(), b"old");
        assert_eq!(backup_ids(&fs, Path::new(ROOT)).unwrap(), ["B1"]);
    }

    #[test]
    fn a_stop_between_files_fails_the_restore_after_the_folder_was_backed_up() {
        let fs = with_backup(MemFs::new(), "B1", "A", &[("a", b"1")]).file_bytes("/s/a", "old");
        let stop = |step: &str| -> Result<(), String> {
            if step == "saves-restore" {
                Err("stop".to_owned())
            } else {
                Ok(())
            }
        };
        let e = Env {
            fs: &fs,
            step: &stop,
            running: &no_game,
            canonical: &same,
            alone: &crate::testing::nobody_else,
        };
        let got = restore_on(&e, Path::new(ROOT), "A", &at("/s"), "B1", NOW);
        assert_eq!(got, Err(Error::Failed("stop".to_owned())));
        assert_eq!(fs.content("/s/a").unwrap(), b"old");
        assert_eq!(backup_ids(&fs, Path::new(ROOT)).unwrap().len(), 2);
    }

    #[test]
    fn a_write_that_fails_during_restore_is_a_failure_and_the_old_file_stays() {
        let fs = with_backup(MemFs::new(), "B1", "A", &[("a", b"1")])
            .file_bytes("/s/a", "old")
            .fail(Op::Rename, "/s/a");
        assert!(matches!(run_restore(&fs, "B1"), Err(Error::Failed(_))));
        assert_eq!(fs.content("/s/a").unwrap(), b"old");
    }

    #[test]
    fn a_failed_pre_restore_backup_stops_the_restore_before_any_write() {
        let id = id_now();
        let fs = with_backup(MemFs::new(), "B1", "A", &[("a", b"1")])
            .file_bytes("/s/a", "old")
            .fail(Op::Rename, format!("{ROOT}/.{id}.partial/files/a"));
        assert!(matches!(run_restore(&fs, "B1"), Err(Error::Failed(_))));
        assert_eq!(fs.content("/s/a").unwrap(), b"old");
    }

    proptest::proptest! {
        #[test]
        fn backing_up_then_losing_the_folder_then_restoring_gives_the_same_files_back(
            files in proptest::collection::btree_map(
                "[a-z]{1,3}(/[a-z]{1,3}){0,2}\\.(fos|nvse)",
                proptest::collection::vec(proptest::num::u8::ANY, 0..40),
                0..6,
            )
        ) {
            // A name may not be both a file and a folder of another name.
            let names: Vec<&String> = files.keys().collect();
            proptest::prop_assume!(names.iter().all(|a| names.iter().all(|b| !b.starts_with(&format!("{a}/")))));
            let mut fs = MemFs::new().dir("/s");
            for (name, bytes) in &files {
                fs = fs.file_bytes(format!("/s/{name}"), bytes.clone());
            }
            if names.iter().any(|n| !RelPath::is_clean(n)) {
                // A name a restore would refuse is refused by the backup, before it makes anything.
                proptest::prop_assert!(matches!(run_backup(&fs), Err(Error::Refused(_))));
                return Ok(());
            }
            let report = run_backup(&fs).unwrap();
            proptest::prop_assert_eq!(report.files, files.len());
            let empty = MemFs::new().dir("/s");
            let mut lost = empty;
            // Carry the backup over to a folder that lost the saves.
            for p in fs.paths() {
                if p.starts_with(ROOT)
                    && let Some(bytes) = fs.content(&p)
                {
                    lost = lost.file_bytes(&p, bytes);
                }
            }
            let restored = run_restore(&lost, "latest").unwrap();
            proptest::prop_assert_eq!(restored.files, files.len());
            proptest::prop_assert_eq!(restored.kept_extra.len(), 0);
            for (name, bytes) in &files {
                let got = lost.content(format!("/s/{name}"));
                proptest::prop_assert_eq!(got.as_ref(), Some(bytes));
            }
        }
    }
}
