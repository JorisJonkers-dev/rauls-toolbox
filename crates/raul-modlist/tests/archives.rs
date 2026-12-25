// SPDX-License-Identifier: GPL-3.0-only
//! The archives of a downloads folder on a made-up list.

use std::path::Path;

use raul_modlist::ModList;
use raul_modlist::archives::{check, copy_in, files_in, remember, staged};
use raul_modlist::install::wants_of;
use raul_modlist::matcher::NoLookup;
use raul_testkit as _;

/// The start of a zip file, and three more bytes.
const ZIP: &[u8] = b"PK\x03\x04abc";

fn list(sources: &[&str]) -> ModList {
    let mut text = String::from(
        "schema = \"raul-modlist/1\"\nid = \"made-up\"\nname = \"Made up\"\ngame = \"fnv\"\ntarget = \"vanilla\"\n\
         plugins = \"loot\"\nrequires = [\"fnv\"]\n",
    );
    for (at, source) in sources.iter().enumerate() {
        let entry = [
            "[[mods]]".to_owned(),
            format!("id = \"mod-{at}\""),
            format!("name = \"Mod {at}\""),
            format!("source = {source}\n"),
        ];
        text.push_str(&entry.join("\n"));
    }
    ModList::parse(&text).unwrap()
}

fn write(folder: &Path, name: &str, bytes: &[u8]) {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join(name), bytes).unwrap();
}

#[test]
fn an_archive_is_found_by_its_name_and_one_that_differs_from_the_list_is_named_and_not_used() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("downloads");
    let list = list(&[
        "{ type = \"nexus\", game = \"newvegas\", mod = 7, file = 70, file_name = \"Roads.zip\", size = 7 }",
        "{ type = \"nexus\", game = \"newvegas\", mod = 8, file = 80, file_name = \"Signs.zip\", size = 99 }",
    ]);
    let none = staged(temp.path(), &folder, &list, &NoLookup, true).unwrap();
    assert_eq!(none.chosen.len(), 0);
    write(&folder, "Roads.zip", ZIP);
    write(&folder, "Signs.zip", ZIP);
    write(&folder, "Signs.zip.meta", b"");
    write(&folder, "Fog.zip.raul-part", ZIP);
    assert_eq!(files_in(&folder).unwrap().len(), 2);
    let found = staged(temp.path(), &folder, &list, &NoLookup, true).unwrap();
    assert_eq!(found.chosen["mod-0"].archive, "Roads.zip");
    assert!(!found.chosen.contains_key("mod-1"));
    assert_eq!(
        (found.unfit[0].id.as_str(), found.unfit[0].archive.as_str()),
        ("mod-1", "Signs.zip")
    );
    assert!(found.unfit[0].why.contains("99"), "{:?}", found.unfit);
}

#[test]
fn a_file_is_the_one_of_the_list_when_its_size_and_its_checksums_say_so() {
    let temp = tempfile::tempdir().unwrap();
    write(temp.path(), "Roads.zip", ZIP);
    let file = temp.path().join("Roads.zip");
    let mut want = wants_of(&list(&["{ type = \"manual\", file_name = \"Roads.zip\" }"])).remove(0);
    assert_eq!(check(&file, &want), Ok(()));
    want.sha256 = Some("0".repeat(64));
    let why = check(&file, &want).unwrap_err();
    assert!(
        why.contains("sha256") && why.contains("the list says 000"),
        "{why}"
    );
    want.md5 = Some("0".repeat(32));
    assert!(check(&file, &want).unwrap_err().contains("md5"));
    want.size = Some(8);
    assert_eq!(
        check(&file, &want).unwrap_err(),
        "it has 7 bytes, and the list says 8"
    );
    assert!(
        check(&temp.path().join("none.zip"), &want)
            .unwrap_err()
            .contains("cannot be read")
    );
}

#[test]
fn a_file_is_copied_in_whole_and_right_or_not_at_all() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("downloads");
    write(temp.path(), "browser.zip", ZIP);
    write(temp.path(), "page.zip", b"<html>not found</html>");
    let want = wants_of(&list(&["{ type = \"manual\", file_name = \"Roads.zip\" }"])).remove(0);
    let copy = |file: &str, name: &str| copy_in(&temp.path().join(file), &folder, name, &want);
    assert!(
        copy("page.zip", "Roads.zip")
            .unwrap_err()
            .contains("no whole archive")
    );
    assert!(
        copy("browser.zip", "../Roads.zip")
            .unwrap_err()
            .contains("no name")
    );
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
    let kept = copy("browser.zip", "Roads.zip").unwrap();
    assert_eq!(std::fs::read(kept).unwrap(), ZIP);
    assert!(temp.path().join("browser.zip").is_file());
    let why = copy("browser.zip", "Roads.zip").unwrap_err();
    assert!(why.contains("another file called `Roads.zip`"), "{why}");
}

#[test]
fn a_file_that_the_list_cannot_name_is_known_again_by_its_checksum() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("downloads");
    let list = list(&["{ type = \"nexus\", game = \"newvegas\", mod = 7 }"]);
    write(&folder, "something else.zip", ZIP);
    let look = || staged(temp.path(), &folder, &list, &NoLookup, false).unwrap();
    assert_eq!(look().chosen.len(), 0);
    remember(
        temp.path(),
        "made-up",
        "mod-0",
        &folder.join("something else.zip"),
    )
    .unwrap();
    assert_eq!(look().chosen["mod-0"].archive, "something else.zip");
}
