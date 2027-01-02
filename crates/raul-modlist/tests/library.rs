// SPDX-License-Identifier: GPL-3.0-only
//! Lists by name.

use raul_modlist::library::{Library, LibraryError, Origin, read_list};
use raul_modlist::{BUNDLED_IDS, ModList};
use raul_testkit as _;

fn list(id: &str) -> ModList {
    ModList::parse(&format!(
        "schema = \"raul-modlist/1\"\nid = \"{id}\"\nname = \"Made up\"\ngame = \"fnv\"\ntarget = \"vanilla\"\n\
         plugins = \"loot\"\n"
    ))
    .unwrap()
}

#[test]
fn a_saved_list_is_found_by_its_name_after_those_raul_carries() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("lists");
    let library = Library::new(Some(folder.clone()));
    assert_eq!(library.lists().len(), BUNDLED_IDS.len());
    let made = list("made-up");
    assert_eq!(library.save(&made).unwrap(), folder.join("made-up.toml"));
    assert_eq!(library.get("made-up").unwrap(), made);
    std::fs::write(folder.join("broken.toml"), "schema = 1").unwrap();
    std::fs::write(folder.join("essentials.toml"), made.to_text()).unwrap();
    let lists = library.lists();
    let names: Vec<&str> = lists.iter().map(|shelf| shelf.id.as_str()).collect();
    assert_eq!(names[..BUNDLED_IDS.len()], *BUNDLED_IDS);
    assert_eq!(names[BUNDLED_IDS.len()..], ["broken", "made-up"]);
    let broken = &lists[BUNDLED_IDS.len()];
    assert_eq!(broken.origin, Origin::Saved);
    assert!(broken.list.as_ref().unwrap_err().contains("broken.toml"));
    // A file cannot stand in for a list that Raul carries.
    assert_eq!(library.get("essentials").unwrap().id, "essentials");
    assert_ne!(library.get("essentials").unwrap().name, "Made up");
    assert!(library.save(&list("essentials")).is_err());
}

#[test]
fn a_name_never_becomes_a_path() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(temp.path().join("other.toml"), list("other").to_text()).unwrap();
    let folder = temp.path().join("lists");
    std::fs::create_dir(&folder).unwrap();
    let library = Library::new(Some(folder));
    for name in ["../other", "../other.toml", "", "."] {
        let error = library.get(name).unwrap_err();
        assert!(matches!(&error, LibraryError::Unknown { .. }), "{error}");
    }
    let why = Library::default().get("nothing").unwrap_err().to_string();
    assert!(why.contains("beautiful"), "{why}");
}

#[test]
fn a_file_that_holds_no_list_is_named() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("list.toml");
    assert!(read_list(&file).is_err());
    std::fs::write(&file, "name = \"Made up\"").unwrap();
    let why = read_list(&file).unwrap_err().to_string();
    assert!(why.contains("list.toml") && why.contains("schema"), "{why}");
    assert!(Library::default().save(&list("made-up")).is_err());
}

#[test]
fn a_file_of_16_mib_is_read_and_one_byte_more_is_no_list() {
    const MOST: usize = 16 * 1024 * 1024;
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("list.toml");
    // A list with a long comment after it.
    let mut text = format!("{}#", list("made-up").to_text());
    text.push_str(&"x".repeat(MOST - text.len()));
    std::fs::write(&file, &text).unwrap();
    assert_eq!(read_list(&file).unwrap().id, "made-up");
    text.push('x');
    std::fs::write(&file, &text).unwrap();
    let why = read_list(&file).unwrap_err().to_string();
    assert!(why.contains("larger than 16777216 bytes"), "{why}");
}

#[test]
fn a_saved_list_is_deleted_and_put_back() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("lists");
    let library = Library::new(Some(folder.clone()));
    let made = list("made-up");
    let file = library.save(&made).unwrap();
    assert!(library.put_back("made-up").is_err(), "nothing was deleted");
    let kept = library.delete("made-up").unwrap();
    assert!(kept.is_file() && !file.exists());
    assert!(library.get("made-up").is_err());
    assert_eq!(library.lists().len(), BUNDLED_IDS.len());
    assert_eq!(library.deleted(), ["made-up"]);
    assert_eq!(library.put_back("made-up").unwrap(), file);
    assert_eq!(library.get("made-up").unwrap(), made);
    assert_eq!(library.deleted(), Vec::<String>::new());
}

#[test]
fn a_deleted_list_is_not_put_over_one_that_has_its_name_again() {
    let temp = tempfile::tempdir().unwrap();
    let library = Library::new(Some(temp.path().to_owned()));
    let (old, mut new) = (list("made-up"), list("made-up"));
    new.name = "Another one".to_owned();
    library.save(&old).unwrap();
    let kept = library.delete("made-up").unwrap();
    library.save(&new).unwrap();
    let why = library.put_back("made-up").unwrap_err().to_string();
    assert!(
        why.contains("again") && why.contains(&kept.display().to_string()),
        "{why}"
    );
    assert_eq!(library.get("made-up").unwrap(), new);
    assert_eq!(read_list(&kept).unwrap(), old);
    // The one that is deleted last is the one that comes back.
    library.delete("made-up").unwrap();
    library.put_back("made-up").unwrap();
    assert_eq!(library.get("made-up").unwrap(), new);
}

#[test]
fn a_file_that_is_not_a_toml_list_is_ignored() {
    let temp = tempfile::tempdir().unwrap();
    let folder = temp.path().join("lists");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("notes.txt"), "not a list").unwrap();
    std::fs::write(folder.join("made-up.toml"), list("made-up").to_text()).unwrap();
    let library = Library::new(Some(folder));
    let lists = library.lists();
    let names: Vec<&str> = lists.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(names[BUNDLED_IDS.len()..], ["made-up"]);
}

#[test]
fn only_a_saved_list_is_deleted_and_no_name_is_a_path() {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(temp.path().join("other.toml"), list("other").to_text()).unwrap();
    let library = Library::new(Some(temp.path().join("lists")));
    let why = library.delete("essentials").unwrap_err();
    assert!(matches!(&why, LibraryError::NotMoved(_)), "{why}");
    for name in ["../other", "", ".", "deleted"] {
        let why = library.delete(name).unwrap_err();
        assert!(matches!(&why, LibraryError::Unknown { .. }), "{why}");
        let why = library.put_back(name).unwrap_err();
        assert!(matches!(&why, LibraryError::Unknown { .. }), "{why}");
    }
    assert!(temp.path().join("other.toml").is_file());
}
