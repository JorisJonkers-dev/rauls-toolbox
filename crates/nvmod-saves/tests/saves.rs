// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-saves
//! Tests of `nvmod_saves` on synthetic saves: every file is built here from the assumed header layout.

use nvdata_testkit::{SaveBuilder, TempDir, write_file};
use nvmod_instance::NvmodInstance;
use nvmod_profile::Target;
use nvmod_saves::{Error, Guard, Location, backup, check, list, locate, restore, transfer};
use nvmod_testkit::{BaseBuilder, snapshot};
use nvmod_testkit::{covers, ids};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const NOW: i64 = 1_794_657_600;

struct Fixture {
    _base: TempDir,
    scratch: TempDir,
}

impl Fixture {
    fn new() -> Fixture {
        let base = TempDir::new("sv-base");
        BaseBuilder::steam().write(base.path());
        let scratch = TempDir::new("sv");
        let instance = NvmodInstance::create(&scratch.path().join("inst"), base.path()).unwrap();
        for (name, local) in [("A", true), ("B", true), ("Shared", false)] {
            instance.create_profile(name).unwrap();
            write_file(
                &instance.root,
                &format!("profiles/{name}/settings.ini"),
                format!("[General]\r\nLocalSaves={local}\r\n").as_bytes(),
            );
            write_file(
                &instance.root,
                &format!("profiles/{name}/plugins.txt"),
                b"FalloutNV.esm\r\nActive.esp\r\n",
            );
        }
        fs::create_dir_all(
            scratch
                .path()
                .join("prefix/pfx/drive_c/users/steamuser/Documents"),
        )
        .unwrap();
        Fixture {
            _base: base,
            scratch,
        }
    }
    fn instance(&self) -> NvmodInstance {
        NvmodInstance::open(&self.scratch.path().join("inst")).unwrap()
    }
    fn target(&self) -> Target {
        let prefix = self.scratch.path().join("prefix");
        Target::from_prefix(&prefix, nvmod_instance::Game::NewVegas).unwrap()
    }
    fn loc(&self, profile: &str) -> Location {
        locate(&self.instance(), profile, Some(&self.target())).unwrap()
    }
    fn save(&self, profile: &str, name: &str, bytes: &[u8]) {
        let file = self.loc(profile).dir.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, bytes).unwrap();
    }
}

fn names(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    snapshot(dir)
}

#[test]
fn the_save_folder_follows_local_saves() {
    covers(&[ids::safety::saves::LOCAL_SAVES_FOLDER]);
    let f = Fixture::new();
    assert!(f.loc("A").local);
    assert!(f.loc("A").dir.ends_with("profiles/A/saves"));
    let shared = f.loc("Shared");
    assert!(!shared.local);
    assert!(shared.dir.ends_with("My Games/FalloutNV/Saves"));
    assert!(matches!(
        locate(&f.instance(), "Shared", None),
        Err(Error::Refused(_))
    ));
    assert!(matches!(
        locate(&f.instance(), "Nope", None),
        Err(Error::Refused(_))
    ));
}

// The join the unit tests (src/list.rs) cannot show: the real folder, the real header read and the real
// modification time.
#[test]
fn saves_on_disk_are_listed_with_a_size_and_a_modification_time() {
    let f = Fixture::new();
    let good = SaveBuilder::new(1)
        .plugins(&["FalloutNV.esm", "Active.esp"])
        .build();
    f.save("A", "Save 1.fos", &good);
    f.save("A", "Save 1.nvse", b"co");
    let saves = list(&f.loc("A")).unwrap();
    assert_eq!(saves.len(), 1);
    assert_eq!(
        (saves[0].status, saves[0].plugins, saves[0].cosave),
        ("ok", Some(2), true)
    );
    assert_eq!(saves[0].size, good.len() as u64);
    assert!(saves[0].modified.is_some_and(|t| t > 0));
}

#[test]
fn backup_then_delete_then_restore_is_byte_identical() {
    covers(&[ids::safety::saves::BACKUP_RESTORE]);
    let f = Fixture::new();
    f.save("A", "Save 1.fos", &SaveBuilder::new(1).body(b"one").build());
    f.save("A", "Save 1.nvse", b"cosave one");
    f.save("A", "sub/Deep.fos", b"deep");
    let dir = f.loc("A").dir;
    let before = names(&dir);
    let report = backup(&f.instance(), "A", &f.loc("A"), NOW).unwrap();
    assert_eq!(report.files, 3);
    assert_eq!(report.id, "20261114T120000Z");
    fs::remove_dir_all(&dir).unwrap();
    let restored = restore(&f.instance(), "A", &f.loc("A"), "latest", NOW + 5).unwrap();
    assert_eq!(restored.files, 3);
    assert_eq!(
        restored.pre_restore, None,
        "an empty folder needs no backup"
    );
    assert_eq!(names(&dir), before);
}

#[test]
fn restore_backs_up_what_is_there_and_never_deletes() {
    covers(&[ids::safety::saves::RESTORE_NEVER_DELETES]);
    let f = Fixture::new();
    f.save("A", "Save 1.fos", b"original");
    let id = backup(&f.instance(), "A", &f.loc("A"), NOW).unwrap().id;
    f.save("A", "Save 1.fos", b"changed since");
    f.save("A", "Save 2.fos", b"new since");
    let r = restore(&f.instance(), "A", &f.loc("A"), &id, NOW).unwrap();
    let dir = f.loc("A").dir;
    assert_eq!(fs::read(dir.join("Save 1.fos")).unwrap(), b"original");
    assert_eq!(fs::read(dir.join("Save 2.fos")).unwrap(), b"new since");
    assert_eq!(r.kept_extra, ["Save 2.fos"]);
    let pre = r.pre_restore.unwrap();
    assert_ne!(pre, id);
    // The way back: restoring the pre-restore backup brings the changed save back.
    restore(&f.instance(), "A", &f.loc("A"), &pre, NOW + 9).unwrap();
    assert_eq!(fs::read(dir.join("Save 1.fos")).unwrap(), b"changed since");
}

// What the unit tests (src/transfer.rs) cannot show: the real copy of files between two profile folders, and that
// a second name for the same folder (a link) is seen as the same folder.
#[test]
fn transfer_copies_between_profile_folders_and_sees_a_linked_folder_as_the_same() {
    let f = Fixture::new();
    f.save("A", "Save 1.fos", b"fos one");
    f.save("A", "Save 1.nvse", b"nvse one");
    let r = transfer(("A", &f.loc("A")), ("B", &f.loc("B")), false).unwrap();
    assert_eq!(r.copied, ["Save 1.fos", "Save 1.nvse"]);
    assert_eq!(
        fs::read(f.loc("B").dir.join("Save 1.nvse")).unwrap(),
        b"nvse one"
    );
    #[cfg(unix)]
    {
        let alias = f.scratch.path().join("alias");
        std::os::unix::fs::symlink(&f.loc("A").dir, &alias).unwrap();
        let linked = Location {
            dir: alias,
            local: true,
            game: nvmod_instance::Game::NewVegas,
        };
        assert!(matches!(
            transfer(("A", &f.loc("A")), ("L", &linked), true),
            Err(Error::Refused(_))
        ));
    }
}

// The join: the profile's own plugins.txt, found in the Instance, against the saves of a real folder.
#[test]
fn check_reads_the_plugin_list_of_the_profile_in_the_instance() {
    let f = Fixture::new();
    f.save(
        "A",
        "Fine.fos",
        &SaveBuilder::new(1)
            .plugins(&["FalloutNV.esm", "ACTIVE.esp"])
            .build(),
    );
    f.save(
        "A",
        "Broken.fos",
        &SaveBuilder::new(2)
            .plugins(&["FalloutNV.esm", "Gone.esp"])
            .build(),
    );
    let r = check(&f.instance(), "A", &f.loc("A")).unwrap();
    assert!(!r.clean);
    assert_eq!(r.active, 2);
    let missing: Vec<&str> = r
        .saves
        .iter()
        .flat_map(|s| s.missing.iter().map(String::as_str))
        .collect();
    assert_eq!(missing, ["Gone.esp"]);
}

// The join: the folders the guard watches come from the Instance's profiles and the prefix, and the changes are
// seen on disk. The decisions (what is expected, the wording) are unit tests in src/guard.rs.
#[test]
fn the_guard_watches_the_profiles_and_the_shared_folder_of_the_instance() {
    let f = Fixture::new();
    f.save("A", "Save 1.fos", b"one");
    f.save("B", "Other.fos", b"other profile");
    f.save("Shared", "Shared.fos", b"shared");
    let target = f.target();
    let guard = Guard::before(&f.instance(), "A", Some(&target)).unwrap();
    f.save("A", "Save 2.fos", b"two");
    f.save("B", "Other.fos", b"damaged");
    f.save("Shared", "Shared.fos", b"damaged");
    let report = guard.after().unwrap();
    assert_eq!(report.changes.len(), 3);
    assert_eq!(report.warnings.len(), 2, "{:?}", report.warnings);
    assert!(report.warnings.iter().any(|w| w.contains("profile B")));
    assert!(report.warnings.iter().any(|w| w.contains("shared")));
}

#[test]
fn nothing_outside_the_save_folder_and_the_backup_folder_is_touched() {
    let f = Fixture::new();
    let sentinel = f.scratch.path().join("sentinel");
    write_file(&sentinel, "Save.fos", b"theirs");
    write_file(&sentinel, "Saves/Other.fos", b"theirs too");
    let guarded = snapshot(&sentinel);
    let profile_files = snapshot(&f.instance().profile_dir("A"));
    f.save("A", "Save 1.fos", &SaveBuilder::new(1).build());
    f.save("B", "Save 9.fos", &SaveBuilder::new(9).build());
    let id = backup(&f.instance(), "A", &f.loc("A"), NOW).unwrap().id;
    restore(&f.instance(), "A", &f.loc("A"), &id, NOW).unwrap();
    transfer(("A", &f.loc("A")), ("B", &f.loc("B")), true).unwrap();
    let _ = list(&f.loc("A")).unwrap();
    let _ = check(&f.instance(), "A", &f.loc("A")).unwrap();
    assert_eq!(snapshot(&sentinel), guarded);
    let after = snapshot(&f.instance().profile_dir("A"));
    for (path, bytes) in &profile_files {
        assert_eq!(after.get(path), Some(bytes), "{path} changed");
    }
    let extra: Vec<&String> = after
        .keys()
        .filter(|k| !profile_files.contains_key(*k))
        .collect();
    assert!(extra.iter().all(|k| k.starts_with("saves/")), "{extra:?}");
}
