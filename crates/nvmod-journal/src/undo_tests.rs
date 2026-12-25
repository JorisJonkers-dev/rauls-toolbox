// SPDX-License-Identifier: GPL-3.0-only
//! What an undo and a rollback refuse: a journal that is damaged, one that this program does not know, one that
//! names a place outside the Instance, and a Mod that is there again.

use super::*;
use nvdata_testkit::{TempDir, write_file};
use nvmod_testkit::BaseBuilder;

struct Scratch {
    _base: TempDir,
    tmp: TempDir,
    instance: NvmodInstance,
}

impl Scratch {
    fn new() -> Scratch {
        let base = TempDir::new("jr-undo-base");
        BaseBuilder::steam().write(base.path());
        let tmp = TempDir::new("jr-undo");
        let instance = NvmodInstance::create(&tmp.path().join("fnv"), base.path()).unwrap();
        instance.create_profile("Default").unwrap();
        write_file(&instance.root, "mods/Kept/Data/kept.txt", b"kept");
        write_file(tmp.path(), "outside/keep.txt", b"outside");
        Scratch {
            _base: base,
            tmp,
            instance,
        }
    }

    /// An entry that changed the Mod list from `old` to `new`.
    fn mods_change(&self, new: &[u8]) -> Entry {
        let entry = begin_kind(&self.instance, "Default", "", KIND_MODS).unwrap();
        write_file(&self.instance.profile_dir("Default"), "modlist.txt", new);
        complete(&self.instance, &entry).unwrap();
        entry
    }

    /// A finished entry with the fields of `edit` changed, as another program or a hand could have written it.
    fn written(&self, edit: &dyn Fn(&mut Journal)) -> Entry {
        let mut entry = begin(&self.instance, "Default", "Kept").unwrap();
        "complete".clone_into(&mut entry.journal.status);
        edit(&mut entry.journal);
        save(
            &journal_root(&self.instance).join(&entry.id),
            &entry.journal,
        )
        .unwrap();
        entry
    }

    fn modlist(&self) -> Vec<u8> {
        fs::read(self.instance.profile_dir("Default").join("modlist.txt")).unwrap()
    }

    fn assert_nothing_is_gone(&self) {
        assert_eq!(
            fs::read(self.instance.root.join("mods/Kept/Data/kept.txt")).unwrap(),
            b"kept"
        );
        assert_eq!(
            fs::read(self.tmp.path().join("outside/keep.txt")).unwrap(),
            b"outside"
        );
    }
}

fn failed<T: std::fmt::Debug>(result: Result<T, RollbackError>) -> String {
    match result.unwrap_err() {
        RollbackError::Failed(why) => why,
        RollbackError::Refused(why) => panic!("refused as nothing to undo: {why}"),
    }
}

#[test]
fn a_change_of_an_unknown_kind_is_not_undone_as_an_install() {
    let s = Scratch::new();
    let entry = s.written(&|j| {
        "repair".clone_into(&mut j.kind);
        j.r#mod.clear();
    });
    let why = failed(rollback(&s.instance));
    assert!(
        why.contains(&entry.id) && why.contains("`repair`") && why.contains("newer"),
        "{why}"
    );
    s.assert_nothing_is_gone();
    assert_eq!(load(&s.instance, &entry.id).unwrap().status(), "complete");
}

#[test]
fn a_rollback_of_a_migration_puts_the_old_instance_file_back() {
    let dir = TempDir::new("jr-undo-migrate");
    let file = dir.path().join(INSTANCE_FILE);
    let old = r#"{"schema":1,"base":"/x","storefront":"gog"}"#;
    fs::write(&file, old).unwrap();
    let instance = NvmodInstance::open(dir.path()).unwrap();
    assert_ne!(fs::read_to_string(&file).unwrap(), old);
    rollback(&instance).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), old);
}

#[test]
fn a_sweep_is_never_undone() {
    let s = Scratch::new();
    let entry = s.written(&|j| {
        KIND_SWEEP.clone_into(&mut j.kind);
        j.r#mod.clear();
    });
    let why = undo(&s.instance, &entry).unwrap_err();
    assert!(why.contains("sweep"), "{why}");
    s.assert_nothing_is_gone();
}

#[test]
fn an_install_whose_mod_is_not_one_plain_name_is_refused() {
    let s = Scratch::new();
    let outside = s.tmp.path().join("outside").display().to_string();
    for name in [
        "",
        ".",
        "..",
        "../mods",
        "../../outside",
        &outside,
        "Kept/Data",
    ] {
        let entry = s.written(&|j| name.clone_into(&mut j.r#mod));
        let why = undo(&s.instance, &entry).unwrap_err();
        assert!(why.contains(&entry.id), "{name}: {why}");
        s.assert_nothing_is_gone();
    }
}

#[test]
fn a_profile_that_is_not_one_plain_name_is_refused() {
    let s = Scratch::new();
    write_file(s.tmp.path(), "outside/modlist.txt", b"+Theirs\n");
    for name in ["", "..", "../../outside"] {
        let entry = s.written(&|j| {
            KIND_MODS.clone_into(&mut j.kind);
            name.clone_into(&mut j.profile);
            j.existed = vec![false; FILES.len()];
        });
        assert!(undo(&s.instance, &entry).is_err(), "{name}");
    }
    assert!(s.tmp.path().join("outside/modlist.txt").is_file());
}

#[test]
fn an_entry_that_gives_another_folder_as_its_own_is_refused() {
    let s = Scratch::new();
    // The last one is the name of an entry, and the saved copies of another change would be put back.
    for id in ["", "..", "../../../outside", "20240102T101500Z"] {
        let mut entry = s.written(&|_| {});
        id.clone_into(&mut entry.journal.id);
        assert!(undo(&s.instance, &entry).is_err(), "{id}");
        s.assert_nothing_is_gone();
    }
    assert!(!s.tmp.path().join("outside/journal.json").exists());
}

#[test]
fn an_operation_outside_the_instance_is_refused_before_anything_is_undone() {
    let s = Scratch::new();
    let absolute = s.tmp.path().join("outside").display().to_string();
    for bad in ["", ".", "..", "../outside", "mods/../../outside", &absolute] {
        let bad = bad.to_owned();
        let moved_to = Op::Move {
            from: "mods/Back".to_owned(),
            to: bad.clone(),
        };
        let moved_from = Op::Move {
            from: bad.clone(),
            to: "mods/Kept".to_owned(),
        };
        let created = Op::Create { path: bad.clone() };
        let rewritten = Op::Restore {
            path: bad.clone(),
            saved: None,
        };
        let saved_elsewhere = Op::Restore {
            path: "mods/Kept/Data/kept.txt".to_owned(),
            saved: Some(bad.clone()),
        };
        for op in [moved_to, moved_from, created, rewritten, saved_elsewhere] {
            for kind in [KIND_LIFECYCLE, KIND_PROFILE] {
                // The good operation is the newer one, so it would be undone first.
                let entry = s.written(&|j| {
                    kind.clone_into(&mut j.kind);
                    j.ops = vec![
                        op.clone(),
                        Op::Create {
                            path: "mods/Kept".to_owned(),
                        },
                    ];
                });
                let why = undo(&s.instance, &entry).unwrap_err();
                assert!(why.contains(&entry.id), "{op:?}: {why}");
                s.assert_nothing_is_gone();
            }
        }
    }
}

#[test]
fn a_change_that_was_cut_off_before_its_journal_was_written_is_passed_over() {
    let s = Scratch::new();
    let before = s.modlist();
    let first = s.mods_change(b"+One\n");
    s.mods_change(b"+Two\n");
    write_file(
        &journal_root(&s.instance).join("9999999999999999-000001-1"),
        "backup/modlist.txt",
        b"+Two\n",
    );
    // A stray file beside the entries is no change either.
    write_file(&journal_root(&s.instance), "notes.txt", b"mine");
    let undone = restore_to(&s.instance, "Default", &first.id).unwrap();
    assert_eq!(undone.len(), 1);
    assert_eq!(s.modlist(), b"+One\n");
    assert_eq!(
        rollback_profile(&s.instance, "Default").unwrap().journal,
        first.id
    );
    assert_eq!(s.modlist(), before);
    assert!(matches!(
        rollback(&s.instance),
        Err(RollbackError::Refused(_))
    ));
}

#[test]
fn a_damaged_journal_stops_a_rollback_instead_of_undoing_an_older_change_across_it() {
    // Text that is no JSON, and bytes that are no text.
    for damage in [&b"{ half"[..], &b"\xff\xfe\x00"[..]] {
        let s = Scratch::new();
        let first = s.mods_change(b"+One\n");
        s.mods_change(b"+Two\n");
        let third = s.mods_change(b"+Three\n");
        let path = journal_root(&s.instance)
            .join(&third.id)
            .join("journal.json");
        fs::write(&path, damage).unwrap();
        for why in [
            failed(rollback(&s.instance)),
            failed(rollback_profile(&s.instance, "Default")),
            failed(restore_to(&s.instance, "Default", &first.id)),
        ] {
            assert_eq!(
                why.matches(&path.display().to_string()).count(),
                1,
                "the file is named once: {why}"
            );
        }
        assert_eq!(s.modlist(), b"+Three\n");
    }
}

#[test]
fn a_mod_that_is_there_again_keeps_the_old_one_in_the_trash() {
    let s = Scratch::new();
    let root = &s.instance.root;
    let mut entry = begin_kind(&s.instance, "Default", "", KIND_LIFECYCLE).unwrap();
    let trash = format!(".nvmod/trash/{}/Kept", entry.id);
    entry.record_move(&s.instance, "mods/Kept", &trash).unwrap();
    fs::create_dir_all(root.join(&trash).parent().unwrap()).unwrap();
    fs::rename(root.join("mods/Kept"), root.join(&trash)).unwrap();
    complete(&s.instance, &entry).unwrap();
    // The player puts another Mod of that name there by hand.
    write_file(root, "mods/Kept/Data/new.txt", b"new");

    let why = failed(rollback(&s.instance));
    assert!(why.contains("mods/Kept") && why.contains(&trash), "{why}");
    assert_eq!(load(&s.instance, &entry.id).unwrap().status(), "complete");
    assert!(root.join(&trash).join("Data/kept.txt").is_file());
    assert!(root.join("mods/Kept/Data/new.txt").is_file());

    // Once the new one is out of the way, the same rollback puts the old one back.
    fs::rename(root.join("mods/Kept"), root.join("mods/New")).unwrap();
    rollback(&s.instance).unwrap();
    s.assert_nothing_is_gone();
}

#[test]
fn a_rename_of_letter_case_only_is_one_place_with_two_spellings() {
    let s = Scratch::new();
    let root = &s.instance.root;
    write_file(root, "mods/Other/a.txt", b"a");
    assert!(same_place(&root.join("mods/Kept"), &root.join("mods/Kept")));
    assert!(!same_place(
        &root.join("mods/Kept"),
        &root.join("mods/Other")
    ));
    assert!(!same_place(
        &root.join("mods/Kept"),
        &root.join("mods/Gone")
    ));
}

#[test]
fn a_power_cut_empties_neither_a_kept_file_nor_the_journal() {
    use nvbase_files::{MemFs, Op as Call};
    let fs = MemFs::new().file_bytes("/p/modlist.txt", "+Kept\n");
    let (entry, kept) = (Path::new("/j/1"), Path::new("/j/1/backup"));
    assert!(keep(&fs, Path::new("/p/modlist.txt"), kept, "modlist.txt").unwrap());
    write_on(&fs, &entry.join("journal.json"), b"{}").unwrap();
    // The folders last: a name that was not flushed can be gone as well.
    let flushed: Vec<_> = fs
        .log()
        .into_iter()
        .filter(|(call, _)| *call == Call::SyncDir)
        .collect();
    assert_eq!(
        flushed,
        [(Call::SyncDir, kept.into()), (Call::SyncDir, entry.into())]
    );
    assert_eq!(fs.log().last(), flushed.last());
    let after = fs.power_cut();
    assert_eq!(after.content(kept.join("modlist.txt")).unwrap(), b"+Kept\n");
    assert_eq!(after.content(entry.join("journal.json")).unwrap(), b"{}");
}

#[test]
fn a_list_that_cannot_be_kept_stops_the_change_and_one_that_is_not_there_does_not() {
    use nvbase_files::{MemFs, Op as Call};
    let whole = || MemFs::new().file_bytes("/p/list", "x").dir("/p/folder");
    let keep = |fs: &MemFs, name: &str| keep(fs, &Path::new("/p").join(name), Path::new("/k"), "0");
    assert_eq!(keep(&whole(), "none"), Ok(false));
    assert_eq!(keep(&whole(), "folder"), Ok(false));
    assert_eq!(keep(&whole(), "list/below a file"), Ok(false));
    for broken in [
        whole().fail(Call::CopyNew, "/k/0"),
        whole().fail(Call::CreateDirAll, "/k"),
        whole().fail(Call::SyncDir, "/k"),
        whole().sized(1),
    ] {
        assert!(keep(&broken, "list").is_err());
    }
    let loop_of_links = whole().link("/p/a", "b").link("/p/b", "a");
    assert!(keep(&loop_of_links, "a").unwrap_err().contains("a: "));
}

#[test]
fn a_profile_whose_restore_was_cut_off_is_changed_by_nothing_but_a_restore() {
    let s = Scratch::new();
    let entry = s.mods_change(b"+New\n");
    let snapshots = s.instance.root.join(".nvmod/backups/Default");
    let journal =
        r#"{"schema_version":1,"status":"in-progress","restoring":"A","pre_restore":"B"}"#;
    write_file(&snapshots, "restore.journal.json", journal.as_bytes());
    for kind in [
        KIND_INSTALL,
        KIND_SORT,
        KIND_MODS,
        KIND_PLUGINS,
        KIND_LIFECYCLE,
    ] {
        let why = begin_kind(&s.instance, "Default", "X", kind).unwrap_err();
        assert!(why.contains("Restore `B`"), "{why}");
    }
    assert!(failed(rollback(&s.instance)).contains("Restore `B`"));
    assert_eq!(s.modlist(), b"+New\n");
    assert_eq!(list(&s.instance, "Default").len(), 1);
    // The files that a program wrote are still collected, and the Profile can still be removed.
    begin_kind(&s.instance, "Default", "", KIND_SWEEP).unwrap();
    begin_kind(&s.instance, "Default", "", KIND_PROFILE).unwrap();
    begin_kind(&s.instance, "Other", "", KIND_MODS).unwrap();
    fs::remove_file(snapshots.join("restore.journal.json")).unwrap();
    undo(&s.instance, &entry).unwrap();
}

impl Scratch {
    /// An install of the Mod `New`, done: a plugin, a texture and a file of its own.
    fn install(&self) -> Entry {
        let entry = begin(&self.instance, "Default", "New").unwrap();
        write_file(&self.instance.root, "mods/New/New.esp", b"plugin");
        write_file(&self.instance.root, "mods/New/textures/a.txt", b"a");
        write_file(&self.instance.root, "mods/New/meta.ini", b"[General]");
        complete(&self.instance, &entry).unwrap();
        entry
    }

    fn there(&self, path: &str) -> bool {
        fs::symlink_metadata(self.instance.root.join(path)).is_ok()
    }

    /// What `report` says was kept, each path below the folder `undone` of its change, with the content of the file.
    fn kept(&self, report: &RollbackReport) -> Vec<(String, String)> {
        let undone = format!(".nvmod/trash/{}/undone/", report.journal);
        let noted = load(&self.instance, &report.journal).unwrap();
        assert_eq!(noted.kept(), report.kept, "the entry says it too");
        let read = |path: &String| {
            let text = fs::read_to_string(self.instance.root.join(path)).unwrap_or_default();
            (path.strip_prefix(&undone).unwrap().to_owned(), text)
        };
        report.kept.iter().map(read).collect()
    }
}

fn pairs(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let own = |(path, text): &(&str, &str)| ((*path).to_owned(), (*text).to_owned());
    files.iter().map(own).collect()
}

#[test]
fn an_undone_install_leaves_nothing_when_nobody_changed_the_mod() {
    let s = Scratch::new();
    s.install();
    let report = rollback(&s.instance).unwrap();
    assert!(!s.there("mods/New") && !s.there(".nvmod/trash"));
    assert_eq!(s.kept(&report), []);
    s.assert_nothing_is_gone();
}

#[test]
fn an_undone_install_keeps_the_files_that_someone_added_or_changed() {
    let s = Scratch::new();
    s.install();
    let root = &s.instance.root;
    write_file(root, "mods/New/config/mine.ini", b"my settings");
    write_file(root, "mods/New/textures/a.txt", b"painted over");
    let report = rollback(&s.instance).unwrap();
    assert!(!s.there("mods/New"));
    let want = [
        ("mods/New/config/mine.ini", "my settings"),
        ("mods/New/textures/a.txt", "painted over"),
    ];
    assert_eq!(s.kept(&report), pairs(&want));
}

#[test]
fn an_install_that_failed_leaves_nothing_and_one_that_was_cut_off_is_kept() {
    let s = Scratch::new();
    let half = || {
        let entry = begin(&s.instance, "Default", "New").unwrap();
        write_file(&s.instance.root, "mods/New/New.esp", b"half");
        entry
    };
    // The run that made the files takes them back itself: nobody else can have added one.
    undo(&s.instance, &half()).unwrap();
    assert!(!s.there("mods/New") && !s.there(".nvmod/trash"));
    // After a crash nobody knows what the change had made by then.
    half();
    let report = rollback(&s.instance).unwrap();
    assert!(!s.there("mods/New"));
    assert_eq!(s.kept(&report), pairs(&[("mods/New", "")]));
    assert!(s.there(&format!("{}/New.esp", report.kept[0])));
}

#[test]
fn what_another_kind_of_change_made_is_taken_back_the_same_way() {
    let s = Scratch::new();
    let root = &s.instance.root;
    let mut entry = begin_kind(&s.instance, "Default", "", KIND_PROFILE).unwrap();
    entry.record_create(&s.instance, "profiles/Copy").unwrap();
    write_file(root, "profiles/Copy/modlist.txt", b"+Kept");
    entry.record_file(&s.instance, "mods/note.txt").unwrap();
    write_file(root, "mods/note.txt", b"note");
    entry.record_file(&s.instance, "mods/other.txt").unwrap();
    write_file(root, "mods/other.txt", b"other");
    complete(&s.instance, &entry).unwrap();
    // The player plays with the copy, and its saves are in it.
    write_file(root, "profiles/Copy/saves/Save1.txt", b"a save");
    write_file(root, "mods/note.txt", b"a longer note");
    let report = rollback(&s.instance).unwrap();
    assert!(!s.there("profiles/Copy") && !s.there("mods/note.txt") && !s.there("mods/other.txt"));
    let want = [
        ("mods/note.txt", "a longer note"),
        ("profiles/Copy/saves/Save1.txt", "a save"),
    ];
    assert_eq!(s.kept(&report), pairs(&want));
}

#[test]
fn an_undo_that_stopped_half_way_names_what_the_first_try_kept() {
    let s = Scratch::new();
    let root = &s.instance.root;
    let mut entry = begin_kind(&s.instance, "Default", "", KIND_LIFECYCLE).unwrap();
    let trash = format!(".nvmod/trash/{}/Gone", entry.id);
    entry.record_move(&s.instance, "mods/Gone", &trash).unwrap();
    write_file(root, &format!("{trash}/a.txt"), b"old");
    entry.record_create(&s.instance, "mods/Made").unwrap();
    write_file(root, "mods/Made/a.txt", b"a");
    complete(&s.instance, &entry).unwrap();
    write_file(root, "mods/Made/mine.txt", b"first");
    write_file(root, "mods/Gone/in-the-way.txt", b"new");
    failed(rollback(&s.instance));
    // The player puts a file there again, clears the way and tries again.
    write_file(root, "mods/Made/mine.txt", b"second");
    fs::remove_dir_all(root.join("mods/Gone")).unwrap();
    let report = rollback(&s.instance).unwrap();
    let texts = report.kept.iter().map(|p| fs::read(root.join(p)).unwrap());
    assert_eq!(texts.collect::<Vec<_>>(), [&b"first"[..], b"second"]);
    assert!(s.there("mods/Gone/a.txt") && !s.there("mods/Made"));
}

#[test]
fn the_undo_of_a_first_stage_keeps_what_a_program_wrote_in_the_tree() {
    let s = Scratch::new();
    let root = &s.instance.root;
    write_file(root, "profiles/Default/modlist.txt", b"+Kept\r\n");
    let first_stage = || {
        let entry = begin_kind(&s.instance, "Default", "", KIND_MODS).unwrap();
        nvmod_deploy::stage(&s.instance, "Default", Options::default()).unwrap();
        complete(&s.instance, &entry).unwrap();
    };
    first_stage();
    write_file(root, "staging/Default/data/logs/run.txt", b"a log");
    let report = rollback(&s.instance).unwrap();
    assert!(!s.there("staging/Default") && !s.there("staging/Default.json"));
    let want = [("staging/Default/data/logs/run.txt", "a log")];
    assert_eq!(s.kept(&report), pairs(&want));
    s.assert_nothing_is_gone();
    // A tree whose record is gone: nobody knows what is new in it, so all of it is kept.
    first_stage();
    fs::remove_file(root.join("staging/Default.json")).unwrap();
    let report = rollback(&s.instance).unwrap();
    assert!(!s.there("staging/Default"));
    assert_eq!(s.kept(&report), pairs(&[("staging/Default", "")]));
}

#[test]
fn a_tree_that_a_profile_change_built_is_taken_back_with_its_manifest() {
    let s = Scratch::new();
    let root = &s.instance.root;
    write_file(root, "profiles/Default/modlist.txt", b"+Kept\r\n");
    let mut entry = begin_kind(&s.instance, "Default", "", KIND_PROFILE).unwrap();
    for path in ["staging/Default", "staging/Default.json"] {
        entry.record_create(&s.instance, path).unwrap();
    }
    nvmod_deploy::stage(&s.instance, "Default", Options::default()).unwrap();
    complete(&s.instance, &entry).unwrap();
    write_file(root, "staging/Default/data/new.txt", b"new");
    let report = rollback(&s.instance).unwrap();
    assert!(!s.there("staging/Default") && !s.there("staging/Default.json"));
    let want = [("staging/Default/data/new.txt", "new")];
    assert_eq!(s.kept(&report), pairs(&want));
}

#[cfg(unix)]
#[test]
fn a_link_in_an_installed_mod_is_kept_as_a_link_and_not_followed() {
    let s = Scratch::new();
    s.install();
    let outside = s.tmp.path().join("outside");
    std::os::unix::fs::symlink(&outside, s.instance.root.join("mods/New/link")).unwrap();
    let report = rollback(&s.instance).unwrap();
    s.assert_nothing_is_gone();
    let link = s.instance.root.join(&report.kept[0]);
    assert_eq!(fs::read_link(link).unwrap(), outside);
}
