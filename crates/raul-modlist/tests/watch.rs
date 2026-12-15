// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! Downloaded archives as the folder watcher sees them: the md5 of a file, the poller, the folder list and what a list
//! wants. Which file is which entry is the matcher's (`tests/matcher.rs`). Synthetic files only.

use raul_testkit::{covers, ids};

use std::collections::BTreeSet;
use std::path::PathBuf;

use raul_modlist::ModList;
use raul_modlist::watch::{
    Entry, Poller, download_dirs, is_archive, is_direct, md5_file, name_of_url, wanted,
};

#[test]
fn md5_of_a_file_is_the_known_digest() {
    let dir = std::env::temp_dir().join(format!("raul-watch-md5-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("f.bin");
    std::fs::write(&p, b"abc").unwrap();
    assert_eq!(md5_file(&p).unwrap(), "900150983cd24fb0d6963f7d28e17f72");
    std::fs::remove_dir_all(&dir).unwrap();
}

fn entry(name: &str, size: u64) -> Entry {
    Entry {
        path: PathBuf::from("/d").join(name),
        size,
    }
}

#[test]
fn archives_are_told_from_partial_and_hidden_files() {
    covers(&[ids::mods::watch::KINDS]);
    assert!(is_archive("A.7z") && is_archive("a.ZIP") && is_archive("a.rar"));
    for no in [
        "a.7z.part",
        "a.crdownload",
        "a.7z.opdownload",
        ".a.7z",
        "notes.txt",
        "a.7z.tmp",
    ] {
        assert!(!is_archive(no), "{no}");
    }
}

#[test]
fn a_new_archive_is_ready_once_its_size_has_settled() {
    covers(&[ids::mods::watch::READY]);
    let mut p = Poller::new();
    p.baseline(&[entry("old.7z", 5)]);
    assert_eq!(
        p.poll(&[entry("old.7z", 5), entry("new.7z", 100)]),
        Vec::<Entry>::new()
    );
    assert_eq!(
        p.poll(&[entry("old.7z", 5), entry("new.7z", 250)]),
        Vec::<Entry>::new(),
        "still growing"
    );
    let ready = p.poll(&[entry("old.7z", 5), entry("new.7z", 250)]);
    assert_eq!(ready, vec![entry("new.7z", 250)]);
    assert_eq!(
        p.poll(&[entry("new.7z", 250)]),
        Vec::<Entry>::new(),
        "reported once"
    );
}

#[test]
fn empty_and_partial_files_are_never_ready() {
    covers(&[ids::mods::watch::PARTIAL]);
    let mut p = Poller::new();
    let l = [
        entry("z.7z", 0),
        entry("a.7z.part", 9),
        entry("b.crdownload", 9),
    ];
    assert_eq!(p.poll(&l), Vec::<Entry>::new());
    assert_eq!(p.poll(&l), Vec::<Entry>::new());
}

#[test]
fn a_single_scan_takes_every_archive_without_waiting() {
    let mut p = Poller::new();
    let got = p.take_all(&[entry("a.7z", 1), entry("n.txt", 1), entry("b.zip", 2)]);
    assert_eq!(got.len(), 2);
    assert_eq!(p.take_all(&[entry("a.7z", 1)]), Vec::<Entry>::new());
}

#[test]
fn download_folders_follow_the_xdg_file_then_home_then_the_instance() {
    covers(&[ids::mods::watch::FOLDERS]);
    let env = |k: &str| (k == "HOME").then(|| "/home/u".to_owned());
    let dirs = download_dirs(
        &env,
        Some("# c\nXDG_DOWNLOAD_DIR=\"$HOME/Herunterladen\"\n"),
        Some(PathBuf::from("/inst/downloads")),
    );
    assert_eq!(
        dirs,
        vec![
            PathBuf::from("/home/u/Herunterladen"),
            PathBuf::from("/home/u/Downloads"),
            PathBuf::from("/inst/downloads"),
        ]
    );
    let none = download_dirs(&|_| None, None, None);
    assert_eq!(none, Vec::<PathBuf>::new());
    let dup = download_dirs(&env, Some("XDG_DOWNLOAD_DIR=\"$HOME/Downloads\""), None);
    assert_eq!(dup, vec![PathBuf::from("/home/u/Downloads")]);
}

#[test]
fn wanted_files_come_from_enabled_missing_mods_with_a_file_source() {
    covers(&[ids::mods::watch::WANTED]);
    let list = ModList::parse(
        r#"
schema = "raul-modlist/1"
id = "t"
name = "T"
game = "fnv"
target = "vanilla"
plugins = "loot"
[[mods]]
id = "n"
name = "N"
source = { type = "nexus", game = "newvegas", mod = 1, file = 2, file_name = "N.7z", size = 9, md5 = "abcdefabcdefabcdefabcdefabcdefab" }
[[mods]]
id = "m"
name = "M"
source = { type = "manual", file_name = "M.zip" }
[[mods]]
id = "present"
name = "P"
source = { type = "manual", file_name = "P.zip" }
[[mods]]
id = "tool"
name = "Tool"
source = { type = "generated", tool = "lodwright-rs" }
"#,
    )
    .unwrap();
    let missing: BTreeSet<String> = ["n", "m", "tool"].map(String::from).into();
    let got = wanted(&list, &missing);
    let ids: Vec<&str> = got.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids, ["n", "m"]);
    assert_eq!(
        got[0].md5.as_deref(),
        Some("abcdefabcdefabcdefabcdefabcdefab"),
        "md5 is carried over"
    );
    assert_eq!(got[0].nexus, Some(("newvegas".into(), 1, Some(2))));
}

#[test]
fn only_a_direct_https_address_to_an_archive_is_fetched_without_a_person() {
    covers(&[ids::mods::watch::HTTPS]);
    assert!(is_direct(
        "https://github.com/o/r/releases/download/v1/x.7z"
    ));
    assert!(is_direct("https://cdn.example/files/x.zip?token=1"));
    assert!(!is_direct("http://moddb.com/mods/x/downloads/y"));
    assert!(!is_direct(
        "https://www.nexusmods.com/newvegas/mods/1?tab=files"
    ));
    assert_eq!(
        name_of_url("https://h/a/My%20Mod.7z?x=1").as_deref(),
        Some("My Mod.7z")
    );
}

#[test]
fn an_entry_with_a_pattern_is_wanted_by_it() {
    let list = ModList::parse(
        r#"
schema = "raul-modlist/1"
id = "t"
name = "T"
game = "fnv"
target = "vanilla"
plugins = "loot"
[[mods]]
id = "ui"
name = "UI"
source = { type = "manual", file_pattern = "Vanilla_UI_Plus_New_Vegas_*.7z" }
"#,
    )
    .unwrap();
    let missing: BTreeSet<String> = ["ui"].map(String::from).into();
    let got = wanted(&list, &missing);
    assert_eq!(
        got.len(),
        1,
        "a pattern alone is something to recognise it by"
    );
    assert_eq!(
        got[0].pattern.as_deref(),
        Some("Vanilla_UI_Plus_New_Vegas_*.7z")
    );
    assert_eq!(got[0].file_name, None);
}
