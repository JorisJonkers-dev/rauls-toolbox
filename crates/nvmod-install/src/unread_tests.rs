// SPDX-License-Identifier: GPL-3.0-only
//! What happens when a file that a change needs is there and cannot be read: the change is refused, and the file
//! is not taken as empty or as missing.

use crate::lifecycle::{Action, apply};
use crate::mods::ModsError;
use crate::{InstallError, Limits, OnConflict, Placement, Request, install};
use nvdata_testkit::{TempDir, write_file};
use nvmod_instance::NvmodInstance;
use nvmod_testkit::BaseBuilder;
use std::fs;

struct Scratch {
    _base: TempDir,
    _tmp: TempDir,
    instance: NvmodInstance,
}

/// Bytes that start as `start` and are more than nvmod reads of a text file.
fn too_large(start: &[u8]) -> Vec<u8> {
    let mut bytes = start.to_vec();
    let size = usize::try_from(nvdata_vfs::limited::MAX_TEXT_FILE).unwrap() + 1;
    bytes.resize(size, b'x');
    bytes
}

/// An Instance with the Mod `Roads` in the Profile `Default`.
fn scratch() -> Scratch {
    let base = TempDir::new("unread-base");
    BaseBuilder::steam().write(base.path());
    let tmp = TempDir::new("unread");
    let instance = NvmodInstance::create(&tmp.path().join("fnv"), base.path()).unwrap();
    instance.create_profile("Default").unwrap();
    write_file(
        &instance.root,
        "profiles/Default/modlist.txt",
        b"+Roads\r\n",
    );
    write_file(&instance.root, "mods/Roads/road.nif", b"road");
    Scratch {
        _base: base,
        _tmp: tmp,
        instance,
    }
}

fn refused<T: std::fmt::Debug>(result: Result<T, ModsError>) -> String {
    match result {
        Err(ModsError::Refused(why)) => why,
        other => panic!("not refused: {other:?}"),
    }
}

#[test]
fn a_note_does_not_replace_a_meta_file_that_cannot_be_read() {
    let s = scratch();
    let meta = s.instance.root.join("mods/Roads/meta.ini");
    // Larger than nvmod reads: it was read as empty, and the note replaced the whole file.
    let mut old = b"[General]\r\nversion=1.2\r\ncomments=\"".to_vec();
    old.resize(
        usize::try_from(nvdata_vfs::limited::MAX_TEXT_FILE).unwrap() + 1,
        b'x',
    );
    fs::write(&meta, &old).unwrap();
    for action in [
        Action::Note {
            text: "mine".to_owned(),
        },
        Action::Categories {
            ids: Vec::new(),
            known: Vec::new(),
        },
    ] {
        let why = refused(apply(&s.instance, "Default", "Roads", &action, false));
        assert!(why.contains("meta.ini"), "{why}");
        assert!(fs::read(&meta).unwrap() == old, "the file is as it was");
    }
}

#[test]
fn a_mod_that_is_replaced_keeps_its_meta_file_or_is_not_replaced() {
    let s = scratch();
    let root = &s.instance.root;
    let new = TempDir::new("unread-new");
    write_file(new.path(), "Roads/road.nif", b"new road");
    let from = new.path().join("Roads");
    let request = Request {
        instance: &s.instance,
        profile: "Default",
        archive: &from,
        name: None,
        dry_run: false,
        answers: None,
        answers_inline: None,
        limits: Limits::default(),
        on_conflict: OnConflict::Replace,
        placement: Placement::Top,
        other_game: false,
    };
    let old = too_large(
        b"[General]
notes=mine
",
    );
    fs::write(root.join("mods/Roads/meta.ini"), &old).unwrap();
    let Err(InstallError::Failed(why)) = install(&request) else {
        panic!("not failed");
    };
    assert!(
        why.contains("meta.ini") && why.contains("rolled back"),
        "{why}"
    );
    assert_eq!(fs::read(root.join("mods/Roads/road.nif")).unwrap(), b"road");
    assert!(fs::read(root.join("mods/Roads/meta.ini")).unwrap() == old);

    fs::write(
        root.join("mods/Roads/meta.ini"),
        b"[General]
notes=mine
",
    )
    .unwrap();
    install(&request).unwrap();
    let meta = fs::read_to_string(root.join("mods/Roads/meta.ini")).unwrap();
    assert!(meta.contains("notes=mine"), "{meta}");
    assert_eq!(
        fs::read(root.join("mods/Roads/road.nif")).unwrap(),
        b"new road"
    );
}

#[test]
fn a_note_makes_the_meta_file_that_is_not_there() {
    let s = scratch();
    let action = Action::Note {
        text: "mine".to_owned(),
    };
    apply(&s.instance, "Default", "Roads", &action, false).unwrap();
    let meta = fs::read_to_string(s.instance.root.join("mods/Roads/meta.ini")).unwrap();
    assert!(meta.contains("mine"), "{meta}");
}

#[test]
fn a_profile_whose_list_cannot_be_read_stops_a_change_of_all_profiles() {
    let s = scratch();
    let root = &s.instance.root;
    let own = b"+Roads\r\n-Maps_separator\r\n";
    write_file(root, "profiles/Default/modlist.txt", own);
    write_file(root, "mods/Maps_separator/meta.ini", b"[General]\r\n");
    s.instance.create_profile("Other").unwrap();
    let other = too_large(own);
    fs::write(root.join("profiles/Other/modlist.txt"), &other).unwrap();
    // A profile without a list has nothing to change.
    fs::create_dir(root.join("profiles/Third")).unwrap();
    let action = Action::SeparatorRemove { all_profiles: true };
    let why = refused(apply(&s.instance, "Default", "Maps", &action, false));
    assert!(
        why.contains("profile `Other`") && why.contains("nothing was changed"),
        "{why}"
    );
    assert_eq!(
        fs::read(root.join("profiles/Default/modlist.txt")).unwrap(),
        own
    );
    assert!(root.join("mods/Maps_separator").is_dir());

    fs::write(root.join("profiles/Other/modlist.txt"), own).unwrap();
    let report = apply(&s.instance, "Default", "Maps", &action, false).unwrap();
    assert_eq!(report.other_profiles, ["Other"]);
    assert_eq!(
        fs::read(root.join("profiles/Other/modlist.txt")).unwrap(),
        b"+Roads\r\n"
    );
}
