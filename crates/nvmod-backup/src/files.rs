// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-backup
//! Which files a snapshot holds, copying with a hash, and finding what runs in the Instance.

use crate::{Snapshot, clock};
use nvbase_digest::{Sha256, Sha256Hasher};
use nvbase_files::{FileSystem, Kind, OnError, Walk};
use nvbase_process::{HostProcesses, PidCheck, ProcessCheck, ProcessSource};
use std::fs;
use std::io::{Read, Write};
use std::path::Path;

/// The text lists MO2 keeps per profile and snapshots cover.
const LISTS: [&str; 5] = [
    "modlist.txt",
    "plugins.txt",
    "loadorder.txt",
    "lockedorder.txt",
    "archives.txt",
];

/// Largest single list or INI a snapshot takes, so a snapshot stays small.
const MAX_FILE: u64 = 16 * 1024 * 1024;

/// Whether a top-level file of a profile folder belongs in a snapshot: the text lists, `profile.json`, and every
/// `.ini` (the game INIs and `settings.ini`).
#[must_use]
pub fn tracked(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    LISTS.contains(&lower.as_str())
        || lower == "profile.json"
        || Path::new(&lower).extension().is_some_and(|e| e == "ini")
}

/// A path in a manifest that is absolute, leaves the snapshot folder, or is not in the clean form a manifest
/// stores (`nvbase_paths::RelPath::is_clean`).
pub(crate) fn unsafe_path(path: &str) -> bool {
    !nvbase_paths::RelPath::is_clean(path)
}

/// The files to copy, `(relative path with /, source)`, sorted. Symbolic links and other non-files are never
/// followed: a tracked name that is not a regular file is refused. So is a folder that cannot be read whole: a
/// snapshot that lacks a file and does not say so would be trusted when it is needed.
pub(crate) fn collect(
    fs: &dyn FileSystem,
    profile_dir: &Path,
    with_saves: bool,
) -> Result<Vec<(String, std::path::PathBuf)>, String> {
    let unreadable = |e: std::io::Error| format!("{}: {e}", profile_dir.display());
    let mut out = Vec::new();
    for entry in fs.list(profile_dir).map_err(unreadable)? {
        let entry = entry.map_err(unreadable)?;
        let name = entry.name.to_string_lossy().into_owned();
        if !tracked(&name) {
            continue;
        }
        if entry.kind != Kind::File {
            return Err(format!(
                "`{name}` is not a regular file; a snapshot never follows links"
            ));
        }
        if entry.len > MAX_FILE {
            return Err(format!(
                "`{name}` is larger than {MAX_FILE} bytes; a snapshot holds text and INIs only"
            ));
        }
        out.push((name, profile_dir.join(&entry.name)));
    }
    if with_saves {
        walk_saves(fs, &profile_dir.join("saves"), "saves", &mut out)?;
    }
    out.sort();
    Ok(out)
}

/// The files below `dir`, named `prefix/…`, none when there is no such folder. Links and special files are passed
/// over, never followed. A folder that cannot be read, or that is nested too deep to walk, is an error.
fn walk_saves(
    fs: &dyn FileSystem,
    dir: &Path,
    prefix: &str,
    out: &mut Vec<(String, std::path::PathBuf)>,
) -> Result<(), String> {
    match fs.stat(dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("{}: {e}", dir.display())),
        Ok(_) => {}
    }
    let walked = Walk::new()
        .on_error(OnError::Fail)
        .run(fs, dir)
        .map_err(|e| e.to_string())?;
    if walked.truncated {
        return Err(format!(
            "{}: the folders are nested too deep for a snapshot",
            dir.display()
        ));
    }
    out.extend(
        walked
            .files
            .into_iter()
            .map(|f| (format!("{prefix}/{}", f.rel), f.path)),
    );
    Ok(())
}

/// Copy `from` to `to` (a real copy) and return its size and SHA-256.
pub(crate) fn copy_hashed(from: &Path, to: &Path) -> Result<(u64, String), String> {
    let mut source = fs::File::open(from).map_err(|e| format!("{}: {e}", from.display()))?;
    let mut target = fs::File::create(to).map_err(|e| format!("{}: {e}", to.display()))?;
    let mut hasher = Sha256Hasher::new();
    let mut buffer = vec![0u8; 64 * 1024];
    let mut size = 0u64;
    loop {
        let n = source
            .read(&mut buffer)
            .map_err(|e| format!("{}: {e}", from.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
        target
            .write_all(&buffer[..n])
            .map_err(|e| format!("{}: {e}", to.display()))?;
        size += n as u64;
    }
    target
        .sync_all()
        .map_err(|e| format!("{}: {e}", to.display()))?;
    Ok((size, hasher.finish().to_hex()))
}

/// The size and SHA-256 of a file.
pub(crate) fn hash(path: &Path) -> Result<(u64, String), String> {
    let file = fs::File::open(path).map_err(|e| e.to_string())?;
    let (size, digest) = Sha256::of_reader(file).map_err(|e| e.to_string())?;
    Ok((size, digest.to_hex()))
}

/// A list file with an MO2 stamp: `(list name, stamp)` for `plugins.txt.2026_11_14_15_30_12`.
pub(crate) fn mo2_stamped(name: &str) -> Option<(&str, &str)> {
    let (base, stamp) = name.rsplit_once('.')?;
    let ok = LISTS[..4].contains(&base)
        && stamp.len() == 19
        && stamp.bytes().enumerate().all(|(i, b)| {
            if [4, 7, 10, 13, 16].contains(&i) {
                b == b'_'
            } else {
                b.is_ascii_digit()
            }
        });
    ok.then_some((base, stamp))
}

/// The Unix time of an MO2 stamp `yyyy_MM_dd_hh_mm_ss`, read as UTC.
pub(crate) fn mo2_time(stamp: &str) -> Option<i64> {
    let s: String = stamp.chars().filter(|c| *c != '_').collect();
    clock::parse_utc(&format!("{}T{}Z", &s[..8], &s[8..]))
}

/// The backups MO2 made in a profile folder, grouped by stamp.
pub(crate) fn mo2_backups(profile_dir: &Path) -> Vec<Snapshot> {
    let mut groups: std::collections::BTreeMap<String, (usize, u64)> =
        std::collections::BTreeMap::new();
    for entry in fs::read_dir(profile_dir).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if let Some((_, stamp)) = mo2_stamped(&name)
            && let Ok(meta) = fs::symlink_metadata(entry.path())
            && meta.is_file()
        {
            let group = groups.entry(stamp.to_owned()).or_default();
            group.0 += 1;
            group.1 += meta.len();
        }
    }
    groups
        .into_iter()
        .filter_map(|(stamp, (files, bytes))| {
            let time = mo2_time(&stamp)?;
            Some(Snapshot {
                id: format!("mo2-{stamp}"),
                source: "mo2",
                created_unix: time,
                created: clock::format_utc(time),
                files,
                bytes,
                with_saves: false,
                problem: None,
                pinned: false,
            })
        })
        .collect()
}

/// What holds the Instance at `root` while it runs a program, when something does: `run nv-rs, pid 4242` (the
/// command and pid in `.nvmod/lock`). The guard is about this Instance, not about process names: a run hands
/// the lock to the program it started, whatever that is called (`nv-viewer`, `raul --play-mode`, a Windows
/// program under Proton), so a game of another Instance or of none never counts, and a game of this one always
/// does. A lock whose process is gone does not count, and neither does one this process holds itself (a
/// writing command takes the lock around its own work). When the system cannot say whether the holder runs, it
/// counts: this guard protects writes, and "cannot tell" is never "gone".
#[must_use]
pub fn game_running(root: &Path) -> Option<String> {
    game_in_use(root, &HostProcesses).map(|use_| match use_ {
        InUse::Running(who) | InUse::Unknown(who) | InUse::Doubt(who, _) => who,
    })
}

/// What stands in the way of a write: something runs, or the system cannot say whether it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InUse {
    /// This runs: the run that holds the Instance lock (`run nv-rs, pid 4242`), or the name of the Mod Organizer 2
    /// process.
    Running(String),
    /// The system cannot say whether this runs; the text names it. A guard of a write refuses.
    Unknown(String),
    /// A program has the process id of this run, and the system cannot say whether it is the run; the second text says
    /// what to do then.
    Doubt(String, String),
}

impl std::fmt::Display for InUse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InUse::Running(name) => {
                write!(
                    f,
                    "`{name}` is running; close it first (a dry run is allowed)"
                )
            }
            InUse::Unknown(what) => write!(
                f,
                "cannot tell whether {what} is running (this system gives no process list nvmod can read); \
                 nothing is written while that is unknown (a dry run is allowed)"
            ),
            InUse::Doubt(who, doubt) => {
                write!(f, "`{who}` may be running: {doubt} (a dry run is allowed)")
            }
        }
    }
}

/// The holder of the Instance lock at `root`, as [`game_running`] sees it, with `source` asked whether it runs.
fn game_in_use(root: &Path, source: &dyn ProcessSource) -> Option<InUse> {
    let (holder, state) = nvmod_plan::InstanceLock::holder(root, source)?;
    if holder.pid == std::process::id() {
        return None;
    }
    let who = format!("{}, pid {}", holder.command, holder.pid);
    Some(match (state, holder.doubt) {
        (PidCheck::Unknown, _) => InUse::Unknown(format!("`{who}`")),
        (_, Some(doubt)) => InUse::Doubt(who, doubt),
        (_, None) => InUse::Running(who),
    })
}

/// What stops a write to the Instance at `root`: the game or a run that holds its lock, or Mod Organizer 2
/// ([`nvmod_plan::mo2_check`], which reads `NVMOD_PROC_DIR` and `NVMOD_MO2_PROCESSES`). `None` only when both are
/// known not to run: a guard of a write treats [`InUse::Unknown`] as a refusal.
#[must_use]
pub fn in_use(root: &Path) -> Option<InUse> {
    in_use_with(root, &HostProcesses, &*nvmod_plan::host_processes())
}

/// [`in_use`] with the process lists given: `pids` is asked about the lock holder, `names` about Mod Organizer 2.
#[must_use]
pub fn in_use_with(
    root: &Path,
    pids: &dyn ProcessSource,
    names: &dyn ProcessSource,
) -> Option<InUse> {
    game_in_use(root, pids).or_else(|| match nvmod_plan::mo2_check(names) {
        ProcessCheck::Running(name) => Some(InUse::Running(name)),
        ProcessCheck::Unknown => Some(InUse::Unknown("Mod Organizer 2".to_owned())),
        ProcessCheck::NotRunning => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvbase_files::{MemFs, OsFs};
    use nvbase_process::FakeProcesses;
    use std::path::PathBuf;

    fn lock(root: &Path, pid: u32, command: &str) {
        fs::create_dir_all(root.join(".nvmod")).unwrap();
        fs::write(
            root.join(".nvmod/lock"),
            format!(r#"{{"pid":{pid},"started":1,"command":"{command}"}}"#),
        )
        .unwrap();
    }

    #[test]
    fn no_lock_means_no_game() {
        let dir = nvdata_testkit::TempDir::new("gr-none");
        assert_eq!(game_running(dir.path()), None);
    }

    #[test]
    fn a_lock_held_by_this_process_does_not_count() {
        let dir = nvdata_testkit::TempDir::new("gr-self");
        lock(dir.path(), std::process::id(), "mods");
        assert_eq!(game_running(dir.path()), None);
    }

    #[test]
    fn a_lock_of_a_process_that_has_ended_does_not_count() {
        let dir = nvdata_testkit::TempDir::new("gr-dead");
        lock(dir.path(), 4_294_967_290, "run nv-rs");
        assert_eq!(game_running(dir.path()), None);
    }

    #[test]
    fn a_lock_whose_holder_runs_is_in_use_by_its_run() {
        let dir = nvdata_testkit::TempDir::new("gr-live-fake");
        lock(dir.path(), 4242, "run nv-rs");
        let nobody = FakeProcesses::new();
        let runs = FakeProcesses::new().running(4242, "nv-rs");
        let itself = runs.clone().started(4242, 1, "x");
        assert_eq!(
            in_use_with(dir.path(), &itself, &nobody),
            Some(InUse::Running("run nv-rs, pid 4242".to_owned()))
        );
        // The number went to a program that started long after the lock was written.
        let stranger = runs.clone().started(4242, 3600, "x");
        assert_eq!(in_use_with(dir.path(), &stranger, &nobody), None);
        // Where nobody can say when it started, the player is told how to find out.
        let doubt = in_use_with(dir.path(), &runs, &nobody).unwrap().to_string();
        assert!(
            doubt.contains("`run nv-rs, pid 4242` may be running"),
            "{doubt}"
        );
        assert!(doubt.contains("safe to delete"), "{doubt}");
    }

    // The system cannot say whether the holder runs: it counts, because a guard of a write never takes "unknown" for
    // "gone".
    #[test]
    fn a_holder_the_system_cannot_judge_still_stands_in_the_way() {
        let dir = nvdata_testkit::TempDir::new("gr-unknown");
        lock(dir.path(), 4242, "run nv-rs");
        let blind = FakeProcesses::blind();
        let found = in_use_with(dir.path(), &blind, &FakeProcesses::new());
        assert_eq!(
            found,
            Some(InUse::Unknown("`run nv-rs, pid 4242`".to_owned()))
        );
        assert!(found.unwrap().to_string().contains("cannot tell"));
    }

    #[test]
    fn mod_organizer_running_stands_in_the_way_and_names_the_process() {
        let dir = nvdata_testkit::TempDir::new("gr-mo2");
        let names = FakeProcesses::new().running(9, "ModOrganizer.exe");
        let found = in_use_with(dir.path(), &FakeProcesses::new(), &names);
        assert_eq!(found, Some(InUse::Running("modorganizer.exe".to_owned())));
        assert_eq!(
            found.unwrap().to_string(),
            "`modorganizer.exe` is running; close it first (a dry run is allowed)"
        );
    }

    // No process list for the names: Mod Organizer 2 may run, so a write is refused.
    #[test]
    fn a_process_list_that_cannot_be_read_is_not_a_free_instance() {
        let dir = nvdata_testkit::TempDir::new("gr-mo2-unknown");
        let found = in_use_with(dir.path(), &FakeProcesses::new(), &FakeProcesses::blind());
        assert_eq!(found, Some(InUse::Unknown("Mod Organizer 2".to_owned())));
    }

    #[test]
    fn nothing_running_and_nothing_unknown_leaves_the_instance_free() {
        let dir = nvdata_testkit::TempDir::new("gr-free");
        lock(dir.path(), 4242, "run nv-rs");
        let procs = FakeProcesses::new().running(1, "init");
        assert_eq!(in_use_with(dir.path(), &procs, &procs), None);
    }

    #[test]
    fn saves_are_named_below_their_prefix_and_a_link_is_never_followed() {
        let dir = nvdata_testkit::TempDir::new("bk-saves");
        let saves = dir.path().join("saves");
        std::fs::create_dir_all(saves.join("sub")).unwrap();
        std::fs::write(saves.join("b.fos"), b"b").unwrap();
        std::fs::write(saves.join("sub/a.fos"), b"a").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(dir.path(), saves.join("out")).unwrap();
        let mut out = Vec::new();
        walk_saves(&OsFs, &saves, "saves", &mut out).unwrap();
        let names: Vec<&str> = out.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["saves/b.fos", "saves/sub/a.fos"]);
        let mut none = Vec::new();
        walk_saves(&OsFs, &dir.path().join("missing"), "saves", &mut none).unwrap();
        assert_eq!(none, Vec::<(String, std::path::PathBuf)>::new());
    }

    /// A profile with its lists and two saves, one of them in a folder below.
    fn with_saves() -> MemFs {
        MemFs::new()
            .file("/p/modlist.txt", 3)
            .file("/p/saves/a.fos", 1)
            .file("/p/saves/old/b.fos", 1)
    }

    #[test]
    fn a_profile_that_cannot_be_read_whole_gives_no_snapshot_that_looks_whole() {
        let names = |fs: &MemFs, saves| {
            collect(fs, Path::new("/p"), saves).map(|found| {
                found
                    .into_iter()
                    .map(|(name, _)| name)
                    .collect::<Vec<String>>()
            })
        };
        assert_eq!(
            names(&with_saves(), true).unwrap(),
            ["modlist.txt", "saves/a.fos", "saves/old/b.fos"]
        );
        // Built with `join`, as the paths in the messages are.
        let saves = Path::new("/p").join("saves");
        for (fs, named) in [
            (with_saves().unreadable("/p/saves"), saves.clone()),
            (with_saves().unreadable("/p/saves/old"), saves.join("old")),
            (with_saves().bad_entry("/p/saves/a.fos"), saves.clone()),
            (
                with_saves().bad_entry("/p/modlist.txt"),
                PathBuf::from("/p"),
            ),
        ] {
            let why = names(&fs, true).unwrap_err();
            assert!(why.starts_with(&format!("{}: ", named.display())), "{why}");
        }
        // A snapshot without the saves does not look at them.
        assert_eq!(
            names(&with_saves().unreadable("/p/saves"), false).unwrap(),
            ["modlist.txt"]
        );
    }

    #[test]
    fn saves_nested_deeper_than_a_walk_goes_refuse_the_snapshot() {
        let deep = "d/".repeat(nvbase_files::DEFAULT_MAX_DEPTH + 1);
        let fs = with_saves().file(format!("/p/saves/{deep}c.fos"), 1);
        let why = collect(&fs, Path::new("/p"), true).unwrap_err();
        assert!(why.contains("nested too deep"), "{why}");
    }
}

#[cfg(test)]
mod scratch_tests {
    use super::*;
    use crate::scratch::scratch;
    use nvbase_files::OsFs;
    use nvdata_testkit::{TempDir, write_file};

    #[test]
    fn the_five_lists_profile_json_and_every_ini_are_tracked_in_any_case() {
        for name in [
            "modlist.txt",
            "PLUGINS.TXT",
            "loadorder.txt",
            "lockedorder.txt",
            "archives.txt",
            "profile.json",
            "Fallout.INI",
            "GECKCustom.ini",
        ] {
            assert!(tracked(name), "{name}");
        }
        for name in [
            "notes.md",
            "modlist.txt.bak",
            "ini",
            "saves",
            "fallout.ini.old",
        ] {
            assert!(!tracked(name), "{name}");
        }
    }

    #[test]
    fn a_manifest_path_is_unsafe_unless_it_is_clean_and_relative() {
        assert!(!unsafe_path("saves/a.fos"));
        for bad in ["", "../x", "/abs", "a/../b", "C:\\x", "nul"] {
            assert!(unsafe_path(bad), "{bad:?}");
        }
    }

    #[test]
    fn a_collected_list_is_sorted_by_name_and_skips_untracked_files() {
        let s = scratch();
        let names: Vec<String> = collect(&OsFs, &s.profile(), false)
            .unwrap()
            .into_iter()
            .map(|(n, _)| n)
            .collect();
        assert_eq!(
            names,
            ["fallout.ini", "loadorder.txt", "modlist.txt", "plugins.txt"]
        );
    }

    #[test]
    fn collecting_from_a_folder_that_cannot_be_read_names_it() {
        let dir = TempDir::new("bk-nodir");
        let why = collect(&OsFs, &dir.path().join("missing"), false).unwrap_err();
        assert!(why.contains("missing"), "{why}");
    }

    #[cfg(unix)]
    #[test]
    fn a_tracked_name_that_is_a_link_is_refused_and_never_followed() {
        let s = scratch();
        fs::remove_file(s.profile().join("plugins.txt")).unwrap();
        std::os::unix::fs::symlink(
            s.profile().join("modlist.txt"),
            s.profile().join("plugins.txt"),
        )
        .unwrap();
        let why = collect(&OsFs, &s.profile(), false).unwrap_err();
        assert!(why.contains("plugins.txt"), "{why}");
    }

    #[test]
    fn a_copy_has_the_bytes_the_size_and_the_hash_of_its_source() {
        let dir = TempDir::new("bk-copy");
        let bytes: Vec<u8> = (0..200_000_u32).map(|i| (i % 251) as u8).collect();
        write_file(dir.path(), "from", &bytes);
        let (size, hash) = copy_hashed(&dir.path().join("from"), &dir.path().join("to")).unwrap();
        assert_eq!(size, 200_000);
        assert_eq!(hash, Sha256::of(&bytes).to_hex());
        assert_eq!(fs::read(dir.path().join("to")).unwrap(), bytes);
        assert_eq!(
            copy_hashed(&dir.path().join("to"), &dir.path().join("to2")).unwrap(),
            (size, hash)
        );
    }

    #[test]
    fn an_empty_file_is_copied_with_size_zero() {
        let dir = TempDir::new("bk-empty");
        write_file(dir.path(), "from", b"");
        let (size, hash) = copy_hashed(&dir.path().join("from"), &dir.path().join("to")).unwrap();
        assert_eq!((size, hash), (0, Sha256::of(b"").to_hex()));
    }

    #[test]
    fn a_copy_that_cannot_open_its_source_or_make_its_target_names_the_path() {
        let dir = TempDir::new("bk-copy-err");
        write_file(dir.path(), "from", b"x");
        let why = copy_hashed(&dir.path().join("gone"), &dir.path().join("to")).unwrap_err();
        assert!(why.contains("gone"), "{why}");
        let why =
            copy_hashed(&dir.path().join("from"), &dir.path().join("no-folder/to")).unwrap_err();
        assert!(why.contains("no-folder"), "{why}");
    }

    #[test]
    fn hashing_a_file_gives_its_size_and_sha256_and_a_missing_file_is_an_error() {
        let dir = TempDir::new("bk-hash");
        write_file(dir.path(), "f", b"abc");
        assert_eq!(
            hash(&dir.path().join("f")).unwrap(),
            (3, Sha256::of(b"abc").to_hex())
        );
        assert!(hash(&dir.path().join("gone")).is_err());
    }

    #[test]
    fn an_mo2_stamped_name_is_a_list_name_a_dot_and_nineteen_characters_of_stamp() {
        assert_eq!(
            mo2_stamped("modlist.txt.2023_11_14_22_13_20"),
            Some(("modlist.txt", "2023_11_14_22_13_20"))
        );
        assert_eq!(
            mo2_stamped("archives.txt.2023_11_14_22_13_20"),
            None,
            "archives.txt is not one MO2 stamps"
        );
        for bad in [
            "modlist.txt",
            "modlist.txt.2023_11_14_22_13_2",
            "modlist.txt.2023-11-14_22_13_20",
            "other.txt.2023_11_14_22_13_20",
            "modlist.txt.2023_11_14_22_13_2x",
            "nodot",
        ] {
            assert_eq!(mo2_stamped(bad), None, "{bad}");
        }
    }

    #[test]
    fn an_mo2_stamp_is_a_utc_time_and_an_impossible_one_is_none() {
        assert_eq!(mo2_time("2023_11_14_22_13_20"), Some(1_700_000_000));
        assert_eq!(mo2_time("2023_13_14_22_13_20"), None);
        assert_eq!(mo2_time("2023_02_31_22_13_20"), None);
    }

    #[test]
    fn an_mo2_backup_that_is_not_a_regular_file_is_not_counted() {
        let s = scratch();
        fs::create_dir(s.profile().join("modlist.txt.2023_11_14_22_13_20")).unwrap();
        assert_eq!(mo2_backups(&s.profile()), Vec::new());
    }
}
